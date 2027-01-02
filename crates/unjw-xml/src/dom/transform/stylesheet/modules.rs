//! Load referenced modules through guest JAXP and URL handlers. The host
//! only computes logical URIs and flattens the resolved declarations.
use super::*;
use unjw_host_wasmtime::MutexExt;

struct Request {
    id: Id,
    href: String,
    base: Option<String>,
    absolute: String,
    ancestors: Vec<String>,
}

struct Modules {
    base: Option<String>,
    tree: Tree,
    root: Id,
    pending: Vec<Request>,
    loaded: HashMap<Id, Id>,
    bases: HashMap<Id, String>,
    policy: String,
}

use crate::external::{allowed, resolve};

impl Request {
    fn field(&self, op: i32, policy: &str) -> Option<String> {
        match op {
            0 => Some(self.href.clone()),
            1 => self.base.clone(),
            2 if allowed(policy, &self.absolute) => Some(self.absolute.clone()),
            _ => None,
        }
    }
}

fn root(at: &Location, tree: &Tree) -> Option<Id> {
    if matches!(tree.nodes[at.id].kind, Kind::Document) {
        tree.root(at.id)
    } else {
        Some(at.id)
    }
}

impl Modules {
    fn prepare(source: &Xml, base: Option<String>, policy: String) -> Option<Self> {
        source.with_tree(|at, tree| {
            let id = root(at, tree)?;
            if !children(tree, id)
                .any(|n| matches!(instruction(tree, n), Some("include" | "import")))
            {
                return None;
            }
            let mut copy = Tree::new();
            let root = copy.copy_subtree_from(tree, id);
            let mut modules = Self {
                base: base.clone(),
                tree: copy,
                root,
                policy,
                loaded: HashMap::new(),
                bases: HashMap::new(),
                pending: Vec::new(),
            };
            let base = base.or_else(|| tree.metadata.uri.clone());
            modules.scan(root, base.clone(), base.into_iter().collect())?;
            Some(modules)
        })
    }

    fn scan(&mut self, id: Id, base: Option<String>, ancestors: Vec<String>) -> Option<()> {
        if ancestors.len() > 64
            || !matches!(
                instruction(&self.tree, id),
                Some("stylesheet" | "transform")
            )
            || attr(&self.tree, id, "version")? != "1.0"
            || !valid_exclusions(&self.tree, id)
        {
            return None;
        }
        let mut requests = Vec::new();
        let mut import_allowed = true;
        for child in children(&self.tree, id) {
            let kind = instruction(&self.tree, child);
            if kind != Some("import") {
                import_allowed = false;
            }
            if !matches!(kind, Some("include" | "import")) {
                continue;
            }
            if (kind == Some("import") && !import_allowed)
                || children(&self.tree, child).next().is_some()
            {
                return None;
            }
            let href = attr(&self.tree, child, "href")?;
            let absolute = resolve(base.as_deref(), &href)?;
            if ancestors.contains(&absolute) {
                return None;
            }
            requests.push(Request {
                id: child,
                href,
                base: base.clone(),
                absolute,
                ancestors: ancestors.clone(),
            });
        }
        self.pending.extend(requests.into_iter().rev());
        Some(())
    }

    fn supply(&mut self, source: &Xml, base: Option<String>) -> Option<()> {
        let request = self.pending.pop()?;
        let child = source
            .with_tree(|at, tree| Some(self.tree.copy_subtree_from(tree, root(at, tree)?)))?;
        let mut ancestors = request.ancestors;
        let base = base.unwrap_or(request.absolute);
        if ancestors.contains(&base) {
            return None;
        }
        ancestors.push(base.clone());
        self.bases.insert(child, base.clone());
        self.loaded.insert(request.id, child);
        self.scan(child, Some(base), ancestors)
    }

    // Includes splice into the current group. Each imported group has lower
    // precedence than its importer and higher precedence than earlier imports.
    fn collect(
        &self,
        id: Id,
        group: &mut Vec<Id>,
        out: &mut Vec<(Id, usize)>,
        starts: &mut Vec<usize>,
    ) -> Option<()> {
        for child in children(&self.tree, id) {
            match instruction(&self.tree, child) {
                Some("include") => self.collect(*self.loaded.get(&child)?, group, out, starts)?,
                Some("import") => self.group(*self.loaded.get(&child)?, out, starts)?,
                _ => group.push(child),
            }
        }
        Some(())
    }

    fn group(&self, id: Id, out: &mut Vec<(Id, usize)>, starts: &mut Vec<usize>) -> Option<()> {
        let first = starts.len();
        let mut group = Vec::new();
        self.collect(id, &mut group, out, starts)?;
        // Postorder gives each group a contiguous interval of imported
        // ranks. apply-imports must not search earlier sibling modules.
        let rank = starts.len();
        starts.push(first);
        out.extend(group.into_iter().map(|id| (id, rank)));
        Some(())
    }

    fn compile(&self) -> Option<Sheet> {
        let mut declarations = Vec::new();
        let mut starts = Vec::new();
        self.group(self.root, &mut declarations, &mut starts)?;
        let mut sheet = Sheet::compile_tree(&self.tree, self.root, &declarations)?;
        sheet.import_starts = starts;
        sheet.module_bases.clone_from(&self.bases);
        sheet.base.clone_from(&self.base);
        sheet.policy.clone_from(&self.policy);
        Some(sheet)
    }
}

// Only processing instructions in the prolog apply. Use the XML parser
// for quoted pseudo-attributes and entity references, without fetching the href.
fn associated(source: &Xml, base: Option<&str>, filters: [Option<String>; 3]) -> Option<String> {
    source.with_tree(|at, tree| {
        let mut selected = None;
        for id in tree.children(at.id) {
            let kind = &tree.nodes[id].kind;
            if matches!(kind, Kind::Element(..)) {
                break;
            }
            let Kind::Instruction(target, data) = kind else {
                continue;
            };
            if &**target != "xml-stylesheet" {
                continue;
            }
            let text = String::from_utf16_lossy(data);
            let Some(attrs) = parse_characters(&format!("<pi {text}/>"), true) else {
                continue;
            };
            let href = attrs.with_tree(|at, tree| {
                let id = tree.root(at.id)?;
                if !matches!(
                    attr(tree, id, "type").as_deref(),
                    Some("text/xsl" | "text/xml" | "application/xml+xslt")
                ) {
                    return None;
                }
                for (key, expected) in ["media", "title", "charset"].into_iter().zip(&filters) {
                    if expected.is_some() && &attr(tree, id, key) != expected {
                        return None;
                    }
                }
                attr(tree, id, "href")
            });
            if let Some(href) = href {
                selected = resolve(base.or(tree.metadata.uri.as_deref()), &href);
            }
        }
        selected
    })
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    services: crate::DomServices<T>,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::XmlAssociatedStylesheet.name(),
        |mut caller: Caller<'_, T>,
         source: Handle,
         base: Option<GuestArray>,
         media: Option<GuestArray>,
         title: Option<GuestArray>,
         charset: Option<GuestArray>,
         template: GuestArray| {
            let mut read = |s: Option<GuestArray>| s.map(|v| string(&mut caller, &v)).transpose();
            let base = read(base)?;
            let filters = [read(media)?, read(title)?, read(charset)?];
            let text = associated(xml(&caller, &source)?, base.as_deref(), filters);
            text.map(|s| char_array(&mut caller, &template, s.encode_utf16()))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlStylesheetPrepare.name(),
        |mut caller: Caller<'_, T>,
         source: Handle,
         base: Option<GuestArray>,
         policy: Option<GuestArray>| {
            let base = base.map(|s| string(&mut caller, &s)).transpose()?;
            let policy = policy
                .map(|s| string(&mut caller, &s))
                .transpose()?
                .unwrap_or_else(|| "all".into());
            let input = xml(&caller, &source)?;
            if let Some(modules) = Modules::prepare(input, base.clone(), policy.clone()) {
                return Ok::<_, wasmtime::Error>((
                    None,
                    Some(ExternRef::new(&mut caller, Mutex::new(modules))?),
                ));
            }
            let sheet = Sheet::compile(input).map(|mut sheet| {
                sheet.base = base;
                sheet.policy = policy;
                Instance::new(Arc::new(sheet))
            });
            Ok((
                sheet.map(|s| ExternRef::new(&mut caller, s)).transpose()?,
                None,
            ))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlStylesheetRequest.name(),
        |mut caller: Caller<'_, T>, handle: Handle, op: i32, template: GuestArray| {
            let text = if let Some(cache) =
                unjw_host_wasmtime::host_ref_opt::<Mutex<Documents>, _>(&caller, &handle)?
            {
                let docs = cache.lock_unpoisoned();
                docs.pending
                    .borrow()
                    .front()
                    .and_then(|r| r.field(op, &docs.policy))
            } else {
                let modules = data::<Mutex<Modules>, _>(&caller, &handle)?.lock_unpoisoned();
                modules
                    .pending
                    .last()
                    .and_then(|r| r.field(op, &modules.policy))
            };
            text.map(|s| char_array(&mut caller, &template, s.encode_utf16()))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlStylesheetSupply.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         source: Handle,
         base: Option<GuestArray>|
         -> Result<i32> {
            let base = base.map(|s| string(&mut caller, &s)).transpose()?;
            if let Some(cache) =
                unjw_host_wasmtime::host_ref_opt::<Mutex<Documents>, _>(&caller, &handle)?
            {
                let mut docs = cache.lock_unpoisoned();
                return Ok(i32::from(
                    docs.supply(xml(&caller, &source)?, base).is_some(),
                ));
            }
            let mut modules = data::<Mutex<Modules>, _>(&caller, &handle)?.lock_unpoisoned();
            Ok(i32::from(
                modules.supply(xml(&caller, &source)?, base).is_some(),
            ))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlStylesheetFinish.name(),
        |mut caller: Caller<'_, T>, handle: Handle| {
            let sheet = data::<Mutex<Modules>, _>(&caller, &handle)?
                .lock_unpoisoned()
                .compile();
            sheet
                .map(|sheet| ExternRef::new(&mut caller, Instance::new(Arc::new(sheet))))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlStylesheetEvaluate.name(),
        move |mut caller: Caller<'_, T>,
              handle: Handle,
              source: Handle,
              locale: wasmtime::Rooted<wasmtime::StructRef>,
              release: i32,
              cache: Option<Handle>|
              -> Result<(Option<Handle>, Option<Handle>, i32)> {
            let parts = (services.decimal_locale)(&mut caller, &locale)?;
            let (result, documents, status) = {
                let instance = data::<Instance, _>(&caller, &handle)?;
                let mut state = instance.state.lock_unpoisoned();
                // A first access yields to Java for URIResolver and stream I/O.
                // Retry against the same input and restore counters before
                // replaying any instructions already executed.
                if let Some(cache) = &cache {
                    let mut docs = data::<Mutex<Documents>, _>(&caller, cache)?.lock_unpoisoned();
                    // One document(node-set) can request several resources. Let
                    // Java resolve them in order before replaying the stylesheet.
                    if !docs.pending.get_mut().is_empty() {
                        return Ok((None, Some(*cache), tr::OK));
                    }
                    state.documents = std::mem::take(&mut *docs);
                }
                let counters = state.counters;
                let result = instance.sheet.apply_localized(
                    xml(&caller, &source)?,
                    &instance.parameters.lock_unpoisoned(),
                    &sort::Locale {
                        release,
                        parts,
                        collator: services.collator,
                    },
                    &mut state,
                );
                let mut documents = std::mem::take(&mut state.documents);
                if !documents.pending.get_mut().is_empty() {
                    state.counters = counters;
                    documents.policy.clone_from(&instance.sheet.policy);
                    (None, Some(documents), tr::OK)
                } else {
                    (result, None, documents.error.get())
                }
            };
            let cache = if let Some(docs) = documents {
                if let Some(cache) = cache {
                    *data::<Mutex<Documents>, _>(&caller, &cache)?.lock_unpoisoned() = docs;
                    Some(cache)
                } else {
                    Some(ExternRef::new(&mut caller, Mutex::new(docs))?)
                }
            } else {
                None
            };
            Ok((
                result
                    .map(|xml| {
                        ExternRef::new(&mut caller, unjw_host_wasmtime::document(Node::Xml(xml)))
                    })
                    .transpose()?,
                cache,
                status,
            ))
        },
    )?;
    Ok(())
}

#[derive(Default)]
pub(super) struct Documents {
    pub error: std::cell::Cell<i32>,
    pub input_uri: Option<String>,
    pending: std::cell::RefCell<std::collections::VecDeque<Request>>,
    policy: String,
    loaded: HashMap<String, Snapshot>,
}

pub(super) struct Snapshot {
    pub order: usize,
    pub uri: String,
    pub doc: fastxml::XmlDocument,
    pub tree: Tree,
    pub ids: HashMap<usize, Id>,
}

impl Documents {
    pub(super) fn load(
        &self,
        hrefs: impl ExactSizeIterator<Item = String>,
        base: Option<String>,
    ) -> Option<Vec<XmlNode>> {
        let mut roots = Vec::new();
        let mut pending = self.pending.borrow_mut();
        let multiple = hrefs.len() > 1;
        let mut seen = std::collections::HashSet::new();
        for href in hrefs {
            let absolute = resolve(base.as_deref(), &href)?;
            if let Some(snapshot) = self.loaded.get(&absolute) {
                roots.push(snapshot.doc.document_node());
            } else if !multiple || seen.insert(absolute.clone()) {
                pending.push_back(Request {
                    id: 0,
                    href,
                    base: base.clone(),
                    absolute,
                    ancestors: vec![],
                });
            }
        }
        if !pending.is_empty() {
            return None;
        }
        if multiple {
            self.unique(&mut roots);
        }
        Some(roots)
    }

    fn supply(&mut self, xml: &Xml, base: Option<String>) -> Option<()> {
        let request = self.pending.get_mut().pop_front()?;
        let mut tree = Tree::new();
        xml.with_tree(|at, source| {
            let id = tree.copy_subtree_from(source, root(at, source)?);
            tree.insert(0, id, None);
            Some(())
        })?;
        let (doc, mut ids, _, _) = xpath::snapshot_at(0, &tree, None)?;
        xpath::index_attributes(&mut ids, &tree, &XPathEvaluator::new(&doc), &doc)?;
        let order = self.loaded.len() + 1;
        let uri = base.unwrap_or_else(|| request.absolute.clone());
        self.loaded.insert(
            request.absolute,
            Snapshot {
                tree,
                ids,
                doc,
                order,
                uri,
            },
        );
        Some(())
    }

    pub(super) fn snapshots(&self) -> impl Iterator<Item = &Snapshot> {
        self.loaded.values()
    }

    pub(super) fn base(&self, node: &XmlNode) -> Option<String> {
        self.owner(node)
            .map(|s| s.uri.clone())
            .or_else(|| self.input_uri.clone())
    }

    pub(super) fn order(&self, node: &XmlNode) -> usize {
        self.owner(node).map_or(0, |s| s.order)
    }

    pub(super) fn unique(&self, nodes: &mut Vec<XmlNode>) {
        if self.loaded.is_empty() {
            nodes.sort_unstable_by_key(XmlNode::id);
        } else {
            nodes.sort_by_cached_key(|node| (self.order(node), node.id()));
        }
        nodes.dedup();
    }

    pub(super) fn owner(&self, node: &XmlNode) -> Option<&Snapshot> {
        self.loaded
            .values()
            .find(|s| s.doc.get_node(node.id()).as_ref() == Some(node))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_node_set_queues_each_missing_uri_once_in_input_order() {
        let mut docs = Documents::default();
        let hrefs = ["b.xml", "./b.xml", "a.xml"].into_iter().map(str::to_owned);
        assert!(
            docs.load(hrefs, Some("file:/lib/input.xml".into()))
                .is_none()
        );
        let queue = docs.pending.get_mut();
        assert_eq!(queue.len(), 2);
        assert_eq!(queue[0].href, "b.xml");
        assert_eq!(queue[1].href, "a.xml");
    }

    #[test]
    fn protocol_policy_uses_the_actual_transport() {
        assert!(allowed("http, FiLE", "jar:file:/s.jar!/a.xsl"));
        assert!(allowed("file", "jrt:/java.base/a"));
        assert!(!allowed("jar:file", "jar:file:/s.jar!/a.xsl"));
        assert!(!allowed("all, file", "https://example.invalid/a"));
        assert!(!allowed("file", "jar:https://example.invalid/s.jar!/a"));
        assert!(!allowed("", "relative.xsl"));
        assert!(allowed("ALL", "relative.xsl"));
    }
}
