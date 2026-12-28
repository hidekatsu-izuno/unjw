//! String URL construction and the components exposed by Java's URL handlers.

mod content;
mod handler;
mod parts;

use std::net::Ipv6Addr;

use unjw::java::binary_archive::directory_entry;
use unjw::wasm::archive_runtime::{Import, MODULE, url as abi};
use wasmtime::{Caller, Linker, Result, error::Context};

use super::http::{GuestArray, char_array, string};

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut super::Runtime,
) -> Result<()> {
    parts::link(linker)?;
    handler::link(linker)?;
    for (parse, boot) in [(Import::UrlParse, false), (Import::BootUrlParse, true)] {
        linker.func_wrap(
            MODULE,
            parse.name(),
            move |mut caller: Caller<'_, T>,
                  input: Option<GuestArray>,
                  template: GuestArray,
                  release: i32| {
                let input = input
                    .as_ref()
                    .map(|input| string(&mut caller, input))
                    .transpose()?;
                let result = input.as_deref().map(|input| Url::parse(input, release));
                let (status, text) = match result {
                    Some(Ok(url)) if !boot && url.protocol == "nested" => {
                        (1, Some("unknown protocol: nested".into()))
                    }
                    Some(Ok(url)) => (0, Some(url.external())),
                    Some(Err(message)) => (1, Some(message)),
                    None => {
                        let argument = match release {
                            17 => Some("<parameter2>"),
                            21.. => Some("spec"),
                            _ => None,
                        };
                        let message = argument.map(|arg| {
                            format!("Cannot invoke \"String.length()\" because \"{arg}\" is null")
                        });
                        (2, message)
                    }
                };
                let text = text
                    .map(|text| char_array(&mut caller, &template, text.encode_utf16()))
                    .transpose()?;
                Ok((status, text))
            },
        )?;
    }
    linker.func_wrap(
        MODULE,
        Import::JarUrlResolve.name(),
        |mut caller: Caller<'_, T>, file: GuestArray, spec: GuestArray, start: i32| {
            let base = string(&mut caller, &file)?;
            let spec = super::http::units(&mut caller, &spec)?;
            let tail = String::from_utf16_lossy(spec.get(start as usize..).unwrap_or_default());
            let address = resolve_jar_reference(&base, tail.trim_end_matches(|c| c <= ' '));
            char_array(&mut caller, &file, address.encode_utf16())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::DirectoryLookupName.name(),
        |mut caller: Caller<'_, T>, path: GuestArray, offset: i32| {
            let text = string(&mut caller, &path)?;
            // Class.getResource strips one leading slash before lookup.
            let name = text.get(offset as usize..).unwrap_or_default();
            let Some(entry) = directory_entry("", name).filter(|entry| entry != name) else {
                return Ok(None);
            };
            Ok(Some(char_array(&mut caller, &path, entry.encode_utf16())?))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::MountedDirectoryResource.name(),
        move |mut caller: Caller<'_, T>, base: GuestArray, name: GuestArray, release: i32| {
            let mut address = string(&mut caller, &base)?;
            let name = string(&mut caller, &name)?;
            // The base URL already contains escapes. The resource name is
            // literal and must stay inside this root, even on a wider mount.
            let Some(entry) = directory_entry("", &name) else {
                return Ok(None);
            };
            unjw::wasm::archive_runtime::web::encode_jar_entry(&mut address, &entry);
            let Some(path) = Url::parse(&address, release).ok().and_then(|url| url.local_path()) else {
                return Ok(None);
            };
            if super::filesystem::compiler_file_type(runtime(caller.data_mut()), &path, release).is_err() {
                return Ok(None);
            }
            Ok(Some(char_array(&mut caller, &base, address.encode_utf16())?))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::MountedJarResource.name(),
        |mut caller: Caller<'_, T>, base: GuestArray, name: GuestArray| {
            // Escape only separators inside the file path. A member name
            // can itself contain "!/" after the first archive separator.
            let escaped = string(&mut caller, &base)?.replace("!/", "%21/");
            let mut address = format!("jar:{escaped}!/");
            unjw::wasm::archive_runtime::web::encode_jar_entry(&mut address, &string(&mut caller, &name)?);
            char_array(&mut caller, &base, address.encode_utf16())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::JarLoaderResource.name(),
            move |mut caller: Caller<'_, T>, base: GuestArray, name: GuestArray| {
                let address = string(&mut caller, &base)?;
                let name = string(&mut caller, &name)?;
                let Some((prefix, entry)) = loader_resource(&address, &name) else {
                    return Ok((None, None));
                };
                Ok((
                    Some(char_array(&mut caller, &base, prefix.encode_utf16())?),
                    Some(char_array(&mut caller, &base, entry.encode_utf16())?),
                ))
            },
        )?;
    linker.func_wrap(
        MODULE,
        Import::JarUrlParts.name(),
        |mut caller: Caller<'_, T>, input: GuestArray, release: i32| {
            let input_text = string(&mut caller, &input)?;
            let Some((archive, entry)) = input_text
                .strip_prefix("jar:")
                .and_then(|path| path.split_once("!/"))
            else {
                return Ok((None, None, None, None));
            };
            let (scheme, path) = if let Some(path) = archive.strip_prefix("unjw:") {
                ("unjw".to_owned(), path)
            } else if let Some(path) = archive.strip_prefix("nested:") {
                ("nested".to_owned(), path)
            } else if let Ok(url) = Url::parse(archive, release) {
                (url.protocol, url.path)
            } else {
                return Ok((None, None, None, None));
            };
            // JarURLConnection propagates only the special runtime fragment
            // to the archive URL. The path and physical entry stay unchanged.
            let (entry, fragment) = entry.split_once('#').unwrap_or((entry, ""));
            let version = if release >= 9 && fragment == "runtime" {
                "#runtime"
            } else {
                ""
            };
            let entry = if entry.is_empty() {
                None
            } else {
                match unescape_path(entry, Some(release)) {
                    Ok(name) => Some(char_array(&mut caller, &input, name.encode_utf16())?),
                    Err(error) => {
                        // Keep the original four-result ABI. A null archive
                        // signals failure, and the two middle slots distinguish
                        // illegal arguments from truncated legacy escapes.
                        let (bounds, message) = error.jar_detail(entry, release);
                        let detail = message
                            .map(|text| char_array(&mut caller, &input, text.encode_utf16()))
                            .transpose()?;
                        return if bounds {
                            Ok((None, None, Some(input), detail))
                        } else {
                            Ok((None, Some(input), None, detail))
                        };
                    }
                }
            };
            Ok((
                Some(char_array(
                    &mut caller,
                    &input,
                    archive.encode_utf16().chain(version.encode_utf16()),
                )?),
                Some(char_array(&mut caller, &input, scheme.encode_utf16())?),
                Some(char_array(&mut caller, &input, path.encode_utf16())?),
                entry,
            ))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::UrlMimeInit.name(),
        move |mut caller: Caller<'_, T>, release: i32| {
            content::initialize(runtime(caller.data_mut()), release);
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::UrlText.name(),
        move |mut caller: Caller<'_, T>, input: GuestArray, component: i32, release: i32| {
            if component == abi::MIME_NAME {
                let path = string(&mut caller, &input)?;
                let Some(mime) = content::name(runtime(caller.data_mut()), &path, release) else {
                    return Ok(None);
                };
                let text: Vec<_> = mime.encode_utf16().collect();
                return char_array(&mut caller, &input, text).map(Some);
            }
            if component == abi::MIME_PREFIX {
                let mime = content::prefix(&super::http::units(&mut caller, &input)?, release);
                return mime
                    .map(|text| char_array(&mut caller, &input, text.encode_utf16()))
                    .transpose();
            }
            let spec = string(&mut caller, &input)?;
            if component == abi::NESTED_ARCHIVE {
                // The resource table stores the virtualized outer ZIP member.
                // Nested and outer URLs escape '$' differently.
                return spec
                    .strip_suffix("#runtime")
                    .unwrap_or(&spec)
                    .strip_prefix("nested:/deployment/!")
                    .filter(|member| !member.contains(['?', '#']))
                    .and_then(decode_path)
                    .filter(|name| !name.ends_with('/'))
                    .map(|name| {
                        let address =
                            unjw::wasm::archive_runtime::web::resource_address(None, &name);
                        char_array(&mut caller, &input, address.encode_utf16())
                    })
                    .transpose();
            }
            let url = match Url::parse(&spec, release) {
                Ok(url) => url,
                // LOCAL_FILE is also used to probe system IDs before URL
                // dispatch. Application protocols are resolved in the guest.
                Err(_) if matches!(component, abi::LOCAL_FILE | abi::LOCAL_JAR_FILE) => return Ok(None),
                Err(_) => wasmtime::bail!("invalid stored URL"),
            };
            let text = match component {
                abi::PROTOCOL => Some(url.protocol.as_str().into()),
                abi::AUTHORITY => url.authority.map(Into::into),
                abi::HOST => Some(url.host.into()),
                abi::USER_INFO => url.user_info.map(Into::into),
                abi::PATH => Some(url.path.into()),
                abi::FILE => Some(url.file()),
                abi::QUERY => url.query.map(Into::into),
                abi::REF => url.fragment.map(Into::into),
                abi::DIRECTORY_ADDRESS => directory_address(&url),
                abi::LOADER_ROOT => Some(loader_root(&url, release)),
                abi::WEB_LOADER_ROOT => Some(web_loader_root(&url, release)),
                abi::DIRECTORY_ROOT => directory_address(&url).map(|address| {
                    if url.query.is_none() && url.path.ends_with('/') {
                        address
                    } else {
                        String::new()
                    }
                }),
                abi::LOCAL_FILE => url.local_path(),
                // URLJarFile decodes URL.getFile(), including the query.
                // A regular FileURLConnection opens URL.getPath() instead.
                abi::LOCAL_JAR_FILE if url.is_local_file() => decode_path(&url.file()),
                abi::LOCAL_JAR_FILE => None,
                _ => wasmtime::bail!("unknown URL component"),
            };
            text.map(|text| char_array(&mut caller, &input, text.encode_utf16()))
                .transpose()
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::UrlPort.name(),
        |mut caller: Caller<'_, T>, input: GuestArray, default: i32, release: i32| {
            let spec = string(&mut caller, &input)?;
            let url = Url::parse(&spec, release)
                .ok()
                .context("invalid stored URL")?;
            Ok(if default != 0 {
                match url.protocol.as_str() {
                    "http" => 80,
                    "https" => 443,
                    "ftp" => 21,
                    _ => -1,
                }
            } else {
                url.port
            })
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::UrlModifiedDate.name(),
        |mut caller: Caller<'_, T>, millis: i64, template: GuestArray| {
            // FileURLConnection omits a zero modification time. HTTP dates
            // use English names and whole seconds in GMT.
            if millis == 0 {
                return Ok(None);
            }
            let Ok(time) = jiff::Timestamp::from_millisecond(millis) else {
                return Ok(None);
            };
            let date = time.strftime("%a, %d %b %Y %H:%M:%S GMT").to_string();
            Ok(Some(char_array(&mut caller, &template, date.encode_utf16())?))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::FileUrlMetadata.name(),
        move |mut caller: Caller<'_, T>, input: Option<GuestArray>, op: i32| {
            let path = input
                .map(|input| super::http::units(&mut caller, &input))
                .transpose()?;
            Ok(super::filesystem::url_metadata(
                runtime(caller.data_mut()),
                path.as_deref(),
                op,
            ))
        },
    )?;
    Ok(())
}

struct Url<'a> {
    protocol: String,
    authority: Option<&'a str>,
    host: &'a str,
    port: i32,
    user_info: Option<&'a str>,
    path: &'a str,
    query: Option<&'a str>,
    fragment: Option<&'a str>,
}

impl<'a> Url<'a> {
    fn parse(spec: &'a str, release: i32) -> std::result::Result<Self, String> {
        let text = spec.trim_matches(|ch| ch <= '\u{20}');
        let text = if text
            .get(..4)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("url:"))
        {
            &text[4..]
        } else {
            text
        };
        let (protocol, rest) = text
            .split_once(':')
            .filter(|(scheme, _)| valid_scheme(scheme))
            .ok_or_else(|| format!("no protocol: {spec}"))?;
        let protocol = protocol.to_ascii_lowercase();
        match protocol.as_str() {
            "https" | "http" | "file" | "ftp" | "jar" | "mailto" => {}
            "jrt" if release >= 9 => {}
            "nested" if rest.starts_with("/deployment/!") => {}
            _ => return Err(format!("unknown protocol: {protocol}")),
        }
        let (file, fragment) = rest
            .split_once('#')
            .map_or((rest, None), |(file, reference)| (file, Some(reference)));
        let (location, query) = file
            .split_once('?')
            .map_or((file, None), |(path, query)| (path, Some(query)));
        // The inner URL may contain a query before the entry separator.
        if protocol == "jar" && !file.contains("!/") {
            return Err("no !/ in spec".into());
        }
        if protocol == "mailto" && location.trim().is_empty() {
            return Err("No email address".into());
        }
        let (authority, path) = match location.strip_prefix("//") {
            Some(rest) if !matches!(protocol.as_str(), "jar" | "mailto") => {
                let split = rest.find('/').unwrap_or(rest.len());
                (Some(&rest[..split]), &rest[split..])
            }
            _ => (None, location),
        };
        let (user_info, host, port) = parse_authority(authority.unwrap_or_default(), release)?;
        Ok(Self {
            protocol,
            authority,
            host,
            port,
            user_info,
            path,
            query,
            fragment,
        })
    }

    fn is_local_file(&self) -> bool {
        self.protocol == "file"
            && (self.host.is_empty() || self.host.eq_ignore_ascii_case("localhost") || self.host == "~")
    }

    fn local_path(&self) -> Option<String> {
        if self.is_local_file() {
            decode_path(self.path)
        } else {
            None
        }
    }

    fn file(&self) -> String {
        self.query.map_or_else(
            || self.path.into(),
            |query| format!("{}?{query}", self.path),
        )
    }

    fn external(&self) -> String {
        let mut text = format!("{}:", self.protocol);
        if let Some(authority) = self.authority.filter(|value| !value.is_empty()) {
            text.push_str("//");
            text.push_str(authority);
        }
        text.push_str(&self.file());
        if let Some(fragment) = self.fragment {
            text.push('#');
            text.push_str(fragment);
        }
        text
    }
}

/// Apply URLStreamHandler's dot segment rules to an already joined URL path.
pub(super) fn normalize_relative_path(path: &str) -> String {
    let units = handler::normalize_relative(path.encode_utf16().collect());
    String::from_utf16(&units).expect("removing ASCII path segments preserves UTF-16")
}

fn valid_scheme(scheme: &str) -> bool {
    let mut bytes = scheme.bytes();
    bytes.next().is_some_and(|byte| byte.is_ascii_alphabetic())
        && bytes.all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'-' | b'.'))
}

fn parse_authority(
    authority: &str,
    release: i32,
) -> std::result::Result<(Option<&str>, &str, i32), String> {
    let (user_info, endpoint) = match authority.split_once('@') {
        Some((_, endpoint)) if endpoint.contains('@') => return Ok((None, "", -1)),
        Some((user, endpoint)) => (Some(user), endpoint),
        None => (None, authority),
    };
    let (host, port) = if endpoint.starts_with('[') {
        let invalid = || format!("Invalid authority field: {authority}");
        let end = endpoint
            .find(']')
            .filter(|&end| end > 2)
            .ok_or_else(invalid)?;
        let address = endpoint[1..end].split('%').next().unwrap_or_default();
        if address.parse::<Ipv6Addr>().is_err() {
            return Err(format!("Invalid host: {}", &endpoint[..=end]));
        }
        let suffix = &endpoint[end + 1..];
        (
            &endpoint[..=end],
            if suffix.is_empty() {
                ""
            } else {
                suffix.strip_prefix(':').ok_or_else(invalid)?
            },
        )
    } else {
        endpoint.split_once(':').unwrap_or((endpoint, ""))
    };
    let port = if port.is_empty() {
        -1
    } else {
        port.parse::<i32>().map_err(|_| {
            if release == 8 {
                format!("For input string: \"{port}\"")
            } else {
                let digits = port.trim_start_matches(['+', '-']);
                let index = digits
                    .bytes()
                    .position(|byte| !byte.is_ascii_digit())
                    .unwrap_or_else(|| digits.len().saturating_sub(1));
                format!(
                    "Error at index {} in: \"{port}\"",
                    index + port.len() - digits.len()
                )
            }
        })?
    };
    if port < -1 {
        return Err(format!("Invalid port number :{port}"));
    }
    Ok((user_info, host, port))
}

// Tomcat exposes unpacked WEB-INF entries as file URLs. In a compiled
// WAR the same search roots are entries of the outer deployment. Map them
// to the compiler's class path keys without opening any host paths.
fn web_loader_root(url: &Url<'_>, release: i32) -> String {
    if url.query.is_none()
        && let Some(member) = url.path.strip_prefix("unjw:/deployment!/")
        && let Some(path) = decode_path(member)
        && (path == "WEB-INF/classes/"
            || path
                .strip_prefix("WEB-INF/lib/")
                .is_some_and(|file| !file.contains('/') && file.ends_with(".jar")))
    {
        return unjw::wasm::archive_runtime::web::deployment_address(Some(&path));
    }
    loader_root(url, release)
}

// URLClassPath treats a default-handler jar:...!/ root as the archive
// itself since Java 9. Subdirectories remain generic URL search roots and
// do not inherit the outer JAR's manifest or package sealing.
fn loader_root(url: &Url<'_>, release: i32) -> String {
    if url.query.is_some() || !url.path.ends_with('/') {
        return String::new();
    }
    if let Some(directory) = directory_address(url) {
        return directory;
    }
    if release >= 9
        && let Some(archive) = url.path.strip_suffix("!/")
    {
        return archive.to_owned();
    }
    format!("jar:{}", url.path)
}

// Only the entry path identifies a file. Keep the original query and
// fragment on the Java URL while looking up the canonical deployment key.
fn directory_address(url: &Url<'_>) -> Option<String> {
    let (archive, member) = url.path.split_once("!/")?;
    if url.protocol != "jar" {
        return None;
    }
    let archive = decode_path(directory_origin(archive)?)?;
    // An empty key cannot match any indexed URL. An unresolvable directory
    // member must not fall back to another archive or to the live filesystem.
    let Some(entry) = decode_path(member).and_then(|name| directory_entry("", &name)) else {
        return Some(String::new());
    };
    Some(unjw::wasm::archive_runtime::web::resource_address(
        Some(&archive),
        &entry,
    ))
}

fn directory_origin(archive: &str) -> Option<&str> {
    archive
        .strip_prefix("unjw:/deployment/")
        .filter(|name| name.ends_with('/'))
}

// Manifest directories share the virtual JAR address format, but their
// loader is scoped to the chosen directory. Resolve only embedded names,
// never paths on the machine executing the Wasm.
fn directory_resource(address: &str, name: &str) -> Option<(String, String)> {
    let (archive, path) = address.split_once("!/")?;
    let entry = directory_entry(&decode_path(path)?, name)?;
    Some((format!("{archive}!/"), entry))
}

// A loader name is a literal entry path, while the directory in its
// search URL is already escaped. Resolve dots before decoding the directory:
// a removed parent can even contain an invalid percent escape.
fn loader_resource(address: &str, name: &str) -> Option<(String, String)> {
    let base = address.strip_prefix("jar:")?;
    if directory_origin(base.split_once("!/")?.0).is_some() {
        return directory_resource(address, name);
    }
    let name = name.replace('%', "%25").replace('#', "%23");
    let resolved = resolve_jar(base, &name);
    let (archive, entry) = resolved.split_once("!/")?;
    Some((format!("{archive}!/"), decode_path(entry)?))
}

// A pathless URL reference keeps the entry verbatim, including dot segments.
// Class loader resource names, in contrast, are literal entry paths.
fn resolve_jar_reference(base: &str, spec: &str) -> String {
    if spec.is_empty() || spec.starts_with('#') {
        return format!("jar:{base}{spec}");
    }
    if spec.starts_with('?')
        && let Some((archive, entry)) = base.rsplit_once("!/")
    {
        let path = entry.split_once('?').map_or(entry, |(path, _)| path);
        return format!("jar:{archive}!/{path}{spec}");
    }
    resolve_jar(base, spec)
}

// Resolve only the entry. The enclosing archive may itself contain slashes
// and dot segments, and percent escapes belong to JarURLConnection.
fn resolve_jar(base: &str, spec: &str) -> String {
    let Some((archive, entry)) = base.rsplit_once("!/") else {
        return "jar:".into();
    };
    let directory = directory_origin(archive).is_some();
    if directory && spec.is_empty() {
        return format!("jar:{base}");
    }
    let entry = if directory {
        entry.split('?').next().unwrap()
    } else {
        entry
    };
    let end = if directory {
        spec.find(['?', '#'])
    } else {
        spec.find('#')
    };
    let (path, fragment) = spec.split_at(end.unwrap_or(spec.len()));
    let mut parts = Vec::new();
    let relative = if let Some(rooted) = path.strip_prefix('/') {
        rooted
    } else {
        if let Some((parent, _)) = entry.rsplit_once('/') {
            parts.extend(parent.split('/'));
        }
        path
    };
    let mut segments = relative.split('/').peekable();
    while let Some(segment) = segments.next() {
        match segment {
            ".." => {
                if parts.pop().is_none() {
                    if directory {
                        // Preserve an unmatched parent so directory_entry can
                        // reject it rather than aliasing an in-root resource.
                        return format!("jar:{archive}!/{path}{fragment}");
                    }
                    if segments.peek().is_none() {
                        return "jar:".into();
                    }
                }
            }
            "." => {}
            _ => {
                parts.push(segment);
                continue;
            }
        }
        if segments.peek().is_none() {
            parts.push("");
        }
    }
    format!("jar:{archive}!/{}{fragment}", parts.join("/"))
}

enum EscapeError {
    Truncated(usize),
    InvalidHex,
    InvalidUtf8,
}

impl EscapeError {
    fn jar_detail(self, entry: &str, release: i32) -> (bool, Option<String>) {
        match self {
            Self::InvalidUtf8 => (
                false,
                Some("Error decoding percent encoded characters".into()),
            ),
            Self::Truncated(offset) if release == 8 => {
                let end = entry[..offset].encode_utf16().count() + 3;
                (true, Some(format!("String index out of range: {end}")))
            }
            Self::Truncated(_) if release < 21 => (true, None),
            _ if release < 21 => (false, None),
            _ => (false, Some(format!("Malformed escape pair: {entry}"))),
        }
    }
}

fn decode_path(path: &str) -> Option<String> {
    unescape_path(path, None).ok()
}

// JarURLConnection uses ParseUtil.decode, which parses two UTF-16 units
// with Integer.parseInt. Ordinary loader paths accept ASCII hex only.
fn unescape_path(path: &str, jar_release: Option<i32>) -> std::result::Result<String, EscapeError> {
    let mut result = String::with_capacity(path.len());
    let mut bytes = Vec::new();
    let mut tail = path;
    while let Some(index) = tail.find('%') {
        result.push_str(&tail[..index]);
        tail = &tail[index..];
        bytes.clear();
        while let Some(pair) = tail.strip_prefix('%') {
            let start = path.len() - tail.len();
            let mut digits = pair.chars();
            let high = digits.next().ok_or(EscapeError::Truncated(start))?;
            if high.len_utf16() != 1 {
                return Err(EscapeError::InvalidHex);
            }
            let low = digits.next().ok_or(EscapeError::Truncated(start))?;
            let hex = |ch: char| {
                ch.to_digit(16)
                    .or_else(|| {
                        let release = jar_release?;
                        if ch.is_ascii() || ch.len_utf16() != 1 {
                            return None;
                        }
                        unjw::java::identifier::digit_value(ch as i32, release, 16)
                    })
                    .ok_or(EscapeError::InvalidHex)
            };
            let low = hex(low)? as u8;
            let byte = match high {
                '+' if jar_release.is_some() => low,
                '-' if jar_release.is_some() => low.wrapping_neg(),
                _ => (hex(high)? as u8) << 4 | low,
            };
            bytes.push(byte);
            tail = digits.as_str();
        }
        result.push_str(std::str::from_utf8(&bytes).map_err(|_| EscapeError::InvalidUtf8)?);
    }
    result.push_str(tail);
    Ok(result)
}

pub(super) fn network_address(spec: &str, release: i32) -> Option<String> {
    use std::fmt::Write;

    let url = Url::parse(spec, release).ok()?;
    if !matches!(url.protocol.as_str(), "http" | "https") || url.host.is_empty() || url.port > 65535
    {
        return None;
    }
    let mut address = format!("{}://{}", url.protocol, url.host);
    if url.port != -1 {
        write!(address, ":{}", url.port).ok()?;
    }
    if url.path.is_empty() {
        address.push('/');
    }
    for byte in url.file().bytes() {
        if byte <= b' ' || !byte.is_ascii() || byte == 127 {
            write!(address, "%{byte:02X}").ok()?;
        } else {
            address.push(char::from(byte));
        }
    }
    Some(address)
}
