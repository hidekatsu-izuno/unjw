//! Assemble a namespace-aware validation tree directly from SAX or StAX events.
use unjw_host_wasmtime::MutexExt;
use super::super::{
    string,
    validation::locations::{Ids, Span},
};
use super::*;
use unjw::wasm::archive_runtime::stax::*;

mod content;
mod handler;
struct Builder {
    events: handler::Events,
    sources: Option<super::super::validation::EventSources>,
    hints: HashMap<String, String>,
    tree: Tree,
    current: Id,
    mappings: Vec<(String, String)>,
    parent: Option<usize>,
    ids: Option<Ids>,
}

impl Builder {
    fn text(&mut self, value: Vec<u16>) {
        let t = &mut self.tree;
        let parent = self.current;
        if parent == 0 || value.is_empty() {
            return;
        }
        if let Some(last) = t.nodes[parent].last
            && let Kind::Characters(doc::XML_TEXT_NODE, text) = &mut t.nodes[last].kind
        {
            text.extend(value);
        } else {
            let id = t.add(Kind::Characters(doc::XML_TEXT_NODE, value));
            t.insert(parent, id, None);
        }
    }

    fn push(
        &mut self,
        kind: i32,
        prefix: String,
        local: String,
        uri: String,
        value: String,
    ) -> Option<()> {
        // Negative element and attribute codes carry SAX qName in the
        // prefix slot. A reader may omit it when namespaces are enabled.
        // namespace-prefixes may expose the mapping a second time as an
        // xmlns attribute. Its declaration is already queued by SAX.
        let sax_attr = kind == SAX_ATTRIBUTE;
        if kind == SAX_ATTRIBUTE
            && (prefix == "xmlns" || prefix.starts_with("xmlns:"))
            && let Some(&existing) = self.tree.nodes[self.current]
                .attributes()
                .iter()
                .find(|&&id| self.tree.attribute(id).name.qualified.as_ref() == prefix)
        {
            self.events.attributes.push(existing);
            return Some(());
        }
        let (kind, prefix, local) = match kind {
            SAX_START | SAX_END | SAX_ATTRIBUTE => {
                let qualified = if prefix.is_empty() { local } else { prefix };
                (-kind, String::new(), qualified)
            }
            _ => (kind, prefix, local),
        };
        let t = &mut self.tree;
        let parent = self.current;
        let name = || {
            let q = if prefix.is_empty() {
                local.clone()
            } else {
                format!("{prefix}:{local}")
            };
            Name::namespaced(q.into(), (!uri.is_empty()).then(|| Arc::from(uri.as_str())))
        };
        match kind {
            SAX_PREFIX_MAPPING => self.mappings.push((prefix, uri)),
            START_ELEMENT => {
                if parent == 0 && t.root(0).is_some() {
                    return None;
                }
                let id = t.add(Kind::Element(name(), Vec::new()));
                t.insert(parent, id, None);
                self.current = id;
                self.events.attributes.clear();
                for (prefix, uri) in std::mem::take(&mut self.mappings) {
                    self.push(13, prefix, String::new(), uri, String::new())?;
                }
            }
            END_ELEMENT => {
                let Kind::Element(open, _) = &t.nodes[parent].kind else {
                    return None;
                };
                if open.qualified != name().qualified {
                    return None;
                }
                self.current = t.nodes[parent].parent?;
            }
            10 | 13 if parent != 0 => {
                let (n, v) = if kind == 13 {
                    let q = if prefix.is_empty() {
                        "xmlns".into()
                    } else {
                        format!("xmlns:{prefix}").into()
                    };
                    (Name::namespaced(q, Some(Arc::from(XMLNS_NS))), uri)
                } else {
                    (name(), value)
                };
                let attr = Attribute::new(n, Some(v.encode_utf16().collect()), Some(parent));
                let id = t.add(Kind::Attribute(attr));
                t.insert_sorted(parent, id);
                if sax_attr {
                    self.events.attributes.push(id);
                }
            }
            CHARACTERS => self.text(value.encode_utf16().collect()),
            PROCESSING_INSTRUCTION => {
                let id = t.add(Kind::Instruction(
                    local.into(),
                    value.encode_utf16().collect(),
                ));
                t.insert(parent, id, None);
            }
            _ => return None,
        }
        Some(())
    }
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    handler::link(linker)?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlSchemaMark.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         closing: i32,
         line: i32,
         column: i32,
         public: Option<GuestArray>,
         system: Option<GuestArray>|
         -> Result<()> {
            let mut read = |a: Option<GuestArray>| a.map(|a| string(&mut caller, &a)).transpose();
            let pair = [read(public)?, read(system)?];
            let mut slot = data::<Mutex<Option<Builder>>, _>(&caller, &handle)?
                .lock_unpoisoned();
            let Some(builder) = slot.as_mut() else {
                return Ok(());
            };
            if builder.ids.as_deref() != Some(&pair) {
                builder.ids = Some(Arc::new(pair));
            }
            let ids = builder.ids.as_ref().unwrap().clone();
            let spans = &mut builder.tree.schema_locations;
            if closing == 0 {
                let parent = builder.parent.replace(spans.len());
                spans.push(Span::reader((line, column), ids, parent));
            } else if let Some(index) = builder.parent {
                builder.parent = spans[index].finish((line, column), ids);
            }
            Ok(())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlSchemaText.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         chars: GuestArray,
         offset: i32,
         len: i32|
         -> Result<i32> {
            let value = super::super::char_range(&mut caller, &chars, offset, len)?;
            let mut slot = data::<Mutex<Option<Builder>>, _>(&caller, &handle)?
                .lock_unpoisoned();
            let Some(builder) = slot.as_mut() else {
                return Ok(0);
            };
            builder.text(value);
            Ok(1)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlSchemaEvent.name(),
        |mut caller: Caller<'_, T>,
         handle: Option<Handle>,
         kind: i32,
         prefix: Option<GuestArray>,
         local: Option<GuestArray>,
         uri: Option<GuestArray>,
         value: Option<GuestArray>|
         -> Result<Option<Handle>> {
            if kind == START_DOCUMENT {
                let builder = Builder {
                    events: Default::default(),
                    sources: None,
                    hints: HashMap::new(),
                    tree: Tree::new(),
                    current: 0,
                    mappings: Vec::new(),
                    parent: None,
                    ids: None,
                };
                return Ok(Some(ExternRef::new(
                    &mut caller,
                    Mutex::new(Some(builder)),
                )?));
            }
            let Some(handle) = handle else {
                return Ok(None);
            };
            let mut text = |a: Option<GuestArray>| -> Result<String> {
                a.map(|a| string(&mut caller, &a))
                    .transpose()
                    .map(Option::unwrap_or_default)
            };
            let (prefix, local, uri, value) =
                (text(prefix)?, text(local)?, text(uri)?, text(value)?);
            let mut slot = data::<Mutex<Option<Builder>>, _>(&caller, &handle)?
                .lock_unpoisoned();
            if kind == END_DOCUMENT {
                let Some(builder) = slot.take() else {
                    return Ok(None);
                };
                drop(slot);
                if builder.current != 0 || builder.tree.root(0).is_none() {
                    return Ok(None);
                }
                let node = Node::Xml(Xml::document(builder.tree));
                return Ok(Some(ExternRef::new(&mut caller, unjw_host_wasmtime::document(node))?));
            }
            Ok(slot
                .as_mut()
                .and_then(|b| b.push(kind, prefix, local, uri, value))
                .map(|_| handle))
        },
    )?;
    Ok(())
}

// Only the root start tag has been received when a dynamic handler
// requests the initial grammar. Release the builder before guest callbacks.
pub(in super::super) fn root_snapshot<T>(
    caller: &Caller<'_, T>,
    source: &Handle,
) -> Result<Option<Xml>> {
    let slot = data::<Mutex<Option<Builder>>, _>(caller, source)?
        .lock_unpoisoned();
    let Some(b) = slot.as_ref() else {
        return Ok(None);
    };
    let mut t = Tree::new();
    let root = t.copy_subtree_from(&b.tree, b.current);
    t.insert(0, root, None);
    Ok(Some(Xml::document(t)))
}

// Transfer the builder only when a previously unseen namespace needs
// resolution. No tree lock is held while the application supplies an LSInput.
pub(in super::super) fn next_schema<T>(
    caller: &Caller<'_, T>,
    sink: &Handle,
    grammar: &super::super::validation::Grammar,
) -> Result<
    Option<(
        super::super::validation::EventSources,
        Option<String>,
        Option<String>,
    )>,
> {
    let mut slot = data::<Mutex<Option<Builder>>, _>(caller, sink)?
        .lock_unpoisoned();
    let Some(b) = slot.as_mut() else {
        return Ok(None);
    };
    let Some(sources) = b.sources.as_ref() else {
        return Ok(None);
    };
    let Some((ns, uri)) = b.tree.event_hint(
        b.current,
        grammar,
        sources.namespaces(),
        &mut b.hints,
        !sources.expand,
    ) else {
        return Ok(None);
    };
    Ok(b.sources.take().map(|s| (s, ns, uri)))
}
pub(in super::super) fn save_sources<T>(
    caller: &Caller<'_, T>,
    sink: &Handle,
    sources: super::super::validation::EventSources,
) -> Result<()> {
    let mut slot = data::<Mutex<Option<Builder>>, _>(caller, sink)?
        .lock_unpoisoned();
    if let Some(b) = slot.as_mut() {
        if b.tree.nodes[b.current].parent == Some(0) {
            b.tree.collect_hints(b.current, &mut b.hints);
        }
        b.sources = Some(sources);
    }
    Ok(())
}
