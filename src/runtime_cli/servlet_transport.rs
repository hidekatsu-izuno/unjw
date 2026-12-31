//! Operator-configured HTTPS redirect target for a cleartext Servlet listener.

use anyhow::{Context, Result, ensure};
use hyper::{Uri, http::uri::PathAndQuery};

pub(super) struct HttpsRedirect {
    origin: String,
}

impl HttpsRedirect {
    pub(super) fn parse(value: &str) -> Result<Self> {
        if value.is_empty() {
            return Ok(Self {
                origin: String::new(),
            });
        }
        let uri: Uri = value.parse().context("invalid HTTPS redirect origin")?;
        ensure!(
            uri.scheme_str() == Some("https")
                && uri.path() == "/"
                && uri.query().is_none()
                && !value.contains('#'),
            "the HTTPS redirect origin must be https://HOST[:PORT]"
        );
        let authority = uri
            .authority()
            .context("the HTTPS redirect origin requires a host")?;
        let host = authority.host();
        ensure!(
            !host.is_empty()
                && !authority.as_str().contains('@')
                && (authority.as_str() == host
                    || authority.port_u16().is_some_and(|port| port != 0)),
            "invalid HTTPS redirect authority"
        );
        Ok(Self {
            origin: format!("https://{authority}"),
        })
    }

    pub(super) fn location(&self, target: Option<&PathAndQuery>) -> Option<String> {
        let path = target?.as_str();
        // A network-path reference would let the request choose a different host.
        if !path.starts_with('/') || (self.origin.is_empty() && path.starts_with("//")) {
            return None;
        }
        let mut location = self.origin.clone();
        location.push_str(path);
        Some(location)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_transport_redirect_preserves_request_target() {
        let relative = HttpsRedirect::parse("").unwrap();
        let target = "/a%20b;v=1?q=%2F+%26".parse().unwrap();
        assert_eq!(
            relative.location(Some(&target)).as_deref(),
            Some("/a%20b;v=1?q=%2F+%26")
        );
        assert!(
            relative
                .location(Some(&"//other.example/path".parse().unwrap()))
                .is_none()
        );
        assert!(relative.location(None).is_none());
        let absolute = HttpsRedirect::parse("https://example.org:8443").unwrap();
        assert_eq!(
            absolute.location(Some(&target)).as_deref(),
            Some("https://example.org:8443/a%20b;v=1?q=%2F+%26")
        );
        assert!(HttpsRedirect::parse("http://example.org").is_err());
    }
}
