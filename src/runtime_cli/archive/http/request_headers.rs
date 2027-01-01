//! Validation and wire formatting for Java HttpRequest headers.

use crate::runtime_cli::archive::object::RootedGcExt as _;
use hyper::{
    Request,
    header::{self, HeaderName, HeaderValue},
};
use unjw::wasm::archive_runtime::{Import, MODULE, http_layout as layout};
use wasmtime::{AsContextMut, Caller, Linker, Result, Rooted, StructRef, Val, error::Context};
use wasmtime_wasi_http::Error;

use crate::runtime_cli::archive::Runtime;

use super::{
    GuestArray, array, array_field, entry, pair_arrays, string, struct_like, structure, units,
};

const RESTRICTED_PROPERTY: &str = "jdk.httpclient.allowRestrictedHeaders";
const RESTRICTED: &[&str] = &["connection", "content-length", "expect", "host", "upgrade"];

#[derive(Default)]
pub(in crate::runtime_cli::archive) struct Settings {
    restrictions: Option<u8>,
    agent: Option<HeaderValue>,
    url_agent: Option<HeaderValue>,
}

#[derive(Clone, Copy)]
pub(in crate::runtime_cli) struct ArchiveRequest {
    pub(super) empty_http1_length: bool,
    pub(super) explicit_length: bool,
    pub(super) target_form: super::TargetForm,
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::InitializeHttpHeaders.name(),
        move |mut caller: Caller<'_, T>| {
            restrictions(runtime(caller.data_mut()));
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::WriteHttpRequestHeader.name(),
        move |mut caller: Caller<'_, T>,
              fields: GuestArray,
              name: GuestArray,
              value: GuestArray,
              replace: i32| {
            let mask = restrictions(runtime(caller.data_mut()));
            match validate(&mut caller, &name, &value, mask)? {
                Ok(key) => {
                    let text = units(&mut caller, &value)?;
                    let value = super::char_array_from_slice(&mut caller, &value, trim(&text))?;
                    Ok((Some(add(&mut caller, fields, name, value, &key, replace != 0)?), None))
                }
                Err(message) => Ok((None, Some(message))),
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::SetHttpRequestHeader.name(),
        move |mut caller: Caller<'_, T>, fields: GuestArray,
              mut name: Rooted<StructRef>, value: Rooted<StructRef>, replace: i32| {
            let mask = restrictions(runtime(caller.data_mut()));
            let key_chars = array_field(&mut caller, &name, 0)?;
            let value_chars = array_field(&mut caller, &value, 0)?;
            let key = match validate(&mut caller, &key_chars, &value_chars, mask)? {
                Ok(key) => key,
                Err(message) => return Ok((None, Some(message))),
            };
            // Builder copies share an immutable array until either is changed.
            // TreeMap.put keeps the first key object even on replacement.
            let mut updated = Vec::new();
            for (previous, item) in string_pairs(&mut caller, &fields)? {
                let chars = array_field(&mut caller, &previous, 0)?;
                if string(&mut caller, &chars)?.eq_ignore_ascii_case(key.as_str()) {
                    name = previous;
                    if replace != 0 {
                        continue;
                    }
                }
                updated.extend([structure(previous), structure(item)]);
            }
            updated.extend([structure(name), structure(value)]);
            Ok((Some(array(&mut caller, &fields, &updated)?), None))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::CopyHttpRequestViews.name(),
        |mut caller: Caller<'_, T>, headers: Rooted<StructRef>, template: GuestArray| {
            let wire = array_field(&mut caller, &headers, 0)?;
            if wire.len(&caller)? == 0 {
                return Ok(None);
            }
            let snapshot = copy_headers(&mut caller, headers, wire, false)?;
            let count = (layout::REQUEST_VERSION - layout::REQUEST_PUBLISHER + 1) as usize;
            let mut slots = vec![Val::AnyRef(None); count];
            slots[(layout::REQUEST_HEADERS - layout::REQUEST_PUBLISHER) as usize] = structure(snapshot);
            Ok(Some(array(&mut caller, &template, &slots)?))
        },
    )?;
    linker.func_wrap(MODULE, Import::BuildHttpRequestHeaders.name(), build_headers::<T>)?;
    Ok(())
}

// A new send or a change of origin creates fresh lists, but preserves
// the immutable String objects. Never rebuild the transport data from
// a cached Java map: the wire pairs are validated and filtered separately.
pub(super) fn copy_headers(
    caller: &mut impl AsContextMut,
    headers: Rooted<StructRef>,
    wire: GuestArray,
    cross_origin: bool,
) -> Result<Rooted<StructRef>> {
    let Some(view) = super::reference_field(&mut *caller, &headers, 1)? else {
        return struct_like(caller, &headers, &[entry(wire), Val::AnyRef(None)]);
    };
    // Before map() the cache contains the sorted snapshot itself.
    // Afterwards the same array is held by the read-only map's delegate.
    let entries = if let Some(entries) = view.rooted_array(caller.as_context_mut())? {
        entries
    } else {
        let map = view.rooted_struct(caller.as_context_mut())?.context("invalid header map")?;
        let delegate = super::struct_field(caller, &map, 0)?;
        array_field(&mut *caller, &delegate, 1)?
    };
    let mut result = Vec::new();
    for (name, list) in string_pairs(caller, &entries)? {
        if cross_origin {
            let chars = array_field(&mut *caller, &name, 0)?;
            if !forward_header(&string(caller, &chars)?) {
                continue;
            }
        }
        let elements = array_field(&mut *caller, &list, 1)?;
        let copy = struct_like(caller, &list, &[Val::I32(0), entry(elements)])?;
        result.extend([structure(name), structure(copy)]);
    }
    let snapshot = array(&mut *caller, &entries, &result)?;
    struct_like(caller, &headers, &[entry(wire), entry(snapshot)])
}

pub(super) fn forward_header(name: &str) -> bool {
    !super::redirect::CROSS_ORIGIN_REMOVALS
        .iter()
        .any(|excluded| name.eq_ignore_ascii_case(excluded))
}

fn validate<T>(
    caller: &mut Caller<'_, T>,
    name: &GuestArray,
    value: &GuestArray,
    mask: u8,
) -> Result<Result<HeaderName, GuestArray>> {
    let (prefix, argument) = match string(caller, name)?.parse::<HeaderName>() {
        Err(_) => ("invalid header name", name),
        Ok(key) if restricted(&key, mask) => ("restricted header name", name),
        Ok(key) if parse_value(&units(caller, value)?).is_some() => return Ok(Ok(key)),
        Ok(_) => ("invalid header value", value),
    };
    let message = prefix.encode_utf16()
        .chain(": \"".encode_utf16())
        .chain(units(caller, argument)?)
        .chain([u16::from(b'"')]);
    Ok(Err(if matches!(argument.ty(&*caller)?.element_type(), wasmtime::StorageType::I8) {
        super::string_storage(caller, argument, message)?
    } else {
        super::char_array(caller, argument, message)?
    }))
}

fn string_pairs(
    caller: &mut impl AsContextMut,
    fields: &GuestArray,
) -> Result<Vec<(Rooted<StructRef>, Rooted<StructRef>)>> {
    let entries = crate::runtime_cli::archive::object::rooted_elems(fields, caller.as_context_mut())?;
    wasmtime::ensure!(entries.len() % 2 == 0, "incomplete request header");
    let mut object = |value: &Val| {
        value.anyref().flatten().context("missing request header")?
            .rooted_struct(caller.as_context_mut())?.context("invalid request header")
    };
    entries.chunks_exact(2).map(|pair| Ok((object(&pair[0])?, object(&pair[1])?))).collect()
}

fn build_headers<T>(
    mut caller: Caller<'_, T>,
    fields: GuestArray,
    pairs: GuestArray,
    list: Rooted<StructRef>,
) -> Result<(GuestArray, GuestArray)> {
    let mut groups = std::collections::BTreeMap::new();
    let mut wire = Vec::new();
    for (name, value) in string_pairs(&mut caller, &fields)? {
        let key = array_field(&mut caller, &name, 0)?;
        let chars = array_field(&mut caller, &value, 0)?;
        let text = units(&mut caller, &chars)?;
        let trimmed = trim(&text);
        let (chars, value) = if trimmed.len() != text.len() {
            let chars = super::string_storage(&mut caller, &chars, trimmed.iter().copied())?;
            (chars, struct_like(&mut caller, &value, &[entry(chars)])?)
        } else {
            (chars, value)
        };
        wire.extend([entry(key), entry(chars)]);
        // Header names have already passed ASCII token validation.
        groups.entry(string(&mut caller, &key)?.to_ascii_lowercase())
            .or_insert_with(|| (name, Vec::new())).1.push(structure(value));
    }
    let mut entries = Vec::with_capacity(groups.len() * 2);
    for (name, values) in groups.into_values() {
        let elements = array(&mut caller, &fields, &values)?;
        let snapshot = struct_like(&mut caller, &list, &[Val::I32(0), entry(elements)])?;
        entries.extend([structure(name), structure(snapshot)]);
    }
    Ok((array(&mut caller, &pairs, &wire)?, array(&mut caller, &fields, &entries)?))
}

fn trim(text: &[u16]) -> &[u16] {
    let start = text
        .iter()
        .position(|unit| *unit > 32)
        .unwrap_or(text.len());
    let end = text
        .iter()
        .rposition(|unit| *unit > 32)
        .map_or(start, |last| last + 1);
    &text[start..end]
}

pub(super) fn restrictions(runtime: &mut Runtime) -> u8 {
    *runtime.http_headers.restrictions.get_or_insert_with(|| {
        let allow = runtime
            .properties
            .get(RESTRICTED_PROPERTY)
            .map(|property| property.trim_matches(|ch| ch <= ' ').split(','));
        RESTRICTED
            .iter()
            .enumerate()
            .fold(0, |mask, (index, name)| {
                if allow.clone().is_some_and(|mut names| {
                    names.any(|allowed| allowed.eq_ignore_ascii_case(name))
                }) {
                    mask
                } else {
                    mask | (1 << index)
                }
            })
    })
}

pub(super) fn restricted(key: &HeaderName, mask: u8) -> bool {
    RESTRICTED
        .iter()
        .enumerate()
        .any(|(index, name)| key.as_str() == *name && mask & (1 << index) != 0)
}

pub(super) fn user_agent(runtime: &mut Runtime, release: i32) -> HeaderValue {
    runtime
        .http_headers
        .agent
        .get_or_insert_with(|| {
            let release = release.max(11).to_string();
            let version = runtime
                .properties
                .get("java.version")
                .map_or(release.as_str(), String::as_str);
            HeaderValue::from_str(&format!("Java-http-client/{version}")).unwrap_or_else(|_| {
                HeaderValue::from_str(&format!("Java-http-client/{release}"))
                    .expect("HTTP user agent")
            })
        })
        .clone()
}

// HttpURLConnection initializes its own default when the first connection
// is opened. The HttpClient implementation has a separate class and cache.
pub(super) fn url_user_agent(runtime: &mut Runtime, release: i32) -> HeaderValue {
    runtime
        .http_headers
        .url_agent
        .get_or_insert_with(|| {
            let fallback = release.to_string();
            let version = runtime.properties.get("java.version").unwrap_or(&fallback);
            let mut value = String::new();
            if let Some(prefix) = runtime.properties.get("http.agent") {
                value.push_str(prefix);
                value.push(' ');
            }
            value.push_str("Java/");
            value.push_str(version);
            HeaderValue::from_str(&value).unwrap_or_else(|_| {
                HeaderValue::from_str(&format!("Java/{release}")).expect("URL user agent")
            })
        })
        .clone()
}

fn add<T>(
    caller: &mut Caller<'_, T>,
    fields: GuestArray,
    mut name: GuestArray,
    value: GuestArray,
    key: &HeaderName,
    replace: bool,
) -> Result<GuestArray> {
    let mut entries = Vec::new();
    let mut found = false;
    for (existing, existing_value) in pair_arrays(caller, &fields)? {
        let same_name = string(caller, &existing)?.eq_ignore_ascii_case(key.as_str());
        if same_name && !found {
            name = existing;
            found = true;
        }
        if !replace || !same_name {
            entries.extend([entry(existing), entry(existing_value)]);
        }
    }
    entries.extend([entry(name), entry(value)]);
    array(caller, &fields, &entries)
}

pub(super) fn parse_legacy(
    caller: &mut impl AsContextMut,
    name: &GuestArray,
    value: &GuestArray,
) -> Result<Option<(HeaderName, HeaderValue)>> {
    Ok(parse(caller, name, value)?.filter(|(key, _)| !restricted(key, u8::MAX)))
}

pub(super) fn parse(
    caller: &mut impl AsContextMut,
    name: &GuestArray,
    value: &GuestArray,
) -> Result<Option<(HeaderName, HeaderValue)>> {
    let Ok(name) = string(caller, name)?.parse::<HeaderName>() else {
        return Ok(None);
    };
    Ok(parse_value(&units(caller, value)?).map(|value| (name, value)))
}

fn parse_value(value: &[u16]) -> Option<HeaderValue> {
    let bytes = value
        .iter()
        .copied()
        .map(u8::try_from)
        .collect::<std::result::Result<Vec<_>, _>>()
        .ok()?;
    HeaderValue::from_maybe_shared(hyper::body::Bytes::from(bytes)).ok()
}

pub(in crate::runtime_cli) fn prepare_http1<B>(
    request: &mut Request<B>,
) -> std::result::Result<(), Error> {
    let empty_length = request
        .extensions()
        .get::<ArchiveRequest>()
        .is_some_and(|request| request.empty_http1_length);
    let authority = request
        .uri()
        .authority()
        .ok_or(Error::HttpRequestUriInvalid)?;
    let default_port = match request.uri().scheme_str() {
        Some("https") => 443,
        _ => 80,
    };
    let host = if authority.port_u16() == Some(default_port) {
        authority.host()
    } else {
        authority.as_str()
    };
    let host = HeaderValue::from_str(host).map_err(|_| Error::HttpRequestUriInvalid)?;
    // The builder checks exact case, but OpenJDK's HTTP/1.1 header
    // filter treats all spellings of CONNECT alike. Keep framing for
    // nonempty bodies so the peer always knows where the request ends.
    let connect = request.method().as_str().eq_ignore_ascii_case("CONNECT");
    let headers = request.headers_mut();
    headers.entry(header::HOST).or_insert(host);
    if connect {
        if headers
            .get(header::CONTENT_LENGTH)
            .is_some_and(|value| value == "0")
        {
            headers.remove(header::CONTENT_LENGTH);
        }
    } else if empty_length && !headers.contains_key(header::TRANSFER_ENCODING) {
        headers
            .entry(header::CONTENT_LENGTH)
            .or_insert(HeaderValue::from_static("0"));
    }
    headers.iter_mut().for_each(|(_, value)| ascii_value(value));
    Ok(())
}

fn ascii_value(value: &mut HeaderValue) {
    if value.as_bytes().is_ascii() {
        return;
    }
    let ascii: Vec<_> = value
        .as_bytes()
        .iter()
        .map(|&byte| if byte.is_ascii() { byte } else { b'?' })
        .collect();
    let mut replacement = HeaderValue::from_bytes(&ascii).expect("ASCII HTTP header value");
    replacement.set_sensitive(value.is_sensitive());
    *value = replacement;
}

pub(super) fn prepare_http2(head: &mut hyper::http::request::Parts) -> Result<(), Error> {
    use hyper::http::uri::PathAndQuery;

    let Some(request) = head.extensions.get::<ArchiveRequest>() else {
        head.headers.remove(header::HOST);
        return Ok(());
    };
    // HTTP/1.1 framing and transport size hints can supply a zero before
    // negotiation. HttpClient only synthesizes positive lengths for HTTP/2.
    if !request.explicit_length
        && head
            .headers
            .get(header::CONTENT_LENGTH)
            .is_some_and(|value| value == "0")
    {
        head.headers.remove(header::CONTENT_LENGTH);
    }
    // Keep the routing URI intact until the connection has selected HTTP/2.
    let form = request.target_form;
    let path = if form.empty_path && head.method.as_str().eq_ignore_ascii_case("OPTIONS") {
        // The asterisk form cannot carry a query. Never silently discard
        // one and send an OPTIONS request for the entire server.
        if form.empty_query || head.uri.query().is_some() {
            return Err(Error::HttpProtocolError);
        }
        PathAndQuery::from_static("*")
    } else if form.empty_query {
        format!("{}?", head.uri.path())
            .parse()
            .map_err(|_| Error::HttpRequestUriInvalid)?
    } else {
        return Ok(());
    };
    let mut parts = head.uri.clone().into_parts();
    parts.path_and_query = Some(path);
    head.uri = hyper::Uri::from_parts(parts).map_err(|_| Error::HttpRequestUriInvalid)?;
    Ok(())
}
