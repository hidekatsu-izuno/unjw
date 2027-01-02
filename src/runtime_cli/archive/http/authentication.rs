//! Challenge-driven HTTP Basic authentication for origin servers and HTTP proxies.

use crate::runtime_cli::archive::object::RootedGcExt as _;
use crate::runtime_cli::MutexExt;
use std::sync::Mutex;

use hyper::{
    Uri,
    header::{self, HeaderMap, HeaderValue},
};
use wasmtime::{AsContextMut, EqRef, Result, Rooted, error::Context};
use wasmtime_wasi_http::Error;

use super::{
    RequestData, array_field, cookies::Source, proxy::Endpoint, redirect, reference_field, units,
};

#[derive(Default)]
pub(super) struct Cache(Mutex<Vec<Credential>>);

#[derive(Clone)]
struct Credential {
    scope: Scope,
    header: HeaderValue,
}

#[derive(PartialEq, Eq, Clone)]
struct Scope {
    scheme: String,
    authority: String,
    directory: String,
}

impl Scope {
    fn from_uri(uri: &Uri) -> Self {
        let path = redirect::normalize(uri.path());
        let directory = path.rsplit_once('/').map_or("", |(directory, _)| directory);
        Self {
            scheme: uri.scheme_str().unwrap_or_default().to_owned(),
            authority: uri
                .authority()
                .map_or("", |authority| authority.as_str())
                .to_owned(),
            directory: format!("{directory}/"),
        }
    }

    fn proxy(uri: &Uri, endpoint: &Endpoint) -> Self {
        let (host, port) = endpoint.address();
        Self {
            scheme: uri.scheme_str().unwrap_or_default().to_owned(),
            authority: format!("{host}:{port}"),
            directory: "/".to_owned(),
        }
    }

    fn includes(&self, target: &Self) -> bool {
        self.scheme == target.scheme
            && self.authority == target.authority
            && target.directory.starts_with(&self.directory)
    }
}

impl Cache {
    fn get(&self, scope: &Scope) -> Option<Credential> {
        self.0
            .lock_unpoisoned()
            .iter()
            .find(|credential| credential.scope.includes(scope))
            .cloned()
    }

    fn remove(&self, rejected: &Credential) {
        self.0
            .lock_unpoisoned()
            .retain(|credential| {
                credential.scope != rejected.scope || credential.header != rejected.header
            });
    }

    fn store(&self, credential: Credential) {
        let mut entries = self.0.lock_unpoisoned();
        entries.retain(|previous| !previous.scope.includes(&credential.scope));
        entries.push(credential);
    }
}

pub(super) struct Exchange<'a> {
    cache: &'a Cache,
    source: &'a Source,
    proxy: Option<&'a Endpoint>,
    proxy_tunnel: bool,
    credential: Option<Credential>,
    retries: i32,
    cached: bool,
    redirected_after_authentication: bool,
}

impl<'a> Exchange<'a> {
    pub(super) fn new(cache: &'a Cache, source: &'a Source, proxy: Option<&'a Endpoint>) -> Self {
        Self {
            cache,
            source,
            proxy,
            proxy_tunnel: false,
            credential: None,
            retries: 0,
            cached: false,
            redirected_after_authentication: false,
        }
    }

    pub(super) fn for_tunnel(cache: &'a Cache, source: &'a Source, proxy: &'a Endpoint) -> Self {
        let mut exchange = Self::new(cache, source, Some(proxy));
        exchange.proxy_tunnel = true;
        exchange
    }

    pub(super) fn apply(&mut self, request: &RequestData, fields: &mut HeaderMap) {
        let name = self.authorization();
        // Java 11 retains user headers on the wire but still retries the challenge.
        // Starting in Java 24 a user header also bypasses the callback entirely.
        if !(12..24).contains(&self.source.authentication_release()) {
            if request.headers.contains_key(&name) {
                return;
            }
        } else {
            fields.remove(&name);
        }
        if self.retries == 0 && !self.redirected_after_authentication {
            self.credential = self.cache.get(&self.scope(&request.uri));
            self.cached = self.credential.is_some();
            self.retries = i32::from(self.cached);
        }
        if let Some(credential) = &self.credential {
            let rules = self.source.proxy_rules();
            let value = credential.header.as_bytes();
            if self.proxy.is_none()
                || rules.allows(false, value) && (!self.proxy_tunnel || rules.allows(true, value))
            {
                fields.insert(name, credential.header.clone());
            }
        }
    }

    pub(super) async fn response(
        &mut self,
        request: &RequestData,
        status: u16,
        fields: &HeaderMap,
    ) -> std::result::Result<bool, Error> {
        let (expected, challenge_header, missing) = if self.proxy.is_some() {
            (
                407,
                header::PROXY_AUTHENTICATE,
                "Proxy-Authenticate header missing for response code 407",
            )
        } else {
            (
                401,
                header::WWW_AUTHENTICATE,
                "WWW-Authenticate header missing for response code 401",
            )
        };
        if status != expected {
            if status != 407 {
                self.accept();
            }
            return Ok(false);
        }
        let tunnel = self.proxy_tunnel || request.uri.scheme_str() == Some("https");
        let rules = self.source.proxy_rules();
        if self.source.authentication_release() >= 24
            && request
                .headers
                .get(self.authorization())
                .is_some_and(|value| self.proxy.is_none() || rules.allows(tunnel, value.as_bytes()))
        {
            return Ok(false);
        }
        if !fields.contains_key(&challenge_header) {
            return self.source.authentication_failure(missing).await;
        }
        let Some(challenge) = challenge(fields, challenge_header) else {
            return Ok(false);
        };
        if self.proxy.is_some() && !rules.allows(tunnel, b"Basic") {
            return Ok(false);
        }
        if let Some(credential) = &self.credential {
            if self.retries > self.source.authentication_retry_limit() {
                let message = format!(
                    "too many authentication attempts. Limit: {}",
                    self.source.authentication_retry_limit()
                );
                return self.source.authentication_failure(&message).await;
            }
            if self.cached {
                self.cache.remove(credential);
            }
        }
        let credentials = if let Some(proxy) = self.proxy {
            self.source
                .proxy_credentials(&request.address, challenge.realm, proxy)
                .await?
        } else {
            self.source
                .credentials(&request.address, challenge.realm)
                .await?
        };
        let Some(credentials) = credentials else {
            return self
                .source
                .authentication_failure("No credentials provided")
                .await;
        };
        let utf8 = challenge.utf8 && self.source.authentication_release() >= 14;
        self.credential = Some(Credential {
            scope: self.scope(&request.uri),
            header: credentials.header(utf8)?,
        });
        self.retries = self.retries.saturating_add(1);
        self.cached = false;
        Ok(true)
    }

    pub(super) fn accept(&mut self) {
        if !self.cached
            && let Some(credential) = self.credential.take()
        {
            self.cache.store(credential);
        }
        if self.proxy.is_some() {
            // An origin challenge can follow the proxy challenge in the same
            // exchange. The now-cached proxy credentials are available on retry.
            self.credential = None;
            self.retries = 0;
            self.cached = false;
        }
    }

    pub(super) fn redirect(&mut self) {
        // Follow redirects without copying the exchange's credentials. A later
        // standalone request can still look up the protection space in the cache.
        self.redirected_after_authentication |= self.retries != 0;
        self.credential = None;
        self.retries = 0;
        self.cached = false;
    }

    fn authorization(&self) -> hyper::header::HeaderName {
        if self.proxy.is_some() {
            header::PROXY_AUTHORIZATION
        } else {
            header::AUTHORIZATION
        }
    }

    fn scope(&self, uri: &Uri) -> Scope {
        self.proxy
            .map_or_else(|| Scope::from_uri(uri), |proxy| Scope::proxy(uri, proxy))
    }
}

struct Basic {
    realm: Option<String>,
    utf8: bool,
}

pub(super) fn basic_challenge(fields: &HeaderMap, proxy: bool) -> Option<(Option<String>, bool)> {
    let name = if proxy {
        header::PROXY_AUTHENTICATE
    } else {
        header::WWW_AUTHENTICATE
    };
    challenge(fields, name).map(|basic| (basic.realm, basic.utf8))
}

fn challenge(fields: &HeaderMap, name: hyper::header::HeaderName) -> Option<Basic> {
    fields.get_all(name).iter().find_map(|value| {
        let text: String = value.as_bytes().iter().copied().map(char::from).collect();
        let text = text.trim_ascii();
        let split = text
            .find(|ch: char| ch.is_ascii_whitespace() || ch == ',')
            .unwrap_or(text.len());
        if !text[..split].eq_ignore_ascii_case("Basic") {
            return None;
        }
        let mut result = Basic {
            realm: None,
            utf8: false,
        };
        let mut parameters = &text[split..];
        while !parameters.is_empty() {
            parameters =
                parameters.trim_start_matches(|ch: char| ch.is_ascii_whitespace() || ch == ',');
            let Some(equal) = parameters.find('=') else {
                break;
            };
            let name = parameters[..equal].trim_ascii_end();
            let value = parameters[equal + 1..].trim_ascii_start();
            let (value, rest) = if let Some(quoted) = value.strip_prefix('"') {
                quoted.split_once('"').unwrap_or((quoted, ""))
            } else {
                let end = value
                    .find(|ch: char| ch.is_ascii_whitespace() || ch == ',')
                    .unwrap_or(value.len());
                value.split_at(end)
            };
            if name.eq_ignore_ascii_case("realm") && result.realm.is_none() {
                result.realm = Some(value.to_owned());
            } else if name.eq_ignore_ascii_case("charset") && value.eq_ignore_ascii_case("UTF-8") {
                result.utf8 = true;
            }
            parameters = rest;
        }
        Some(result)
    })
}

pub(super) struct Password(Vec<u16>, usize);

impl Password {
    pub(super) fn decode(store: &mut impl AsContextMut, value: Rooted<EqRef>) -> Result<Self> {
        let authentication = value
            .rooted_struct(store.as_context_mut())?
            .context("invalid password authentication")?;
        let username =
            if let Some(username) = reference_field(store.as_context_mut(), &authentication, 0)? {
                let username = username
                    .rooted_struct(store.as_context_mut())?
                    .context("invalid authentication username")?;
                let chars = array_field(store.as_context_mut(), &username, 0)?;
                units(store, &chars)?
            } else {
                "null".encode_utf16().collect()
            };
        let password = array_field(store.as_context_mut(), &authentication, 1)?;
        let split = username.len();
        let mut text = username;
        text.push(u16::from(b':'));
        text.extend(units(store, &password)?);
        Ok(Self(text, split))
    }

    // RFC 1929 uses length-prefixed ISO-8859-1 fields. Preserve colons
    // within either field instead of splitting the HTTP Basic string.
    pub(super) fn socks_packet(&self) -> Option<Vec<u8>> {
        let mut packet = vec![1];
        for units in [&self.0[..self.1], &self.0[self.1 + 1..]] {
            let offset = packet.len();
            packet.push(0);
            packet.extend(
                char::decode_utf16(units.iter().copied())
                    .map(|ch| u8::try_from(ch.unwrap_or('?')).unwrap_or(b'?')),
            );
            packet[offset] = u8::try_from(packet.len() - offset - 1).ok()?;
        }
        Some(packet)
    }

    pub(super) fn header(&self, utf8: bool) -> std::result::Result<HeaderValue, Error> {
        let text = char::decode_utf16(self.0.iter().copied()).map(|unit| unit.unwrap_or('?'));
        let bytes = if utf8 {
            text.collect::<String>().into_bytes()
        } else {
            text.map(|ch| u8::try_from(ch).unwrap_or(b'?')).collect()
        };
        let encoded = unjw_crypto::base64::encode_block(&bytes);
        let mut header = HeaderValue::from_str(&format!("Basic {encoded}"))
            .map_err(|_| Error::HttpProtocolError)?;
        header.set_sensitive(true);
        Ok(header)
    }
}
