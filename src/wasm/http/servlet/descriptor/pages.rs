//! Translate the effective WAR resource tree before servlet linkage.
use super::{BinaryArchive, Deployment, JspConfig, Registration, archive_runtime, web};
use crate::java::compiler::emit::jsp::{
    Arithmetic, Beans, Capture, Collection, Comparison, Iteration, PageSettings, Part, RequestMap,
    Scope, Url, Value, servlet,
};
use anyhow::{Context, Result, bail, ensure};
use std::{
    collections::BTreeMap,
    io::{Read, Seek},
};

mod assignment;
mod collections;
mod conditional;
mod encoding;
mod lambda;
mod scripting;
mod tag_file;
mod tld;
mod validation;
mod xml;

pub(super) fn translate<R: Read + Seek>(
    archive: &mut BinaryArchive<R>,
    libraries: &super::Libraries,
    deployment: &mut Deployment,
    web: &mut web::Resources,
    classes: &mut BTreeMap<String, Vec<u8>>,
    remap: bool,
) -> Result<()> {
    let mut pages = BTreeMap::<String, Vec<usize>>::new();
    for (index, registration) in deployment.servlets.iter().enumerate() {
        if let Some(path) = registration.class.strip_prefix("jsp:") {
            pages.entry(path.to_owned()).or_default().push(index);
        }
    }
    for path in web.files.keys() {
        if path.starts_with("/WEB-INF/classes/")
            || path.starts_with("/WEB-INF/lib/")
            || path.starts_with("/META-INF/")
        {
            continue;
        }
        let suffix = web::extension(path);
        if !matches!(suffix, "jspf" | "tag" | "tagx")
            && (matches!(suffix, "jsp" | "jspx")
                || groups(&deployment.jsp_config, path).next().is_some())
            && !deployment.servlet_mappings.iter().any(|(_, pattern)| {
                pattern != "/" && archive_runtime::matches_servlet_path(pattern, path)
            })
        {
            let name = format!("jsp:{path}");
            ensure!(
                !deployment.servlets.iter().any(|s| s.name == name),
                "duplicate page registration {name}"
            );
            let index = deployment.servlets.len();
            deployment.servlets.push(Registration {
                name,
                class: String::new(),
                params: vec![],
                load_on_startup: None,
                async_supported: None,
                multipart: None,
                run_as: None,
                role_links: vec![],
            });
            deployment.servlet_mappings.push((index, path.clone()));
            pages.entry(path.clone()).or_default().push(index);
        }
    }
    let provider = !pages.is_empty() && archive.declares_el_provider(remap);
    let mut scripts = scripting::Sources::default();
    let mut beans = None;
    let mut catalog = tld::Catalog::default();
    for (id, (path, indices)) in pages.into_iter().enumerate() {
        web.files
            .get_mut(&path)
            .with_context(|| format!("missing jsp-file {path}"))?
            .static_file = false;
        let name = format!("unjw/pages/Page{id}");
        let mut page = Page::new(
            archive.target_release(),
            web,
            &deployment.jsp_config,
            &mut catalog,
            libraries,
        );
        page.el_provider = provider;
        page.deferred_literal = groups(&deployment.jsp_config, &path)
            .find_map(|group| group.properties[5].as_deref())
            .map_or(deployment.effective_version < (2, 5), |value| value == "true");
        for group in groups(&deployment.jsp_config, &path) {
            page.scripts.disabled |= group.properties[3].as_deref() == Some("true");
            page.ignore_el |= group.properties[0].as_deref() == Some("true");
            page.trim |= group.properties[6].as_deref() == Some("true");
            page.strict_namespaces |= group.properties[9].as_deref() == Some("true");
            if page.content_type.is_none() {
                page.content_type = group.properties[7].clone();
            }
        }
        for group in groups(&deployment.jsp_config, &path) {
            for file in &group.preludes {
                page.include(file, false)?;
            }
        }
        page.include(&path, true)?;
        for group in groups(&deployment.jsp_config, &path) {
            for file in &group.codas {
                page.include(file, false)?;
            }
        }
        if let Some(open) = page.open.last() {
            bail!(
                "{}:{}: unclosed JSTL action {}",
                open.path,
                open.line,
                open.tag
            );
        }
        page.validate_imports(&path)?;
        let buffer = match page.buffer {
            Some(size) => size,
            None => groups(&deployment.jsp_config, &path)
                .find_map(|g| g.properties[8].as_deref())
                .map(buffer_size)
                .transpose()?
                .unwrap_or(8192),
        };
        let auto_flush = page.auto_flush.unwrap_or(true);
        ensure!(
            buffer != 0 || auto_flush,
            "{path}: buffer=none requires autoFlush=true"
        );
        let mut content = page.content_type.unwrap_or_else(|| "text/html".into());
        if !content.to_ascii_lowercase().contains("charset=") {
            content.push_str(";charset=");
            content.push_str(page.encoding.as_deref().unwrap_or("ISO-8859-1"));
        }
        if let Some(header) = page.xml_output.header(&content) {
            page.parts.insert(0, Part::Text(header));
        }
        page.catalog.validate(archive)?;
        page.scripts.resolve_setters(&mut beans, || bean_accessors(archive))
            .with_context(|| format!("resolving JSP setters in {path}"))?;
        let script_parent = scripts.add(&name, &path, page.scripts, &page.parts, page.session);
        // Without a loop variable no binding is needed. Keep the compiled items
        // expression unless an application resolver can affect its value.
        let resolve_items = page.unbound_deferred && (provider || scripts.has_resolver(archive)?);
        if resolve_items || !page.deferred_names.is_empty() || page.provider_used.get() {
            scripts.deferred_loop();
            page.custom_tags = true;
        }
        let bytecode = servlet(
            &name,
            archive.target_release(),
            PageSettings {
                script_parent: script_parent.as_deref(),
                content_type: &content,
                buffer,
                auto_flush,
                info: page.info.as_deref(),
                error_page: page.error_page.as_deref(),
                is_error_page: page.is_error_page.unwrap_or(false),
                error_context: page.error_context.get(),
                session: page.session,
                strict_el: page.error_on_el_not_found.unwrap_or_else(|| {
                    groups(&deployment.jsp_config, &path)
                        .find_map(|group| group.properties[1].as_deref())
                        == Some("true")
                }),
                dynamic_page: page.dynamic_page.get(),
                page_map: page.page_map.get() || page.custom_tags,
                custom_tags: page.custom_tags,
                resolve_items,
                deferred_names: &page.deferred_names,
                classic_tags: &page.catalog.classic,
                id_consumers: &page.catalog.id_consumers,
                invocation: page.invocation.get(),
            },
            &page.parts,
            classes,
            &mut beans,
            || bean_accessors(archive),
        )
        .with_context(|| format!("generating {path}"))?;
        classes.insert(name.clone(), bytecode);
        for i in indices {
            deployment.servlets[i].class = name.replace('/', ".");
        }
    }
    scripts.compile(archive, classes, provider)
}

fn groups<'a>(
    config: &'a JspConfig,
    path: &'a str,
) -> impl Iterator<Item = &'a super::JspPropertyGroup> {
    config.groups.iter().filter(move |g| {
        g.patterns
            .iter()
            .any(|p| archive_runtime::matches_servlet_path(p, path))
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Library {
    Core,
    Formatting,
    Xml,
    Sql,
    Functions,
    Custom(usize),
}

impl Library {
    fn from_uri(uri: &str) -> Option<Self> {
        match uri {
            "jakarta.tags.core" | "http://java.sun.com/jsp/jstl/core" => Some(Self::Core),
            "jakarta.tags.sql" | "http://java.sun.com/jsp/jstl/sql" => Some(Self::Sql),
            "jakarta.tags.xml" | "http://java.sun.com/jsp/jstl/xml" => Some(Self::Xml),
            "jakarta.tags.fmt" | "http://java.sun.com/jsp/jstl/fmt" => Some(Self::Formatting),
            "jakarta.tags.functions" | "http://java.sun.com/jsp/jstl/functions" => {
                Some(Self::Functions)
            }
            _ => None,
        }
    }
}

fn buffer_size(value: &str) -> Result<i32> {
    if value == "none" {
        return Ok(0);
    }
    value
        .strip_suffix("kb")
        .and_then(|n| n.trim().parse::<i32>().ok())
        .filter(|n| *n >= 0)
        .and_then(|n| n.checked_mul(1024))
        .context("invalid JSP buffer size")
}

struct Page<'a> {
    bean_types: BTreeMap<String, String>,
    scripts: scripting::Scripts,
    validation: validation::Source,
    tag_file: Option<tag_file::Declaration>,
    tag_jar: Option<&'a super::fragments::Library>,
    libraries: BTreeMap<String, Library>,
    catalog: &'a mut tld::Catalog,
    tag_libraries: &'a super::Libraries,
    custom_tags: bool,
    el_provider: bool,
    provider_used: std::cell::Cell<bool>,
    release: u16,
    web: &'a web::Resources,
    config: &'a JspConfig,
    open: Vec<conditional::Open>,
    parts: Vec<Part>,
    stack: Vec<String>,
    content_type: Option<String>,
    buffer: Option<i32>,
    auto_flush: Option<bool>,
    info: Option<String>,
    error_page: Option<String>,
    is_error_page: Option<bool>,
    error_context: std::cell::Cell<bool>,
    encoding: Option<String>,
    source_encoding: Option<&'static str>,
    xml_output: xml::Output,
    session: bool,
    parameters: std::cell::RefCell<Vec<String>>,
    invocation: std::cell::Cell<bool>,
    dynamic_page: std::cell::Cell<bool>,
    page_map: std::cell::Cell<bool>,
    ignore_el: bool,
    deferred_literal: bool,
    unbound_deferred: bool,
    deferred_names: std::collections::BTreeSet<String>,
    trim: bool,
    strict_namespaces: bool,
    error_on_el_not_found: Option<bool>,
    total: usize,
}

impl<'a> Page<'a> {
    fn new(
        release: u16,
        web: &'a web::Resources,
        config: &'a JspConfig,
        catalog: &'a mut tld::Catalog,
        tag_libraries: &'a super::Libraries,
    ) -> Self {
        Self {
            bean_types: Default::default(),
            scripts: Default::default(),
            tag_file: None,
            tag_jar: None,
            release,
            web,
            config,
            libraries: BTreeMap::new(),
            validation: validation::Source::default(),
            catalog,
            tag_libraries,
            custom_tags: false,
            el_provider: false,
            provider_used: Default::default(),
            open: vec![],
            parts: vec![],
            stack: vec![],
            content_type: None,
            buffer: None,
            auto_flush: None,
            info: None,
            error_page: None,
            is_error_page: None,
            error_context: Default::default(),
            encoding: None,
            source_encoding: None,
            xml_output: Default::default(),
            session: true,
            parameters: Default::default(),
            invocation: Default::default(),
            dynamic_page: Default::default(),
            page_map: Default::default(),
            ignore_el: false,
            deferred_literal: false,
            unbound_deferred: false,
            deferred_names: Default::default(),
            trim: false,
            strict_namespaces: false,
            error_on_el_not_found: None,
            total: 0,
        }
    }

    fn include(&mut self, file: &str, primary: bool) -> Result<()> {
        let mut path = Vec::new();
        if !file.starts_with('/')
            && let Some(parent) = self.stack.last()
        {
            let parent = if self.tag_jar.is_some() {
                parent
                    .split_once("!/")
                    .map(|(_, name)| name)
                    .unwrap_or(&parent[1..])
            } else {
                &parent[1..]
            };
            path.extend(parent.split('/'));
            path.pop();
        }
        for segment in file.split('/') {
            match segment {
                "" | "." => {}
                ".." => {
                    ensure!(
                        path.pop().is_some(),
                        "include escapes document root: {file}"
                    );
                }
                _ => path.push(segment),
            }
        }
        let path = format!("/{}", path.join("/"));
        let source = if let Some(jar) = self.tag_jar {
            format!("/{}!{path}", jar.path)
        } else {
            path.clone()
        };
        ensure!(!self.stack.contains(&source), "cyclic JSP include {source}");
        ensure!(
            self.stack.len() < 64,
            "too many nested includes at {source}"
        );
        let bytes: &[u8] = if let Some(jar) = self.tag_jar {
            ensure!(
                path.starts_with("/META-INF/tags/")
                    && super::fragments::web_resource_path(&path[1..]),
                "invalid tag file include {source}"
            );
            let entries = &jar.archive.resources;
            entries
                .binary_search_by(|entry| entry.path.as_str().cmp(&path[1..]))
                .ok()
                .map(|index| entries[index].bytes.as_slice())
        } else {
            self.web.files.get(&path).map(|file| &file.bytes[..])
        }
        .with_context(|| format!("missing JSP resource {source}"))?;
        self.total += bytes.len() + 1;
        ensure!(
            self.total <= 16 * 1024 * 1024,
            "expanded JSP exceeds 16 MiB: {path}"
        );
        let decoded = self.decode_source(&source, bytes)?;
        if primary {
            self.encoding = Some(if decoded.xml { "UTF-8" } else { decoded.encoding }.into());
        }
        // A nested include has independent declarations. Restore the
        // caller's encoding before parsing its next directive.
        let enclosing = self.source_encoding.replace(decoded.encoding);
        self.stack.push(source);
        let result = if decoded.xml {
            self.xml(&decoded.text, &path, primary)
        } else {
            self.parse(&decoded.text, &path)
        };
        self.source_encoding = enclosing;
        self.stack.pop();
        result
    }

    fn parse(&mut self, source: &str, path: &str) -> Result<()> {
        let mut rest = source;
        let mut line = 1;
        while !rest.is_empty() {
            let original = rest;
            let parsed = (|| -> Result<&str> {
                if let Some(body) = rest.strip_prefix("<%--") {
                    ensure!(!self.in_dispatch(), "expected jsp:param");
                    return Ok(body.split_once("--%>").context("unclosed JSP comment")?.1);
                }
                if let Some(body) = rest.strip_prefix("<%@") {
                    let (directive, tail) = body.split_once("%>").context("unclosed directive")?;
                    let (kind, attrs) = directive
                        .trim()
                        .split_once(char::is_whitespace)
                        .context("missing directive attributes")?;
                    self.directive(kind, attributes(attrs)?)?;
                    return Ok(tail);
                }
                if let Some(body) = rest.strip_prefix("</jsp:") {
                    let (kind, tail) = split_tag(body).context("unclosed JSP end tag")?;
                    self.close_tag(&format!("jsp:{}", kind.trim_end()))?;
                    return Ok(tail);
                }
                if let Some(body) = rest.strip_prefix("<jsp:") {
                    let (tag, tail) = split_tag(body).context("unclosed JSP action")?;
                    let tag = tag.trim_end();
                    let (kind, attrs) = tag
                        .strip_suffix('/')
                        .unwrap_or(tag)
                        .split_once(char::is_whitespace)
                        .unwrap_or((tag.trim_end_matches('/'), ""));
                    let name = format!("jsp:{kind}");
                    self.open_action(
                        name.clone(),
                        kind,
                        ordered_attributes(attrs)?,
                        path,
                        line,
                        false,
                    )?;
                    if tag.ends_with('/') {
                        self.close_tag(&name)?;
                    } else if kind == "body" {
                        return self.custom_body(tail);
                    }
                    return Ok(tail);
                }
                if let Some((prefix, body)) = self.tag(rest) {
                    return self.library_tag(prefix, body, rest.starts_with("</"), path, line);
                }
                if let Some(body) = rest.strip_prefix("<%") {
                    let (body, tail) = body
                        .split_once("%>")
                        .context("unclosed JSP scripting element")?;
                    let (kind, body) = if let Some(text) = body.strip_prefix('!') {
                        ("declaration", text)
                    } else if let Some(text) = body.strip_prefix('=') {
                        ("expression", text)
                    } else {
                        ("scriptlet", body)
                    };
                    self.validation.script(kind, path, line);
                    self.script(kind, &body.replace("%\\>", "%>"))?;
                    return Ok(tail);
                }
                let end = rest
                    .match_indices('<')
                    .find(|(at, _)| {
                        rest[*at..].starts_with("<%")
                            || rest[*at..].starts_with("<jsp:")
                            || rest[*at..].starts_with("</jsp:")
                            || self.tag(&rest[*at..]).is_some()
                    })
                    .map_or(rest.len(), |(at, _)| at);
                self.text(&rest[..end], &mut line, self.strict_namespaces)?;
                Ok(&rest[end..])
            })()
            .with_context(|| format!("{path}:{line}"))?;
            rest = parsed;
            line += original[..original.len() - rest.len()]
                .matches('\n')
                .count();
        }
        Ok(())
    }

    fn taglib(&mut self, attrs: BTreeMap<&str, &str>) -> Result<()> {
        let prefix = *attrs.get("prefix").context("missing taglib prefix")?;
        let uri = attrs.get("uri");
        ensure!(
            attrs.len() == 2
                && super::super::java_identifier(prefix)
                && !matches!(
                    prefix,
                    "jsp" | "jspx" | "java" | "javax" | "jakarta" | "servlet" | "sun" | "sunw"
                ),
            "invalid taglib prefix or attributes"
        );
        let library = if let Some(uri) = uri {
            self.library(uri)?
                .with_context(|| format!("unsupported taglib URI {uri}"))?
        } else if let Some(dir) = attrs.get("tagdir") {
            self.directory(dir)?
        } else {
            bail!("missing taglib URI")
        };
        if let Some(uri) = uri {
            self.validation.import(uri, library);
        } else if let Some(dir) = attrs.get("tagdir") {
            self.validation.import(&format!("urn:jsptagdir:{dir}"), library);
        }
        ensure!(
            self.libraries
                .insert(prefix.into(), library)
                .is_none_or(|old| old == library),
            "conflicting taglib prefix {prefix}"
        );
        Ok(())
    }

    fn tag<'s>(&self, source: &'s str) -> Option<(&'s str, &'s str)> {
        if self.libraries.is_empty() {
            return None;
        }
        let name = source
            .strip_prefix("</")
            .or_else(|| source.strip_prefix('<'))?;
        let end = name.find([':', '<', '>', ' ', '\t', '\r', '\n'])?;
        let prefix = &name[..end];
        let rest = name[end..].strip_prefix(':')?;
        self.libraries
            .contains_key(prefix)
            .then_some((prefix, rest))
    }

    fn expression(&self, text: &str) -> Result<Value> {
        if self.el_provider {
            self.provider_used.set(true);
            return Ok(Value::Provider(format!("${{{text}}}")));
        }
        self.argument(text, 0)
    }

    fn argument(&self, text: &str, depth: usize) -> Result<Value> {
        ensure!(depth < 64, "JSTL function nesting limit exceeded");
        let expr = text.trim();
        ensure!(!expr.is_empty(), "missing EL operand");
        if let Some(value) = self.parameter(expr) {
            return Ok(value);
        }
        if let Some(value) = self.assignment(expr, depth)? {
            return Ok(value);
        }
        if let Some(value) = self.stored_lambda(expr, depth)? {
            return Ok(value);
        }
        let operand = |s: &str| -> Result<Box<Value>> { self.argument(s, depth + 1).map(Box::new) };
        // Parse both branches for diagnostics but never emit the unreachable
        // branch of a constant condition. Leave runtime coercions intact.
        let select = |test: Box<Value>, yes: Box<Value>, no: Box<Value>| match *test {
            Value::Boolean(true) => *yes,
            Value::Boolean(false) | Value::Null => *no,
            Value::Literal(ref s) if s.eq_ignore_ascii_case("true") => *yes,
            Value::Literal(_) => *no,
            _ => Value::Select(test, yes, no),
        };
        let suffix = match self.split_operator(expr)? {
            Some(Split::Select(test, yes, no)) => {
                return Ok(select(operand(test)?, operand(yes)?, operand(no)?));
            }
            Some(Split::Binary(left, op, right)) => {
                if let Operator::Math(op) = op {
                    return Ok(op.binary(*operand(left)?, *operand(right)?));
                }
                if let Operator::Compare(comparison) = op {
                    return Ok(comparison.binary(operand(left)?, operand(right)?));
                }
                let test = operand(left)?;
                let rhs = Box::new(Value::Truth(operand(right)?, false));
                return Ok(if op == Operator::And {
                    select(test, rhs, Box::new(Value::Boolean(false)))
                } else {
                    select(test, Box::new(Value::Boolean(true)), rhs)
                });
            }
            Some(Split::Suffix(base, key)) => Some((base, key)),
            None => None,
        };
        if let Some(call) = self.lambda_call(expr, depth)? {
            return Ok(call);
        }
        if let Some(inner) = expr.strip_prefix('(').and_then(|s| s.strip_suffix(')')) {
            return self.argument(inner, depth + 1);
        }
        let unary = |word: &str| {
            expr.strip_prefix(word)
                .filter(|s| s.starts_with(char::is_whitespace) || s.starts_with(['(', '[', '{']))
        };
        if let Some(arg) = expr.strip_prefix('-')
            && expr.parse::<i64>().is_err()
        {
            return Ok(match *operand(arg)? {
                Value::Integer(n) => Value::Integer(n.wrapping_neg()),
                Value::Double(n) => Value::Double(-n),
                Value::Null => Value::Integer(0),
                value => Value::Negate(Box::new(value)),
            });
        }
        if let Some(arg) = expr.strip_prefix('!').or_else(|| unary("not")) {
            return Ok(match *operand(arg)? {
                Value::Boolean(b) => Value::Boolean(!b),
                Value::Null => Value::Boolean(true),
                Value::Literal(text) => Value::Boolean(!text.eq_ignore_ascii_case("true")),
                Value::Empty { value, negate } => Value::Empty {
                    value,
                    negate: !negate,
                },
                value => Value::Truth(Box::new(value), true),
            });
        }
        if let Some(arg) = unary("empty") {
            return Ok(match *operand(arg)? {
                Value::Null => Value::Boolean(true),
                Value::Boolean(_) | Value::Integer(_) | Value::Double(_) => Value::Boolean(false),
                Value::Literal(text) => Value::Boolean(text.is_empty()),
                Value::Collection(literal) => match literal.constant_len() {
                    Some(len) => Value::Boolean(len == 0),
                    None => Value::Empty {
                        value: Box::new(Value::Collection(literal)),
                        negate: false,
                    },
                },
                value => Value::Empty {
                    value: Box::new(value),
                    negate: false,
                },
            });
        }
        if let Some((base, suffix)) = suffix
            && expr.parse::<f64>().is_err()
        {
            let base = base.trim_end();
            let key = if let Some(key) = suffix.strip_prefix('.') {
                let key = key.trim_start();
                ensure!(
                    super::super::java_identifier(key),
                    "unsupported EL property {key}"
                );
                Value::Literal(key.to_owned())
            } else {
                let key = suffix
                    .strip_prefix('[')
                    .and_then(|s| s.strip_suffix(']'))
                    .context("invalid EL index")?;
                *operand(key)?
            };
            if let Some(parameter) = self.parameter(base) {
                return Ok(match key {
                    Value::Literal(name) if name.parse::<i32>().is_err() => {
                        Value::ScopedMember(Box::new(parameter), name)
                    }
                    other => Value::Index(Box::new(parameter), Box::new(other)),
                });
            }
            if let Value::Literal(name) = &key
                && let Some(value) = Value::servlet_property(base, name)?
            {
                return Ok(value);
            }
            return Ok(match base {
                "param" => Value::Parameter(Box::new(key)),
                "paramValues" => Value::ParameterValues(Box::new(key)),
                "cookie" => Value::Cookie(Box::new(key)),
                "header" => Value::Header(Box::new(key)),
                "headerValues" => Value::HeaderValues(Box::new(key)),
                "requestScope" => Value::Attribute(Box::new(key)),
                "applicationScope" => Value::ApplicationAttribute(Box::new(key)),
                "sessionScope" => Value::SessionAttribute(Box::new(key)),
                "initParam" => Value::InitParameter(Box::new(key)),
                "pageScope" => {
                    if matches!(&key,Value::Literal(name) if name.starts_with("jakarta.servlet.jsp.jsp"))
                    {
                        self.page_map.set(true);
                    } else if !matches!(key, Value::Literal(_)) {
                        self.dynamic_page.set(true);
                    }
                    Value::PageAttribute(Box::new(key))
                }
                _ => {
                    let base = self.argument(base, depth + 1)?;
                    if let Value::Collection(literal) = base {
                        return Ok(literal.indexed(key));
                    }
                    match key {
                        Value::Literal(name) if name.parse::<i32>().is_err() => match base {
                            Value::Lookup(root) => Value::Member(root, name),
                            _ => Value::ScopedMember(Box::new(base), name),
                        },
                        key => Value::Index(Box::new(base), Box::new(key)),
                    }
                }
            });
        }
        if let Some(body) = expr.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            return self.collection(body, true, depth + 1);
        }
        if let Some(body) = expr.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
            return self.collection(body, false, depth + 1);
        }
        if let Some((prefix, call)) = expr.split_once(':')
            && let Some(lib @ (Library::Functions | Library::Custom(_))) =
                self.libraries.get(prefix)
        {
            let (name, body) = call
                .strip_suffix(')')
                .and_then(|s| s.split_once('('))
                .context("invalid JSTL function call")?;
            let fields = self.fields(body, false)?;
            if *lib == Library::Functions {
                ensure!(fields.len() <= 3, "too many JSTL function arguments");
            }
            let args = fields
                .into_iter()
                .map(|(_, arg)| self.argument(arg, depth + 1))
                .collect::<Result<Vec<_>>>()?;
            if let Library::Custom(id) = lib {
                return self.catalog.call(*id, name.trim_end(), args);
            }
            return Value::function(prefix, name.trim_end(), args);
        }
        if expr == "pageContext" {
            // Fixed pageContext getters have already been lowered. A saved
            // context or a computed key can also expose the error properties.
            self.error_context.set(true);
            self.page_map.set(true);
            return Ok(Value::PageContext);
        }
        if expr == "pageScope" {
            self.page_map.set(true);
            return Ok(Value::PageMap);
        }
        expression(expr)
    }

    fn attribute(&self, text: &str) -> Result<Value> {
        if self.ignore_el || !text.contains("${") {
            return Ok(Value::Literal(text.into()));
        }
        // Only an expression occupying the entire attribute retains its
        // Java type. Even a null next to another expression forces string
        // conversion, including when all other fragments fold to empty.
        let mut rest = text;
        let mut parts = vec![];
        let mut pending = String::new();
        while let Some((before, tail)) = rest.split_once("${") {
            if let Some(escaped) = before.strip_suffix('\\') {
                pending.push_str(escaped);
                pending.push_str("${");
                rest = tail;
                continue;
            }
            let (expr, after) =
                split_expression(tail).context("unclosed EL expression in attribute")?;
            let value = self.expression(expr)?;
            if before.is_empty() && after.is_empty() && rest.len() == text.len() {
                return Ok(value);
            }
            pending.push_str(before);
            match value {
                Value::Literal(text) => pending.push_str(&text),
                Value::Integer(n) => pending.push_str(&n.to_string()),
                Value::Boolean(b) => pending.push_str(if b { "true" } else { "false" }),
                Value::Null => (),
                other => {
                    if !pending.is_empty() {
                        parts.push(Value::Literal(std::mem::take(&mut pending)));
                    }
                    parts.push(other);
                }
            }
            rest = after;
        }
        pending.push_str(rest);
        if parts.is_empty() {
            return Ok(Value::Literal(pending));
        }
        if !pending.is_empty() {
            parts.push(Value::Literal(pending));
        }
        Ok(Value::Composite(parts))
    }

    fn library_tag<'s>(
        &mut self,
        prefix: &str,
        body: &'s str,
        closing: bool,
        path: &str,
        line: usize,
    ) -> Result<&'s str> {
        let (tag, rest) = split_tag(body).context("unclosed JSTL action")?;
        let tag = tag.trim_end();
        let (kind, attrs) = tag
            .strip_suffix('/')
            .unwrap_or(tag)
            .split_once(char::is_whitespace)
            .unwrap_or((tag.trim_end_matches('/'), ""));
        let name = format!("{prefix}:{kind}");
        ensure!(
            self.libraries[prefix] != Library::Functions,
            "unsupported JSTL action {name}"
        );
        if closing {
            ensure!(
                attrs.is_empty() && !tag.ends_with('/'),
                "invalid closing tag {name}"
            );
            self.close_tag(&name)?;
            return Ok(rest);
        }
        let ordered = ordered_attributes(attrs)?;
        self.validation.attributes(ordered.values().copied(), false, path, line);
        self.open_tag(
            self.libraries[prefix],
            name.clone(),
            kind,
            ordered,
            false,
            path,
            line,
        )?;
        if tag.ends_with('/') {
            self.close_tag(&name)?;
        } else {
            return self.custom_body(rest);
        }
        Ok(rest)
    }

    // JSP.1 TagDependentBody. Only the matching end tag delimits the
    // text. In particular, don't parse includes, comments, EL or Java.
    fn custom_body<'s>(&mut self, rest: &'s str) -> Result<&'s str> {
        let Some(explicit) = conditional::Open::raw_body(&self.open) else {
            return Ok(rest);
        };
        if !explicit {
            let start = rest.trim_start_matches([' ', '\t', '\r', '\n']);
            if ["<jsp:attribute", "<jsp:body"].iter().any(|prefix| {
                start.strip_prefix(*prefix).is_some_and(|tail| {
                    tail.starts_with(['>', '/']) || tail.starts_with(char::is_whitespace)
                })
            }) {
                return Ok(start);
            }
        }
        let tag = &self.open.last().unwrap().tag;
        for (offset, tail) in rest.match_indices("</") {
            if let Some(end) = rest[offset + tail.len()..].strip_prefix(tag.as_str())
                && end.trim_start_matches([' ', '\t', '\r', '\n']).starts_with('>')
            {
                self.literal(&rest[..offset]);
                return Ok(&rest[offset..]);
            }
        }
        bail!("unclosed tagdependent body {tag}")
    }

    fn nullable_attribute(&self, text: &str) -> Result<Option<Value>> {
        Ok(match self.attribute(text)? {
            Value::Null => None,
            value => Some(value),
        })
    }

    fn directive(&mut self, kind: &str, attrs: BTreeMap<&str, &str>) -> Result<()> {
        if kind == "taglib" {
            return self.taglib(attrs);
        }
        if kind == "include" {
            ensure!(attrs.len() == 1, "invalid include directive");
            return self.include(attrs.get("file").context("missing include file")?, false);
        }
        if matches!(kind, "page" | "tag")
            && let Some(&name) = attrs.get("pageEncoding")
            && let Some(actual) = self.source_encoding
        {
            self.check_encoding(actual, name)?;
        }
        let mut attrs = attrs;
        if matches!(kind, "page" | "tag")
            && let Some(value) = attrs.remove("errorOnELNotFound")
        {
            let flag = value.parse::<bool>().context("invalid errorOnELNotFound")?;
            ensure!(
                self.error_on_el_not_found.is_none_or(|old| old == flag),
                "conflicting errorOnELNotFound"
            );
            self.error_on_el_not_found = Some(flag);
        }
        if self.tag_file.is_some() {
            return self.file_directive(kind, attrs);
        }
        ensure!(kind == "page", "unsupported JSP directive {kind}");
        for (name, value) in attrs {
            match name {
                "buffer" => {
                    let size = buffer_size(value)?;
                    ensure!(
                        self.buffer.is_none_or(|old| old == size),
                        "conflicting JSP buffer"
                    );
                    self.buffer = Some(size);
                }
                "autoFlush" => {
                    let flag = value.parse::<bool>().context("invalid autoFlush")?;
                    ensure!(
                        self.auto_flush.is_none_or(|old| old == flag),
                        "conflicting autoFlush"
                    );
                    self.auto_flush = Some(flag);
                }
                "errorPage" => {
                    ensure!(
                        !value.is_empty() && !value.contains("${"),
                        "expected static errorPage"
                    );
                    ensure!(
                        self.error_page.as_deref().is_none_or(|old| old == value),
                        "conflicting errorPage"
                    );
                    self.error_page = Some(value.into());
                }
                "isErrorPage" => {
                    let flag = value.parse::<bool>().context("invalid isErrorPage")?;
                    ensure!(
                        self.is_error_page.is_none_or(|old| old == flag),
                        "conflicting isErrorPage"
                    );
                    self.is_error_page = Some(flag);
                }
                "info" => {
                    ensure!(
                        self.info.as_deref().is_none_or(|old| old == value),
                        "conflicting page info"
                    );
                    self.info = Some(value.into());
                }
                "language" if value == "java" => {}
                "import" => {
                    for name in value.split(',').map(str::trim) {
                        ensure!(
                            name.trim_end_matches(".*")
                                .split('.')
                                .all(super::super::java_identifier),
                            "invalid JSP import {name}"
                        );
                        self.scripts.imports.push(name.into());
                    }
                }
                "session" => self.session = value.parse()?,
                "contentType" => self.content_type = Some(value.into()),
                "pageEncoding" => {}
                "isELIgnored" => self.ignore_el = value.parse()?,
                "deferredSyntaxAllowedAsLiteral" => self.deferred_literal = value.parse()?,
                "trimDirectiveWhitespaces" => self.trim = value.parse()?,
                _ => bail!("unsupported page attribute {name}"),
            }
        }
        Ok(())
    }

    // Static includes and constant EL can share a writer call. Never
    // coalesce across a dispatch or a request-dependent expression.
    fn literal(&mut self, text: &str) {
        // Repeated includes should still share constant-pool entries.
        // Leave long source literals intact for the classfile writer.
        const MERGE_LIMIT: usize = 512;
        if let Some(Part::Text(previous)) = self.parts.last_mut()
            && previous.len() + text.len() <= MERGE_LIMIT
        {
            previous.push_str(text);
        } else if !text.is_empty() {
            self.parts.push(Part::Text(text.into()));
        }
    }

    fn write_expression(&mut self, value: Value) {
        if let Some(text) = value.rendered_constant() {
            self.literal(&text);
        } else {
            self.parts.push(Part::Expression(value));
        }
    }

    fn text(&mut self, text: &str, line: &mut usize, strict: bool) -> Result<()> {
        if self.trim && text.trim().is_empty() {
            return Ok(());
        }
        self.template(text, line, Self::literal, strict)
    }

    fn template(
        &mut self,
        mut text: &str,
        line: &mut usize,
        emit: fn(&mut Self, &str),
        strict: bool,
    ) -> Result<()> {
        let source = text;
        // Check only classic template spans. Expressions, JSP comments,
        // scriptlets and tagdependent bodies are not markup.
        let write = |page: &mut Self, span: &str, offset: usize, line: &mut usize| -> Result<()> {
            if strict && let Some((pos, prefix)) = unknown_prefix(span) {
                *line += source[..offset + pos].matches('\n').count();
                bail!("undeclared JSP namespace {prefix}");
            }
            emit(page, span);
            Ok(())
        };
        while !self.ignore_el {
            // Scan only template text. A quoted "#{" inside an immediate
            // expression belongs to the EL parser.
            let immediate = text.find("${");
            let prefix = &text[..immediate.unwrap_or(text.len())];
            if !self.deferred_literal && let Some((before, tail)) = prefix.split_once("#{") {
                let Some(literal) = before.strip_suffix('\\') else {
                    *line += source[..source.len() - text.len() + before.len()].matches('\n').count();
                    bail!("deferred expression in JSP template text");
                };
                write(self, literal, source.len() - text.len(), line)?;
                self.literal("#{");
                text = &text[prefix.len() - tail.len()..];
                continue;
            }
            let Some(offset) = immediate else { break };
            let tail = &text[offset + 2..];
            if let Some(literal) = prefix.strip_suffix('\\') {
                write(self, literal, source.len() - text.len(), line)?;
                self.literal("${");
                text = tail;
                continue;
            }
            write(self, prefix, source.len() - text.len(), line)?;
            let (value, rest) = split_expression(tail)
                .context("unclosed EL expression")
                .and_then(|(expr, rest)| Ok((self.expression(expr)?, rest)))
                .inspect_err(|_| {
                    *line += source[..source.len() - tail.len()].matches('\n').count();
                })?;
            match value {
                Value::Literal(text) => self.literal(&text),
                Value::Integer(n) => self.literal(&n.to_string()),
                Value::Boolean(b) => self.literal(if b { "true" } else { "false" }),
                Value::Null => (),
                other => self.write_expression(other),
            }
            text = rest;
        }
        write(self, text, source.len() - text.len(), line)?;
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Operator {
    Or,
    And,
    Compare(Comparison),
    Math(Arithmetic),
}

impl Operator {
    fn precedence(self) -> u8 {
        match self {
            Self::Or => 1,
            Self::And => 2,
            Self::Compare(Comparison::Equal | Comparison::Unequal) => 3,
            Self::Compare(_) => 4,
            Self::Math(Arithmetic::Concat) => 5,
            Self::Math(Arithmetic::Add | Arithmetic::Subtract) => 6,
            Self::Math(_) => 7,
        }
    }
}

enum Split<'a> {
    Binary(&'a str, Operator, &'a str),
    Suffix(&'a str, &'a str),
    Select(&'a str, &'a str, &'a str),
}

// Find the lowest-precedence operator outside literals, keys and calls.
// Match conditional separators right-associatively, skipping taglib prefixes.
impl Page<'_> {
    fn split_operator<'s>(&self, text: &'s str) -> Result<Option<Split<'s>>> {
        use Comparison::*;
        use Operator::*;
        let mut quote = None;
        let mut nesting = 0usize;
        let mut chars = text.char_indices();
        let mut binary: Option<(&str, Operator, &str)> = None;
        let mut operand_start = 0;
        let mut suffix = None;
        let mut question = None;
        let mut nested = 0;
        while let Some((i, ch)) = chars.next() {
            if let Some(q) = quote {
                if ch == '\\' {
                    chars.next();
                } else if q == ch {
                    quote = None;
                }
                continue;
            }
            match ch {
                '\'' | '"' => quote = Some(ch),
                '[' if nesting == 0 && i != 0 => {
                    suffix = Some(i);
                    nesting += 1;
                }
                '.' if nesting == 0
                    && !text[i + 1..].starts_with(|c: char| c.is_ascii_digit())
                    && i != 0 =>
                {
                    suffix = Some(i);
                }
                '(' | '[' | '{' => nesting += 1,
                ')' | ']' | '}' => {
                    nesting = nesting.checked_sub(1).context("unbalanced EL expression")?
                }
                _ if nesting != 0 => (),
                '?' => {
                    if question.is_some() {
                        nested += 1;
                    } else {
                        question = Some(i);
                    }
                }
                ':' if question.is_some() => {
                    if self.function_colon(text, i) {
                        continue;
                    }
                    if nested == 0 {
                        let start = question.unwrap();
                        return Ok(Some(Split::Select(
                            &text[..start],
                            &text[start + 1..i],
                            &text[i + 1..],
                        )));
                    }
                    nested -= 1;
                }
                _ if question.is_none() => {
                    let (left, rest) = text.split_at(i);
                    if i < operand_start {
                        continue;
                    }
                    if matches!(ch, '+' | '-') {
                        let part = text[operand_start..i].trim_start();
                        // Signs on a unary operand or exponent do not split a sum.
                        if part.is_empty()
                            || matches!(part.trim_end(), "empty" | "not" | "!")
                            || (part
                                .strip_suffix(['e', 'E'])
                                .is_some_and(|n| n.parse::<f64>().is_ok())
                                && rest[1..].starts_with(|c: char| c.is_ascii_digit()))
                        {
                            if ch == '-' && part.is_empty() {
                                operand_start = i + 1;
                            }
                            continue;
                        }
                    }
                    let Some((token, op)) = [
                        ("+=", Math(Arithmetic::Concat)),
                        ("+", Math(Arithmetic::Add)),
                        ("-", Math(Arithmetic::Subtract)),
                        ("*", Math(Arithmetic::Multiply)),
                        ("/", Math(Arithmetic::Divide)),
                        ("%", Math(Arithmetic::Remainder)),
                        ("div", Math(Arithmetic::Divide)),
                        ("mod", Math(Arithmetic::Remainder)),
                        ("||", Or),
                        ("&&", And),
                        ("==", Compare(Equal)),
                        ("!=", Compare(Unequal)),
                        ("<=", Compare(LessEqual)),
                        (">=", Compare(GreaterEqual)),
                        ("<", Compare(Less)),
                        (">", Compare(Greater)),
                        ("or", Or),
                        ("and", And),
                        ("eq", Compare(Equal)),
                        ("ne", Compare(Unequal)),
                        ("le", Compare(LessEqual)),
                        ("ge", Compare(GreaterEqual)),
                        ("lt", Compare(Less)),
                        ("gt", Compare(Greater)),
                    ]
                    .into_iter()
                    .find(|(token, _)| {
                        rest.strip_prefix(token).is_some_and(|tail| {
                            !token.as_bytes()[0].is_ascii_alphabetic()
                                || ((left.ends_with(char::is_whitespace)
                                    || left.ends_with([')', ']', '}', '\'', '"']))
                                    && (tail.starts_with(char::is_whitespace)
                                        || tail.starts_with(['(', '[', '{', '\'', '"'])))
                        })
                    }) else {
                        continue;
                    };
                    let len = token.len();
                    operand_start = i + len;
                    if binary.is_none_or(|(_, prev, _)| op.precedence() <= prev.precedence()) {
                        binary = Some((left, op, &rest[len..]));
                    }
                }
                _ => (),
            }
        }
        ensure!(question.is_none(), "missing ':' in EL conditional");
        ensure!(nesting == 0, "unbalanced EL expression");
        Ok(binary
            .map(|(l, op, r)| Split::Binary(l, op, r))
            .or_else(|| suffix.map(|i| Split::Suffix(&text[..i], &text[i..]))))
    }
}

// Declared tags have already been separated by Page::parse. Match a
// qualified element name, not a URL or an attribute containing a colon.
fn unknown_prefix(text: &str) -> Option<(usize, &str)> {
    for (at, _) in text.match_indices('<') {
        let rest = &text[at + 1..];
        let name = rest.strip_prefix('/').unwrap_or(rest);
        let Some(end) = name.find(|c: char| c.is_whitespace() || matches!(c, '/' | '>' | '<')) else {
            continue;
        };
        let Some((prefix, local)) = name[..end].split_once(':') else { continue };
        let valid = |part: &str| {
            let mut chars = part.chars();
            chars.next().is_some_and(|ch| ch == '_' || ch.is_alphabetic())
                && chars.all(|ch| ch.is_alphanumeric() || matches!(ch, '_' | '-' | '.'))
        };
        if valid(prefix) && valid(local) {
            return Some((at, prefix));
        }
    }
    None
}

fn split_tag(text: &str) -> Option<(&str, &str)> {
    let mut quote = None;
    for (i, ch) in text.char_indices() {
        match quote {
            Some(end) if end == ch => quote = None,
            None if matches!(ch, '\'' | '"') => quote = Some(ch),
            None if ch == '>' => return Some((&text[..i], &text[i + 1..])),
            _ => {}
        }
    }
    None
}

// A closing brace inside a quoted EL literal or map key belongs to the
// string. Keep the common unquoted path allocation free.
fn split_expression(tail: &str) -> Option<(&str, &str)> {
    let mut braces = 0usize;
    let mut quote = None;
    let mut chars = tail.char_indices();
    while let Some((offset, ch)) = chars.next() {
        match quote {
            Some(_) if ch == '\\' => {
                chars.next()?;
            }
            Some(delimiter) if ch == delimiter => quote = None,
            None if matches!(ch, '\'' | '"') => quote = Some(ch),
            None if ch == '{' => braces += 1,
            None if ch == '}' && braces > 0 => braces -= 1,
            None if ch == '}' => return Some((&tail[..offset], &tail[offset + 1..])),
            _ => {}
        }
    }
    None
}

fn quoted(text: &str) -> Result<String> {
    let delimiter = text.chars().next().context("expected a quoted EL string")?;
    ensure!(
        matches!(delimiter, '\'' | '"'),
        "expected a quoted EL string"
    );
    let inner = text[1..]
        .strip_suffix(delimiter)
        .context("unclosed EL string")?;
    let mut result = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(mut ch) = chars.next() {
        ensure!(ch != delimiter, "unsupported EL string {text}");
        if ch == '\\' {
            ch = chars.next().context("incomplete EL escape")?;
            ensure!(ch == delimiter || ch == '\\', "invalid EL escape in {text}");
        }
        result.push(ch);
    }
    Ok(result)
}

fn attributes(text: &str) -> Result<BTreeMap<&str, &str>> {
    Ok(ordered_attributes(text)?.into_iter().collect())
}

fn ordered_attributes(mut text: &str) -> Result<indexmap::IndexMap<&str, &str>> {
    let mut result = indexmap::IndexMap::new();
    while !text.trim().is_empty() {
        let (name, value) = text
            .trim_start()
            .split_once('=')
            .context("expected attribute value")?;
        let value = value.trim_start();
        let quote = value.chars().next().context("missing attribute value")?;
        ensure!(matches!(quote, '\'' | '"'), "expected quoted attribute");
        let (value, tail) = value[1..].split_once(quote).context("unclosed attribute")?;
        ensure!(
            result.insert(name.trim(), value).is_none(),
            "duplicate attribute {name}"
        );
        text = tail;
    }
    Ok(result)
}

fn variable(attrs: &mut BTreeMap<&str, &str>) -> Result<(String, Option<Scope>)> {
    let key = attrs.remove("var").context("missing JSTL var")?;
    ensure!(
        !key.is_empty() && !key.contains("${") && !key.contains("#{"),
        "expected static JSTL var"
    );
    Ok((key.into(), scope(attrs.remove("scope"))?))
}

fn scope(name: Option<&str>) -> Result<Option<Scope>> {
    Ok(match name {
        None => None,
        Some("page") => Some(Scope::Page),
        Some("request") => Some(Scope::Request),
        Some("session") => Some(Scope::Session),
        Some("application") => Some(Scope::Application),
        Some(scope) => bail!("invalid JSTL scope {scope}"),
    })
}

fn expression(text: &str) -> Result<Value> {
    let expr = text.trim();
    match expr {
        "null" => return Ok(Value::Null),
        "true" | "false" => return Ok(Value::Boolean(expr == "true")),
        _ => {}
    }
    if expr.starts_with(['\'', '"']) {
        return quoted(expr).map(Value::Literal);
    }
    if let Ok(number) = expr.parse::<i64>()
        && !expr.starts_with('+')
    {
        return Ok(Value::Integer(number));
    }
    if expr.contains(['.', 'e', 'E'])
        && !expr.starts_with('+')
        && expr.bytes().any(|c| c.is_ascii_digit())
        && let Ok(n) = expr.parse::<f64>()
    {
        return Ok(Value::Double(n));
    }
    property(expr)
}

fn property(expr: &str) -> Result<Value> {
    match expr {
        "cookie" => return Ok(Value::Cookies),
        "requestScope" => return Ok(Value::RequestMap(RequestMap::Request)),
        "sessionScope" => return Ok(Value::RequestMap(RequestMap::Session)),
        "applicationScope" => return Ok(Value::RequestMap(RequestMap::Application)),
        "param" => return Ok(Value::RequestMap(RequestMap::Parameter)),
        "paramValues" => return Ok(Value::RequestMap(RequestMap::ParameterValues)),
        "initParam" => return Ok(Value::RequestMap(RequestMap::InitParameter)),
        "header" => return Ok(Value::RequestMap(RequestMap::Header)),
        "headerValues" => return Ok(Value::RequestMap(RequestMap::HeaderValues)),
        _ => {}
    }
    if super::super::java_identifier(expr) {
        ensure!(
            !matches!(expr, "pageScope" | "pageContext"),
            "unsupported EL implicit object {expr}"
        );
        return Ok(Value::Lookup(expr.into()));
    }
    bail!("unsupported EL expression {expr}")
}

// Resolve shadowing identically for JSP analysis and script compilation.
fn application_classes<R: Read + Seek>(
    archive: &BinaryArchive<R>,
) -> (std::collections::HashSet<String>, Vec<(usize, usize)>) {
    let mut classes = std::collections::HashSet::new();
    let mut entries = Vec::new();
    for unit in archive.class_unit_order() {
        for entry in 0..archive.units()[unit].entries.len() {
            let item = &archive.units()[unit].entries[entry];
            if !item.is_class() || item.name.starts_with("META-INF/") {
                continue;
            }
            let name = item.name.strip_suffix(".class").expect("class entry");
            if name.starts_with("java/")
                || crate::wasm::bytecode::declarations::runtime_class_exists(
                    archive.target_release(),
                    archive.opentelemetry,
                    name,
                )
                || !classes.insert(name.to_owned())
            {
                continue;
            }
            entries.push((unit, entry));
        }
    }
    (classes, entries)
}

// A single lazy scan per deployment, only for pages with bean properties.
fn bean_accessors<R: Read + Seek>(archive: &mut BinaryArchive<R>) -> Result<Beans> {
    use crate::java::classfile::ClassFile;
    let mut beans = Beans::default();
    let attribute = memchr::memmem::Finder::new(b"setAttribute");
    // Resolve the class path before inspecting return types. A factory
    // can refer to an interface in a later JAR. Read each class body once.
    let (classes, entries) = application_classes(archive);
    for (unit, entry) in entries {
        let bytes = archive.read_entry(unit, entry)?;
        if let Ok((class, _)) = ClassFile::read_model(&bytes)
            && class.version.major <= archive.target_release() + 44
            && archive.units()[unit].entries[entry]
                .name
                .strip_suffix(".class")
                == Some(class.name.as_str())
        {
            beans.add(class, attribute.find(&bytes).is_some(), &classes);
        }
    }
    beans.finish_fields();
    Ok(beans)
}
