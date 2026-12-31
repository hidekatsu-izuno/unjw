use std::collections::HashSet;

use anyhow::{Context, Result, anyhow, ensure};
use serde_json::{Value, json};

use super::{DISPATCH_REQUEST, DISPATCH_TYPES, web};

/// Container overrides kept separate from the application's ServletContext settings.
#[derive(Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TomcatContext {
    pub context_get_resource_requires_slash: Option<bool>,
    pub send_redirect_body: Option<bool>,
    pub use_relative_redirects: Option<bool>,
    pub cookies: Option<bool>,
    pub session_cookie_name: Option<String>,
    pub session_cookie_path: Option<String>,
    pub session_cookie_domain: Option<String>,
    pub session_cookie_path_uses_trailing_slash: Option<bool>,
    pub use_http_only: Option<bool>,
}

pub struct ServletMappings {
    pub websockets: super::websocket_routes::Registry,
    pub tomcat: TomcatContext,
    pub routes: Vec<(i32, String)>,
    pub names: Vec<String>,
    pub error_pages: Vec<(u16, String)>,
    pub filters: Vec<FilterMapping>,
    pub sessions: SessionSettings,
    pub request_encoding: Option<String>,
    pub response_encoding: Option<String>,
    pub locale_encodings: Vec<(String, String)>,
    pub multipart: Vec<(i32, MultipartConfig)>,
    pub async_servlets: Vec<i32>,
    pub async_filters: Vec<i32>,
    pub security: Vec<(i32, ServletSecurityPolicy)>,
    pub descriptor_security: Vec<(String, ServletDescriptorSecurity)>,
    pub protected_transport: Vec<(String, ServletTransportPolicy)>,
    pub deny_uncovered_methods: bool,
    pub role_references: ServletRoleReferences,
    pub basic: Option<ServletBasicConfig>,
    pub request_listeners: bool,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServletRoleReferences {
    pub links: Vec<(i32, Vec<(String, String)>)>,
    pub declared_double_star: bool,
}

impl ServletRoleReferences {
    fn is_empty(&self) -> bool {
        self.links.is_empty() && !self.declared_double_star
    }

    fn validate(&self, servlets: usize) -> Result<()> {
        let mut entries = HashSet::new();
        for (slot, roles) in &self.links {
            let mut aliases = HashSet::new();
            ensure!(
                *slot >= 0
                    && (*slot as usize) < servlets
                    && entries.insert(*slot)
                    && !roles.is_empty()
                    && roles.iter().all(|(alias, role)| {
                        !alias.is_empty()
                            && !alias.contains('\0')
                            && !role.is_empty()
                            && !role.contains('\0')
                            && aliases.insert(alias)
                    }),
                "invalid Servlet security role references"
            );
        }
        Ok(())
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServletSecurityPolicy<A = ServletAccess> {
    #[serde(rename = "deny_by_default")]
    pub default_access: A,
    pub methods: Vec<(String, A)>,
}

pub type ServletDescriptorSecurity = ServletSecurityPolicy<Option<ServletAccess>>;
pub type ServletTransportPolicy = ServletSecurityPolicy<bool>;

impl<A> ServletSecurityPolicy<A> {
    pub fn access(&self, method: &str) -> &A {
        self.methods
            .iter()
            .find(|(name, _)| name == method)
            .map_or(&self.default_access, |(_, access)| access)
    }
}

#[derive(PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ServletAccess {
    Denied(bool),
    Roles(Vec<String>),
    RoleConstraint(ServletRoleConstraint),
}

#[derive(PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServletRoleConstraint {
    pub roles: Vec<String>,
    pub any_authenticated: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub all_declared: bool,
}

impl Default for ServletAccess {
    fn default() -> Self {
        Self::Denied(false)
    }
}

impl ServletAccess {
    pub fn requires_authentication(&self) -> bool {
        !matches!(self, Self::Denied(_))
    }

    pub fn is_unrestricted(&self) -> bool {
        matches!(self, Self::Denied(false))
    }

    fn valid(&self, basic: bool) -> bool {
        let valid_names = |roles: &[String]| {
            roles
                .iter()
                .all(|role| !role.is_empty() && !role.contains('\0'))
        };
        match self {
            Self::Denied(_) => true,
            Self::Roles(roles) => basic && !roles.is_empty() && valid_names(roles),
            Self::RoleConstraint(rule) => basic && valid_names(&rule.roles),
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServletBasicConfig {
    pub realm_name: String,
    pub declared_double_star: bool,
    #[serde(default)]
    pub session_authentication: bool,
    #[serde(skip)]
    pub client_cert: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MultipartConfig {
    pub location: String,
    pub max_file_size: i64,
    pub max_request_size: i64,
    pub file_size_threshold: i32,
}

impl Default for MultipartConfig {
    fn default() -> Self {
        Self {
            location: String::new(),
            max_file_size: -1,
            max_request_size: -1,
            file_size_threshold: 0,
        }
    }
}

#[derive(PartialEq, Eq)]
pub struct SessionSettings {
    pub timeout_seconds: i32,
    pub cookies: bool,
    pub cookie_name: String,
    pub cookie_name_explicit: bool,
    pub cookie_attributes: Vec<(String, String)>,
    pub url_parameter: Option<String>,
}

impl Default for SessionSettings {
    fn default() -> Self {
        Self {
            timeout_seconds: 30 * 60,
            cookies: true,
            cookie_name: "JSESSIONID".into(),
            cookie_name_explicit: false,
            cookie_attributes: Vec::new(),
            url_parameter: None,
        }
    }
}

pub struct FilterMapping {
    pub filter: i32,
    pub target: FilterTarget,
    pub dispatchers: u8,
}

pub enum FilterTarget {
    Path(String),
    Servlet(i32),
    ServletName(String),
    AnyServlet,
}

pub fn valid_url_pattern(pattern: &str) -> bool {
    if pattern.contains(['?', '#', '\\']) || pattern.chars().any(char::is_control) {
        return false;
    }
    if let Some(extension) = pattern.strip_prefix("*.") {
        return !extension.is_empty() && !extension.contains(['*', '/']);
    }
    pattern.is_empty()
        || pattern.starts_with('/') && !pattern.strip_suffix("/*").unwrap_or(pattern).contains('*')
}

impl ServletMappings {
    // Keep the order and index of every registration, including duplicates.
    // Only routes have a binary representation. The rest of the deployment
    // is an ordinary JSON object with an empty routes array.
    pub fn encode(&self) -> Result<Vec<u8>> {
        if self.routes.len() < 8
            || self.routes.len() > i32::MAX as usize
            || self.routes.iter().any(|(slot, path)| {
                *slot as usize >= self.names.len()
                    || u16::try_from(*slot).is_err()
                    || path.len() > u16::MAX as usize
            })
        {
            return self.encode_json(&self.routes);
        }
        let mut bytes = b"JWR\x01".to_vec();
        bytes.extend_from_slice(&(self.routes.len() as u32).to_le_bytes());
        for (slot, path) in &self.routes {
            bytes.extend_from_slice(&(*slot as u16).to_le_bytes());
            bytes.extend_from_slice(&(path.len() as u16).to_le_bytes());
            bytes.extend_from_slice(path.as_bytes());
        }
        bytes.extend_from_slice(&self.encode_json(&[])?);
        Ok(bytes)
    }

    fn encode_json(&self, routes: &[(i32, String)]) -> Result<Vec<u8>> {
        if self.names.is_empty()
            && self.error_pages.is_empty()
            && self.filters.is_empty()
            && self.tomcat == TomcatContext::default()
            && self.sessions == SessionSettings::default()
            && self.request_encoding.is_none()
            && self.response_encoding.is_none()
            && self.locale_encodings.is_empty()
            && self.multipart.is_empty()
            && self.async_servlets.is_empty()
            && self.async_filters.is_empty()
            && self.security.is_empty()
            && self.descriptor_security.is_empty()
            && self.protected_transport.is_empty()
            && !self.deny_uncovered_methods
            && self.role_references.is_empty()
            && self.basic.is_none()
            && self.websockets.entries().is_empty()
            && !self.request_listeners
        {
            return Ok(serde_json::to_vec(routes)?);
        }
        let filters: Vec<_> = self
            .filters
            .iter()
            .map(|mapping| {
                let target = match &mapping.target {
                    FilterTarget::Path(pattern) => json!(pattern),
                    FilterTarget::Servlet(servlet) => json!(servlet),
                    FilterTarget::ServletName(name) => json!({"servlet-name": name}),
                    FilterTarget::AnyServlet => Value::Null,
                };
                if mapping.dispatchers == 1 << DISPATCH_REQUEST {
                    json!((mapping.filter, target))
                } else {
                    json!((mapping.filter, target, mapping.dispatchers))
                }
            })
            .collect();
        let mut metadata = json!({
            "routes": routes,
            "names": self.names,
            "errors": self.error_pages,
            "filters": filters,
            "sessions": (
                self.sessions.timeout_seconds,
                self.sessions.cookies,
                &self.sessions.cookie_name,
                &self.sessions.cookie_attributes,
            ),
            "session-url-parameter": self.sessions.url_parameter,
            "session-cookie-name-explicit": self.sessions.cookie_name_explicit,
            "request-encoding": self.request_encoding,
            "response-encoding": self.response_encoding,
            "locale-encodings": self.locale_encodings,
            "multipart": self.multipart,
            "async-servlets": self.async_servlets,
            "async-filters": self.async_filters,
            "security": self.security,
            "descriptor-security": self.descriptor_security,
            "protected-transport": self.protected_transport,
            "deny-uncovered-methods": self.deny_uncovered_methods,
            "role-references": self.role_references,
            "basic": self.basic,
        });
        // Older readers must never interpret a certificate login as BASIC.
        if self.basic.as_ref().is_some_and(|config| config.client_cert) {
            metadata["client-cert"] = metadata["basic"].take();
        }
        if self.tomcat != TomcatContext::default() {
            metadata["tomcat-context"] = serde_json::to_value(&self.tomcat)?;
        }
        if !self.websockets.entries().is_empty() {
            metadata["websockets"] = serde_json::to_value(self.websockets.entries())?;
        }
        if self.request_listeners {
            metadata["request-listeners"] = Value::Bool(true);
        }
        Ok(serde_json::to_vec(&metadata)?)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self> {
        let Some(mut input) = bytes.strip_prefix(b"JWR") else {
            return Self::decode_json(bytes);
        };
        ensure!(
            input.first() == Some(&1),
            "unsupported Servlet route version"
        );
        input = &input[1..];
        let word = |input: &mut &[u8]| -> Result<u32> {
            let (bytes, rest) = input
                .split_first_chunk::<4>()
                .context("truncated Servlet route header")?;
            *input = rest;
            Ok(u32::from_le_bytes(*bytes))
        };
        let count = word(&mut input)? as usize;
        ensure!(
            count > 0 && count <= i32::MAX as usize && count <= input.len() / 4,
            "invalid Servlet route count"
        );
        let mut routes = Vec::with_capacity(count.min(4096));
        for _ in 0..count {
            let entry = word(&mut input)?;
            let slot = (entry & 0xffff) as i32;
            let path = input
                .split_off(..(entry >> 16) as usize)
                .context("truncated Servlet route")?;
            routes.push((slot, std::str::from_utf8(path)?.to_owned()));
        }
        let mut deployment = Self::decode_json(input)?;
        ensure!(
            deployment.routes.is_empty()
                && routes
                    .iter()
                    .all(|(slot, _)| (*slot as usize) < deployment.names.len()),
            "invalid Servlet route target"
        );
        deployment.routes = routes;
        Ok(deployment)
    }

    fn decode_json(bytes: &[u8]) -> Result<Self> {
        let value: Value = serde_json::from_slice(bytes)?;
        // Early binaries stored the Servlet routes as a bare array.
        let mut tomcat = TomcatContext::default();
        let mut sessions = SessionSettings::default();
        let mut names = Vec::new();
        let mut error_pages = Vec::new();
        let mut request_encoding = None;
        let mut response_encoding = None;
        let mut locale_encodings = Vec::new();
        let mut multipart: Vec<(i32, MultipartConfig)> = Vec::new();
        let mut async_servlets = Vec::<i32>::new();
        let mut async_filters = Vec::<i32>::new();
        let mut security = Vec::<(i32, ServletSecurityPolicy)>::new();
        let mut descriptor_security = Vec::<(String, ServletDescriptorSecurity)>::new();
        let mut protected_transport = Vec::<(String, ServletTransportPolicy)>::new();
        let mut deny_uncovered_methods = false;
        let mut role_references = ServletRoleReferences::default();
        let mut basic: Option<ServletBasicConfig> = None;
        let mut websockets = super::websocket_routes::Registry::default();
        let mut request_listeners = false;
        let (routes, filters) = if let Value::Object(mut fields) = value {
            if let Some(value) = fields.remove("tomcat-context") {
                tomcat = serde_json::from_value(value)?;
            }
            if let Some(settings) = fields.remove("sessions") {
                let (timeout_seconds, cookies, cookie_name, cookie_attributes) =
                    serde_json::from_value(settings)?;
                sessions = SessionSettings {
                    timeout_seconds,
                    cookies,
                    cookie_name,
                    cookie_attributes,
                    ..sessions
                };
            }
            // Artifacts without this field only supported cookie tracking.
            if let Some(parameter) = fields.remove("session-url-parameter") {
                sessions.url_parameter = serde_json::from_value(parameter)?;
            }
            if let Some(explicit) = fields.remove("session-cookie-name-explicit") {
                sessions.cookie_name_explicit = serde_json::from_value(explicit)?;
            }
            let routes = fields.remove("routes").context("missing Servlet routes")?;
            if let Some(value) = fields.remove("names") {
                names = serde_json::from_value(value)?;
            }
            if let Some(value) = fields.remove("errors") {
                error_pages = serde_json::from_value(value)?;
            }
            if let Some(value) = fields.remove("request-encoding") {
                request_encoding = serde_json::from_value(value)?;
            }
            if let Some(value) = fields.remove("response-encoding") {
                response_encoding = serde_json::from_value(value)?;
            }
            if let Some(value) = fields.remove("locale-encodings") {
                locale_encodings = serde_json::from_value(value)?;
            }
            if let Some(value) = fields.remove("async-servlets") {
                async_servlets = serde_json::from_value(value)?;
                ensure!(
                    async_servlets
                        .iter()
                        .all(|&slot| slot >= 0 && (slot as usize) < names.len()),
                    "invalid asynchronous Servlet slot"
                );
            }
            if let Some(value) = fields.remove("async-filters") {
                async_filters = serde_json::from_value(value)?;
                ensure!(
                    async_filters.iter().all(|&slot| slot >= 0),
                    "invalid asynchronous filter slot"
                );
            }
            if let Some(value) = fields.remove("basic") {
                basic = serde_json::from_value(value)?;
                ensure!(
                    basic
                        .as_ref()
                        .is_none_or(|config| !config.realm_name.chars().any(char::is_control)),
                    "invalid Servlet BASIC realm name"
                );
            }
            if let Some(value) = fields.remove("client-cert") {
                ensure!(
                    basic.is_none(),
                    "conflicting Servlet authentication methods"
                );
                let mut config: ServletBasicConfig = serde_json::from_value(value)?;
                config.client_cert = true;
                config.session_authentication = false;
                basic = Some(config);
            }
            if let Some(value) = fields.remove("websockets") {
                for endpoint in serde_json::from_value::<Vec<_>>(value)? {
                    websockets.register(endpoint)?;
                }
            }
            if let Some(value) = fields.remove("request-listeners") {
                request_listeners = serde_json::from_value(value)?;
            }
            if let Some(value) = fields.remove("security") {
                security = serde_json::from_value(value)?;
                let mut registered = HashSet::new();
                for (slot, policy) in &security {
                    let mut methods = HashSet::new();
                    ensure!(
                        *slot >= 0
                            && (*slot as usize) < names.len()
                            && registered.insert(*slot)
                            && (!policy.default_access.is_unrestricted()
                                || !policy.methods.is_empty())
                            && policy.default_access.valid(basic.is_some())
                            && policy.methods.iter().all(|(method, access)| {
                                hyper::Method::from_bytes(method.as_bytes()).is_ok()
                                    && methods.insert(method)
                                    && access.valid(basic.is_some())
                            }),
                        "invalid Servlet security policy"
                    );
                }
            }
            if let Some(value) = fields.remove("descriptor-security") {
                descriptor_security = serde_json::from_value(value)?;
                let mut patterns = HashSet::new();
                let valid = |access: &Option<ServletAccess>| {
                    access
                        .as_ref()
                        .is_none_or(|access| access.valid(basic.is_some()))
                };
                for (pattern, policy) in &descriptor_security {
                    let mut methods = HashSet::new();
                    ensure!(
                        valid_url_pattern(pattern)
                            && patterns.insert(pattern)
                            && valid(&policy.default_access)
                            && policy.methods.iter().all(|(method, access)| {
                                hyper::Method::from_bytes(method.as_bytes()).is_ok()
                                    && methods.insert(method)
                                    && valid(access)
                            }),
                        "invalid Servlet descriptor security policy"
                    );
                }
            }
            if let Some(value) = fields.remove("deny-uncovered-methods") {
                deny_uncovered_methods = serde_json::from_value(value)?;
            }
            if let Some(value) = fields.remove("protected-transport") {
                protected_transport = serde_json::from_value(value)?;
                let declared: HashSet<_> = descriptor_security
                    .iter()
                    .map(|(pattern, _)| pattern)
                    .collect();
                let mut patterns = HashSet::new();
                for (pattern, policy) in &protected_transport {
                    let mut methods = HashSet::new();
                    ensure!(
                        declared.contains(&pattern)
                            && patterns.insert(pattern)
                            && (policy.default_access
                                || policy.methods.iter().any(|(_, required)| *required))
                            && policy.methods.iter().all(|(method, _)| {
                                hyper::Method::from_bytes(method.as_bytes()).is_ok()
                                    && methods.insert(method)
                            }),
                        "invalid Servlet protected transport policy"
                    );
                }
            }
            if let Some(value) = fields.remove("role-references") {
                role_references = serde_json::from_value(value)?;
                role_references.validate(names.len())?;
            }
            if let Some(value) = fields.remove("multipart") {
                multipart = serde_json::from_value(value)?;
                let mut registered = HashSet::new();
                for (slot, config) in &multipart {
                    ensure!(
                        *slot >= 0
                            && (*slot as usize) < names.len()
                            && registered.insert(*slot)
                            && config.file_size_threshold >= 0
                            && config.max_file_size >= -1
                            && config.max_request_size >= -1,
                        "invalid Servlet multipart configuration"
                    );
                }
            }
            let wire = fields
                .remove("filters")
                .context("missing filter mappings")?;
            let entries: Vec<Vec<Value>> = serde_json::from_value(wire)?;
            let filters = entries
                .into_iter()
                .map(|mut values| {
                    let dispatchers = match values.len() {
                        2 => 1 << DISPATCH_REQUEST,
                        3 => serde_json::from_value(values.pop().unwrap())?,
                        _ => return Err(anyhow!("invalid filter mapping")),
                    };
                    ensure!(
                        dispatchers != 0 && dispatchers < (1 << DISPATCH_TYPES.len()),
                        "invalid filter dispatcher mask"
                    );
                    let target = values.pop().unwrap();
                    let filter: i32 = serde_json::from_value(values.pop().unwrap())?;
                    ensure!(filter >= 0, "negative filter index");
                    let target = match target {
                        Value::Null => FilterTarget::AnyServlet,
                        Value::String(path) => FilterTarget::Path(path),
                        Value::Number(slot) => {
                            let slot = slot.as_u64().context("invalid filter Servlet index")?;
                            FilterTarget::Servlet(i32::try_from(slot)?)
                        }
                        Value::Object(mut fields) => {
                            let name = fields
                                .remove("servlet-name")
                                .context("invalid filter target")?;
                            FilterTarget::ServletName(serde_json::from_value(name)?)
                        }
                        _ => return Err(anyhow!("invalid filter mapping target")),
                    };
                    Ok(FilterMapping {
                        filter,
                        target,
                        dispatchers,
                    })
                })
                .collect::<Result<_>>()?;
            (routes, filters)
        } else {
            (value, Vec::new())
        };
        Ok(Self {
            tomcat,
            routes: serde_json::from_value(routes)?,
            names,
            error_pages,
            filters,
            sessions,
            request_encoding,
            response_encoding,
            locale_encodings,
            multipart,
            async_servlets,
            async_filters,
            security,
            descriptor_security,
            protected_transport,
            deny_uncovered_methods,
            role_references,
            basic,
            websockets,
            request_listeners,
        })
    }

    pub fn filter_chain(&self, servlet: i32, request_path: &str) -> Vec<i32> {
        self.dispatch_filters(servlet, Some(request_path), DISPATCH_REQUEST)
    }

    pub fn error_page(&self, status: u16) -> Option<&str> {
        self.error_pages
            .iter()
            .find(|(code, _)| *code == status)
            .or_else(|| self.error_pages.iter().find(|(code, _)| *code == 0))
            .map(|(_, path)| path.as_str())
    }

    pub fn dispatch_filters(&self, servlet: i32, path: Option<&str>, dispatcher: i32) -> Vec<i32> {
        if self.filters.is_empty() {
            return Vec::new();
        }
        let mut seen = HashSet::new();
        let mask = 1u8.checked_shl(dispatcher as u32).unwrap_or_default();
        let name = if servlet == web::DEFAULT_SERVLET {
            Some("default")
        } else {
            self.names.get(servlet as usize).map(String::as_str)
        };
        // The filter chain evaluates URL mappings before servlet names.
        let paths = self
            .filters
            .iter()
            .filter(|mapping| matches!(&mapping.target, FilterTarget::Path(_)));
        let names = self
            .filters
            .iter()
            .filter(|mapping| !matches!(&mapping.target, FilterTarget::Path(_)));
        paths
            .chain(names)
            .filter(|mapping| {
                if mapping.dispatchers & mask == 0 {
                    return false;
                }
                let applies = match &mapping.target {
                    FilterTarget::Path(pattern) => {
                        pattern == "*" || path.is_some_and(|path| matches_path(pattern, path))
                    }
                    FilterTarget::Servlet(target) => *target == servlet,
                    FilterTarget::ServletName(target) => Some(target.as_str()) == name,
                    FilterTarget::AnyServlet => true,
                };
                applies && seen.insert(mapping.filter)
            })
            .map(|mapping| mapping.filter)
            .collect()
    }
}

pub(crate) fn matches_path(pattern: &str, path: &str) -> bool {
    if pattern == path || pattern.is_empty() && path == "/" || pattern == "/*" {
        return true;
    }
    if let Some(prefix) = pattern.strip_suffix("/*") {
        return path
            .strip_prefix(prefix)
            .is_some_and(|tail| tail.is_empty() || tail.starts_with('/'));
    }
    if let Some(extension) = pattern
        .strip_prefix("*.")
        .filter(|suffix| !suffix.is_empty())
    {
        return path
            .rsplit('/')
            .next()
            .and_then(|segment| segment.rsplit_once('.'))
            .is_some_and(|(_, suffix)| suffix == extension);
    }
    false
}

#[cfg(test)]
mod tests {
    use super::{
        FilterMapping, FilterTarget::*, ServletMappings, ServletRoleReferences, SessionSettings,
        TomcatContext,
    };
    use crate::wasm::archive_runtime::{DISPATCH_FORWARD, DISPATCH_INCLUDE, DISPATCH_REQUEST};

    #[test]
    fn websocket_routes_round_trip_and_reject_conflicting_metadata() {
        let mut m = ServletMappings::decode(b"[]").unwrap();
        assert_eq!(m.encode().unwrap(), b"[]");
        m.websockets
            .register(super::super::websocket_routes::Endpoint {
                class: "chat/Chat".into(),
                path: "/chat/{room}".into(),
            })
            .unwrap();
        let data = m.encode().unwrap();
        let decoded = ServletMappings::decode(&data).unwrap();
        let hit = decoded
            .websockets
            .resolve("/chat/%E6%97%A5")
            .unwrap()
            .unwrap();
        assert_eq!(hit.parameters, [("room", "日".to_owned())]);
        let mut invalid: serde_json::Value = serde_json::from_slice(&data).unwrap();
        invalid["websockets"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({"class":"chat/Other","path":"/chat/{other}"}));
        assert!(ServletMappings::decode(&serde_json::to_vec(&invalid).unwrap()).is_err());
    }

    #[test]
    fn binary_routes_preserve_order_and_validate_records() {
        let mut m = ServletMappings::decode(br#"[]"#).unwrap();
        m.names = vec!["one".into(), "two".into()];
        m.routes = ["", "/", "/店/*", "*.文", "/📚", "/a", "/b", "/a"]
            .into_iter()
            .enumerate()
            .map(|(i, path)| ((i % 2) as i32, path.into()))
            .collect();
        let data = m.encode().unwrap();
        assert!(data.starts_with(b"JWR\x01"));
        let decoded = ServletMappings::decode(&data).unwrap();
        assert_eq!(decoded.names, m.names);
        assert_eq!(decoded.routes, m.routes);
        assert_eq!(
            ServletMappings::decode(&m.encode_json(&m.routes).unwrap())
                .unwrap()
                .routes,
            m.routes
        );
        for at in 0..data.len() {
            assert!(ServletMappings::decode(&data[..at]).is_err(), "length {at}");
        }
        for (at, byte) in [(3, 2), (7, 255), (8, 2), (11, 255), (16, 255)] {
            let mut corrupt = data.clone();
            corrupt[at] = byte;
            assert!(ServletMappings::decode(&corrupt).is_err(), "offset {at}");
        }
        let mut dual =
            data[..8 + m.routes.iter().map(|(_, p)| 4 + p.len()).sum::<usize>()].to_vec();
        dual.extend(m.encode_json(&m.routes).unwrap());
        assert!(ServletMappings::decode(&dual).is_err());
        m.routes[0].1 = "x".repeat(65536);
        let oversized = m.encode().unwrap();
        assert!(oversized.starts_with(b"{"));
        assert_eq!(
            ServletMappings::decode(&oversized).unwrap().routes,
            m.routes
        );
        m.routes.pop();
        m.routes[0].1.clear();
        assert!(m.encode().unwrap().starts_with(b"{"));
    }

    #[test]
    fn retains_dispatchers_and_named_routes_in_binary_metadata() {
        let mappings = ServletMappings {
            tomcat: TomcatContext {
                use_relative_redirects: Some(false),
                session_cookie_name: Some("SITEID".into()),
                ..TomcatContext::default()
            },
            routes: vec![(0, "/path".into())],
            names: vec!["example".into()],
            error_pages: vec![(0, "/default".into()), (404, "/path".into())],
            filters: vec![
                FilterMapping {
                    filter: 0,
                    target: Path("/path".into()),
                    dispatchers: (1 << DISPATCH_REQUEST) | (1 << DISPATCH_FORWARD),
                },
                FilterMapping {
                    filter: 1,
                    target: Servlet(0),
                    dispatchers: (1 << DISPATCH_FORWARD) | (1 << DISPATCH_INCLUDE),
                },
            ],
            sessions: SessionSettings::default(),
            request_encoding: Some("UTF-8".into()),
            response_encoding: Some("ISO-8859-1".into()),
            locale_encodings: vec![("en-gb".into(), "UTF-16LE".into())],
            multipart: vec![(0, super::MultipartConfig::default())],
            async_servlets: vec![0],
            async_filters: vec![1],
            security: Vec::new(),
            descriptor_security: Vec::new(),
            protected_transport: Vec::new(),
            deny_uncovered_methods: false,
            role_references: ServletRoleReferences::default(),
            basic: None,
            websockets: Default::default(),
            request_listeners: false,
        };
        let mappings = ServletMappings::decode(&mappings.encode().unwrap()).unwrap();
        assert_eq!(mappings.names, ["example"]);
        assert_eq!(mappings.tomcat.use_relative_redirects, Some(false));
        assert_eq!(
            mappings.tomcat.session_cookie_name.as_deref(),
            Some("SITEID")
        );
        assert_eq!(mappings.request_encoding.as_deref(), Some("UTF-8"));
        assert_eq!(mappings.response_encoding.as_deref(), Some("ISO-8859-1"));
        assert_eq!(
            mappings.locale_encodings,
            [(String::from("en-gb"), String::from("UTF-16LE"))]
        );
        assert_eq!(mappings.multipart, [(0, super::MultipartConfig::default())]);
        assert_eq!(mappings.async_servlets, [0]);
        assert_eq!(mappings.async_filters, [1]);
        assert_eq!(mappings.error_page(404), Some("/path"));
        assert_eq!(mappings.error_page(500), Some("/default"));
        assert_eq!(mappings.filter_chain(0, "/path"), [0]);
        assert_eq!(
            mappings.dispatch_filters(0, Some("/path"), DISPATCH_FORWARD),
            [0, 1]
        );
        assert_eq!(mappings.dispatch_filters(0, None, DISPATCH_FORWARD), [1]);
        assert_eq!(
            mappings.dispatch_filters(0, Some("/path"), DISPATCH_INCLUDE),
            [1]
        );
    }

    #[test]
    fn reads_filter_mappings_in_order_and_deduplicates_matching_declarations() {
        let mappings = ServletMappings {
            tomcat: TomcatContext::default(),
            routes: vec![(0, "/".into())],
            names: vec!["example".into()],
            error_pages: Vec::new(),
            filters: [
                (4, ServletName("example".into())),
                (0, Path("/p/*".into())),
                (1, Path("*.json".into())),
                (2, Path("".into())),
                (3, Path("/".into())),
                (0, Servlet(0)),
                (5, AnyServlet),
            ]
            .into_iter()
            .map(|(filter, target)| FilterMapping {
                filter,
                target,
                dispatchers: 1 << super::DISPATCH_REQUEST,
            })
            .collect(),
            sessions: SessionSettings {
                timeout_seconds: 420,
                cookies: true,
                cookie_name: "WARSESSION".into(),
                cookie_name_explicit: true,
                cookie_attributes: vec![("HttpOnly".into(), "true".into())],
                url_parameter: Some("WARSESSION".into()),
            },
            request_encoding: None,
            response_encoding: None,
            locale_encodings: Vec::new(),
            multipart: Vec::new(),
            async_servlets: Vec::new(),
            async_filters: Vec::new(),
            security: Vec::new(),
            descriptor_security: Vec::new(),
            protected_transport: Vec::new(),
            deny_uncovered_methods: false,
            role_references: ServletRoleReferences::default(),
            basic: None,
            websockets: Default::default(),
            request_listeners: false,
        };
        let decoded = ServletMappings::decode(&mappings.encode().unwrap()).unwrap();
        assert_eq!(decoded.routes, mappings.routes);
        assert!(decoded.sessions == mappings.sessions);
        assert_eq!(decoded.filter_chain(0, "/p/item.json"), [0, 1, 4, 5]);
        assert_eq!(decoded.filter_chain(0, "/prefix.json/path"), [4, 0, 5]);
        assert_eq!(decoded.filter_chain(0, "/"), [2, 3, 4, 0, 5]);
        assert_eq!(decoded.filter_chain(1, "/p"), [0, 5]);

        let old = ServletMappings::decode(br#"[[0,"/"]]"#).unwrap();
        assert_eq!(old.routes, mappings.routes);
        assert!(old.sessions == SessionSettings::default());
        assert!(old.filter_chain(0, "/p/item.json").is_empty());
        let cookie_only = ServletMappings::decode(
            br#"{"routes":[[0,"/"]],"filters":[],"sessions":[420,true,"WARSESSION",[]]}"#,
        )
        .unwrap();
        assert!(cookie_only.sessions.url_parameter.is_none());
        assert!(cookie_only.sessions.cookies);
        assert_eq!(cookie_only.sessions.cookie_name, "WARSESSION");
    }
}
