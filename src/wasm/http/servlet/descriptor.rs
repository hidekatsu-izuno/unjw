//! Effective Servlet deployment metadata from web.xml and source annotations.

mod environment;
pub(in crate::wasm) use environment::Environment;
mod pages;
mod security_constraints;
mod tomcat;

use crate::java::classfile::JakartaNamespace;
use std::collections::{HashMap, HashSet};
use std::io::{Read, Seek};

use crate::wasm::deployment_xml::{Document, Node};

use crate::java::binary_archive::BinaryArchive;
use crate::wasm::{
    CompileError, Result,
    archive::Resource,
    archive_runtime::{self, MultipartConfig, ServletMappings, web},
};

use super::fragments::{self, Libraries};
use super::initializers::{self, Provider};
use super::{annotations::DeploymentAnnotations, binary_resources};

const DESCRIPTOR: &str = "WEB-INF/web.xml";
pub(super) const SERVLET_MAJOR_VERSION: u8 = 6;
pub(super) const SERVLET_MINOR_VERSION: u8 = 1;

type Parameters = Vec<(String, String)>;
type Layer<'a> = (&'a str, Node<'a>);

fn locale_encoding_mappings(root: Node<'_>) -> Result<Parameters> {
    children(root, "locale-encoding-mapping-list")
        .flat_map(|list| children(list, "locale-encoding-mapping"))
        .map(|entry| {
            let locale = required(entry, "locale")?
                .to_ascii_lowercase()
                .replace('_', "-");
            Ok((locale, required(entry, "encoding")?))
        })
        .collect()
}

fn mime_mappings(root: Node<'_>) -> Result<Parameters> {
    children(root, "mime-mapping")
        .map(|entry| {
            Ok((
                required(entry, "extension")?.to_ascii_lowercase(),
                required(entry, "mime-type")?,
            ))
        })
        .collect()
}

fn welcome_files(root: Node<'_>) -> Result<Vec<String>> {
    children(root, "welcome-file-list")
        .flat_map(|list| children(list, "welcome-file"))
        .map(|entry| {
            let value = text(entry)?;
            let name = value.trim();
            let valid = || {
                let mut depth = 0;
                for segment in name.split('/') {
                    match segment {
                        "" => return false,
                        "." => {}
                        ".." if depth == 0 => return false,
                        ".." => depth -= 1,
                        _ => depth += 1,
                    }
                }
                depth != 0
            };
            if name
                .chars()
                .any(|character| matches!(character, '?' | '#' | '\\') || character.is_control())
                || !valid()
            {
                return Err(invalid(format!("invalid welcome file path {name:?}")));
            }
            Ok(name.to_owned())
        })
        .collect()
}

#[derive(Default)]
pub(in crate::wasm) struct JspConfig {
    pub taglibs: Parameters,
    pub groups: Vec<JspPropertyGroup>,
}

impl JspConfig {
    fn merge(layers: &[Layer<'_>]) -> Result<Self> {
        let mut groups = Vec::new();
        let mut taglibs = Vec::new();
        for &(path, root) in layers {
            let layer = Self::read(root).map_err(|error| fragments::in_fragment(path, error))?;
            groups.extend(layer.groups);
            taglibs.push((path, layer.taglibs));
        }
        Ok(Self {
            taglibs: merged_parameters("taglib URI", taglibs)?,
            groups,
        })
    }

    fn read(root: Node<'_>) -> Result<Self> {
        let mut config = Self::default();
        let mut uris = HashSet::new();
        for element in children(root, "jsp-config") {
            for taglib in children(element, "taglib") {
                let uri = required(taglib, "taglib-uri")?;
                if !uris.insert(uri.clone()) {
                    return Err(invalid(format!("duplicate taglib URI {uri:?}")));
                }
                config
                    .taglibs
                    .push((uri, required(taglib, "taglib-location")?));
            }
            for group in children(element, "jsp-property-group") {
                config.groups.push(JspPropertyGroup::read(group)?);
            }
        }
        Ok(config)
    }
}

pub(in crate::wasm) struct JspPropertyGroup {
    pub patterns: Vec<String>,
    pub preludes: Vec<String>,
    pub codas: Vec<String>,
    pub properties: [Option<String>; 10],
}

impl JspPropertyGroup {
    fn read(group: Node<'_>) -> Result<Self> {
        let patterns = children(group, "url-pattern")
            .map(read_pattern)
            .collect::<Result<Vec<_>>>()?;
        if patterns.is_empty() {
            return Err(invalid("a jsp-property-group requires a url-pattern"));
        }
        let mut seen = HashSet::new();
        let patterns = patterns
            .into_iter()
            .filter(|p| seen.insert(p.clone()))
            .collect();
        let boolean = |name| boolean_field(group, name).map(|value| value.map(|v| v.to_string()));
        Ok(Self {
            patterns,
            preludes: children(group, "include-prelude")
                .map(text)
                .collect::<Result<_>>()?,
            codas: children(group, "include-coda")
                .map(text)
                .collect::<Result<_>>()?,
            // Corresponds to the scalar getter slots of JspPropertyGroupDescriptor.
            properties: [
                boolean("el-ignored")?,
                boolean("error-on-el-not-found")?,
                field(group, "page-encoding")?,
                boolean("scripting-invalid")?,
                boolean("is-xml")?,
                boolean("deferred-syntax-allowed-as-literal")?,
                boolean("trim-directive-whitespaces")?,
                field(group, "default-content-type")?,
                field(group, "buffer")?,
                boolean("error-on-undeclared-namespace")?,
            ],
        })
    }
}

fn login_config(root: Node<'_>) -> Result<Option<(String, String)>> {
    let Some(config) = single_element(root, "login-config")? else {
        return Ok(None);
    };
    let method = field(config, "auth-method")?
        .unwrap_or_default()
        .trim()
        .to_owned();
    let realm = field(config, "realm-name")?.unwrap_or_else(|| "unjw".into());
    if method == "BASIC" && realm.chars().any(char::is_control) {
        return Err(invalid("BASIC realm-name contains control characters"));
    }
    Ok(Some((method, realm)))
}

pub(super) fn web_document(resources: &[Resource]) -> Result<Document> {
    let xml = resources
        .iter()
        .find(|resource| resource.path == DESCRIPTOR)
        .map(|resource| std::str::from_utf8(&resource.bytes))
        .transpose()
        .map_err(invalid)?
        .unwrap_or("<web-app/>");
    let document = Document::parse_web(xml, legacy_servlet_version(xml)).map_err(invalid)?;
    if !document.root_element().has_tag_name("web-app") {
        return Err(invalid("expected a web-app element"));
    }
    Ok(document)
}

fn servlet_version(web: Node<'_>) -> Result<(u8, u8)> {
    let version = web.view().get_attribute("version");
    let Some(version) = version.as_deref().map(str::trim) else {
        return Ok(web
            .legacy_version()
            .unwrap_or((SERVLET_MAJOR_VERSION, SERVLET_MINOR_VERSION)));
    };
    let parsed = version
        .split_once('.')
        .and_then(|(major, minor)| Some((major.parse().ok()?, minor.parse().ok()?)));
    parsed
        .filter(|version| matches!(version, (2, 2..=5) | (3, 0..=1) | (4..=5, 0) | (6, 0..=1)))
        .ok_or_else(|| {
            invalid(format!(
                "unsupported Servlet descriptor version {version:?}"
            ))
        })
}

fn legacy_servlet_version(xml: &str) -> Option<(u8, u8)> {
    let public = crate::wasm::deployment_xml::after_prolog(xml)?
        .strip_prefix("<!DOCTYPE")?
        .trim_start()
        .strip_prefix("web-app")?
        .trim_start()
        .strip_prefix("PUBLIC")?
        .trim_start();
    let quote = public
        .chars()
        .next()
        .filter(|quote| matches!(quote, '\'' | '"'))?;
    match public[1..].split_once(quote)?.0 {
        "-//Sun Microsystems, Inc.//DTD Web Application 2.2//EN" => Some((2, 2)),
        "-//Sun Microsystems, Inc.//DTD Web Application 2.3//EN" => Some((2, 3)),
        _ => None,
    }
}

pub(super) fn metadata_complete(element: Node<'_>) -> Result<bool> {
    match element
        .view()
        .get_attribute("metadata-complete")
        .as_deref()
        .map(str::trim)
    {
        Some("true" | "1") => Ok(true),
        None | Some("false" | "0") => Ok(false),
        Some(value) => Err(invalid(format!(
            "invalid metadata-complete value {value:?}"
        ))),
    }
}

fn select<'a, T: Eq>(
    label: &str,
    values: impl IntoIterator<Item = (&'a str, T)>,
) -> Result<Option<T>> {
    let mut selected: Option<(&str, T)> = None;
    for (path, value) in values {
        if path == DESCRIPTOR {
            return Ok(Some(value));
        }
        if let Some((previous, existing)) = &selected {
            if *existing != value {
                return Err(fragments::input(
                    path,
                    format!("conflicting {label} with {previous}"),
                ));
            }
        } else {
            selected = Some((path, value));
        }
    }
    Ok(selected.map(|(_, value)| value))
}

fn select_field<T: Eq>(
    layers: &[Layer<'_>],
    label: &str,
    read: impl Fn(Node<'_>) -> Result<Option<T>>,
) -> Result<Option<T>> {
    let mut values = Vec::new();
    for &(path, element) in layers {
        if let Some(value) = read(element).map_err(|error| fragments::in_fragment(path, error))? {
            values.push((path, value));
        }
    }
    select(label, values)
}

fn merged_parameters<'a>(
    label: &str,
    parts: impl IntoIterator<Item = (&'a str, Parameters)>,
) -> Result<Parameters> {
    let mut entries: Parameters = Vec::new();
    let mut index = HashMap::new();
    for (path, params) in parts {
        for (name, value) in params {
            if let Some(&(previous, slot)) = index.get(&name) {
                let (_, existing): &(String, String) = &entries[slot];
                if previous != DESCRIPTOR && *existing != value {
                    return Err(fragments::input(
                        path,
                        format!("conflicting {label} {name:?} with {previous}"),
                    ));
                }
            } else {
                index.insert(name.clone(), (path, entries.len()));
                entries.push((name, value));
            }
        }
    }
    Ok(entries)
}

fn combine_parameters(layers: &[Layer<'_>], element: &str) -> Result<Parameters> {
    let parts = layers
        .iter()
        .map(|&(path, node)| {
            parameters(node, element)
                .map(|params| (path, params))
                .map_err(|error| fragments::in_fragment(path, error))
        })
        .collect::<Result<Vec<_>>>()?;
    merged_parameters(element, parts)
}

fn mapping_nodes<'a>(layers: &'a [Layer<'a>], kind: &str) -> Result<Vec<Layer<'a>>> {
    let tag = format!("{kind}-mapping");
    let key = format!("{kind}-name");
    let mut primary = HashSet::new();
    let mut mappings = Vec::new();
    for &(path, node) in layers {
        for element in node
            .children()
            .filter(|node| node.has_tag_name(tag.as_str()))
        {
            let name =
                required(element, &key).map_err(|error| fragments::in_fragment(path, error))?;
            if path == DESCRIPTOR {
                primary.insert(name);
            } else if primary.contains(&name) {
                continue;
            }
            mappings.push((path, element));
        }
    }
    Ok(mappings)
}

pub(super) struct Registration {
    pub name: String,
    pub class: String,
    pub params: Parameters,
    pub load_on_startup: Option<i32>,
    pub async_supported: Option<bool>,
    pub multipart: Option<MultipartConfig>,
    pub run_as: Option<String>,
    pub role_links: Parameters,
}

impl Registration {
    fn supplement(&mut self, annotation: Self) {
        for (name, value) in annotation.params {
            if !self.params.iter().any(|(existing, _)| existing == &name) {
                self.params.push((name, value));
            }
        }
        self.load_on_startup = self.load_on_startup.or(annotation.load_on_startup);
        self.async_supported = self.async_supported.or(annotation.async_supported);
    }
}

enum FilterTarget {
    Path(String),
    Servlet(Option<usize>),
}

struct FilterMapping {
    filter: usize,
    dispatchers: u8,
    target: FilterTarget,
}

#[derive(Default)]
struct SessionConfig {
    timeout: Option<i32>,
    cookie_name: Option<String>,
    cookie_attributes: Parameters,
    tracking_modes: Option<(bool, bool)>,
}

impl SessionConfig {
    fn merge(layers: &[Layer<'_>]) -> Result<Self> {
        let mut configs = Vec::new();
        for &(path, root) in layers {
            configs.push((
                path,
                Self::read(root).map_err(|error| fragments::in_fragment(path, error))?,
            ));
        }
        let tracking_modes = configs
            .first()
            .and_then(|(_, main)| main.tracking_modes)
            .or_else(|| {
                configs
                    .iter()
                    .skip(1)
                    .filter_map(|(_, part)| part.tracking_modes)
                    .reduce(|(cookies, urls), (next_cookies, next_urls)| {
                        (cookies || next_cookies, urls || next_urls)
                    })
            });
        Ok(Self {
            timeout: select(
                "session-timeout",
                configs
                    .iter()
                    .filter_map(|(path, config)| config.timeout.map(|timeout| (*path, timeout))),
            )?,
            cookie_name: select(
                "session cookie name",
                configs.iter().filter_map(|(path, config)| {
                    config.cookie_name.clone().map(|name| (*path, name))
                }),
            )?,
            cookie_attributes: merged_parameters(
                "session cookie setting",
                configs
                    .into_iter()
                    .map(|(path, config)| (path, config.cookie_attributes)),
            )?,
            tracking_modes,
        })
    }

    fn read(web: Node<'_>) -> Result<Self> {
        let mut config = Self::default();
        let Some(session) = single_element(web, "session-config")? else {
            return Ok(config);
        };
        config.timeout = integer_field(session, "session-timeout")?;
        if let Some(cookie) = single_element(session, "cookie-config")? {
            config.cookie_name = field(cookie, "name")?.map(|value| value.trim().to_owned());
            for (element, attribute) in [("path", "Path"), ("domain", "Domain")] {
                if let Some(value) = field(cookie, element)? {
                    config
                        .cookie_attributes
                        .push((attribute.into(), value.trim().into()));
                }
            }
            for (element, attribute) in [("http-only", "HttpOnly"), ("secure", "Secure")] {
                if let Some(value) = boolean_field(cookie, element)? {
                    config
                        .cookie_attributes
                        .push((attribute.into(), value.to_string()));
                }
            }
            if let Some(value) = integer_field(cookie, "max-age")? {
                config
                    .cookie_attributes
                    .push(("Max-Age".into(), value.to_string()));
            }
        }
        for element in children(session, "tracking-mode") {
            let value = text(element)?;
            let (cookies, urls) = config.tracking_modes.get_or_insert((false, false));
            match value.trim() {
                "COOKIE" => *cookies = true,
                "URL" => *urls = true,
                "SSL" => {
                    return Err(invalid(
                        "SSL session tracking requires a TLS session identifier",
                    ));
                }
                _ => return Err(invalid(format!("invalid tracking-mode value {value:?}"))),
            }
        }
        Ok(config)
    }
}

#[derive(Clone, Eq, Hash, PartialEq)]
enum ErrorMatch {
    Status(u16),
    Exception(String),
    Default,
}

pub(super) struct Deployment {
    distributable: bool,
    servlets: Vec<Registration>,
    servlet_mappings: Vec<(usize, String)>,
    context_name: Option<String>,
    effective_version: (u8, u8),
    context_params: Parameters,
    environment: Environment,
    request_encoding: Option<String>,
    response_encoding: Option<String>,
    locale_encodings: Parameters,
    mime_types: Parameters,
    welcome_files: Vec<String>,
    jsp_config: JspConfig,
    security_constraints: Vec<security_constraints::Constraint>,
    unsupported_login: bool,
    security_roles: Vec<String>,
    annotated_roles: Vec<String>,
    pub basic_realm: Option<String>,
    pub client_cert: bool,
    deny_uncovered_methods: bool,
    session_config: SessionConfig,
    filters: Vec<Registration>,
    // URL matches precede servlet-name matches.
    filter_mappings: Vec<FilterMapping>,
    error_pages: Vec<(ErrorMatch, String)>,
    listeners: Vec<String>,
    lifecycle: LifecycleMethods,
}

#[derive(Default)]
pub(in crate::wasm) struct LifecycleMethods {
    pub post: HashMap<String, String>,
    pub pre: HashMap<String, String>,
}

fn lifecycle_methods(
    layers: &[Layer<'_>],
    tag: &str,
    namespace: JakartaNamespace<'_>,
) -> Result<HashMap<String, String>> {
    let mut parts = Vec::new();
    for &(path, root) in layers {
        let mut callbacks = HashMap::new();
        for node in children(root, tag) {
            let read = |name| required(node, name).map_err(|e| fragments::in_fragment(path, e));
            let class = read("lifecycle-callback-class")?;
            let method = read("lifecycle-callback-method")?;
            if !class.split('.').all(super::java_identifier) || !super::java_identifier(&method) {
                return Err(fragments::input(
                    path,
                    format!("invalid {tag} callback {class}.{method}"),
                ));
            }
            let key = namespace.binary_name(&class).replace('.', "/");
            if callbacks.insert(key, method).is_some() {
                return Err(fragments::input(
                    path,
                    format!("duplicate {tag} callback for {class}"),
                ));
            }
        }
        parts.push((path, callbacks.into_iter().collect()));
    }
    Ok(merged_parameters(tag, parts)?.into_iter().collect())
}

pub(in crate::wasm) struct BinaryRegistration {
    pub name: String,
    pub class: String,
    pub params: Parameters,
    pub load_on_startup: Option<i32>,
    pub run_as: Option<String>,
}

pub(in crate::wasm) struct BinaryDeployment {
    pub session_store: bool,
    pub distributable: bool,
    pub servlets: Vec<BinaryRegistration>,
    pub annotated_servlets: Vec<String>,
    pub deployment_annotations: bool,
    pub filters: Vec<BinaryRegistration>,
    pub initializers: Vec<initializers::BinaryInitializer>,
    pub websocket_archives: Vec<initializers::WebSocketArchive>,
    pub listeners: Vec<String>,
    pub lifecycle: LifecycleMethods,
    pub exception_pages: Vec<(String, String)>,
    pub context: BinaryContext,
    pub mappings: ServletMappings,
    pub web: web::Resources,
}

impl BinaryDeployment {
    pub fn may_dispatch_async(&self) -> bool {
        // Startup callbacks can enable async even if the descriptor enables no servlet.
        !self.mappings.async_servlets.is_empty()
            || !self.initializers.is_empty()
            || !self.listeners.is_empty()
            || !self.filters.is_empty()
            || self
                .servlets
                .iter()
                .any(|entry| entry.load_on_startup.is_some_and(|priority| priority >= 0))
    }
}

pub(in crate::wasm) struct BinaryContext {
    pub environment: Environment,
    pub name: Option<String>,
    pub params: Parameters,
    pub ordered_libraries: Option<Vec<String>>,
    pub effective_version: (u8, u8),
    pub session_timeout: i32,
    pub session_tracking_modes: i32,
    pub session_cookie_name: Option<String>,
    pub session_cookie_attributes: Parameters,
    pub jsp: JspConfig,
}

pub(in crate::wasm) fn binary_registrations<R: Read + Seek>(
    archive: &mut BinaryArchive<R>,
    mut resources: Vec<Resource>,
    entry: Option<&str>,
    namespace: JakartaNamespace<'_>,
    platform_parents: impl Fn(&str) -> Vec<String>,
) -> Result<BinaryDeployment> {
    let remap = namespace.enabled;
    let entry = entry.map(|name| namespace.binary_name(name));
    let entry = entry.as_deref();
    resources.extend(initializers::application_services(archive, remap)?);
    let libraries = Libraries::read(&resources, archive.target_release())?;
    let mut annotated_servlets = Vec::new();
    let mut generated = std::collections::BTreeMap::new();
    let mut deployment_annotations = false;
    let mut initializers = Vec::new();
    let mut websockets = archive_runtime::websocket_routes::Registry::default();
    let mut websocket_archives = Vec::new();
    let mut settings = Deployment::read(
        &resources,
        &libraries,
        entry,
        Some(web::DEFAULT_SERVLET as usize),
        namespace,
        |deploy_annotations, providers| {
            deployment_annotations = deploy_annotations;
            let annotations = if deploy_annotations {
                super::binary_annotations::scan(archive, &libraries, namespace, &mut generated)?
            } else {
                DeploymentAnnotations::default()
            };
            // metadata-complete suppresses Servlet annotations, not SCI type
            // discovery. Absolute ordering still excludes unlisted JARs.
            let scan_websockets = annotations.websocket_candidates
                || !deploy_annotations
                || libraries.included().count() != libraries.annotation_libraries().count();
            initializers = initializers::binary(
                archive,
                &libraries,
                providers,
                namespace,
                platform_parents,
                scan_websockets,
                &mut websockets,
                &mut websocket_archives,
            )?;
            annotated_servlets.extend(
                annotations
                    .servlets
                    .iter()
                    .map(|entry| entry.registration.class.clone()),
            );
            Ok(annotations)
        },
    )?;
    if settings.unsupported_login {
        return Err(invalid(
            "the binary Servlet runtime cannot apply this deployment's security rules",
        ));
    }
    let mut web = binary_resources::collect(
        archive,
        &libraries,
        std::mem::take(&mut settings.mime_types),
        std::mem::take(&mut settings.welcome_files),
        |path| {
            settings.jsp_config.groups.iter().any(|group| {
                group
                    .patterns
                    .iter()
                    .any(|pattern| archive_runtime::matches_servlet_path(pattern, path))
            })
        },
    )
    .map_err(|error| invalid(format!("reading web resources: {error:#}")))?;
    let tomcat = tomcat::read(&web, &mut settings.context_params)?;
    pages::translate(archive, &libraries, &mut settings, &mut web, &mut generated, remap)
        .map_err(|error| invalid(format!("translating JSP: {error:#}")))?;
    archive
        .add_generated_classes("unjw-generated-pages.jar", generated)
        .map_err(|error| invalid(format!("adding generated servlets: {error:#}")))?;
    let descriptor_security = security_constraints::policies(
        &settings.security_constraints,
        &settings.security_roles,
        &settings.annotated_roles,
        settings.basic_realm.is_some(),
    )?;
    let mut routes = settings.servlet_mappings;
    if routes.is_empty() && entry.is_some() {
        routes.push((0, "/".to_owned()));
    }
    let slot = |index| i32::try_from(index).map_err(|_| invalid("too many Servlet registrations"));
    let declared_double_star = settings
        .security_roles
        .iter()
        .chain(&settings.annotated_roles)
        .any(|role| role == "**");
    let role_references = archive_runtime::ServletRoleReferences {
        links: settings
            .servlets
            .iter_mut()
            .enumerate()
            .filter(|(_, servlet)| !servlet.role_links.is_empty())
            .map(|(index, servlet)| Ok((slot(index)?, std::mem::take(&mut servlet.role_links))))
            .collect::<Result<_>>()?,
        declared_double_star,
    };
    let routes = routes
        .into_iter()
        .map(|(servlet, pattern)| Ok((slot(servlet)?, pattern)))
        .collect::<Result<_>>()?;
    let filters = settings
        .filter_mappings
        .into_iter()
        .map(|mapping| {
            use archive_runtime::FilterTarget as Target;
            let target = match mapping.target {
                FilterTarget::Path(pattern) => Target::Path(pattern),
                FilterTarget::Servlet(Some(servlet)) => Target::Servlet(slot(servlet)?),
                FilterTarget::Servlet(None) => Target::AnyServlet,
            };
            Ok(archive_runtime::FilterMapping {
                filter: slot(mapping.filter)?,
                target,
                dispatchers: mapping.dispatchers,
            })
        })
        .collect::<Result<_>>()?;
    let registration = |entry: Registration| BinaryRegistration {
        name: entry.name,
        class: entry.class,
        params: entry.params,
        load_on_startup: entry.load_on_startup,
        run_as: entry.run_as,
    };
    let sessions = settings.session_config;
    let names = settings
        .servlets
        .iter()
        .map(|servlet| servlet.name.clone())
        .collect();
    let multipart = settings
        .servlets
        .iter()
        .enumerate()
        .filter_map(|(index, servlet)| servlet.multipart.clone().map(|config| (index, config)))
        .map(|(index, config)| Ok((slot(index)?, config)))
        .collect::<Result<_>>()?;
    let session_timeout = sessions.timeout.unwrap_or(30);
    let async_slots = |entries: &[Registration]| {
        entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| entry.async_supported == Some(true))
            .map(|(index, _)| slot(index))
            .collect::<Result<Vec<_>>>()
    };
    let async_servlets = async_slots(&settings.servlets)?;
    let async_filters = async_slots(&settings.filters)?;
    let (cookies, urls) = sessions.tracking_modes.unwrap_or((true, true));
    let cookies = cookies && tomcat.cookies.unwrap_or(true);
    use archive_runtime::servlet_context_settings::{TRACK_COOKIE, TRACK_URL};
    let session_tracking_modes =
        (i32::from(cookies) * TRACK_COOKIE) | (i32::from(urls) * TRACK_URL);
    let session_cookie_name = sessions.cookie_name.clone();
    let session_cookie_attributes = sessions.cookie_attributes.clone();
    let sessions = archive_runtime::SessionSettings {
        timeout_seconds: session_timeout
            .checked_mul(60)
            .ok_or_else(|| invalid("session-timeout exceeds the supported interval"))?,
        cookies,
        url_parameter: urls.then(|| {
            sessions
                .cookie_name
                .as_deref()
                .unwrap_or("jsessionid")
                .into()
        }),
        cookie_name: sessions.cookie_name.unwrap_or_else(|| "JSESSIONID".into()),
        cookie_name_explicit: session_cookie_name.is_some(),
        cookie_attributes: sessions.cookie_attributes,
    };
    let mut error_pages = Vec::new();
    let mut exception_pages = Vec::new();
    for (kind, location) in settings.error_pages {
        match kind {
            ErrorMatch::Status(status) => error_pages.push((status, location)),
            ErrorMatch::Default => error_pages.push((0, location)),
            ErrorMatch::Exception(class) => exception_pages.push((class, location)),
        }
    }
    let session_store = archive.session_store.take();
    if let Some(option) = &session_store {
        archive
            .add_session_store(option)
            .map_err(|error| invalid(error.to_string()))?;
        settings.listeners.insert(
            0,
            crate::java::binary_archive::session_store::LISTENER.replace('/', "."),
        );
    }
    Ok(BinaryDeployment {
        session_store: session_store.is_some(),
        distributable: settings.distributable,
        servlets: settings.servlets.into_iter().map(registration).collect(),
        annotated_servlets,
        deployment_annotations,
        filters: settings.filters.into_iter().map(registration).collect(),
        initializers,
        websocket_archives,
        listeners: settings.listeners,
        lifecycle: settings.lifecycle,
        exception_pages,
        context: BinaryContext {
            jsp: settings.jsp_config,
            name: settings.context_name,
            params: settings.context_params,
            environment: settings.environment,
            ordered_libraries: libraries.ordered_names(),
            effective_version: settings.effective_version,
            session_timeout,
            session_tracking_modes,
            session_cookie_name,
            session_cookie_attributes,
        },
        mappings: ServletMappings {
            websockets,
            tomcat,
            routes,
            names,
            error_pages,
            filters,
            sessions,
            request_encoding: settings.request_encoding,
            response_encoding: settings.response_encoding,
            locale_encodings: settings.locale_encodings,
            multipart,
            async_servlets,
            async_filters,
            security: Vec::new(),
            descriptor_security: descriptor_security.access,
            protected_transport: descriptor_security.protected_transport,
            deny_uncovered_methods: settings.deny_uncovered_methods,
            role_references,
            basic: settings
                .basic_realm
                .map(|realm_name| archive_runtime::ServletBasicConfig {
                    realm_name,
                    declared_double_star,
                    session_authentication: !settings.client_cert,
                    client_cert: settings.client_cert,
                }),
            request_listeners: false,
        },
        web,
    })
}

impl Deployment {
    pub(super) fn read(
        resources: &[Resource],
        libraries: &Libraries,
        class: Option<&str>,
        default_servlet: Option<usize>,
        namespace: JakartaNamespace<'_>,
        scan_annotations: impl FnOnce(bool, &[Provider]) -> Result<DeploymentAnnotations>,
    ) -> Result<Self> {
        let document = web_document(resources)?;
        let web = document.root_element();
        let mut deployment = Self {
            servlets: class
                .into_iter()
                .map(|class| Registration {
                    name: class.rsplit('.').next().unwrap().to_owned(),
                    class: class.to_owned(),
                    params: Vec::new(),
                    load_on_startup: None,
                    async_supported: None,
                    multipart: None,
                    run_as: None,
                    role_links: Vec::new(),
                })
                .collect(),
            servlet_mappings: Vec::new(),
            context_name: None,
            effective_version: servlet_version(web)?,
            distributable: single_element(web, "distributable")?.is_some(),
            context_params: Vec::new(),
            environment: Environment::default(),
            request_encoding: None,
            response_encoding: None,
            locale_encodings: Vec::new(),
            mime_types: Vec::new(),
            welcome_files: Vec::new(),
            jsp_config: JspConfig::default(),
            security_constraints: Vec::new(),
            unsupported_login: false,
            security_roles: Vec::new(),
            annotated_roles: Vec::new(),
            basic_realm: None,
            client_cert: false,
            deny_uncovered_methods: false,
            session_config: SessionConfig::default(),
            filters: Vec::new(),
            filter_mappings: Vec::new(),
            error_pages: Vec::new(),
            listeners: Vec::new(),
            lifecycle: LifecycleMethods::default(),
        };
        deployment.deny_uncovered_methods =
            single_element(web, "deny-uncovered-http-methods")?.is_some();
        let deploy_annotations = !metadata_complete(web)?;
        let mut fragment_documents = Vec::new();
        if deploy_annotations {
            for library in libraries.included() {
                if let Some(fragment) = library.fragment() {
                    let path = format!("{}!/{}", library.path, fragment.path);
                    let fragment = fragments::fragment_document(&path, &fragment.bytes)?;
                    // An included fragment can opt out of distribution. A library
                    // with no descriptor contributes no restriction.
                    deployment.distributable &=
                        single_element(fragment.root_element(), "distributable")?.is_some();
                    fragment_documents.push((path, fragment));
                }
            }
        }
        let layers: Vec<_> = std::iter::once((DESCRIPTOR, web))
            .chain(
                fragment_documents
                    .iter()
                    .map(|(path, fragment)| (path.as_str(), fragment.root_element())),
            )
            .collect();
        let services =
            resources
                .iter()
                .map(|resource| (None, resource))
                .chain(libraries.included().flat_map(|library| {
                    library
                        .archive
                        .resources
                        .iter()
                        .map(|resource| (Some(library.path.as_str()), resource))
                }));
        let providers = initializers::providers(services, namespace)?;
        let annotations = scan_annotations(deploy_annotations, &providers)?;

        deployment.context_name = field(web, "display-name")?.map(|value| value.trim().to_owned());
        deployment.environment = Environment::read(&layers, &annotations)?;
        deployment.context_params = combine_parameters(&layers, "context-param")?;
        deployment.request_encoding =
            select_field(&layers, "request-character-encoding", |root| {
                field(root, "request-character-encoding")
            })?;
        deployment.response_encoding =
            select_field(&layers, "response-character-encoding", |root| {
                field(root, "response-character-encoding")
            })?;
        if let Some((method, realm)) = select_field(&layers, "login-config", login_config)? {
            deployment.unsupported_login =
                !matches!(method.as_str(), "" | "NONE" | "BASIC" | "CLIENT-CERT");
            deployment.client_cert = method == "CLIENT-CERT";
            deployment.basic_realm = (method == "BASIC" || deployment.client_cert).then_some(realm);
        }
        let mut locale_encodings = Vec::new();
        let mut mime_types = Vec::new();
        for &(path, root) in &layers {
            for element in children(root, "security-role") {
                let role = required(element, "role-name")
                    .map_err(|error| fragments::in_fragment(path, error))?;
                if !deployment.security_roles.contains(&role) {
                    deployment.security_roles.push(role);
                }
            }
            let mappings = locale_encoding_mappings(root)
                .map_err(|error| fragments::in_fragment(path, error))?;
            locale_encodings.push((path, mappings));
            let mappings =
                mime_mappings(root).map_err(|error| fragments::in_fragment(path, error))?;
            mime_types.push((path, mappings));
            deployment
                .welcome_files
                .extend(welcome_files(root).map_err(|error| fragments::in_fragment(path, error))?);
            deployment.security_constraints.extend(
                security_constraints::read(root)
                    .map_err(|error| fragments::in_fragment(path, error))?,
            );
        }
        deployment.locale_encodings = merged_parameters("locale encoding", locale_encodings)?;
        deployment.mime_types = merged_parameters("MIME mapping", mime_types)?;
        deployment.jsp_config = JspConfig::merge(&layers)?;
        deployment.session_config = SessionConfig::merge(&layers)?;
        deployment.lifecycle = LifecycleMethods {
            post: lifecycle_methods(&layers, "post-construct", namespace)?,
            pre: lifecycle_methods(&layers, "pre-destroy", namespace)?,
        };
        let mut listener_classes = HashSet::new();
        for &(path, root) in &layers {
            for element in children(root, "listener") {
                let class = required(element, "listener-class")
                    .map_err(|error| fragments::in_fragment(path, error))?;
                if !class.split('.').all(super::java_identifier) {
                    return Err(fragments::input(
                        path,
                        format!("invalid listener class name {class:?}"),
                    ));
                }
                let class = namespace.binary_name(&class);
                if listener_classes.insert(class.clone()) {
                    deployment.listeners.push(class);
                }
            }
        }
        deployment.listeners.extend(
            annotations
                .listeners
                .into_iter()
                .filter(|class| listener_classes.insert(class.clone())),
        );
        let mut servlet_names = HashMap::new();
        let mut selected = false;
        for (name, definitions) in group_registrations(&layers, "servlet")? {
            let registration = registration(
                &definitions,
                name,
                "servlet",
                namespace,
                annotations.servlets.iter().map(|item| &item.registration),
            )?;
            let name = registration.name.clone();
            let index = deployment.add_servlet(registration, class, &mut selected);
            if servlet_names.insert(name.clone(), index).is_some() {
                return Err(invalid(format!("duplicate servlet name {name:?}")));
            }
        }
        let mut annotated_routes = Vec::new();
        for annotation in annotations.servlets {
            let registration = annotation.registration;
            let index = if let Some(&index) = servlet_names.get(&registration.name) {
                let declared = &mut deployment.servlets[index];
                if declared.class != registration.class {
                    continue;
                }
                declared.supplement(registration);
                index
            } else {
                let name = registration.name.clone();
                let index = deployment.add_servlet(registration, class, &mut selected);
                servlet_names.insert(name, index);
                index
            };
            annotated_routes.push((index, annotation.paths));
        }
        if let Some(class) = class.filter(|_| !selected) {
            let fallback = &mut deployment.servlets[0].name;
            if servlet_names.contains_key(fallback) {
                *fallback = class.to_owned();
            }
            if servlet_names.insert(fallback.clone(), 0).is_some() {
                return Err(invalid(format!("duplicate servlet name {fallback:?}")));
            }
        }
        if let Some(default_servlet) = default_servlet {
            servlet_names
                .entry("default".to_owned())
                .or_insert(default_servlet);
        }
        for registration in &mut deployment.servlets {
            if let Some(role) = annotations.run_as.get(&registration.class) {
                registration.run_as = Some(role.clone());
            }
            if registration.multipart.is_none() {
                registration.multipart = annotations.multipart.get(&registration.class).cloned();
            }
        }
        let mut patterns = HashMap::new();
        let mut descriptor_routes = HashSet::new();
        for (path, element) in mapping_nodes(&layers, "servlet")? {
            let name = required(element, "servlet-name")?;
            let servlet = *servlet_names
                .get(&name)
                .ok_or_else(|| fragments::input(path, format!("unknown servlet name {name:?}")))?;
            descriptor_routes.insert(servlet);
            let mut any = false;
            for url in children(element, "url-pattern") {
                any = true;
                let pattern =
                    read_pattern(url).map_err(|error| fragments::in_fragment(path, error))?;
                deployment
                    .add_servlet_mapping(&mut patterns, servlet, pattern)
                    .map_err(|error| fragments::in_fragment(path, error))?;
            }
            if !any {
                return Err(invalid("servlet-mapping needs a url-pattern"));
            }
        }
        for (servlet, paths) in annotated_routes {
            if !descriptor_routes.contains(&servlet) {
                for path in paths {
                    deployment.add_servlet_mapping(&mut patterns, servlet, path)?;
                }
            }
        }

        let mut filters = HashMap::new();
        for (name, definitions) in group_registrations(&layers, "filter")? {
            let filter = registration(
                &definitions,
                name,
                "filter",
                namespace,
                annotations.filters.iter().map(|item| &item.registration),
            )?;
            if filters
                .insert(filter.name.clone(), deployment.filters.len())
                .is_some()
            {
                return Err(invalid(format!("duplicate filter name {:?}", filter.name)));
            }
            deployment.filters.push(filter);
        }
        let mut annotated_filters = Vec::new();
        let mut annotated_dispatchers = HashMap::new();
        for annotation in annotations.filters {
            let registration = annotation.registration;
            let index = if let Some(&index) = filters.get(&registration.name) {
                let declared = &mut deployment.filters[index];
                if declared.class != registration.class {
                    continue;
                }
                declared.supplement(registration);
                index
            } else {
                let index = deployment.filters.len();
                filters.insert(registration.name.clone(), index);
                deployment.filters.push(registration);
                index
            };
            annotated_dispatchers.insert(index, annotation.dispatchers);
            annotated_filters.push((index, annotation.paths, annotation.servlets));
        }

        let mut name_matches = Vec::new();
        let mut descriptor_url_filters = HashSet::new();
        let mut descriptor_name_filters = HashSet::new();
        let mut descriptor_dispatchers = HashMap::new();
        for (path, element) in mapping_nodes(&layers, "filter")? {
            let filter = required(element, "filter-name")?;
            let filter = *filters
                .get(&filter)
                .ok_or_else(|| fragments::input(path, format!("unknown filter {filter:?}")))?;
            let mut dispatchers = 0;
            for dispatcher in children(element, "dispatcher") {
                let name = text(dispatcher)?;
                dispatchers |= dispatcher_bit(name.trim())
                    .ok_or_else(|| invalid(format!("unknown dispatcher {name:?}")))?;
            }
            if dispatchers == 0 {
                dispatchers = annotated_dispatchers
                    .get(&filter)
                    .copied()
                    .unwrap_or(REQUEST);
            } else {
                *descriptor_dispatchers.entry(filter).or_insert(0) |= dispatchers;
            }
            let mut has_target = false;
            for child in element.children().filter(Node::is_element) {
                if child.has_tag_name("url-pattern") {
                    has_target = true;
                    descriptor_url_filters.insert(filter);
                    deployment.filter_mappings.push(FilterMapping {
                        filter,
                        dispatchers,
                        target: FilterTarget::Path(read_pattern(child)?),
                    });
                }
                if child.has_tag_name("servlet-name") {
                    descriptor_name_filters.insert(filter);
                    let name = text(child)?;
                    has_target = true;
                    name_matches.push(FilterMapping {
                        filter,
                        dispatchers,
                        target: servlet_target(&servlet_names, name.trim())?,
                    });
                }
            }
            if !has_target {
                return Err(invalid(
                    "filter-mapping needs a url-pattern or servlet-name",
                ));
            }
        }
        for (filter, paths, names) in annotated_filters {
            let dispatchers = descriptor_dispatchers
                .get(&filter)
                .copied()
                .unwrap_or(annotated_dispatchers[&filter]);
            if !descriptor_url_filters.contains(&filter) {
                deployment
                    .filter_mappings
                    .extend(paths.into_iter().map(|path| FilterMapping {
                        filter,
                        dispatchers,
                        target: FilterTarget::Path(path),
                    }));
            }
            if !descriptor_name_filters.contains(&filter) {
                for name in names {
                    name_matches.push(FilterMapping {
                        filter,
                        dispatchers,
                        target: servlet_target(&servlet_names, &name)?,
                    });
                }
            }
        }
        deployment.filter_mappings.extend(name_matches);
        let mut errors = HashMap::new();
        for &(path, root) in &layers {
            let mut local = HashSet::new();
            for element in children(root, "error-page") {
                let (key, location) = error_page(element, namespace)
                    .map_err(|error| fragments::in_fragment(path, error))?;
                if !local.insert(key.clone()) {
                    return Err(fragments::input(path, "duplicate error-page mapping"));
                }
                if let Some((previous, expected)) = errors.get(&key) {
                    if *previous != DESCRIPTOR && *expected != location {
                        return Err(fragments::input(
                            path,
                            format!("conflicting error-page mapping with {previous}"),
                        ));
                    }
                } else {
                    errors.insert(key.clone(), (path, location.clone()));
                    deployment.error_pages.push((key, location));
                }
            }
        }
        // Ignore annotations on unrelated archive classes. Resolve the
        // component set after web.xml, fragments and annotations are merged.
        for class in deployment
            .servlets
            .iter()
            .chain(&deployment.filters)
            .map(|entry| &entry.class)
            .chain(&deployment.listeners)
        {
            if let Some(roles) = annotations.roles.get(class) {
                deployment.annotated_roles.extend(
                    roles
                        .iter()
                        .filter(|role| !role.is_empty() && !role.contains('\0'))
                        .cloned(),
                );
            }
        }
        Ok(deployment)
    }

    fn add_servlet(
        &mut self,
        registration: Registration,
        entry: Option<&str>,
        selected: &mut bool,
    ) -> usize {
        if entry == Some(registration.class.as_str()) && !*selected {
            *selected = true;
            self.servlets[0] = registration;
            0
        } else {
            let index = self.servlets.len();
            self.servlets.push(registration);
            index
        }
    }

    fn add_servlet_mapping(
        &mut self,
        patterns: &mut HashMap<String, usize>,
        servlet: usize,
        pattern: String,
    ) -> Result<()> {
        if let Some(previous) = patterns.insert(pattern.clone(), servlet) {
            if previous != servlet {
                return Err(invalid(format!(
                    "URL pattern {pattern:?} maps to multiple servlets"
                )));
            }
        } else {
            self.servlet_mappings.push((servlet, pattern));
        }
        Ok(())
    }
}

fn group_registrations<'a>(
    layers: &[Layer<'a>],
    kind: &str,
) -> Result<Vec<(String, Vec<Layer<'a>>)>> {
    let mut result: Vec<(String, Vec<Layer<'a>>)> = Vec::new();
    let mut positions: HashMap<String, usize> = HashMap::new();
    let name = format!("{kind}-name");
    for &(path, root) in layers {
        let mut local = HashSet::new();
        for element in root.children().filter(|node| node.has_tag_name(kind)) {
            let key =
                required(element, &name).map_err(|error| fragments::in_fragment(path, error))?;
            if !local.insert(key.clone()) {
                return Err(fragments::input(
                    path,
                    format!("duplicate {kind} name {key:?}"),
                ));
            }
            if let Some(&position) = positions.get(&key) {
                result[position].1.push((path, element));
            } else {
                positions.insert(key.clone(), result.len());
                result.push((key, vec![(path, element)]));
            }
        }
    }
    Ok(result)
}

fn registration<'a>(
    layers: &[Layer<'_>],
    name: String,
    kind: &str,
    namespace: JakartaNamespace<'_>,
    mut annotations: impl Iterator<Item = &'a Registration>,
) -> Result<Registration> {
    let key = format!("{kind}-class");
    let class = match select_field(layers, &format!("{key} for {name:?}"), |element| {
        field(element, &key)?
            .map(|value| {
                let class = value.trim();
                if !class.split('.').all(super::java_identifier) {
                    return Err(invalid(format!("invalid {kind} class name {class:?}")));
                }
                Ok(namespace.binary_name(class))
            })
            .transpose()
    })? {
        Some(class) => class,
        None => {
            if kind == "servlet"
                && let Some(path) =
                    select_field(layers, "jsp-file", |element| field(element, "jsp-file"))?
            {
                if !path.starts_with('/') || !fragments::web_resource_path(&path[1..]) {
                    return Err(invalid(format!("invalid jsp-file path {path:?}")));
                }
                format!("jsp:{path}")
            } else {
                annotations
                    .find(|registration| registration.name == name)
                    .map(|registration| registration.class.clone())
                    .ok_or_else(|| invalid(format!("missing {kind}-class for {name:?}")))?
            }
        }
    };
    let load_on_startup = if kind == "servlet" {
        select_field(
            layers,
            &format!("load-on-startup for {name:?}"),
            |element| {
                field(element, "load-on-startup")?
                    .map(|value| {
                        let value = value.trim();
                        if value.is_empty() {
                            Ok(0)
                        } else {
                            value.parse().map_err(|_| {
                                invalid(format!("invalid load-on-startup value {value:?}"))
                            })
                        }
                    })
                    .transpose()
            },
        )?
    } else {
        None
    };
    let mut multipart = Vec::new();
    if kind == "servlet" {
        for &(path, element) in layers {
            if let Some(config) = single_element(element, "multipart-config")
                .map_err(|error| fragments::in_fragment(path, error))?
            {
                multipart.push((path, config));
            }
        }
    }
    let multipart = (!multipart.is_empty())
        .then(|| multipart_config(&multipart))
        .transpose()?;
    let async_supported = select_field(
        layers,
        &format!("async-supported for {name:?}"),
        |element| boolean_field(element, "async-supported"),
    )?;
    let run_as = if kind == "servlet" {
        select_field(layers, &format!("run-as for {name:?}"), |element| {
            single_element(element, "run-as")?
                .map(|element| required(element, "role-name"))
                .transpose()
        })?
    } else {
        None
    };
    let role_links = if kind == "servlet" {
        let mut parts = Vec::new();
        for &(path, element) in layers {
            let mut references = HashSet::new();
            let links = children(element, "security-role-ref")
                .map(|element| {
                    let name = required(element, "role-name")?;
                    if !references.insert(name.clone()) {
                        return Err(invalid(format!(
                            "duplicate security role reference {name:?}"
                        )));
                    }
                    let link = field(element, "role-link")?
                        .map(|link| link.trim().to_owned())
                        .unwrap_or_else(|| name.clone());
                    if link.is_empty() {
                        return Err(invalid("empty role-link"));
                    }
                    Ok((name, link))
                })
                .collect::<Result<Parameters>>()
                .map_err(|error| fragments::in_fragment(path, error))?;
            parts.push((path, links));
        }
        merged_parameters("security role link", parts)?
    } else {
        Vec::new()
    };
    Ok(Registration {
        name,
        class,
        params: combine_parameters(layers, "init-param")?,
        async_supported,
        load_on_startup,
        multipart,
        run_as,
        role_links,
    })
}

fn multipart_config(layers: &[Layer<'_>]) -> Result<MultipartConfig> {
    let number = |name, default, minimum| {
        select_field(layers, name, |element| {
            field(element, name)?
                .map(|value| {
                    value
                        .trim()
                        .parse::<i64>()
                        .ok()
                        .filter(|&n| n >= minimum)
                        .ok_or_else(|| invalid(format!("invalid {name} value {value:?}")))
                })
                .transpose()
        })
        .map(|number| number.unwrap_or(default))
    };
    let location = select_field(layers, "multipart location", |element| {
        field(element, "location").map(|value| value.map(|path| path.trim().to_owned()))
    })?
    .unwrap_or_default();
    Ok(MultipartConfig {
        location,
        max_file_size: number("max-file-size", -1, -1)?,
        max_request_size: number("max-request-size", -1, -1)?,
        file_size_threshold: i32::try_from(number("file-size-threshold", 0, 0)?)
            .map_err(|_| invalid("file-size-threshold exceeds an int"))?,
    })
}

fn error_page(element: Node<'_>, namespace: JakartaNamespace<'_>) -> Result<(ErrorMatch, String)> {
    let location = required(element, "location")?;
    if !location.starts_with('/') {
        return Err(invalid("error-page location must begin with '/'"));
    }
    let status = field(element, "error-code")?;
    let exception = field(element, "exception-type")?;
    let key = match (status, exception) {
        (Some(_), Some(_)) => {
            return Err(invalid(
                "error-page cannot have both error-code and exception-type",
            ));
        }
        (Some(status), None) => ErrorMatch::Status(
            status
                .trim()
                .parse()
                .ok()
                .filter(|value| (100..=599).contains(value))
                .ok_or_else(|| invalid(format!("invalid HTTP error-code {status:?}")))?,
        ),
        (None, Some(exception)) => {
            let exception = exception.trim();
            if !exception.split('.').all(super::java_identifier) {
                return Err(invalid(format!("invalid exception-type {exception:?}")));
            }
            ErrorMatch::Exception(namespace.binary_name(exception))
        }
        (None, None) => ErrorMatch::Default,
    };
    Ok((key, location))
}

const REQUEST: u8 = 1 << archive_runtime::DISPATCH_REQUEST;

pub(super) fn dispatcher_bit(name: &str) -> Option<u8> {
    archive_runtime::DISPATCH_TYPES
        .iter()
        .position(|&kind| kind == name)
        .map(|ordinal| 1 << ordinal)
}

fn servlet_target(servlets: &HashMap<String, usize>, name: &str) -> Result<FilterTarget> {
    if name == "*" {
        return Ok(FilterTarget::Servlet(None));
    }
    let servlet = servlets
        .get(name)
        .copied()
        .ok_or_else(|| invalid(format!("unknown servlet name {name:?} in filter mapping")))?;
    Ok(FilterTarget::Servlet(Some(servlet)))
}

fn read_pattern(node: Node<'_>) -> Result<String> {
    let pattern = text(node)?;
    let pattern = pattern.trim();
    if !valid_pattern(pattern) {
        return Err(invalid(format!("invalid URL pattern {pattern:?}")));
    }
    Ok(pattern.to_owned())
}

pub(super) use crate::wasm::archive_runtime::valid_url_pattern as valid_pattern;

fn parameters(parent: Node<'_>, element: &str) -> Result<Parameters> {
    let mut names = HashSet::new();
    children(parent, element)
        .map(|parameter| {
            let name = required(parameter, "param-name")?;
            if !names.insert(name.clone()) {
                return Err(invalid(format!(
                    "duplicate initialization parameter {name:?}"
                )));
            }
            let value = field(parameter, "param-value")?
                .ok_or_else(|| invalid(format!("missing param-value for {name:?}")))?;
            Ok((name, value))
        })
        .collect()
}

pub(super) fn children<'a>(parent: Node<'a>, name: &'a str) -> impl Iterator<Item = Node<'a>> {
    parent
        .children()
        .filter(move |node| node.has_tag_name(name))
}

pub(super) fn single_element<'a>(parent: Node<'a>, name: &str) -> Result<Option<Node<'a>>> {
    let mut matches = parent.children().filter(|node| node.has_tag_name(name));
    let element = matches.next();
    if matches.next().is_some() {
        return Err(invalid(format!("duplicate {name} element")));
    }
    Ok(element)
}

pub(super) fn field(parent: Node<'_>, name: &str) -> Result<Option<String>> {
    single_element(parent, name)?.map(text).transpose()
}

fn integer_field(parent: Node<'_>, name: &str) -> Result<Option<i32>> {
    field(parent, name)?
        .map(|value| {
            value
                .trim()
                .parse()
                .map_err(|_| invalid(format!("invalid {name} value {value:?}")))
        })
        .transpose()
}

fn boolean_field(parent: Node<'_>, name: &str) -> Result<Option<bool>> {
    field(parent, name)?
        .map(|value| match value.trim() {
            "true" | "1" => Ok(true),
            "false" | "0" => Ok(false),
            _ => Err(invalid(format!("invalid {name} value {value:?}"))),
        })
        .transpose()
}

fn required(parent: Node<'_>, name: &str) -> Result<String> {
    field(parent, name)?
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
        .ok_or_else(|| invalid(format!("missing {name}")))
}

pub(super) fn text(node: Node<'_>) -> Result<String> {
    let mut content = String::new();
    for child in node.children() {
        if child.is_element() {
            return Err(invalid(format!(
                "expected text in {}",
                node.view().get_name()
            )));
        }
        if child.is_text() {
            content.push_str(&child.view().get_content().unwrap_or_default());
        }
    }
    Ok(content)
}

fn invalid(error: impl std::fmt::Display) -> CompileError {
    CompileError::Input(format!("{DESCRIPTOR}: {error}"))
}
