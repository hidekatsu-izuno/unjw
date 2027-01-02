use std::net::{Ipv4Addr, Ipv6Addr};

use unjw::wasm::archive_runtime::{self as abi, Import, uri};
use wasmtime::{Caller, Linker, Result, error::Context};

use super::http::{GuestArray, char_array, units};

mod construct;
mod resolution;
mod rest;
pub(super) use rest::link as link_rest;
mod value;
pub(super) use resolution::{RedirectView, guest_fields, request_address, resolve_http};

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    resolution::link(linker)?;
    linker.func_wrap(
        abi::MODULE,
        Import::RmiEndpoint.name(),
        |mut caller: Caller<'_, T>, input: GuestArray| -> Result<_> {
            let raw = read(&mut caller, &input)?;
            let Some((local, port, host, prefix, name)) = rmi_name(&raw) else {
                return Ok((-1, 0, None, None, None));
            };
            let host = char_array(&mut caller, &input, host.encode_utf16())?;
            let prefix = char_array(&mut caller, &input, prefix.encode_utf16())?;
            let name = if name.is_empty() {
                None
            } else {
                Some(char_array(&mut caller, &input, name.encode_utf16())?)
            };
            Ok((local, port, Some(host), Some(prefix), name))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::UriCheckVersioned.name(),
        check_uri::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::UriCheckServer.name(),
        |mut caller: Caller<'_, T>, input: GuestArray| {
            let text = read(&mut caller, &input)?;
            match construct::server_error(&text) {
                None => Ok((-1, None)),
                Some((reason, index)) => Ok((
                    index,
                    Some(char_array(&mut caller, &input, reason.encode_utf16())?),
                )),
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::UriAuthorityParts.name(),
        |mut caller: Caller<'_, T>,
         scheme: Option<GuestArray>,
         authority: Option<GuestArray>,
         path: Option<GuestArray>,
         query: Option<GuestArray>,
         fragment: Option<GuestArray>,
         release: i32,
         template: GuestArray| {
            let scheme = read_optional(&mut caller, scheme)?;
            let authority = read_optional(&mut caller, authority)?;
            let path = read_optional(&mut caller, path)?;
            let query = read_optional(&mut caller, query)?;
            let fragment = read_optional(&mut caller, fragment)?;
            let value = construct::Components {
                scheme: scheme.as_deref(),
                authority: construct::Authority::Registry(authority.as_deref()),
                path: path.as_deref(),
                query: query.as_deref(),
                fragment: fragment.as_deref(),
            }
            .construct(release);
            constructed_parts(&mut caller, &template, value)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::UriServerParts.name(),
        |mut caller: Caller<'_, T>,
         scheme: Option<GuestArray>,
         user_info: Option<GuestArray>,
         host: Option<GuestArray>,
         port: i32,
         path: Option<GuestArray>,
         query: Option<GuestArray>,
         fragment: Option<GuestArray>,
         release: i32,
         template: GuestArray| {
            let scheme = read_optional(&mut caller, scheme)?;
            let user_info = read_optional(&mut caller, user_info)?;
            let host = read_optional(&mut caller, host)?;
            let path = read_optional(&mut caller, path)?;
            let query = read_optional(&mut caller, query)?;
            let fragment = read_optional(&mut caller, fragment)?;
            let value = construct::Components {
                scheme: scheme.as_deref(),
                authority: construct::Authority::Server {
                    user_info: user_info.as_deref(),
                    host: host.as_deref(),
                    port,
                },
                path: path.as_deref(),
                query: query.as_deref(),
                fragment: fragment.as_deref(),
            }
            .construct(release);
            constructed_parts(&mut caller, &template, value)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::UriSpecificParts.name(),
        |mut caller: Caller<'_, T>,
         scheme: Option<GuestArray>,
         part: Option<GuestArray>,
         fragment: Option<GuestArray>,
         release: i32,
         template: GuestArray| {
            let scheme = read_optional(&mut caller, scheme)?;
            let part = read_optional(&mut caller, part)?;
            let fragment = read_optional(&mut caller, fragment)?;
            let value = construct::specific(
                scheme.as_deref(),
                part.as_deref(),
                fragment.as_deref(),
                release,
            );
            constructed_parts(&mut caller, &template, value)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::UriComponent.name(),
        |mut caller: Caller<'_, T>, input: GuestArray, component: i32, decoded: i32| {
            let text = read(&mut caller, &input)?;
            if component == uri::ASCII {
                let normalized = icu_normalizer::ComposingNormalizer::new_nfc().normalize(&text);
                let ascii = escape(normalized.as_bytes(), |byte| byte.is_ascii());
                return char_array(&mut caller, &input, ascii.encode_utf16()).map(Some);
            }
            let parsed = parse(&text).ok().context("invalid stored URI")?;
            let raw = match component {
                uri::SCHEME => parsed.scheme,
                uri::SPECIFIC => Some(parsed.specific),
                uri::AUTHORITY => parsed.authority,
                uri::USER_INFO => parsed.server.and_then(|server| server.user_info),
                uri::HOST => parsed.server.map(|server| server.host),
                uri::PATH => parsed.path,
                uri::QUERY => parsed.query,
                uri::FRAGMENT => parsed.fragment,
                _ => wasmtime::bail!("invalid URI component"),
            };
            raw.map(|value| {
                let value = if decoded != 0 {
                    decode_component(value, component, decoded)
                } else {
                    value.to_owned()
                };
                char_array(&mut caller, &input, value.encode_utf16())
            })
            .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::UriPort.name(),
        |mut caller: Caller<'_, T>, input: GuestArray| -> Result<i32> {
            let text = read(&mut caller, &input)?;
            let parsed = parse(&text).ok().context("invalid stored URI")?;
            Ok(parsed.server.map_or(-1, |server| server.port))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::FileUriPath.name(),
        |mut caller: Caller<'_, T>, input: GuestArray, root_only: i32| {
            let text = read(&mut caller, &input)?;
            let parsed = parse(&text).ok().context("invalid stored URI")?;
            let (status, value) = match file_path(parsed, root_only != 0) {
                Ok(path) => (uri::FILE_OK, path),
                Err(message) if message.is_empty() => (uri::FILE_NULL_SCHEME, String::new()),
                Err(message) => (uri::FILE_ARGUMENT, message.to_owned()),
            };
            char_array(&mut caller, &input, value.encode_utf16()).map(|array| (status, array))
        },
    )?;
    Ok(())
}

// Only loopback endpoints participate in the per-runtime registry.
// A syntactically valid remote endpoint must never resolve to a local binding.
fn rmi_name(raw: &str) -> Option<(i32, i32, &str, String, String)> {
    let uri = parse(raw).ok()?;
    if uri.scheme.is_some_and(|s| !s.eq_ignore_ascii_case("rmi"))
        || uri.query.is_some() || uri.fragment.is_some()
    {
        return None;
    }
    let path = uri.path?;
    let name = decode(path.strip_prefix('/').unwrap_or(path), false);
    let (host, port) = match (uri.server, uri.authority) {
        (Some(s), _) if s.user_info.is_none() => (s.host, s.port),
        (None, None | Some("")) => ("", -1),
        (None, Some(a)) if a.starts_with(':') => ("localhost", a[1..].parse().ok()?),
        _ => return None,
    };
    let port = if port < 0 { 1099 } else { port };
    let prefix = if port > 0 { format!("//{host}:{port}/") }
        else if host.is_empty() { "/".to_string() } else { format!("//{host}/") };
    let local = host.is_empty() || host.eq_ignore_ascii_case("localhost")
        || matches!(host, "127.0.0.1" | "[::1]");
    let port = if port == 0 { 1099 } else { port };
    Some((if local { port } else { -2 }, port, host, prefix, name))
}

fn check_uri<T>(
    mut caller: Caller<'_, T>,
    input: GuestArray,
    release: i32,
) -> Result<(i32, Option<GuestArray>)> {
    let text = read(&mut caller, &input)?;
    match construct::validate(&text, release, false) {
        Ok(()) => Ok((-1, None)),
        Err((reason, offset)) => {
            let index = offset.map_or(-1, |i| text[..i].encode_utf16().count() as i32);
            Ok((
                index,
                Some(char_array(&mut caller, &input, reason.encode_utf16())?),
            ))
        }
    }
}

fn read<T>(caller: &mut Caller<'_, T>, input: &GuestArray) -> Result<String> {
    Ok(String::from_utf16_lossy(&units(caller, input)?))
}

fn constructed_parts<T>(
    caller: &mut Caller<'_, T>,
    template: &GuestArray,
    value: construct::Constructed,
) -> Result<(GuestArray, i32, Option<GuestArray>)> {
    let text = char_array(caller, template, value.text.encode_utf16())?;
    if let Some((reason, index)) = value.error {
        let reason = char_array(caller, template, reason.encode_utf16())?;
        Ok((text, index, Some(reason)))
    } else {
        Ok((text, -1, None))
    }
}

fn read_optional<T>(
    caller: &mut Caller<'_, T>,
    value: Option<GuestArray>,
) -> Result<Option<String>> {
    value.map(|value| read(caller, &value)).transpose()
}

pub(super) fn cookie_uri_value(first: &str, second: Option<&str>) -> Result<i32> {
    let first = first.encode_utf16().collect::<Vec<_>>();
    let second = second.map(|s| s.encode_utf16().collect::<Vec<_>>());
    value::operation(&first, second.as_deref())
}

pub(super) fn cookie_target(
    text: &str,
) -> Option<(Option<&str>, Option<&str>, Option<String>, i32)> {
    let uri = parse(text).ok()?;
    Some((
        uri.scheme,
        uri.server.map(|server| server.host),
        uri.path.map(|path| decode(path, false)),
        uri.server.map_or(-1, |server| server.port),
    ))
}

pub(super) fn proxy_target(
    text: &str,
) -> std::result::Result<(&str, std::borrow::Cow<'_, str>), String> {
    let uri = parse(text)
        .ok()
        .ok_or_else(|| "invalid stored URI".to_owned())?;
    let host = uri.server.map(|server| server.host.into()).or_else(|| {
        uri.authority.map(|authority| {
            let authority = decode(authority, true);
            let start = authority.find('@').map_or(0, |index| index + 1);
            let host = &authority[start..];
            host.rsplit_once(':')
                .map_or(host, |(host, _)| host)
                .to_owned()
                .into()
        })
    });
    match (uri.scheme, host) {
        (Some(scheme), Some(host)) => Ok((scheme, host)),
        (scheme, host) => Err(format!(
            "protocol = {} host = {}",
            scheme.unwrap_or("null"),
            host.as_deref().unwrap_or("null")
        )),
    }
}

struct Uri<'a> {
    scheme: Option<&'a str>,
    specific: &'a str,
    authority: Option<&'a str>,
    server: Option<Server<'a>>,
    path: Option<&'a str>,
    query: Option<&'a str>,
    fragment: Option<&'a str>,
}

#[derive(Clone, Copy)]
struct Server<'a> {
    user_info: Option<&'a str>,
    host: &'a str,
    port: i32,
}

type SyntaxError = (&'static str, usize);

/// Information lost when formatting the HTTP/1.1 request target. The
/// negotiated protocol can change on each hop, including after h2c upgrade.
#[derive(Clone, Copy, Default)]
pub(super) struct TargetForm {
    pub empty_path: bool,
    pub empty_query: bool,
    // java.net.URI can retain ports too large for a transport socket.
    pub port: i32,
}

pub(super) enum TargetError {
    Invalid,
    MissingAuthority,
    MissingHost,
}

/// Build the transport URI independently of the Java-visible request address.
/// User information and fragments are never part of the HTTP request target.
pub(super) fn http_target(
    text: &str,
    redirect_from: Option<&str>,
) -> Result<(String, TargetForm), TargetError> {
    let parsed = parse(text).map_err(|_| TargetError::Invalid)?;
    let scheme = parsed.scheme.ok_or(TargetError::Invalid)?;
    transport_target(&parsed, scheme, redirect_from)
}

/// Validate the Java URI before formatting the HTTP/1.1 upgrade request.
/// Preserve the source URI for the proxy selector and handshake response.
pub(super) fn websocket_target(
    text: &str,
    include_address: impl FnOnce() -> bool,
) -> Result<(String, String), String> {
    let parsed = parse(text).map_err(|_| format!("invalid URI: {text}"))?;
    let scheme = parsed.scheme.unwrap_or("null");
    let http = if scheme.eq_ignore_ascii_case("ws") {
        "http"
    } else if scheme.eq_ignore_ascii_case("wss") {
        "https"
    } else {
        return Err(format!("invalid URI scheme: {scheme}"));
    };
    if parsed.server.is_none() || parsed.fragment.is_some() {
        let reason = if parsed.server.is_none() {
            "URI must contain a host"
        } else {
            "URI must not contain a fragment"
        };
        return Err(if include_address() {
            format!("{reason}: {text}")
        } else {
            reason.to_owned()
        });
    }
    let (target, _) =
        transport_target(&parsed, http, None).map_err(|_| format!("invalid URI: {text}"))?;
    Ok((format!("{http}{}", &text[scheme.len()..]), target))
}

fn transport_target(
    parsed: &Uri<'_>,
    scheme: &str,
    redirect_from: Option<&str>,
) -> Result<(String, TargetForm), TargetError> {
    use std::fmt::Write;
    // The redirect filter compares raw authorities only for matching schemes.
    // Endpoint validation happens later, when constructing the next exchange.
    if let Some(previous) = redirect_from
        && scheme.eq_ignore_ascii_case(previous)
        && parsed.authority.is_none()
    {
        return Err(TargetError::MissingAuthority);
    }
    let server = parsed.server.ok_or(TargetError::MissingHost)?;
    let mut target = String::with_capacity(parsed.specific.len() + scheme.len() + 2);
    write!(target, "{scheme}://{}", server.host).expect("writing to String");
    if server.port >= 0 {
        write!(target, ":{}", server.port).expect("writing to String");
    }
    let mut append = |part: &str| {
        if part.is_ascii() {
            target.push_str(part);
        } else {
            let normalized = icu_normalizer::ComposingNormalizer::new_nfc().normalize(part);
            target.push_str(&escape(normalized.as_bytes(), |byte| byte.is_ascii()));
        }
    };
    let path = parsed.path.ok_or(TargetError::Invalid)?;
    append(if path.is_empty() { "/" } else { path });
    if let Some(query) = parsed.query.filter(|query| !query.is_empty()) {
        append("?");
        append(query);
    }
    Ok((
        target,
        TargetForm {
            port: server.port,
            empty_path: path.is_empty(),
            empty_query: parsed.query == Some(""),
        },
    ))
}

fn parse(text: &str) -> std::result::Result<Uri<'_>, SyntaxError> {
    let (head, fragment) = text
        .split_once('#')
        .map_or((text, None), |(head, frag)| (head, Some(frag)));
    let colon = head
        .find(':')
        .filter(|&index| !head[..index].contains(['/', '?']));
    let (scheme, offset) = if let Some(index) = colon {
        let scheme = &head[..index];
        if scheme.is_empty() {
            return Err(("Expected scheme name", 0));
        }
        if !scheme
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphabetic)
        {
            return Err(("Illegal character in scheme name", 0));
        }
        if let Some(invalid) = scheme
            .bytes()
            .position(|byte| !byte.is_ascii_alphanumeric() && !matches!(byte, b'+' | b'-' | b'.'))
        {
            return Err(("Illegal character in scheme name", invalid));
        }
        (Some(scheme), index + 1)
    } else {
        (None, 0)
    };
    let specific = &head[offset..];
    let mut uri = Uri {
        scheme,
        specific,
        authority: None,
        server: None,
        path: None,
        query: None,
        fragment,
    };
    if scheme.is_some() && !specific.starts_with('/') {
        if specific.is_empty() {
            return Err(("Expected scheme-specific part", offset));
        }
        validate(specific, offset, "Illegal character in opaque part", broad)?;
    } else {
        let (body, query) = specific
            .split_once('?')
            .map_or((specific, None), |(body, query)| (body, Some(query)));
        let (path, start) = if let Some(rest) = body.strip_prefix("//") {
            let authority_end = rest.find('/').unwrap_or(rest.len());
            let authority = &rest[..authority_end];
            if authority.is_empty() && rest.is_empty() && query.is_none() && fragment.is_none() {
                return Err(("Expected authority", offset + 2));
            }
            validate_authority(authority, offset + 2)?;
            if !authority.is_empty() {
                uri.authority = Some(authority);
                uri.server = server(authority);
                if let Some(bracket) = authority.find(['[', ']'])
                    && uri.server.is_none()
                {
                    return Err(("Malformed IPv6 address", offset + 2 + bracket));
                }
            }
            (&rest[authority_end..], offset + 2 + authority_end)
        } else {
            (body, offset)
        };
        validate(path, start, "Illegal character in path", path_char)?;
        if let Some(query) = query {
            validate(
                query,
                offset + body.len() + 1,
                "Illegal character in query",
                broad,
            )?;
        }
        uri.path = Some(path);
        uri.query = query;
    }
    if let Some(fragment) = fragment {
        validate(
            fragment,
            head.len() + 1,
            "Illegal character in fragment",
            broad,
        )?;
    }
    Ok(uri)
}

fn validate_authority(text: &str, offset: usize) -> std::result::Result<(), SyntaxError> {
    const REASON: &str = "Illegal character in authority";
    let permitted = |byte| broad(byte) && byte != b'?';
    // Only the host may contain a bracketed IPv6 literal. In particular,
    // a raw '%' in user info must never be treated as a scope delimiter.
    if let Some((user, _)) = text.split_once('@')
        && user.contains(['[', ']'])
    {
        validate(user, offset, "Illegal character in user info", path_char)?;
    }
    if let Some(start) = text.find('[') {
        let end = text[start..]
            .find(']')
            .map_or(text.len(), |end| start + end + 1);
        validate(&text[..start], offset, REASON, permitted)?;
        if !text.as_bytes()[start..end]
            .iter()
            .all(|&byte| permitted(byte) || byte == b'%')
        {
            return Err((REASON, offset + start));
        }
        validate(&text[end..], offset + end, REASON, permitted)
    } else {
        validate(text, offset, REASON, permitted)
    }
}

fn escape_byte(bytes: &[u8]) -> Option<u8> {
    let [high, low, ..] = bytes else { return None };
    let high = char::from(*high).to_digit(16)?;
    let low = char::from(*low).to_digit(16)?;
    Some(((high << 4) | low) as u8)
}

fn validate(
    text: &str,
    start: usize,
    reason: &'static str,
    permitted: impl Fn(u8) -> bool,
) -> std::result::Result<(), SyntaxError> {
    for (index, ch) in text.char_indices() {
        if ch == '%' {
            if escape_byte(&text.as_bytes()[index + 1..]).is_none() {
                return Err(("Malformed escape pair", start + index));
            }
        } else if ch.is_ascii() && !permitted(ch as u8)
            || !ch.is_ascii() && (ch.is_whitespace() || ch.is_control())
        {
            return Err((reason, start + index));
        }
    }
    Ok(())
}

fn server(authority: &str) -> Option<Server<'_>> {
    let (user_info, address) = authority
        .split_once('@')
        .map_or((None, authority), |(user, address)| (Some(user), address));
    let (host, suffix) = if let Some(address_without_bracket) = address.strip_prefix('[') {
        let closing = address_without_bracket.find(']')? + 2;
        let ip = &address[1..closing - 1];
        let ipv6 = if let Some((ip, scope)) = ip.split_once('%') {
            if scope.is_empty() || !scope.bytes().all(scope_char) {
                return None;
            }
            ip
        } else {
            ip
        };
        parse_ipv6(ipv6).then_some(())?;
        (&address[..closing], &address[closing..])
    } else {
        let end = address.find(':').unwrap_or(address.len());
        let host = &address[..end];
        let labels = host.strip_suffix('.').unwrap_or(host);
        if labels.is_empty()
            || !labels.split('.').all(|label| {
                !label.is_empty()
                    && !label.starts_with('-')
                    && !label.ends_with('-')
                    && label
                        .bytes()
                        .all(|ch| ch.is_ascii_alphanumeric() || ch == b'-')
            })
        {
            return None;
        }
        if labels.contains('.')
            && labels
                .rsplit_once('.')
                .is_some_and(|(_, tld)| tld.as_bytes()[0].is_ascii_digit())
            && parse_ipv4(host).is_none()
        {
            return None;
        }
        (host, &address[end..])
    };
    let port = match suffix {
        "" | ":" => -1,
        port => {
            let port = port.strip_prefix(':')?;
            if !port.bytes().all(|byte| byte.is_ascii_digit()) {
                return None;
            }
            port.parse().ok()?
        }
    };
    Some(Server {
        user_info,
        host,
        port,
    })
}

fn scope_char(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b'-')
}

fn parse_ipv4(host: &str) -> Option<Ipv4Addr> {
    let mut labels = host.split('.');
    let mut octets = [0; 4];
    for octet in &mut octets {
        let label = labels.next()?;
        if !label.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        *octet = label.parse().ok()?;
    }
    labels.next().is_none().then(|| octets.into())
}

fn parse_ipv6(host: &str) -> bool {
    if host.parse::<Ipv6Addr>().is_ok() {
        return true;
    }
    host.rsplit_once(':').is_some_and(|(prefix, suffix)| {
        parse_ipv4(suffix)
            .is_some_and(|ipv4| format!("{prefix}:{ipv4}").parse::<Ipv6Addr>().is_ok())
    })
}

// InetAddress and JMX check the numeric value of each hex group, while
// URI also restricts its width. Only InetAddress limits a dotted tail
// to the 15 characters of an IPv4 literal. Never perform a DNS lookup.
pub(super) fn inet_ipv6(host: &str) -> Option<Ipv6Addr> {
    if let Ok(ip) = host.parse() {
        return Some(ip);
    }
    if !host.contains(':') || !host.is_ascii() {
        return None;
    }
    let mut normalized = String::with_capacity(45);
    let mut groups = host.split(':').peekable();
    let mut separators = 0;
    while let Some(group) = groups.next() {
        if group.contains('.') {
            if groups.peek().is_some() || group.len() > 15 {
                return None;
            }
            normalized.push_str(&parse_ipv4(group)?.to_string());
        } else if !group.is_empty() {
            let digits = group.trim_start_matches('0');
            if digits.len() > 4 {
                return None;
            }
            normalized.push_str(if digits.is_empty() { "0" } else { digits });
        }
        if groups.peek().is_some() {
            separators += 1;
            if separators > 8 {
                return None;
            }
            normalized.push(':');
        }
    }
    normalized.parse().ok()
}

fn broad(byte: u8) -> bool {
    path_char(byte) || matches!(byte, b'?' | b'[' | b']')
}

pub(super) fn path_char(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || b"-_.!~*'();:@&=+$,/".contains(&byte)
}

pub(super) fn escape(bytes: &[u8], literal: impl Fn(u8) -> bool) -> String {
    use std::fmt::Write;
    let mut text = String::with_capacity(bytes.len());
    for &byte in bytes {
        if literal(byte) {
            text.push(char::from(byte));
        } else {
            write!(text, "%{byte:02X}").expect("printing to String");
        }
    }
    text
}

fn needs_dot_prefix(path: &str) -> bool {
    path.split('/')
        .next()
        .is_some_and(|first| first.contains(':'))
}

fn decode_component(text: &str, component: i32, decoded: i32) -> String {
    if component == uri::SPECIFIC {
        // A literal scope delimiter is possible only inside the authority.
        // Brackets in the query or an opaque part must not hide escapes.
        if let Some(rest) = text.strip_prefix("//") {
            let end = rest.find(['/', '?']).unwrap_or(rest.len()) + 2;
            let mut value = decode(&text[..end], true);
            value.push_str(&decode(&text[end..], false));
            return value;
        }
        return decode(text, false);
    }
    decode(text, component == uri::AUTHORITY || decoded == uri::DECODE_PRESERVE_BRACKETS)
}

fn decode(text: &str, preserve_brackets: bool) -> String {
    let mut result = Vec::with_capacity(text.len());
    let mut rest = text.as_bytes();
    let mut brackets = false;
    while let Some((&byte, remaining)) = rest.split_first() {
        if byte == b'%'
            && !brackets
            && let Some(value) = escape_byte(remaining)
        {
            result.push(value);
            rest = &remaining[2..];
        } else {
            if preserve_brackets && byte == b'[' {
                brackets = true;
            } else if byte == b']' {
                brackets = false;
            }
            result.push(byte);
            rest = remaining;
        }
    }
    String::from_utf8(result).unwrap_or_else(|error| {
        abi::charset_decoder::decode_utf8_with_replacement(error.as_bytes())
    })
}

fn file_path(uri: Uri<'_>, root_only: bool) -> std::result::Result<String, &'static str> {
    let Some(scheme) = uri.scheme else {
        return Err(if root_only { "" } else { "URI is not absolute" });
    };
    if !root_only && uri.path.is_none() {
        return Err("URI is not hierarchical");
    }
    if !scheme.eq_ignore_ascii_case("file") {
        return Err(if root_only {
            "URI does not match this provider"
        } else {
            "URI scheme is not \"file\""
        });
    }
    if uri.authority.is_some() {
        return Err(if root_only {
            "Authority component present"
        } else {
            "URI has an authority component"
        });
    }
    let path = uri.path.ok_or("Path component is undefined")?;
    if root_only && decode(path, false) != "/" {
        return Err("Path component should be '/'");
    }
    if !root_only && uri.fragment.is_some() {
        return Err("URI has a fragment component");
    }
    if uri.query.is_some() {
        return Err(if root_only {
            "Query component present"
        } else {
            "URI has a query component"
        });
    }
    if uri.fragment.is_some() {
        return Err("Fragment component present");
    }
    if path.is_empty() {
        return Err("URI path component is empty");
    }
    // Literal UTF-8 and percent-encoded bytes can coexist in a URI path.
    let path = decode(path, false);
    if path.contains('\0') {
        return Err("Nul character not allowed");
    }
    Ok(path)
}
