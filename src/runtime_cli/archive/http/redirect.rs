use std::fmt::Write;

use hyper::{
    Method, Uri,
    header::{self, HeaderMap},
};
use unjw::wasm::archive_runtime as abi;
use wasmtime_wasi_http::Error;

use super::{super::Runtime, HeaderText, RequestData, http_uri, proxy, url_input};

pub(super) const DEFAULT_ATTEMPTS: usize = 5;

// HttpClient removes these user headers from both the next request and
// HttpResponse.request(). Proxy credentials are handled separately on the wire.
pub(super) const CROSS_ORIGIN_REMOVALS: [&str; 5] =
    ["authorization", "cookie", "origin", "referer", "host"];

pub(super) fn retry_limit(runtime: &mut Runtime, release: i32) -> usize {
    *runtime.http_retry_limit.get_or_insert_with(|| {
        runtime
            .properties
            .get("jdk.httpclient.redirects.retrylimit")
            .and_then(|text| proxy::decode_number(text, release))
            .map_or(DEFAULT_ATTEMPTS, |limit| {
                usize::try_from(limit).unwrap_or_default()
            })
    })
}

// HttpURLConnection reads the property once at class initialization.
// Authentication challenges and redirects consume the same attempt budget.
pub(super) fn url_limit(runtime: &mut Runtime, release: i32) -> i32 {
    *runtime.url_redirect_limit.get_or_insert_with(|| {
        runtime
            .properties
            .get("http.maxRedirects")
            .and_then(|text| proxy::decode_number(text, release))
            .unwrap_or(20)
            .max(1)
    })
}

#[derive(Debug)]
pub(super) enum Failure {
    MissingLocation,
    MissingAuthority,
    InvalidEndpoint(String),
    MalformedLocation(String),
    Invalid(Error),
}

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        Self::Invalid(error)
    }
}

pub(super) fn next(
    request: &RequestData,
    status: u16,
    headers: &HeaderMap,
    header_text: HeaderText,
    release: i32,
    policy: i32,
    strict_post: bool,
    attempts: usize,
    limit: usize,
) -> Result<Option<RequestData>, Failure> {
    let url_connection = policy == abi::HTTP_REDIRECT_URL;
    let follows = if url_connection {
        matches!(status, 300 | 301 | 302 | 303 | 307) && headers.contains_key(header::LOCATION)
    } else {
        matches!(status, 301 | 302 | 303 | 307 | 308)
    };
    if policy == abi::HTTP_REDIRECT_NEVER || !follows {
        return Ok(None);
    }
    // HttpURLConnection uses getHeaderField, HttpClient uses firstValue.
    let locations = headers.get_all(header::LOCATION);
    let location = if url_connection {
        locations.iter().next_back()
    } else {
        locations.iter().next()
    };
    let location: String = location
        .ok_or(Failure::MissingLocation)?
        .as_bytes()
        .iter()
        .map(|&byte| header_text.decode(byte))
        .collect();
    // HttpClient parses Location as a URI before checking the redirect
    // policy against its scheme. URLConnection uses its own URL rules.
    let (address, redirect_view) = if url_connection {
        (
            resolve_url(&request.address, &location).ok_or(Error::HttpRequestUriInvalid)?,
            super::RedirectView::Address,
        )
    } else {
        super::super::uri::resolve_http(&request.address, &location, release)
            .ok_or(Failure::MalformedLocation(location))?
    };
    let (scheme, _) = address
        .split_once(':')
        .ok_or(Error::HttpRequestUriInvalid)?;
    let old_scheme = request
        .uri
        .scheme_str()
        .ok_or(Error::HttpRequestUriInvalid)?;
    if url_connection && !scheme.eq_ignore_ascii_case(old_scheme) {
        return Ok(None);
    }
    if policy == abi::HTTP_REDIRECT_NORMAL
        && !scheme.eq_ignore_ascii_case(old_scheme)
        && !scheme.eq_ignore_ascii_case("https")
    {
        return Ok(None);
    }
    if !url_connection && attempts >= limit {
        return Ok(None);
    }
    let (target, target_form) = if url_connection {
        if url_input::missing_authority(&address) {
            return Err(Failure::MissingAuthority);
        }
        url_input::transport_uri(&address).map(|uri| (uri, super::TargetForm::default()))
    } else {
        use super::super::uri::{TargetError, http_target};
        let (target, form) =
            http_target(&address, Some(old_scheme)).map_err(|error| match error {
                TargetError::MissingAuthority => Failure::MissingAuthority,
                TargetError::MissingHost => {
                    Failure::InvalidEndpoint("hostname can't be null".into())
                }
                TargetError::Invalid => Failure::Invalid(Error::HttpRequestUriInvalid),
            })?;
        http_uri(&target).map(|uri| (uri, form))
    }
    .ok_or(Error::HttpRequestUriInvalid)?;
    let mut headers = request.headers.clone();
    let same_destination = if url_connection {
        same_url_destination(&request.uri, &target)
    } else {
        same_origin(&request.address, &address)
    };
    if !same_destination {
        let removals: &[&str] = if url_connection {
            &["authorization", "cookie", "cookie2", "host"]
        } else {
            &CROSS_ORIGIN_REMOVALS
        };
        for &name in removals {
            headers.remove(name);
        }
        headers.remove("proxy-authorization");
    }
    let as_get = if url_connection {
        !strict_post && status != 307 && request.method == Method::POST
    } else {
        status == 303 || matches!(status, 301 | 302) && request.method == Method::POST
    };
    let (method, body) = if as_get {
        if url_connection {
            headers.clear();
        }
        (Method::GET, None)
    } else {
        (request.method.clone(), request.body.clone())
    };
    Ok(Some(RequestData {
        address,
        redirect_view,
        uri: target,
        target_form,
        method,
        headers,
        body,
        version: request.version,
        expect_continue: request.expect_continue,
    }))
}

pub(super) fn same_url_destination(left: &Uri, right: &Uri) -> bool {
    let effective_port = |uri: &Uri| {
        uri.port_u16()
            .unwrap_or(if uri.scheme_str() == Some("https") {
                443
            } else {
                80
            })
    };
    left.scheme() == right.scheme()
        && effective_port(left) == effective_port(right)
        && left
            .host()
            .zip(right.host())
            .is_some_and(|(left, right)| left.eq_ignore_ascii_case(right))
}

pub(super) fn same_origin(left: &str, right: &str) -> bool {
    // Java compares the raw authorities, including user info and explicit
    // ports. Those can differ even if both route to the same transport URI.
    fn origin(text: &str) -> Option<(&str, &str)> {
        let (scheme, rest) = text.split_once("://")?;
        Some((scheme, rest.split(['/', '?', '#']).next()?))
    }
    match (origin(left), origin(right)) {
        (Some((a, left)), Some((b, right))) => a.eq_ignore_ascii_case(b) && left == right,
        _ => false,
    }
}

fn resolve_url(base: &str, location: &str) -> Option<String> {
    if !valid_location(location) {
        return None;
    }
    let (scheme, rest) = base.split_once("://")?;
    if let Some(index) = location.find([':', '/', '?', '#'])
        && location.as_bytes()[index] == b':'
    {
        let mut scheme = location[..index].bytes();
        return (scheme.next().is_some_and(|byte| byte.is_ascii_alphabetic())
            && scheme
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'-' | b'.')))
        .then(|| location.to_owned());
    }
    let location = match location.strip_prefix("//") {
        Some("") => return None,
        Some(path) if path.starts_with(['/', '?', '#']) => path,
        Some(_) => return Some(format!("{scheme}:{location}")),
        None => location,
    };
    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let origin = &base[..scheme.len() + 3 + authority_end];
    if location.starts_with('/') {
        return Some(format!("{origin}{location}"));
    }
    let without_fragment = base.split_once('#').map_or(base, |(base, _)| base);
    if location.starts_with('#') {
        return Some(format!("{without_fragment}{location}"));
    }
    let path = rest[authority_end..].split(['?', '#']).next()?;
    let directory = path.rsplit_once('/').map_or("", |(dir, _)| dir);
    let boundary = location.find(['?', '#']).unwrap_or(location.len());
    if location.is_empty() {
        return Some(base.to_owned());
    }
    let joined = format!("{directory}/{}", &location[..boundary]);
    let resolved = if path.is_empty() || boundary == 0 {
        joined
    } else {
        super::super::url::normalize_relative_path(&joined)
    };
    Some(format!("{origin}{resolved}{}", &location[boundary..]))
}

pub(super) fn normalize(path: &str) -> String {
    let mut segments = Vec::new();
    let mut trailing_slash = false;
    for segment in path.split('/') {
        trailing_slash = match segment {
            "" | "." => true,
            ".." if segments.last().is_some_and(|previous| *previous != "..") => {
                segments.pop();
                true
            }
            segment => {
                segments.push(segment);
                false
            }
        };
    }
    let mut result = String::new();
    for segment in segments {
        write!(result, "/{segment}").expect("writing to a string");
    }
    if trailing_slash || result.is_empty() {
        result.push('/');
    }
    result
}

fn valid_location(location: &str) -> bool {
    !location.bytes().any(|byte| {
        matches!(
            byte,
            0..=32 | 127 | b'\\' | b'<' | b'>' | b'"' | b'{' | b'}' | b'|' | b'^' | b'`'
        )
    })
}

#[cfg(test)]
mod tests {
    use super::super::RequestBody;
    use super::*;
    use hyper::header::HeaderValue;

    #[test]
    fn normal_stops_at_an_https_downgrade_and_always_filters_headers() {
        let mut request_headers = HeaderMap::new();
        request_headers.insert(header::AUTHORIZATION, HeaderValue::from_static("example"));
        request_headers.insert(header::COOKIE, HeaderValue::from_static("key=value"));
        request_headers.insert("x-kept", HeaderValue::from_static("example"));
        let request = RequestData::new(
            "https://example.test/original".into(),
            "POST",
            request_headers,
            Some(RequestBody::Bytes("body".into())),
        )
        .unwrap();
        let mut response = HeaderMap::new();
        response.insert(
            header::LOCATION,
            HeaderValue::from_static("http://example.test/destination"),
        );
        assert!(
            next(
                &request,
                307,
                &response,
                HeaderText::Latin1,
                25,
                abi::HTTP_REDIRECT_NORMAL,
                false,
                1,
                DEFAULT_ATTEMPTS
            )
            .unwrap()
            .is_none()
        );
        let redirected = next(
            &request,
            307,
            &response,
            HeaderText::Latin1,
            25,
            abi::HTTP_REDIRECT_ALWAYS,
            false,
            1,
            DEFAULT_ATTEMPTS,
        )
        .unwrap()
        .unwrap();
        assert_eq!(redirected.method, Method::POST);
        assert!(
            matches!(redirected.body, Some(RequestBody::Bytes(body)) if body.as_ref() == b"body")
        );
        assert!(!redirected.headers.contains_key(header::AUTHORIZATION));
        assert!(!redirected.headers.contains_key(header::COOKIE));
        assert_eq!(redirected.headers["x-kept"], "example");
        assert!(
            next(
                &request,
                307,
                &response,
                HeaderText::Latin1,
                25,
                abi::HTTP_REDIRECT_ALWAYS,
                false,
                DEFAULT_ATTEMPTS,
                DEFAULT_ATTEMPTS,
            )
            .unwrap()
            .is_none()
        );
    }

    #[test]
    fn resolves_relative_locations_and_preserves_the_path_for_empty_references() {
        let resolve = |base: &str, child: &str| {
            super::super::super::uri::resolve_http(base, child, 25).map(|(address, _)| address)
        };
        let base = "https://example.test/a/b/old?before=1#old";
        for (location, expected) in [
            ("../new?q=2#part", "https://example.test/a/new?q=2#part"),
            // See JDK-6920138 in docs/ISSUES_OpenJDK.md.
            ("?after=2", "https://example.test/a/b/old?after=2"),
            ("", "https://example.test/a/b/old?before=1"),
            ("#part", "https://example.test/a/b/old?before=1#part"),
            ("//other.test/new", "https://other.test/new"),
            ("///new", "https://example.test/new"),
            ("./%2e/new", "https://example.test/a/b/%2e/new"),
        ] {
            assert_eq!(resolve(base, location).as_deref(), Some(expected));
        }
        assert!(resolve(base, "/new%Q0").is_none());
        assert!(resolve(base, "bad scheme:other").is_none());
        assert_eq!(
            resolve("http://example.test", "?q=1").as_deref(),
            Some("http://example.test?q=1")
        );
    }
}
