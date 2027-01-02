//! HTTP/1.1 upgrade syntax shared by servlet handlers and WebSocket endpoints.
//! Endpoint routing, Origin policy and ownership of OnUpgrade stay with callers.
use hyper::header::{HeaderMap, HeaderName};
#[cfg(feature = "websocket")]
use unjw_crypto::base64;

pub fn tokens(headers: &HeaderMap, name: HeaderName) -> impl Iterator<Item = &str> {
    headers
        .get_all(name)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|value| value.split(',').map(str::trim))
}

fn token(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b))
}

pub fn protocol(value: &str) -> bool {
    value.split_once('/').map_or_else(
        || token(value),
        |(name, version)| token(name) && token(version),
    )
}

#[cfg(feature = "websocket")]
pub fn accept(key: &str) -> std::io::Result<String> {
    const GUID: &[u8] = b"258EAFA5-E914-47DA-95CA-C5AB0DC85B11";
    let digest = unjw_crypto::sha1(&[key.as_bytes(), GUID])?;
    Ok(base64::encode_block(&digest))
}

#[cfg(feature = "websocket")]
pub fn websocket<B>(
    request: &hyper::Request<B>,
    choose: impl FnOnce(&[&str]) -> Option<String>,
) -> Option<hyper::http::response::Builder> {
    use hyper::{Method, Response, StatusCode, Version, header};
    let headers = request.headers();
    let single = |name: &'static str| {
        let mut values = headers.get_all(name).iter();
        let first = values.next()?.to_str().ok()?.trim();
        values.next().is_none().then_some(first)
    };
    if request.method() != Method::GET
        || request.version() != Version::HTTP_11
        || single("host")?.is_empty()
        || single("sec-websocket-version")? != "13"
        || !tokens(headers, header::CONNECTION).any(|v| v.eq_ignore_ascii_case("upgrade"))
        || !tokens(headers, header::UPGRADE).any(|v| v.eq_ignore_ascii_case("websocket"))
        || headers.get_all(header::ORIGIN).iter().count() > 1
    {
        return None;
    }
    let key = single("sec-websocket-key")?;
    if key.len() != 24 || base64::decode_block(key).ok()?.len() != 16 {
        return None;
    }
    let mut offered = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for line in headers.get_all("sec-websocket-protocol").iter() {
        for value in line.to_str().ok()?.split(',').map(str::trim) {
            if !token(value) || !seen.insert(value) {
                return None;
            }
            offered.push(value);
        }
    }
    let mut response = Response::builder()
        .status(StatusCode::SWITCHING_PROTOCOLS)
        .header(header::CONNECTION, "Upgrade")
        .header(header::UPGRADE, "websocket")
        .header("Sec-WebSocket-Accept", accept(key).ok()?);
    if let Some(selected) = choose(&offered) {
        if !seen.contains(selected.as_str()) {
            return None;
        }
        response = response.header("Sec-WebSocket-Protocol", selected);
    }
    Some(response)
}

#[cfg(all(test, feature = "websocket"))]
mod tests {
    use super::*;
    use hyper::{Request, StatusCode, header::HeaderValue};
    fn request() -> Request<()> {
        Request::builder()
            .header("host", "server.example.com")
            .header("connection", "keep-alive")
            .header("connection", "Upgrade")
            .header("upgrade", "WebSocket")
            .header("Sec-WebSocket-Version", "13")
            .header("Sec-WebSocket-Key", "dGhlIHNhbXBsZSBub25jZQ==")
            .header("Sec-WebSocket-Protocol", "chat, superchat")
            .header("Sec-WebSocket-Protocol", "events")
            .body(())
            .unwrap()
    }
    #[test]
    fn upgrade_preserves_protocol_order_and_rfc6455_accept() {
        let response = websocket(&request(), |offered| {
            assert_eq!(offered, &["chat", "superchat", "events"]);
            Some("superchat".into())
        })
        .unwrap()
        .body(())
        .unwrap();
        assert_eq!(response.status(), StatusCode::SWITCHING_PROTOCOLS);
        assert_eq!(
            response.headers()["sec-websocket-accept"],
            "s3pPLMBiTxaQ9kYGzzhZRbK+xOo="
        );
        assert_eq!(response.headers()["sec-websocket-protocol"], "superchat");
        let plain = websocket(&request(), |_| None).unwrap().body(()).unwrap();
        assert!(!plain.headers().contains_key("sec-websocket-protocol"));
        assert!(websocket(&request(), |_| Some("Chat".into())).is_none());
    }

    #[test]
    fn invalid_offers_are_rejected_before_protocol_selection() {
        for (name, value) in [
            ("sec-websocket-key", "dGhlIHNhbXBsZSBub25jZQ=="),
            ("sec-websocket-version", "13"),
            ("sec-websocket-protocol", "chat"),
            ("sec-websocket-protocol", "x/y"),
            ("host", "other"),
        ] {
            let mut input = request();
            input
                .headers_mut()
                .append(name, HeaderValue::from_static(value));
            assert!(websocket(&input, |_| panic!("invalid offer")).is_none());
        }
    }
}
