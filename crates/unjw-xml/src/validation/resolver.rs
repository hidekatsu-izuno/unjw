//! Compile grammars supplied through the guest. The guest resolves each request
//! outside the host call so application code may throw or re-enter JAXP.
use unjw_host_wasmtime::MutexExt;
use super::*;
use std::collections::{HashMap, HashSet};

const XSD: &str = "http://www.w3.org/2001/XMLSchema";

struct Request {
    include: bool,
    namespace: Option<String>,
    location: Option<String>,
    base: Option<String>,
}

// The Schema owns definitions keyed by the expanded instance hint, not by
// the LSInput URI (which is the base for imports). A Validator also retains
// its latest lookup across reset. Never hold a lock over a guest callback.
type HintKey = (String, Option<String>);
#[derive(Clone)]
enum Definition {
    Closed(Arc<Grammar>),
    // Child bindings vary by document. Retain just the root source, never
    // the assembled grammar containing another document's children.
    Open(Arc<Vec<u8>>, Option<String>),
}

#[derive(Default)]
pub(super) struct Pool {
    initial: Option<Arc<Grammar>>,
    definitions: Arc<Mutex<HashMap<HintKey, Definition>>>,
    last: Mutex<Option<HintKey>>,
}

impl Pool {
    fn get(&self, ns: &str) -> Option<Arc<Grammar>> {
        if let Some(schema) = &self.initial
            && schema
                .elements_ns
                .keys()
                .any(|name| name.namespace_uri.as_ref() == ns)
        {
            return Some(schema.clone());
        }
        let last = self.last.lock_unpoisoned().clone()?;
        if last.0 != ns {
            return None;
        }
        match self.definitions.lock_unpoisoned().get(&last)? {
            Definition::Closed(schema) => Some(schema.clone()),
            Definition::Open(..) => None,
        }
    }

    pub(super) fn existing(&self, xml: &dom::Xml) -> Option<Arc<Grammar>> {
        let (ns, _) = xml.schema_hint()?;
        self.get(ns.as_deref().unwrap_or_default())
    }
}

struct Instance {
    xml: dom::Xml,
    base: Option<String>,
    expand: bool,
    wildcard: bool,
    optional_child: Option<usize>,
    ignored: HashSet<usize>,
}

// Retain the source builder only while a dynamic SAX document with
// open content is being parsed. A child binding belongs to that document.
pub(in super::super) struct EventSources {
    sources: Sources,
    seen: HashSet<(String, String)>,
    pub(in super::super) expand: bool,
}
impl EventSources {
    pub(in super::super) fn namespaces(&self) -> &HashSet<String> {
        &self.sources.namespaces
    }
}

#[derive(Default)]
struct Compilation {
    event_child: Option<(bool, Arc<Grammar>, usize)>,
    pool: Option<Arc<Pool>>,
    cached: Option<Arc<Grammar>>,
    root_key: Option<HintKey>,
    open_root: Option<Definition>,
    instance: Option<Instance>,
    compiled: Option<Schema>,
    sources: Sources,
    seen: HashSet<(String, String)>,
    requests: Vec<Request>,
}

fn system_id(base: Option<&str>, location: &str) -> String {
    let mut expanded = resolve(base, location);
    if base.is_some_and(|s| s.starts_with("file:/") && !s.starts_with("file://"))
        && expanded.starts_with("file:///")
        && !location.starts_with("file:")
    {
        expanded.replace_range(5..7, "");
    }
    expanded
}

fn resolve(base: Option<&str>, location: &str) -> String {
    if url::Url::parse(location).is_ok() {
        return location.to_owned();
    }
    external::resolve(base, location)
        .map(|uri| uri.to_string())
        .unwrap_or_else(|| location.to_owned())
}

// Keep the literal system ID for callbacks, but compare equivalent URL
// spellings (e.g. file:/ and file:///) when following recursive includes.
fn key(namespace: &str, uri: &str) -> (String, String) {
    let uri = url::Url::parse(uri)
        .map(String::from)
        .unwrap_or_else(|_| uri.to_owned());
    (namespace.to_owned(), uri)
}

// Java 8 still asks for grammars under a skip wildcard. Later versions
// skip those callbacks as well as the validation itself.
fn has_open_content(root: &fastxml::XmlRoNode, java8: bool) -> bool {
    let mut nodes = vec![root.clone()];
    while let Some(node) = nodes.pop() {
        if node.get_namespace_uri().as_deref() != Some(XSD) {
            continue;
        }
        let name = node.get_name();
        match name.as_str() {
            "annotation" => continue,
            "any" if java8 || node.get_attribute("processContents").as_deref() != Some("skip") => {
                return true;
            }
            "element" if node.get_attribute("ref").is_none() => {
                if let Some(ty) = node.get_attribute("type") {
                    if ty.rsplit(':').next() == Some("anyType") {
                        return true;
                    }
                } else if !node.get_child_nodes().iter().any(|n| {
                    n.is_element() && matches!(n.get_name().as_str(), "simpleType" | "complexType")
                }) {
                    return true;
                }
            }
            _ => {}
        }
        nodes.extend(
            node.get_child_nodes()
                .into_iter()
                .filter(|n| n.is_element()),
        );
    }
    false
}

// XSD's default type accepts mixed content with lax element and attribute
// wildcards. Use one named definition for untyped local and global elements, including
// the validator's flattened child lookup.
fn install_any_type(schema: &mut Schema) {
    use fastxml::schema::types::{
        ComplexType, ContentModelType, FlattenedChildren, NsName, ProcessContents, TypeDef,
        WildcardConstraint, WildcardNamespace,
    };
    use fastxml::schema::types::{ContentModel, ElementDef};
    fn locals(ty: &mut TypeDef) -> &mut [ElementDef] {
        let TypeDef::Complex(complex) = ty else {
            return &mut [];
        };
        match &mut complex.content {
            ContentModel::Sequence(v)
            | ContentModel::Choice(v)
            | ContentModel::All(v)
            | ContentModel::ComplexExtension { elements: v, .. } => v,
            _ => &mut [],
        }
    }
    let key = NsName::new(XSD, "anyType");
    let mut used = false;
    // Visit anonymous types iteratively. Named references are already covered
    // by the types table, including recursive declarations.
    let mut pending: Vec<_> = schema
        .elements_ns
        .values_mut()
        .chain(schema.types_ns.values_mut().flat_map(locals))
        .collect();
    while let Some(element) = pending.pop() {
        if element.inline_type.is_none() && element.type_ref.is_none() && element.ref_ns.is_none() {
            element.type_ns = Some(key.clone());
        }
        used |= element.type_ns.as_ref() == Some(&key);
        if let Some(ty) = &mut element.inline_type {
            pending.extend(locals(ty));
        }
    }
    if !used {
        return;
    }
    let wildcard = WildcardConstraint {
        namespace: WildcardNamespace::Any,
        process_contents: ProcessContents::Lax,
        min_occurs: 0,
        max_occurs: None,
        target_namespace: None,
    };
    let mut ty = ComplexType::new("anyType");
    ty.mixed = true;
    ty.wildcard = Some(wildcard.clone());
    ty.attr_wildcard = Some(wildcard.clone());
    let mut children = FlattenedChildren::with_content_model(ContentModelType::Sequence);
    children.wildcard = Some(wildcard);
    schema.types_ns.insert(key.clone(), TypeDef::Complex(ty));
    schema
        .ns_type_children_cache
        .insert(key, Arc::new(children));
}

impl Compilation {
    fn add(&mut self, mut bytes: Vec<u8>, mut id: Option<String>, nested: bool) -> Option<()> {
        let tree = fastxml::Parser::from_reader(bytes.as_slice())
            .parse()
            .ok()?;
        let root = tree.get_root_element_ro().ok()?;
        if root.get_name() != "schema" || root.get_namespace_uri().as_deref() != Some(XSD) {
            return None;
        }
        if let Some(instance) = &mut self.instance {
            instance.optional_child = None;
            self.compiled = None;
            instance.wildcard |= has_open_content(&root, !instance.expand);
            if instance.wildcard && self.sources.namespaces.is_empty() && self.open_root.is_none() {
                self.open_root = Some(Definition::Open(Arc::new(bytes.clone()), id.clone()));
            }
        }
        let mut namespace = root.get_attribute("targetNamespace");
        let mut include = false;
        if nested {
            let request = self.requests.pop()?;
            include = request.include;
            // A chameleon include acquires the enclosing namespace. Modify
            // only this private schema copy, never a caller's source DOM.
            if include
                && namespace.is_none()
                && let Some(ns) = &request.namespace
            {
                tree.get_root_element()
                    .ok()?
                    .set_attribute("targetNamespace", ns);
                bytes = fastxml::Printer::from(&tree).to_string().ok()?.into_bytes();
                namespace = Some(ns.clone());
            }
            if request.namespace != namespace {
                return None;
            }
            if let Some(location) = &request.location {
                let requested = resolve(request.base.as_deref(), location);
                self.seen
                    .insert(key(namespace.as_deref().unwrap_or_default(), &requested));
            }
            id = id
                .or(request.location)
                .map(|s| resolve(request.base.as_deref(), &s));
        }
        let ns = namespace.as_deref().unwrap_or_default();
        if !include && !self.sources.namespaces.insert(ns.to_owned()) {
            return Some(());
        }
        if let Some(uri) = &id {
            self.seen.insert(key(ns, uri));
        }
        if memchr::memmem::find(&bytes, b"enumeration").is_some() {
            self.sources.facets.collect(&root, ns);
        }
        for child in root.get_child_nodes().into_iter().rev() {
            if !child.is_element() || child.get_namespace_uri().as_deref() != Some(XSD) {
                continue;
            }
            let include = match child.get_name().as_str() {
                "include" | "redefine" => true,
                "import" => false,
                _ => continue,
            };
            let location = child.get_attribute("schemaLocation");
            if include && location.is_none() {
                return None;
            }
            let target = if include {
                namespace.clone()
            } else {
                child.get_attribute("namespace")
            };
            if !include && target == namespace {
                return None;
            }
            self.requests.push(Request {
                include,
                namespace: target,
                location,
                base: id.clone(),
            });
        }
        let uri =
            id.unwrap_or_else(|| format!("urn:unjw:source:{}", self.sources.namespaces.len()));
        self.sources.builder = std::mem::take(&mut self.sources.builder).add(uri, bytes);
        Some(())
    }

    fn child_request(&mut self) -> Option<Request> {
        let instance = self.instance.as_mut().filter(|i| i.wildcard)?;
        // Resolve all imports before inspecting the compiled particle.
        // Retain the builder only until the last child namespace is known.
        if self.compiled.is_none() {
            let mut schema = self.sources.builder.clone().resolve().ok()?;
            install_any_type(&mut schema);
            self.compiled = Some(schema);
        }
        let schema = self.compiled.as_ref()?;
        let (id, (namespace, location), optional) = instance.xml.child_hint(
            schema,
            &self.sources.namespaces,
            &instance.ignored,
            !instance.expand,
        )?;
        instance.optional_child = optional.then_some(id);
        let location = if instance.expand {
            location.map(|s| system_id(instance.base.as_deref(), &s))
        } else {
            location
        };
        Some(Request {
            include: false,
            namespace,
            location,
            base: instance.base.clone(),
        })
    }

    fn pending(&mut self) -> bool {
        while let Some(req) = self.requests.last() {
            let ns = req.namespace.as_deref().unwrap_or_default();
            let known = if req.include {
                req.location.as_deref().is_some_and(|s| {
                    self.seen
                        .contains(&key(ns, &resolve(req.base.as_deref(), s)))
                })
            } else {
                self.sources.namespaces.contains(ns)
            };
            if !known {
                return true;
            }
            self.requests.pop();
        }
        if let Some(req) = self.child_request() {
            self.requests.push(req);
            return true;
        }
        false
    }
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::XmlSchemaSystemId.name(),
        |mut caller: Caller<'_, T>, base: GuestArray, system: GuestArray| {
            let base = string(&mut caller, &base)?;
            let location = string(&mut caller, &system)?;
            let expanded = system_id(Some(&base), &location);
            char_array(&mut caller, &system, expanded.encode_utf16())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlSchemaStage.name(),
        |mut caller: Caller<'_, T>,
         state: Option<Handle>,
         source: Option<Handle>,
         id: Option<GuestArray>,
         op: i32|
         -> Result<(Option<Handle>, i32)> {
            // Operations 3–5 are the dynamic counterparts of loading
            // an explicit schema source and creating a compilation.
            if op == 6 {
                let value = state.context("missing schema")?;
                let seed = value.data(&caller)?.context("missing schema object")?;
                let pool = if let Some(pool) = seed.downcast_ref::<Arc<Pool>>() {
                    Pool {
                        initial: pool.initial.clone(),
                        definitions: pool.definitions.clone(),
                        last: Mutex::new(pool.last.lock_unpoisoned().clone()),
                    }
                } else {
                    Pool {
                        initial: Some(data::<Arc<Grammar>, _>(&caller, &value)?.clone()),
                        ..Pool::default()
                    }
                };
                return Ok((Some(ExternRef::new(&mut caller, Arc::new(pool))?), 0));
            }
            if op == 4 {
                return Ok((
                    Some(ExternRef::new(&mut caller, Arc::new(Pool::default()))?),
                    0,
                ));
            }
            if op == 8 {
                let state = state.context("missing active grammar")?;
                let sink = source.context("missing SAX event sink")?;
                let grammar = data::<Arc<Grammar>, _>(&caller, &state)?.clone();
                let Some((saved, namespace, location)) =
                    dom::schema_event::next_schema(&caller, &sink, &grammar)?
                else {
                    return Ok((Some(state), 0));
                };
                let base = id.map(|a| string(&mut caller, &a)).transpose()?;
                let location = if saved.expand {
                    location.map(|s| system_id(base.as_deref(), &s))
                } else {
                    location
                };
                let batch = Compilation {
                    event_child: Some((saved.expand, grammar, saved.sources.namespaces.len())),
                    sources: saved.sources,
                    seen: saved.seen,
                    requests: vec![Request {
                        include: false,
                        namespace,
                        location,
                        base,
                    }],
                    ..Compilation::default()
                };
                return Ok((Some(ExternRef::new(&mut caller, Mutex::new(batch))?), 1));
            }
            if matches!(op, 3 | 5) {
                let pool =
                    data::<Arc<Pool>, _>(&caller, &state.context("missing schema pool")?)?.clone();
                let base = id.map(|a| string(&mut caller, &a)).transpose()?;
                let handle = source.as_ref().context("missing validation input")?;
                let snapshot;
                let xml = match unjw_host_wasmtime::document_ref::<Node, _>(&caller, &handle)? {
                    Some(Node::Xml(xml)) => xml,
                    Some(_) => return Ok((None, 0)),
                    None => {
                        snapshot = dom::schema_event::root_snapshot(&caller, handle)?;
                        let Some(xml) = snapshot.as_ref() else {
                            return Ok((None, 0));
                        };
                        xml
                    }
                };
                let Some((namespace, location)) = xml.schema_hint() else {
                    return Ok((None, 0));
                };
                // OpenJDK 8 exposes literal instance hints. Later releases
                // resolve them against the document URI before the callback.
                let location = if op == 5 {
                    location.map(|s| system_id(base.as_deref(), &s))
                } else {
                    location
                };
                let instance = Instance {
                    xml: xml.clone(),
                    base: base.clone(),
                    expand: op == 5,
                    wildcard: false,
                    optional_child: None,
                    ignored: HashSet::new(),
                };
                let req = Request {
                    include: false,
                    namespace,
                    location,
                    base,
                };
                let cached = pool.get(req.namespace.as_deref().unwrap_or_default());
                let pending = cached.is_none();
                if pending {
                    *pool.last.lock_unpoisoned() = None;
                }
                let root_key = Some((
                    req.namespace.clone().unwrap_or_default(),
                    req.location
                        .as_deref()
                        .map(|uri| resolve(req.base.as_deref(), uri)),
                ));
                let mut batch = Compilation {
                    pool: Some(pool),
                    root_key,
                    instance: Some(instance),
                    cached,
                    ..Compilation::default()
                };
                if pending {
                    batch.requests.push(req);
                }
                return Ok((
                    Some(ExternRef::new(&mut caller, Mutex::new(batch))?),
                    i32::from(pending),
                ));
            }
            // An unchanged SAX child already has a compiled grammar.
            if op == 2
                && source.is_some()
                && let Some(handle) = state.as_ref()
                && handle
                    .data(&caller)?
                    .is_some_and(|v| v.is::<Arc<Grammar>>())
            {
                return Ok((state, 0));
            }
            let mut batch = if let Some(state) = state {
                std::mem::take(
                    &mut *data::<Mutex<Compilation>, _>(&caller, &state)?
                        .lock_unpoisoned(),
                )
            } else {
                Compilation::default()
            };
            if op == 2 {
                // An unresolved child keeps the previous bindings. The
                // element step handles strict vs lax wildcard diagnostics.
                if let (Some(sink), Some((expand, grammar, original))) =
                    (source.as_ref(), batch.event_child.as_ref())
                    && batch.requests.len() == 1
                    && !batch.requests[0].include
                    && !batch
                        .sources
                        .namespaces
                        .contains(batch.requests[0].namespace.as_deref().unwrap_or_default())
                    && batch.sources.namespaces.len() == *original
                {
                    dom::schema_event::save_sources(
                        &caller,
                        sink,
                        EventSources {
                            sources: batch.sources,
                            seen: batch.seen,
                            expand: *expand,
                        },
                    )?;
                    return Ok((Some(ExternRef::new(&mut caller, grammar.clone())?), 0));
                }
                // Do not publish a partially resolved schema on a null LSInput.
                if !batch.requests.is_empty() && !batch.sources.namespaces.is_empty() {
                    return Ok((None, 0));
                }
                if let Some(cached) = batch.cached {
                    return Ok((Some(ExternRef::new(&mut caller, cached)?), 0));
                }
                let stream = source.as_ref().and_then(|sink| {
                    let expand = batch.event_child.as_ref().map(|v| v.0).or_else(|| {
                        batch
                            .instance
                            .as_ref()
                            .filter(|i| i.wildcard)
                            .map(|i| i.expand)
                    })?;
                    Some((sink, expand))
                });
                let schema = if let Some((sink, expand)) = stream {
                    let Some(mut schema) = batch
                        .compiled
                        .take()
                        .or_else(|| batch.sources.builder.clone().resolve().ok())
                    else {
                        return Ok((None, 0));
                    };
                    if batch.event_child.is_some() {
                        install_any_type(&mut schema);
                    }
                    let Some(grammar) = batch.sources.facets.clone().finish(schema) else {
                        return Ok((None, 0));
                    };
                    dom::schema_event::save_sources(
                        &caller,
                        sink,
                        EventSources {
                            sources: std::mem::take(&mut batch.sources),
                            seen: batch.seen,
                            expand,
                        },
                    )?;
                    grammar
                } else if batch.sources.namespaces.is_empty() {
                    Grammar::builtin()
                } else if let Some(schema) = batch
                    .compiled
                    .or_else(|| batch.sources.builder.resolve().ok())
                {
                    let Some(grammar) = batch.sources.facets.finish(schema) else {
                        return Ok((None, 0));
                    };
                    grammar
                } else {
                    return Ok((None, 0));
                };
                let schema = Arc::new(schema);
                if let (Some(pool), Some(key)) = (batch.pool, batch.root_key)
                    && (stream.is_some() || !batch.sources.namespaces.is_empty())
                {
                    if let Some(root) = batch.open_root {
                        pool.definitions
                            .lock_unpoisoned()
                            .entry(key)
                            .or_insert(root);
                    } else if !batch.instance.is_some_and(|i| i.wildcard) {
                        pool.definitions
                            .lock_unpoisoned()
                            .entry(key.clone())
                            .or_insert_with(|| Definition::Closed(schema.clone()));
                        *pool.last.lock_unpoisoned() = Some(key);
                    }
                }
                return Ok((Some(ExternRef::new(&mut caller, schema)?), 0));
            }
            if op == 7 {
                // A null LSInput is recoverable for lax content. Ignore only
                // this element, since a later sibling may supply a location.
                if let Some(instance) = batch.instance.as_mut()
                    && let Some(id) = instance.optional_child.take()
                {
                    instance.ignored.insert(id);
                    batch.requests.pop();
                } else {
                    return Ok((Some(ExternRef::new(&mut caller, Mutex::new(batch))?), 0));
                }
            } else {
                let id = id.map(|a| string(&mut caller, &a)).transpose()?;
                let Some(source) = source else {
                    return Ok((None, 0));
                };
                // The resolver still observes the initial request of a fresh
                // validator. Once it supplies an input, reuse a prior definition.
                let previous = if batch.sources.namespaces.is_empty() {
                    batch
                        .pool
                        .as_ref()
                        .zip(batch.root_key.as_ref())
                        .and_then(|(pool, key)| {
                            pool.definitions
                                .lock_unpoisoned()
                                .get(key)
                                .cloned()
                        })
                } else {
                    None
                };
                let added = match previous {
                    Some(Definition::Closed(schema)) => {
                        batch.cached = Some(schema);
                        batch.requests.clear();
                        if let Some(pool) = &batch.pool {
                            *pool.last.lock_unpoisoned() = batch.root_key.clone();
                        }
                        Some(())
                    }
                    Some(Definition::Open(bytes, base)) => {
                        batch.open_root = Some(Definition::Open(bytes.clone(), base.clone()));
                        batch.add((*bytes).clone(), base, true)
                    }
                    None => {
                        input(&caller, &source)?.and_then(|bytes| batch.add(bytes, id, op == 1))
                    }
                };
                if added.is_none() {
                    return Ok((None, 0));
                }
            }
            let pending = batch.pending();
            Ok((
                Some(ExternRef::new(&mut caller, Mutex::new(batch))?),
                i32::from(pending),
            ))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlSchemaRequest.name(),
        |mut caller: Caller<'_, T>, state: Handle, field: i32, template: GuestArray| {
            // Field 3 uses the effective policy as the output array template.
            // Never hold a compilation lock while accessing guest memory.
            let policy = (field == 3).then(|| string(&mut caller, &template)).transpose()?;
            let text = {
                let batch = data::<Mutex<Compilation>, _>(&caller, &state)?
                    .lock_unpoisoned();
                let req = batch.requests.last().context("missing schema request")?;
                match field {
                    0 => req.namespace.clone(),
                    1 => req.location.clone(),
                    3 => req.location.as_deref().map(|href| {
                        let target = system_id(req.base.as_deref(), href);
                        let remote_jar = target.split_once(':').is_some_and(|(scheme, inner)| {
                            scheme.eq_ignore_ascii_case("jar")
                                && !inner.split_once(':').is_some_and(|(p, _)| p.eq_ignore_ascii_case("file"))
                        });
                        if !remote_jar && external::allowed(policy.as_deref().unwrap_or(""), &target) {
                            target
                        } else {
                            String::new()
                        }
                    }),
                    _ => req.base.clone(),
                }
            };
            text.map(|s| char_array(&mut caller, &template, s.encode_utf16()))
                .transpose()
        },
    )?;
    Ok(())
}
