//! Synchronous redispatch of an active Servlet request.

use crate::runtime_cli::archive::object::RootedGcExt as _;
mod registration;

use std::{
    borrow::Cow,
    collections::HashMap,
    sync::{Arc, OnceLock},
};

use indexmap::IndexSet;
use unjw::wasm::archive_runtime::{self as abi, Import, ServletMappings, web};
use wasmtime::{ArrayRef, ArrayRefPre, Caller, EqRef, Linker, Rooted, StructRef, Val};

use super::multipart::{Multipart, RegisteredConfig};
use super::{
    Exchange, GuestArray, Host, active, char_array, parameters::text_value, security, string,
};
use crate::runtime_cli::{
    archive::object::{Payload, PayloadAllocator},
    servlet_path,
    servlet_routing::Mappings,
};

const ATTRIBUTE_FIELDS: [&str; 6] = [
    "request_uri",
    "context_path",
    "servlet_path",
    "path_info",
    "query_string",
    "mapping",
];

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum DefaultServlet {
    ExistingFiles,
    Redispatch,
}

pub(super) struct Routing {
    pub(super) context_path: String,
    pub(super) encoded_context: String,
    pub(super) mapper_ready: bool,
    pub(super) has_rest_resources: bool,
    pub(super) paths: Arc<Mappings<u8>>,
    pub(super) security: security::Policies,
    deployment: ServletMappings,
    fixed_paths: Vec<OnceLock<Arc<PathFields>>>,
    before_filter_count: usize,
    multipart_overrides: HashMap<i32, RegisteredConfig>,
    pub(super) web: Option<web::Resources>,
    default_dispatch: DefaultServlet,
}

impl Routing {
    pub(super) fn new(
        mut deployment: ServletMappings,
        web: Option<web::Resources>,
        https_redirect: Option<crate::runtime_cli::servlet_transport::HttpsRedirect>,
        context_path: &str,
        default_dispatch: DefaultServlet,
    ) -> anyhow::Result<Self> {
        let mut paths = Mappings::default();
        let mut security = security::Policies::new(
            std::mem::take(&mut deployment.security),
            std::mem::take(&mut deployment.descriptor_security),
            deployment.deny_uncovered_methods,
            std::mem::take(&mut deployment.role_references),
            deployment.basic.take(),
            std::mem::take(&mut deployment.protected_transport),
            https_redirect,
        )?;
        for (index, (slot, pattern)) in deployment.routes.iter().enumerate() {
            paths.insert(pattern.as_bytes(), i32::try_from(index)?);
            security.add_mapping(*slot, &pattern.encode_utf16().collect::<Vec<_>>());
        }
        Ok(Self {
            context_path: context_path.into(),
            encoded_context: web::context_path(context_path),
            mapper_ready: false,
            // Generated resource registrations use "rest:{path}". A filter
            // can parse a form even before forwarding to one of these paths.
            has_rest_resources: deployment.names.iter().any(|n| n.starts_with("rest:")),
            paths: Arc::new(paths),
            security,
            fixed_paths: vec![OnceLock::new(); deployment.routes.len()],
            deployment,
            before_filter_count: 0,
            multipart_overrides: HashMap::new(),
            web,
            default_dispatch,
        })
    }

    // Only retain values determined entirely by deployment metadata.
    // A welcome file, encoded prefix or matrix parameter can change the
    // observed URI even when lookup found the same servlet.
    pub(super) fn incoming_path(
        &self,
        index: Option<i32>,
        prefix: &str,
        uri: &hyper::Uri,
        mapped: &str,
        servlet: i32,
        pattern: &str,
    ) -> RequestPath {
        let fixed = index.and_then(|index| {
            let i = index as usize;
            let (slot, registered) = self.deployment.routes.get(i)?;
            (*slot == servlet
                && registered == pattern
                && pattern == mapped
                && prefix == self.encoded_context
                && uri.path().strip_prefix(prefix) == Some(pattern))
                .then(|| &self.fixed_paths[i])
        });
        let name = if servlet < 0 { "default" } else { self.name(servlet) };
        RequestPath::with_cache(prefix, uri.path(), uri.query(), mapped, pattern, name, fixed)
    }

    pub(super) fn multipart(&self, servlet: i32) -> Multipart {
        let registered = self.multipart_overrides.get(&servlet).cloned();
        let config = self
            .deployment
            .multipart
            .iter()
            .find_map(|(slot, config)| (*slot == servlet).then_some(config))
            .cloned();
        Multipart::new(config, registered)
    }

    pub(super) fn set_multipart_config(&mut self, servlet: i32, config: RegisteredConfig) -> bool {
        if self.deployment.names.get(servlet as usize).is_none() {
            return false;
        }
        self.multipart_overrides.insert(servlet, config);
        true
    }

    fn application(&self, path: &str) -> Option<(i32, &str)> {
        let route = self.paths.select(path.as_bytes())?;
        let (servlet, pattern) = &self.deployment.routes[route as usize];
        Some((*servlet, pattern))
    }

    pub(super) fn secures_missing_resource(&self, path: &str) -> bool {
        !protected(path) && self.security.matches_descriptor(path)
    }

    pub(super) fn select<'a>(
        &'a self,
        path: &'a str,
        kind: i32,
    ) -> Option<(i32, &'a str, Cow<'a, str>)> {
        self.select_indexed(path, kind, self.paths.select(path.as_bytes()))
    }

    // Incoming HTTP requests already searched the read-only deployment
    // index. Internal dispatches and welcome files use their own target.
    pub(super) fn select_indexed<'a>(
        &'a self,
        path: &'a str,
        kind: i32,
        index: Option<i32>,
    ) -> Option<(i32, &'a str, Cow<'a, str>)> {
        let internal = kind != abi::DISPATCH_REQUEST;
        if !internal && protected(path) {
            return None;
        }
        let default_missing = match self.default_dispatch {
            DefaultServlet::ExistingFiles => false,
            DefaultServlet::Redispatch => true,
        };
        let application = index.map(|i| {
            let (servlet, pattern) = &self.deployment.routes[i as usize];
            (*servlet, pattern.as_str())
        });
        let default = (web::DEFAULT_SERVLET, "/");
        if let Some(web) = self.web.as_ref()
            && application.is_none_or(|(_, pattern)| pattern == "/")
        {
            if path.ends_with('/') {
                let candidates: Vec<_> = web
                    .welcome
                    .iter()
                    .map(|name| format!("{path}{name}"))
                    .filter(|mapped| internal || !protected(mapped))
                    .collect();
                for mapped in &candidates {
                    if web.static_file(mapped).is_some() {
                        let (servlet, pattern) = self.application(mapped).unwrap_or(default);
                        return Some((servlet, pattern, Cow::Owned(mapped.clone())));
                    }
                }
                for mapped in candidates {
                    if let Some((servlet, pattern)) = self
                        .application(&mapped)
                        .filter(|(_, pattern)| *pattern != "/")
                    {
                        return Some((servlet, pattern, Cow::Owned(mapped)));
                    }
                }
            }
            if application.is_none()
                && (web.static_file(path).is_some()
                    || web.directories.contains(path) && !path.ends_with('/')
                    || default_missing && path.starts_with('/'))
            {
                return Some((default.0, default.1, Cow::Borrowed(path)));
            }
        }
        application.map(|(servlet, pattern)| (servlet, pattern, Cow::Borrowed(path)))
    }

    pub(super) fn filters(&self, servlet: i32, path: Option<&str>, kind: i32) -> Vec<i32> {
        self.deployment.dispatch_filters(servlet, path, kind)
    }

    pub(super) fn async_supported(&self, servlet: i32, filters: &[i32]) -> bool {
        (self.default_dispatch == DefaultServlet::Redispatch && servlet == web::DEFAULT_SERVLET
            || self.deployment.async_servlets.contains(&servlet))
            && filters
                .iter()
                .all(|filter| self.deployment.async_filters.contains(filter))
    }

    pub(super) fn set_async_supported(&mut self, filter: bool, slot: i32, enabled: bool) -> bool {
        if slot < 0 || !filter && self.deployment.names.get(slot as usize).is_none() {
            return false;
        }
        let slots = if filter {
            &mut self.deployment.async_filters
        } else {
            &mut self.deployment.async_servlets
        };
        match slots.iter().position(|&entry| entry == slot) {
            Some(index) if !enabled => {
                slots.swap_remove(index);
            }
            None if enabled => slots.push(slot),
            _ => {}
        }
        true
    }

    pub(super) fn name(&self, servlet: i32) -> &str {
        if servlet == web::DEFAULT_SERVLET {
            return "default";
        }
        self.deployment
            .names
            .get(servlet as usize)
            .map_or("", String::as_str)
    }

    pub(super) fn error_page(&self, status: u16) -> Option<&str> {
        self.deployment.error_page(status)
    }

    pub(super) fn has_request_listeners(&self) -> bool {
        self.deployment.request_listeners
    }

    fn named(&self, name: &str) -> Option<i32> {
        self.deployment
            .names
            .iter()
            .position(|candidate| name == candidate)
            .and_then(|index| i32::try_from(index).ok())
            .or_else(|| (name == "default" && self.web.is_some()).then_some(web::DEFAULT_SERVLET))
    }

    pub(super) fn destination(
        &self,
        target: &str,
        named: bool,
        kind: i32,
    ) -> Option<(i32, Option<RequestPath>, Vec<i32>)> {
        if named {
            let servlet = self.named(target)?;
            return Some((servlet, None, self.filters(servlet, None, kind)));
        }
        let path = servlet_path::canonical(target)?;
        let (servlet, pattern, mapped) = self.select(&path, kind)?;
        let (uri, query) = target
            .split_once('?')
            .map_or((target, None), |(uri, query)| (uri, Some(query)));
        let view = RequestPath::new(
            &self.encoded_context,
            &format!("{}{uri}", self.encoded_context),
            query,
            &mapped,
            pattern,
            self.name(servlet),
        );
        Some((
            servlet,
            Some(view),
            self.filters(servlet, Some(&mapped), kind),
        ))
    }
}

fn protected(path: &str) -> bool {
    path.strip_prefix('/')
        .and_then(|path| path.split('/').next())
        .is_some_and(|first| {
            first.eq_ignore_ascii_case("WEB-INF") || first.eq_ignore_ascii_case("META-INF")
        })
}

type Mapping = Arc<OnceLock<wasmtime::OwnedRooted<EqRef>>>;

pub(super) struct RequestPath {
    // Clones retained by forward and async dispatch refer to the same Java object.
    mapping_object: OnceLock<Mapping>,
    pub(super) query: Option<String>,
    fields: Arc<PathFields>,
}

impl Clone for RequestPath {
    fn clone(&self) -> Self {
        // A clone can precede the first getHttpServletMapping call. Install
        // one shared identity slot before either dispatch can access it.
        Self {
            mapping_object: OnceLock::from(self.mapping_object().clone()),
            query: self.query.clone(),
            fields: Arc::clone(&self.fields),
        }
    }
}

impl std::ops::Deref for RequestPath {
    type Target = PathFields;

    fn deref(&self) -> &PathFields {
        &self.fields
    }
}

pub(super) struct PathFields {
    pub(super) context_path: String,
    pub(super) uri: String,
    pub(super) mapped: String,
    pub(super) servlet_path: String,
    pub(super) path_info: Option<String>,
    pattern: String,
    pub(super) servlet: String,
}

impl RequestPath {
    fn mapping_object(&self) -> &Mapping {
        self.mapping_object.get_or_init(Arc::default)
    }

    pub(super) fn relative_uri(&self) -> &str {
        self.uri
            .strip_prefix(&self.context_path)
            .unwrap_or(&self.uri)
    }

    pub(super) fn new(
        context_path: &str,
        uri: &str,
        query: Option<&str>,
        mapped: &str,
        pattern: &str,
        servlet: &str,
    ) -> Self {
        Self::with_cache(context_path, uri, query, mapped, pattern, servlet, None)
    }

    fn with_cache(
        context_path: &str,
        uri: &str,
        query: Option<&str>,
        mapped: &str,
        pattern: &str,
        servlet: &str,
        fixed: Option<&OnceLock<Arc<PathFields>>>,
    ) -> Self {
        let build = || Arc::new(PathFields::new(context_path, uri, mapped, pattern, servlet));
        Self {
            fields: match fixed {
                Some(cache) => Arc::clone(cache.get_or_init(build)),
                None => build(),
            },
            query: query.map(str::to_owned),
            mapping_object: OnceLock::new(),
        }
    }
}

impl PathFields {
    fn new(context_path: &str, uri: &str, mapped: &str, pattern: &str, servlet: &str) -> Self {
        let (servlet_path, path_info) = if pattern.is_empty() {
            (String::new(), Some("/".to_owned()))
        } else if let Some(prefix) = pattern.strip_suffix("/*") {
            (
                prefix.to_owned(),
                mapped
                    .strip_prefix(prefix)
                    .filter(|part| !part.is_empty())
                    .map(str::to_owned),
            )
        } else {
            (mapped.to_owned(), None)
        };
        Self {
            context_path: context_path.to_owned(),
            uri: uri.to_owned(),
            mapped: mapped.to_owned(),
            servlet_path,
            path_info,
            pattern: pattern.to_owned(),
            servlet: servlet.to_owned(),
        }
    }
}

impl RequestPath {
    fn attribute(&self, name: &str) -> Option<&str> {
        match name {
            "request_uri" => Some(&self.uri),
            "context_path" => Some(&self.context_path),
            "servlet_path" => Some(&self.servlet_path),
            "path_info" => self.path_info.as_deref(),
            "query_string" => self.query.as_deref(),
            _ => None,
        }
    }

    fn mapping(&self, field: i32) -> Option<&str> {
        let (kind, value) = match self.pattern.as_str() {
            "" => ("CONTEXT_ROOT", Some("")),
            "/" => ("DEFAULT", Some("")),
            pattern if pattern.ends_with("/*") => {
                ("PATH", self.path_info.as_deref().map(without_slash))
            }
            pattern if pattern.starts_with("*.") => (
                "EXTENSION",
                self.servlet_path
                    .rsplit_once('.')
                    .map(|(stem, _)| without_slash(stem)),
            ),
            _ => ("EXACT", Some(without_slash(&self.servlet_path))),
        };
        match field {
            abi::SERVLET_MAPPING_PATTERN => Some(&self.pattern),
            abi::SERVLET_MAPPING_NAME => Some(&self.servlet),
            abi::SERVLET_MAPPING_KIND => Some(kind),
            abi::SERVLET_MAPPING_VALUE => value,
            _ => None,
        }
    }
}

fn without_slash(path: &str) -> &str {
    path.strip_prefix('/').unwrap_or(path)
}

pub(super) struct Dispatch {
    parameters: std::sync::Arc<super::parameters::ParameterView>,
    kind: i32,
    servlet: i32,
    filters: Vec<i32>,
    forwarded_from: Option<RequestPath>,
    included_path: Option<RequestPath>,
    async_allowed: bool,
}

impl Exchange {
    pub(super) fn role_servlet(&self) -> i32 {
        self.dispatches
            .last()
            .map(|frame| frame.servlet)
            .or_else(|| self.parked_async_cycle().map(|cycle| cycle.request_servlet))
            .unwrap_or(self.original_servlet)
    }

    pub(super) fn including(&self) -> bool {
        self.dispatches
            .iter()
            .any(|dispatch| dispatch.kind == abi::DISPATCH_INCLUDE)
    }

    pub(super) fn parameters(&self) -> impl Iterator<Item = &str> {
        self.parameter_view().queries().chain(self.original_query())
    }

    pub(super) fn original_query(&self) -> Option<&str> {
        self.original_path().unwrap_or(&self.view).query.as_deref()
    }

    fn dispatch_parameters(&self) -> Option<&Arc<super::parameters::ParameterView>> {
        if let Some(dispatch) = self.dispatches.last() {
            return Some(&dispatch.parameters);
        }
        self.async_dispatch_cycle
            .as_deref()
            .or_else(|| self.parked_async_cycle())
            .map(|cycle| &cycle.parameters)
    }

    pub(super) fn parameter_view(&self) -> &Arc<super::parameters::ParameterView> {
        self.dispatch_parameters().unwrap_or_else(|| self.parameters_state.view())
    }

    pub(super) fn has_parameter_overlay(&self) -> bool {
        // A scalar lookup on the original request never needs a map.
        self.dispatch_parameters()
            .is_some_and(|view| !Arc::ptr_eq(view, self.parameters_state.view()))
    }

    fn parked_async_cycle(&self) -> Option<&super::asynchronous::Cycle> {
        self.async_cycle.as_deref().filter(|_| !self.can_start_async)
    }

    pub(super) fn request_path(&self) -> &RequestPath {
        if self.dispatches.is_empty()
            && let Some(cycle) = self.parked_async_cycle()
        {
            return &cycle.request_path;
        }
        &self.view
    }

    pub(super) fn dispatch_attribute(&self, name: &str, remap: bool) -> Option<&str> {
        let name = name.strip_prefix("jakarta.servlet.").or_else(|| {
            if remap {
                name.strip_prefix("javax.servlet.")
            } else {
                None
            }
        })?;
        let (scope, field) = name.split_once('.')?;
        self.attribute_path(scope)?.attribute(field)
    }

    fn attribute_path(&self, scope: &str) -> Option<&RequestPath> {
        match scope {
            "forward" => self.forward_path(),
            "include" => self.dispatches.last()?.included_path.as_ref(),
            "async" => self.async_original.as_ref(),
            _ => None,
        }
    }

    fn dispatch_attribute_names(&self, remap: bool) -> IndexSet<String> {
        let mut names = IndexSet::new();
        for &scope in &abi::SERVLET_MAPPING_SCOPES[1..] {
            if let Some(path) = self.attribute_path(scope) {
                for field in ATTRIBUTE_FIELDS {
                    if field == "mapping" || path.attribute(field).is_some() {
                        names.insert(format!("jakarta.servlet.{scope}.{field}"));
                        if remap {
                            names.insert(format!("javax.servlet.{scope}.{field}"));
                        }
                    }
                }
            }
        }
        names
    }

    fn mapping_path(&self, scope: &str) -> Option<&RequestPath> {
        match scope {
            "current" => Some(self.request_path()),
            _ => self.attribute_path(scope),
        }
    }

    pub(super) fn mapping_text(&self, field: i32, scope: &str) -> Option<&str> {
        self.mapping_path(scope)?.mapping(field)
    }

    pub(super) fn original_path(&self) -> Option<&RequestPath> {
        self.dispatches
            .iter()
            .find_map(|frame| frame.forwarded_from.as_ref())
    }

    fn forward_path(&self) -> Option<&RequestPath> {
        self.dispatches
            .iter()
            .filter(|frame| matches!(frame.kind, abi::DISPATCH_FORWARD | abi::DISPATCH_ERROR))
            .find_map(|frame| frame.forwarded_from.as_ref())
    }

    pub(super) fn included_path(&self) -> Option<&RequestPath> {
        self.dispatches
            .iter()
            .rev()
            .take_while(|frame| frame.kind == abi::DISPATCH_INCLUDE)
            .find_map(|frame| frame.included_path.as_ref())
    }

    pub(super) fn dispatch_type(&self) -> i32 {
        self.dispatches
            .last()
            .map_or(abi::DISPATCH_REQUEST, |frame| frame.kind)
    }

    pub(super) fn begin_dispatch(
        &mut self,
        kind: i32,
        servlet: i32,
        target: Option<RequestPath>,
        filters: Vec<i32>,
    ) {
        let mut frame = Dispatch {
            parameters: self
                .parameter_view()
                .child(target.as_ref().and_then(|path| path.query.clone())),
            kind,
            servlet,
            filters: std::mem::replace(&mut self.filters, filters),
            forwarded_from: None,
            included_path: None,
            async_allowed: self.async_allowed,
        };
        if matches!(kind, abi::DISPATCH_FORWARD | abi::DISPATCH_ERROR) {
            self.body.clear();
            self.encoding.discard_buffer();
            if let Some(mut target) = target {
                if target.query.is_none() {
                    target.query.clone_from(&self.view.query);
                }
                frame.forwarded_from = Some(std::mem::replace(&mut self.view, target));
            }
        } else if kind == abi::DISPATCH_ASYNC {
            if let Some(target) = target {
                frame.forwarded_from = Some(std::mem::replace(&mut self.view, target));
            }
        } else {
            frame.included_path = target;
        }
        self.dispatches.push(frame);
    }

    pub(super) fn end_dispatch(&mut self, succeeded: bool) {
        if let Some(frame) = self.dispatches.pop() {
            self.filters = frame.filters;
            self.async_allowed = frame.async_allowed;
            if let Some(original) = frame.forwarded_from {
                self.view = original;
            }
            // A pending async cycle owns the response as the enclosing dispatch returns.
            if succeeded
                && frame.kind == abi::DISPATCH_FORWARD
                && self.pending_error.is_none()
                && self.async_cycle.is_none()
            {
                self.committed = true;
                self.closed = true;
            }
        }
    }
}

pub(super) fn link(linker: &mut Linker<Host>) -> wasmtime::Result<()> {
    registration::link(linker)?;
    linker.func_wrap(abi::MODULE, Import::ServletDispatcherTarget.name(), target)?;
    linker.func_wrap(abi::MODULE, Import::ServletDispatchBegin.name(), begin)?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletDispatchEnd.name(),
        |mut caller: Caller<'_, Host>, token: i64, succeeded: i32| -> wasmtime::Result<()> {
            if let Some(exchange) = active(&mut caller, token) {
                exchange.end_dispatch(succeeded != 0);
            }
            super::flush_pending(&mut caller, token)?;
            Ok(())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletMapping.name(),
        |mut caller: Caller<'_, Host>,
         token: i64,
         scope: i32,
         value: Option<Rooted<EqRef>>|
         -> wasmtime::Result<Option<Rooted<EqRef>>> {
            let Some(path) = abi::SERVLET_MAPPING_SCOPES
                .get(scope as usize)
                .and_then(|name| active(&mut caller, token)?.mapping_path(name))
            else {
                return Ok(None);
            };
            let object = path.mapping_object().clone();
            if let Some(value) = value {
                let _ = object.set(value.to_owned_rooted(&mut caller)?);
            }
            Ok(object.get().map(|root| root.to_rooted(&mut caller)))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletDispatchType.name(),
        |mut caller: Caller<'_, Host>, token: i64| {
            active(&mut caller, token)
                .map_or(abi::DISPATCH_REQUEST, |exchange| exchange.dispatch_type())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletDispatchAttributeNames.name(),
        attribute_names::<false>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletLegacyDispatchAttributeNames.name(),
        attribute_names::<true>,
    )?;
    Ok(())
}

fn attribute_names<const REMAP: bool>(
    mut caller: Caller<'_, Host>,
    token: i64,
    existing: GuestArray,
    text: Rooted<StructRef>,
    chars: GuestArray,
) -> wasmtime::Result<GuestArray> {
    let Some(exchange) = active(&mut caller, token) else {
        return Ok(existing);
    };
    let mut names = exchange.dispatch_attribute_names(REMAP);
    if names.is_empty() {
        return Ok(existing);
    }

    let mut entries: Vec<_> = crate::runtime_cli::archive::object::rooted_elems(&existing, &mut caller)?;
    for entry in &entries {
        let name = entry
            .unwrap_anyref()
            .ok_or_else(|| wasmtime::Error::msg("missing request attribute name"))?
            .unwrap_rooted_struct(&mut caller)?;
        let name = name
            .payload_field(&mut caller, 0)?
            .unwrap_anyref()
            .ok_or_else(|| wasmtime::Error::msg("missing request attribute name contents"))?
            .unwrap_rooted_array(&mut caller)?;
        names.shift_remove(&string(&mut caller, &name)?);
    }
    if names.is_empty() {
        return Ok(existing);
    }

    let ty = text.ty(&caller)?;
    let allocator = PayloadAllocator::new(&mut caller, ty);
    for name in names {
        let text = text_value(&mut caller, &allocator, &chars, &name)?;
        entries.push(Val::AnyRef(Some(text.into())));
    }
    let ty = existing.ty(&caller)?;
    let array = ArrayRefPre::new(&mut caller, ty);
    ArrayRef::new_fixed(&mut caller, &array, &entries)
}

fn target(
    mut caller: Caller<'_, Host>,
    token: i64,
    mode: i32,
    raw: GuestArray,
) -> wasmtime::Result<Option<GuestArray>> {
    if mode == abi::DISPATCH_ABSOLUTE && !caller.data().routing.mapper_ready {
        return Ok(None);
    }
    let raw_path = string(&mut caller, &raw)?;
    if mode == abi::DISPATCH_NAMED {
        return Ok(caller.data().routing.named(&raw_path).map(|_| raw));
    }
    let canonical = match mode {
        abi::DISPATCH_ABSOLUTE if raw_path.is_empty() => Cow::Borrowed("/"),
        abi::DISPATCH_ABSOLUTE if raw_path.starts_with('/') => Cow::Borrowed(raw_path.as_str()),
        abi::DISPATCH_RELATIVE => {
            let path = raw_path
                .split_once('#')
                .map_or(raw_path.as_str(), |(path, _)| path);
            if path.starts_with('/') {
                Cow::Borrowed(path)
            } else {
                let Some(exchange) = active(&mut caller, token) else {
                    return Ok(None);
                };
                // The include supplies the servlet path, but getPathInfo()
                // continues to describe the enclosing request. Both have
                // already been mapped, unlike the raw request URI.
                let current = exchange.request_path();
                let base = if let Some(servlet) = exchange.attribute_path("include") {
                    let mut base = servlet.servlet_path.clone();
                    if let Some(info) = &current.path_info {
                        base.push_str(info);
                    }
                    Cow::Owned(base)
                } else {
                    Cow::Borrowed(current.mapped.as_str())
                };
                let directory = base.rsplit_once('/').map_or("", |(prefix, _)| prefix);
                Cow::Owned(servlet_path::join_directory(directory, path))
            }
        }
        _ => return Ok(None),
    };
    if servlet_path::canonical(&canonical).is_none() {
        return Ok(None);
    }
    char_array(&mut caller, &raw, canonical.encode_utf16()).map(Some)
}

fn begin(
    mut caller: Caller<'_, Host>,
    token: i64,
    raw: GuestArray,
    mode: i32,
    kind: i32,
) -> wasmtime::Result<i32> {
    let Some(exchange) = active(&mut caller, token) else {
        return Ok(abi::DISPATCH_INACTIVE);
    };
    if kind == abi::DISPATCH_FORWARD && exchange.is_committed() {
        return Ok(abi::DISPATCH_COMMITTED);
    }
    if !matches!(kind, abi::DISPATCH_FORWARD | abi::DISPATCH_INCLUDE) {
        return Ok(abi::DISPATCH_INACTIVE);
    }
    let path = string(&mut caller, &raw)?;
    let destination = caller
        .data()
        .routing
        .destination(&path, mode == abi::DISPATCH_NAMED, kind);
    let allowed = destination
        .as_ref()
        .is_some_and(|(slot, _, filters)| caller.data().routing.async_supported(*slot, filters));
    let exchange = active(&mut caller, token).expect("active request");
    let Some((servlet, target, filters)) = destination else {
        if kind == abi::DISPATCH_FORWARD {
            exchange.send_error(
                404,
                Some(super::error::missing_resource(
                    path.split('?').next().unwrap(),
                )),
            );
        }
        return Ok(abi::DISPATCH_NOT_FOUND);
    };
    exchange.begin_dispatch(kind, servlet, target, filters);
    exchange.async_allowed &= allowed;
    Ok(servlet)
}

#[test]
fn fixed_paths_share_only_routing_fields() {
    let cache = OnceLock::new();
    let make = |query| RequestPath::with_cache(
        "/app", "/app/item", query, "/item", "/item", "items", Some(&cache),
    );
    let a = make(Some("id=10"));
    let b = make(None);
    assert!(Arc::ptr_eq(&a.fields, &b.fields));
    assert!(a.mapping_object.get().is_none());
    let forwarded = a.clone();
    assert!(Arc::ptr_eq(a.mapping_object(), forwarded.mapping_object()));
    assert!(b.mapping_object.get().is_none());
    assert!(!Arc::ptr_eq(a.mapping_object(), b.mapping_object()));
    assert_eq!(a.query.as_deref(), Some("id=10"));
    assert_eq!(b.query, None);
}
