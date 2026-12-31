//! Java can supply more distinct header names than http::HeaderMap supports.
//! Keep room for the bounded set of transport fields (framing, authentication,
//! cookies, User-Agent, If-Modified-Since and the WebSocket handshake).
use hyper::header::{Entry, HeaderMap, HeaderName, HeaderValue};

pub(crate) fn append(
    headers: &mut HeaderMap,
    name: HeaderName,
    value: HeaderValue,
) -> Result<(), ()> {
    store(headers, name, value, true)
}

pub(crate) fn store(
    headers: &mut HeaderMap,
    name: HeaderName,
    value: HeaderValue,
    append: bool,
) -> Result<(), ()> {
    // Avoid preallocating transport fields on ordinary small requests. The
    // threshold is an allocation optimization, not a limit on header count.
    if headers.keys_len() >= 1024 && !headers.contains_key(&name) {
        headers.try_reserve(1 + 16).map_err(|_| ())?;
    }
    if append {
        headers.try_append(name, value).map(|_| ()).map_err(|_| ())
    } else {
        headers.try_insert(name, value).map(|_| ()).map_err(|_| ())
    }
}

// URLConnection.setRequestProperty replaces only the most recent value.
// Report whether the caller should record a new spelling for the name.
pub(crate) fn update(
    headers: &mut HeaderMap,
    name: &HeaderName,
    value: HeaderValue,
    replace: bool,
) -> Result<bool, ()> {
    if replace
        && let Entry::Occupied(mut entry) = headers.try_entry(name).map_err(|_| ())?
        && let Some(last) = entry.iter_mut().last()
    {
        *last = value;
        return Ok(false);
    }
    append(headers, name.clone(), value)?;
    Ok(true)
}

// The WebSocket builder already supplies decoded text. Trim only SP and
// HTAB so CR/LF and other invalid controls still reach HeaderValue validation.
// Match HTTP/1's Latin-1 input check and one '?' per non-ASCII character.
pub(crate) fn websocket_value(text: &str) -> Option<HeaderValue> {
    let text = text.trim_matches([' ', '\t']);
    if text.is_ascii() {
        return HeaderValue::from_str(text).ok();
    }
    let bytes = text
        .chars()
        .map(|ch| {
            u8::try_from(ch)
                .ok()
                .map(|b| if b.is_ascii() { b } else { b'?' })
        })
        .collect::<Option<Vec<_>>>()?;
    HeaderValue::from_maybe_shared(hyper::body::Bytes::from(bytes)).ok()
}

// Strip all proxy fields from the origin request, including fields that
// policy excludes from CONNECT. Do not use a partial map after a failure.
pub(crate) fn take_proxy(
    headers: &mut HeaderMap,
    mut allow: impl FnMut(&HeaderName, &HeaderValue) -> bool,
) -> Result<HeaderMap, ()> {
    let mut proxy = HeaderMap::new();
    let mut failed = false;
    headers.retain(|name, value| {
        if !name.as_str().starts_with("proxy-") {
            return true;
        }
        if !failed && allow(name, value) {
            failed = proxy.try_append(name.clone(), value.clone()).is_err();
        }
        false
    });
    if failed { Err(()) } else { Ok(proxy) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn websocket_header_validation_and_encoding() {
        for (raw, expected) in [(" \t", ""), (" a\tb ", "a\tb"), (" caféÿ ", "caf??")] {
            assert_eq!(websocket_value(raw).unwrap(), expected);
        }
        for invalid in ["\nline", "line\r ", "a\0b", "ÿ\u{7f}", "Ā", "😀"] {
            assert!(websocket_value(invalid).is_none());
        }
    }

    #[test]
    fn proxy_fields_are_filtered_per_value_and_never_sent_to_origin() {
        let mut headers = HeaderMap::new();
        headers.append("proxy-example", HeaderValue::from_static("one"));
        headers.append("proxy-example", HeaderValue::from_static("skip"));
        headers.append("proxy-example", HeaderValue::from_static("two"));
        headers.append("example", HeaderValue::from_static("kept"));
        let proxy = take_proxy(&mut headers, |_, value| value != "skip").unwrap();
        assert_eq!(
            proxy.get_all("proxy-example").iter().collect::<Vec<_>>(),
            ["one", "two"]
        );
        assert_eq!(headers.len(), 1);
        assert_eq!(headers["example"], "kept");
    }

    #[test]
    fn capacity_failure_preserves_values_and_transport_space() {
        let mut headers = HeaderMap::new();
        let key = HeaderName::from_static("x-test");
        let value = HeaderValue::from_static("first");
        append(&mut headers, key.clone(), value.clone()).unwrap();
        let mut rejected = false;
        for i in 0..65536 {
            let name = HeaderName::from_bytes(format!("x-{i}").as_bytes()).unwrap();
            let before = headers.len();
            if update(&mut headers, &name, value.clone(), true).is_err() {
                assert_eq!(headers.len(), before);
                assert!(!headers.contains_key(&name));
                rejected = true;
                break;
            }
        }
        assert!(rejected);
        assert!(update(&mut headers, &key, value.clone(), false).unwrap());
        assert!(!update(&mut headers, &key, HeaderValue::from_static("last"), true).unwrap());
        assert_eq!(
            headers.get_all(&key).iter().collect::<Vec<_>>(),
            ["first", "last"]
        );
        for i in 0..16 {
            let name = HeaderName::from_bytes(format!("transport-{i}").as_bytes()).unwrap();
            headers.try_insert(name, value.clone()).unwrap();
        }
    }
}
