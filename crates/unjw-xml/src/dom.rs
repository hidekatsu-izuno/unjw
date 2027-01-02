//! XML DOM backed by fastxml parsing and a mutable document arena.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, Weak},
};
use unjw_host_wasmtime::MutexExt;
use wasmtime::error::Context as _;

use fastxml::{Parser, event::XmlEvent};
use unjw_host_abi::{self as abi, Import, document as doc};
use wasmtime::{Caller, ExternRef, Linker, Result, ensure};

use super::{GuestArray, Handle, Node, char_array, data, units};

mod adopt;
mod attributes;
mod copy;
pub(super) mod dtd;
mod parser_names;
pub(super) use dtd::{Defaults, Expansion, SaxResolver};
mod iterator;
mod ls_filter;
mod ls_stream;
mod navigation;
mod range;
mod schema;
pub(super) mod schema_event;
mod transform;
mod xpath;
use attributes::Attribute;

pub type Id = usize;
type DomResult<T> = std::result::Result<T, i32>;

pub const XML_NS: &str = "http://www.w3.org/XML/1998/namespace";
pub const XMLNS_NS: &str = "http://www.w3.org/2000/xmlns/";

#[derive(Clone)]
pub struct Xml {
    location: Arc<Mutex<Location>>,
}

#[derive(Clone)]
pub struct Location {
    pub tree: Arc<Mutex<Tree>>,
    pub id: Id,
}

pub(super) struct List {
    root: Xml,
    selector: Selector,
    cached: Mutex<Option<CachedItems>>,
}

struct CachedItems {
    tree: Weak<Mutex<Tree>>,
    revision: u64,
    nodes: Vec<Id>,
}

enum Selector {
    Snapshot(Vec<Xml>),
    Children,
    Tag(String),
    Namespace(Option<String>, String),
}

pub struct Tree {
    schema_locations: Vec<super::validation::locations::Span>,
    nodes: Vec<Entry>,
    copy_views: HashMap<Id, Weak<Mutex<Location>>>,
    has_copy_handlers: bool,
    copy_owners: HashMap<Id, i32>,
    free: Vec<Id>,
    revision: u64,
    metadata: transform::Metadata,
    iterators: Vec<Weak<Mutex<iterator::Cursor>>>,
    // Open ancestors at the first parse error, consumed by the LS cursor.
    ls_incomplete: Box<[Id]>,
}

pub struct Entry {
    // A live handle owns the arena through its location. The slot keeps a
    // weak reference so that unreferenced documents can be collected.
    handle: Weak<Mutex<Location>>,
    schema_type: Option<Arc<schema::Info>>,
    copy_handler: bool,
    ignorable_space: bool,
    pub kind: Kind,
    pub parent: Option<Id>,
    pub previous: Option<Id>,
    pub next: Option<Id>,
    pub first: Option<Id>,
    pub last: Option<Id>,
    count: usize,
}

pub enum Kind {
    Vacant,
    Document,
    Element(Name, Vec<Id>),
    Attribute(Attribute),
    Characters(i32, Vec<u16>),
    Instruction(Arc<str>, Vec<u16>),
    Fragment,
    Dtd(Box<dtd::Declaration>),
}

#[derive(Clone)]
pub struct Name {
    pub qualified: Arc<str>,
    local_start: Option<usize>,
    pub namespace: Option<Arc<str>>,
}

enum CharacterResult {
    Edited,
    Slice(Vec<u16>),
    Split(Id),
}

impl Name {
    fn plain(qualified: Arc<str>) -> Self {
        Self {
            qualified,
            local_start: None,
            namespace: None,
        }
    }

    pub fn namespaced(qualified: Arc<str>, namespace: Option<Arc<str>>) -> Self {
        let local_start = Some(qualified.find(':').map_or(0, |separator| separator + 1));
        Self {
            qualified,
            local_start,
            namespace,
        }
    }

    fn checked(name: String, namespace: Option<&str>, aware: bool) -> DomResult<Self> {
        if !valid_name(&name) {
            return Err(doc::DOM_INVALID_CHARACTER_ERR);
        }
        if !aware {
            return Ok(Self::plain(name.into()));
        }
        let namespace = namespace.filter(|value| !value.is_empty());
        let (prefix, local) = split_name(&name);
        if prefix.is_some_and(|prefix| prefix.is_empty() || !valid_name(local))
            || local.contains(':')
            || prefix.is_some() && namespace.is_none()
            || prefix == Some("xml") && namespace != Some(XML_NS)
            || (prefix == Some("xmlns") || name == "xmlns") != (namespace == Some(XMLNS_NS))
        {
            return Err(doc::DOM_NAMESPACE_ERR);
        }
        Ok(Self::namespaced(name.into(), namespace.map(Arc::from)))
    }

    pub fn local(&self) -> Option<&str> {
        self.local_start.map(|start| &self.qualified[start..])
    }

    pub fn prefix(&self) -> Option<&str> {
        self.local_start
            .filter(|&start| start > 0)
            .map(|start| &self.qualified[..start - 1])
    }
}

fn split_name(name: &str) -> (Option<&str>, &str) {
    match name.split_once(':') {
        Some((prefix, local)) => (Some(prefix), local),
        None => (None, name),
    }
}

fn name_start(c: char) -> bool {
    matches!(c,
            ':' | '_' | 'a'..='z' | 'A'..='Z'
            | '\u{C0}'..='\u{D6}' | '\u{D8}'..='\u{F6}' | '\u{F8}'..='\u{2FF}'
            | '\u{370}'..='\u{37D}' | '\u{37F}'..='\u{1FFF}'
            | '\u{200C}'..='\u{200D}' | '\u{2070}'..='\u{218F}' | '\u{2C00}'..='\u{2FEF}'
            | '\u{3001}'..='\u{D7FF}' | '\u{F900}'..='\u{FDCF}' | '\u{FDF0}'..='\u{FFFD}'
            | '\u{10000}'..='\u{EFFFF}'
    )
}

pub fn valid_name(name: &str) -> bool {
    name.chars().next().is_some_and(name_start) && valid_token(name)
}

pub(super) fn valid_token(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| name_start(c) || matches!(
        c, '0'..='9' | '-' | '.' | '\u{B7}' | '\u{300}'..='\u{36F}' | '\u{203F}'..='\u{2040}'
    ))
}

impl Entry {
    fn new(kind: Kind) -> Self {
        Self {
            handle: Weak::new(),
            schema_type: None,
            copy_handler: false,
            ignorable_space: false,
            kind,
            parent: None,
            previous: None,
            next: None,
            first: None,
            last: None,
            count: 0,
        }
    }

    pub fn code(&self) -> i32 {
        match &self.kind {
            Kind::Vacant => unreachable!("vacant DOM node"),
            Kind::Document => doc::DOCUMENT,
            Kind::Element(..) => doc::ELEMENT,
            Kind::Attribute(_) => doc::XML_ATTRIBUTE,
            Kind::Characters(kind, _) => *kind,
            Kind::Instruction(..) => doc::XML_INSTRUCTION,
            Kind::Fragment => doc::XML_FRAGMENT,
            Kind::Dtd(info) => info.kind,
        }
    }

    fn node_type(&self) -> i32 {
        match self.code() {
            doc::ELEMENT => 1,
            doc::XML_ATTRIBUTE => 2,
            doc::XML_TEXT_NODE => 3,
            doc::XML_CDATA => 4,
            doc::XML_INSTRUCTION => 7,
            doc::XML_COMMENT => 8,
            doc::DOCUMENT => 9,
            doc::XML_FRAGMENT => 11,
            doc::XML_ENTITY_REFERENCE => 5,
            doc::XML_ENTITY => 6,
            doc::XML_DOCTYPE => 10,
            doc::XML_NOTATION => 12,
            _ => unreachable!("DOM arena type"),
        }
    }

    fn node_name(&self) -> &str {
        match &self.kind {
            Kind::Vacant => unreachable!("vacant DOM node"),
            Kind::Document => "#document",
            Kind::Element(name, _) => &name.qualified,
            Kind::Attribute(attribute) => &attribute.name.qualified,
            Kind::Characters(doc::XML_TEXT_NODE, _) => "#text",
            Kind::Characters(doc::XML_CDATA, _) => "#cdata-section",
            Kind::Characters(..) => "#comment",
            Kind::Instruction(target, _) => target,
            Kind::Fragment => "#document-fragment",
            Kind::Dtd(info) => &info.name,
        }
    }

    fn value(&self) -> Option<&[u16]> {
        match &self.kind {
            Kind::Characters(_, data) | Kind::Instruction(_, data) => Some(data),
            _ => None,
        }
    }

    pub fn name(&self) -> Option<&Name> {
        match &self.kind {
            Kind::Element(name, _) => Some(name),
            Kind::Attribute(attribute) => Some(&attribute.name),
            _ => None,
        }
    }

    fn attribute(&self) -> Option<&Attribute> {
        match &self.kind {
            Kind::Attribute(attribute) => Some(attribute),
            _ => None,
        }
    }

    pub fn attributes(&self) -> &[Id] {
        match &self.kind {
            Kind::Element(_, attributes) => attributes,
            _ => &[],
        }
    }
}

impl Tree {
    pub fn entries(&self) -> &[Entry] {
        &self.nodes
    }


    fn new() -> Self {
        Self {
            schema_locations: Vec::new(),
            nodes: vec![Entry::new(Kind::Document)],
            copy_views: HashMap::new(),
            has_copy_handlers: false,
            copy_owners: HashMap::new(),
            free: Vec::new(),
            revision: 0,
            metadata: transform::Metadata::default(),
            iterators: Vec::new(),
            ls_incomplete: Box::default(),
        }
    }

    pub fn add(&mut self, kind: Kind) -> Id {
        self.insert_entry(Entry::new(kind))
    }

    fn insert_entry(&mut self, entry: Entry) -> Id {
        if let Some(id) = self.free.pop() {
            self.nodes[id] = entry;
            return id;
        }
        let id = self.nodes.len();
        self.nodes.push(entry);
        id
    }

    pub fn handle(&mut self, tree: &Arc<Mutex<Self>>, id: Id) -> Xml {
        let entry = &mut self.nodes[id];
        assert!(!matches!(entry.kind, Kind::Vacant));
        let location = entry.handle.upgrade().unwrap_or_else(|| {
            let location = Arc::new(Mutex::new(Location {
                tree: Arc::clone(tree),
                id,
            }));
            entry.handle = Arc::downgrade(&location);
            location
        });
        Xml { location }
    }

    pub fn children(&self, parent: Id) -> impl Iterator<Item = Id> + '_ {
        std::iter::successors(self.nodes[parent].first, |child| self.nodes[*child].next)
    }

    pub fn descendants(&self, parent: Id) -> impl Iterator<Item = Id> + '_ {
        std::iter::successors(self.nodes[parent].first, move |&child| {
            if let Some(first) = self.nodes[child].first {
                return Some(first);
            }
            let mut ancestor = child;
            while ancestor != parent {
                if let Some(next) = self.nodes[ancestor].next {
                    return Some(next);
                }
                ancestor = self.nodes[ancestor].parent?;
            }
            None
        })
    }

    pub fn root(&self, document: Id) -> Option<Id> {
        self.children(document)
            .find(|&id| self.nodes[id].code() == doc::ELEMENT)
    }

    pub fn insert(&mut self, parent: Id, child: Id, before: Option<Id>) {
        if let Kind::Dtd(info) = &mut self.nodes[child].kind {
            info.attached = true;
        }
        let previous = match before {
            Some(next) => self.nodes[next].previous,
            None => self.nodes[parent].last,
        };
        self.nodes[child].parent = Some(parent);
        self.nodes[child].previous = previous;
        self.nodes[child].next = before;
        if let Some(previous) = previous {
            self.nodes[previous].next = Some(child);
        } else {
            self.nodes[parent].first = Some(child);
        }
        if let Some(next) = before {
            self.nodes[next].previous = Some(child);
        } else {
            self.nodes[parent].last = Some(child);
        }
        self.nodes[parent].count += 1;
        self.revision += 1;
    }

    fn unlink(&mut self, child: Id) {
        if !self.iterators.is_empty() && self.nodes[child].parent.is_some() {
            self.repair_iterators(child);
        }
        let node = &mut self.nodes[child];
        let Some(parent) = node.parent.take() else {
            return;
        };
        let previous = node.previous.take();
        let next = node.next.take();
        if let Some(previous) = previous {
            self.nodes[previous].next = next;
        } else {
            self.nodes[parent].first = next;
        }
        if let Some(next) = next {
            self.nodes[next].previous = previous;
        } else {
            self.nodes[parent].last = previous;
        }
        self.nodes[parent].count -= 1;
        self.revision += 1;
    }

    fn validate_child_edit(
        &self,
        parent: Id,
        op: i32,
        child: Id,
        reference: Option<Id>,
    ) -> DomResult<()> {
        if matches!(
            self.nodes[parent].code(),
            doc::XML_ENTITY_REFERENCE | doc::XML_ENTITY
        ) {
            return Err(7);
        }
        if op == doc::DOM_REMOVE {
            if self.nodes[child].parent != Some(parent) {
                return Err(doc::DOM_NOT_FOUND_ERR);
            }

            return Ok(());
        }
        if let Some(reference) = reference {
            if self.nodes[reference].parent != Some(parent) {
                return Err(doc::DOM_NOT_FOUND_ERR);
            }
            if reference == child {
                return Ok(());
            }
        }
        let parent_kind = self.nodes[parent].code();
        if !matches!(
            parent_kind,
            doc::DOCUMENT | doc::ELEMENT | doc::XML_FRAGMENT | doc::XML_ATTRIBUTE
        ) || std::iter::successors(Some(parent), |id| self.nodes[*id].parent)
            .any(|id| id == child)
        {
            return Err(doc::DOM_HIERARCHY_ERR);
        }

        let replacing =
            reference.filter(|_| matches!(op, doc::DOM_REPLACE | doc::DOM_REPLACE_INSERT));
        let fragment = self.nodes[child].code() == doc::XML_FRAGMENT;
        {
            // Check the full fragment and the document root before touching any links.
            let incoming: &mut dyn Iterator<Item = Id> = if fragment {
                &mut self.children(child)
            } else {
                &mut std::iter::once(child)
            };
            let max_one_element = parent_kind == doc::DOCUMENT;
            let mut has_root = max_one_element
                && self
                    .root(parent)
                    .is_some_and(|id| Some(id) != replacing && id != child);
            for incoming in incoming {
                match self.nodes[incoming].code() {
                    kind if parent_kind == doc::XML_ATTRIBUTE
                        && !matches!(kind, doc::XML_TEXT_NODE | doc::XML_ENTITY_REFERENCE) =>
                    {
                        return Err(doc::DOM_HIERARCHY_ERR);
                    }
                    doc::ELEMENT if max_one_element => {
                        if has_root {
                            return Err(doc::DOM_HIERARCHY_ERR);
                        }
                        has_root = true;
                    }
                    doc::XML_DOCTYPE
                        if !max_one_element
                            || self.children(parent).any(|id| {
                                Some(id) != replacing
                                    && id != child
                                    && self.nodes[id].code() == doc::XML_DOCTYPE
                            }) =>
                    {
                        return Err(doc::DOM_HIERARCHY_ERR);
                    }
                    doc::XML_ENTITY | doc::XML_NOTATION | doc::DOCUMENT | doc::XML_ATTRIBUTE => {
                        return Err(doc::DOM_HIERARCHY_ERR);
                    }
                    doc::XML_TEXT_NODE | doc::XML_CDATA | doc::XML_ENTITY_REFERENCE
                        if max_one_element =>
                    {
                        return Err(doc::DOM_HIERARCHY_ERR);
                    }
                    _ => {}
                }
            }
        }

        Ok(())
    }

    pub fn mutate(&mut self, parent: Id, op: i32, child: Id, reference: Option<Id>) -> DomResult<()> {
        self.validate_child_edit(parent, op, child, reference)?;
        if op == doc::DOM_REMOVE {
            self.unlink(child);
            return Ok(());
        }
        if reference == Some(child) {
            // Xerces removes and reinserts even when the order is unchanged.
            if !self.iterators.is_empty() {
                self.repair_iterators(child);
            }
            return Ok(());
        }
        let parent_kind = self.nodes[parent].code();
        let replacing = reference.filter(|_| op == doc::DOM_REPLACE);
        let fragment = self.nodes[child].code() == doc::XML_FRAGMENT;
        if parent_kind == doc::XML_ATTRIBUTE {
            self.prepare_attribute_children(parent);
        }
        // Replace by inserting before the old child first. Iterators
        // positioned in the old subtree must see the new predecessor.
        let before = reference;
        if fragment {
            while let Some(first) = self.nodes[child].first {
                self.unlink(first);
                self.insert(parent, first, before);
            }
        } else {
            self.unlink(child);
            self.insert(parent, child, before);
        }
        if let Some(old) = replacing {
            self.unlink(old);
        }
        Ok(())
    }

    fn base_uri(&self, mut id: Id) -> Option<String> {
        // Walk up to the nearest absolute base, then resolve relative references
        // in document order. Moving a subtree changes its base immediately.
        let mut relative = Vec::new();
        let mut base = loop {
            let entry = &self.nodes[id];
            match &entry.kind {
                Kind::Document => {
                    let uri = self.metadata.uri.as_deref()?;
                    if !uri.is_empty() {
                        url::Url::parse(uri).ok()?;
                    }
                    break uri.to_owned();
                }
                Kind::Element(name, attributes) => {
                    if let Some(&attr) = attributes.iter().find(|&&a| {
                        let n = &self.nodes[a].attribute().unwrap().name;
                        if name.local_start.is_some() {
                            n.namespace.as_deref() == Some(XML_NS) && n.local() == Some("base")
                        } else {
                            n.qualified.as_ref() == "xml:base"
                        }
                    }) {
                        let value = String::from_utf16(&self.text(attr)?).ok()?;
                        if url::Url::parse(&value).is_ok() {
                            break value;
                        }
                        if !value.is_empty() {
                            relative.push(value);
                        }
                    }
                }
                Kind::Instruction(..) => {}
                _ => return None,
            }
            id = entry.parent?;
        };
        for part in relative.iter().rev() {
            base = url::Url::parse(&base).ok()?.join(part).ok()?.to_string();
        }
        Some(base)
    }

    pub fn text(&self, id: Id) -> Option<Vec<u16>> {
        let entry = &self.nodes[id];
        match entry.code() {
            doc::DOCUMENT => None,
            doc::XML_ATTRIBUTE => Some(self.attribute_value(id)),
            doc::ELEMENT | doc::XML_FRAGMENT | doc::XML_ENTITY | doc::XML_ENTITY_REFERENCE => {
                let mut text = Vec::new();
                for node in self.descendants(id).map(|child| &self.nodes[child]) {
                    if !node.ignorable_space
                        && matches!(node.code(), doc::XML_TEXT_NODE | doc::XML_CDATA)
                    {
                        text.extend_from_slice(node.value().expect("text node"));
                    }
                }
                Some(text)
            }
            _ => entry.value().map(<[u16]>::to_vec),
        }
    }

    pub fn set_text(&mut self, id: Id, value: Option<Vec<u16>>, content: bool) {
        match &mut self.nodes[id].kind {
            Kind::Characters(_, old) | Kind::Instruction(_, old) => {
                *old = value.unwrap_or_default();
            }
            Kind::Attribute(_) => self.set_attribute_value(id, value),
            Kind::Element(..) | Kind::Fragment if content => {
                while let Some(first) = self.nodes[id].first {
                    self.unlink(first);
                }
                if let Some(value) = value.filter(|value| !value.is_empty()) {
                    let node = self.add(Kind::Characters(doc::XML_TEXT_NODE, value));
                    self.insert(id, node, None);
                }
            }
            _ => {}
        }
    }

    // Both the original DomSet ABI and range-aware callers use this path.
    fn bulk(
        &mut self,
        root: Id,
        op: i32,
        value: Option<Vec<u16>>,
        edits: Option<&mut Vec<range::Edit>>,
    ) -> i32 {
        use range::Edit;
        if matches!(op, doc::DOM_SET_TEXT | doc::DOM_SET_NODE_VALUE) {
            if let Some(log) = edits {
                match self.nodes[root].code() {
                    doc::ELEMENT | doc::XML_FRAGMENT if op == doc::DOM_SET_TEXT => {
                        log.push(Edit::Clear(root, self.children(root).collect()));
                    }
                    doc::XML_TEXT_NODE => log.push(Edit::Reset(root)),
                    _ => {}
                }
            }
            self.set_text(root, value, op == doc::DOM_SET_TEXT);
            return 0;
        }
        if op == doc::DOM_REPLACE_WHOLE {
            return self.replace_whole(root, value, edits);
        }
        let flags = if op == doc::DOM_NORMALIZE {
            0
        } else {
            op - doc::DOM_NORMALIZE_DOCUMENT
        };
        self.normalize(root, flags, edits);
        0
    }

    fn normalize(&mut self, root: Id, flags: i32, mut edits: Option<&mut Vec<range::Edit>>) {
        use range::Edit;
        let mut parents = vec![root];
        while let Some(parent) = parents.pop() {
            parents.extend_from_slice(self.nodes[parent].attributes());
            let mut index = 0;
            let mut cursor = self.nodes[parent].first;
            while let Some(child) = cursor {
                let kind = self.nodes[child].code();
                if kind == doc::XML_COMMENT && flags & 1 != 0 {
                    let previous = self.nodes[child].previous;
                    cursor = self.nodes[child].next;
                    self.unlink(child);
                    if let Some(log) = &mut edits {
                        log.push(Edit::Remove {
                            parent,
                            child,
                            index,
                        });
                    }
                    // Xerces keeps the following text node when a removed
                    // comment joins two text runs, preserving its identity.
                    if let (Some(left), Some(right)) = (previous, cursor)
                        && self.nodes[left].code() == doc::XML_TEXT_NODE
                        && self.nodes[right].code() == doc::XML_TEXT_NODE
                    {
                        let [first, second] = self.nodes.get_disjoint_mut([left, right]).unwrap();
                        let Kind::Characters(_, text) = &mut second.kind else {
                            unreachable!()
                        };
                        let prefix = first.value().unwrap();
                        if let Some(log) = &mut edits {
                            log.push(Edit::Prepend(right, prefix.len()));
                            log.push(Edit::Remove {
                                parent,
                                child: left,
                                index: index - 1,
                            });
                        }
                        text.splice(..0, prefix.iter().copied());
                        self.unlink(left);
                        index -= 1;
                    }
                    continue;
                }
                if kind == doc::XML_CDATA && flags & 2 != 0 {
                    let units = self.nodes[child].value().unwrap().to_vec();
                    if let Some(left) = self.nodes[child].previous
                        && self.nodes[left].code() == doc::XML_TEXT_NODE
                    {
                        let Kind::Characters(_, text) = &mut self.nodes[left].kind else {
                            unreachable!()
                        };
                        text.extend(units);
                        if let Some(log) = &mut edits {
                            log.push(Edit::Reset(left));
                            log.push(Edit::Remove {
                                parent,
                                child,
                                index,
                            });
                        }
                        cursor = Some(left);
                        index -= 1;
                    } else {
                        let text = self.add(Kind::Characters(doc::XML_TEXT_NODE, units));
                        self.insert(parent, text, Some(child));
                        if let Some(log) = &mut edits {
                            log.push(Edit::Replace {
                                parent,
                                child,
                                index,
                            });
                        }
                        cursor = Some(text);
                    }
                    self.unlink(child);
                    continue;
                }
                if self.nodes[child].code() != doc::XML_TEXT_NODE {
                    if self.nodes[child].first.is_some()
                        || !self.nodes[child].attributes().is_empty()
                    {
                        parents.push(child);
                    }
                    cursor = self.nodes[child].next;
                    index += 1;
                    continue;
                }
                while let Some(next) = self.nodes[child].next
                    && self.nodes[next].code() == doc::XML_TEXT_NODE
                {
                    let [first, second] = self
                        .nodes
                        .get_disjoint_mut([child, next])
                        .expect("distinct text nodes");
                    let (Kind::Characters(_, text), Kind::Characters(_, other)) =
                        (&mut first.kind, &second.kind)
                    else {
                        unreachable!("adjacent text nodes")
                    };
                    text.extend_from_slice(other);
                    if let Some(log) = &mut edits {
                        log.push(range::Edit::Reset(child));
                        log.push(range::Edit::Remove {
                            parent,
                            child: next,
                            index: index + 1,
                        });
                    }
                    self.unlink(next);
                }
                cursor = self.nodes[child].next;
                if self.nodes[child].value().is_some_and(<[u16]>::is_empty) {
                    if let Some(log) = &mut edits {
                        log.push(range::Edit::Remove {
                            parent,
                            child,
                            index,
                        });
                    }
                    self.unlink(child);
                } else {
                    index += 1;
                }
            }
        }
    }

    fn characters(
        &mut self,
        id: Id,
        op: i32,
        start: i32,
        count: i32,
        data: Option<Vec<u16>>,
    ) -> DomResult<CharacterResult> {
        let Kind::Characters(_, value) = &mut self.nodes[id].kind else {
            return Err(doc::DOM_HIERARCHY_ERR);
        };
        if op == doc::DOM_APPEND_DATA {
            value.extend(data.into_iter().flatten());
            return Ok(CharacterResult::Edited);
        }
        let start = usize::try_from(start).map_err(|_| doc::DOM_INDEX_SIZE_ERR)?;
        let count = usize::try_from(count).map_err(|_| doc::DOM_INDEX_SIZE_ERR)?;
        if start > value.len() || op == doc::DOM_SUBSTRING && start == value.len() {
            return Err(doc::DOM_INDEX_SIZE_ERR);
        }
        let end = start.saturating_add(count).min(value.len());
        match op {
            doc::DOM_SUBSTRING => return Ok(CharacterResult::Slice(value[start..end].to_vec())),
            doc::DOM_INSERT_DATA | doc::DOM_REPLACE_DATA => {
                // Java's string insertion writes the literal "null" for a null argument.
                let data = data.unwrap_or_else(|| "null".encode_utf16().collect());
                value.splice(start..end, data);
            }
            doc::DOM_DELETE_DATA => {
                value.drain(start..end);
            }
            doc::DOM_SPLIT_TEXT => {
                let tail = value.split_off(start);
                let sibling = self.add(Kind::Characters(doc::XML_TEXT_NODE, tail));
                if let Some(parent) = self.nodes[id].parent {
                    self.insert(parent, sibling, self.nodes[id].next);
                }
                return Ok(CharacterResult::Split(sibling));
            }
            _ => return Err(doc::DOM_HIERARCHY_ERR),
        }
        Ok(CharacterResult::Edited)
    }
}

#[cfg(test)]
fn parse(bytes: &[u8], aware: bool) -> Option<Xml> {
    parse_bytes(bytes.to_vec(), i32::from(aware))
}

pub fn parse_bytes(bytes: Vec<u8>, flags: i32) -> Option<Xml> {
    let (decoded, initial) = super::xml_input::document_bytes(bytes)?;
    parse_xml_with_subset(&decoded, flags, Some(initial), None)
}

pub(super) fn parse_characters(text: &str, aware: bool) -> Option<Xml> {
    parse_text(text, i32::from(aware))
}

pub(super) fn parse_text(text: &str, flags: i32) -> Option<Xml> {
    parse_text_with_subset(text, flags, None)
}

fn parse_text_with_subset(
    text: &str,
    flags: i32,
    external: Option<dtd::External<'_>>,
) -> Option<Xml> {
    parse_xml_with_subset(text.as_bytes(), flags, None, external)
}

type NamespaceScope = Vec<(String, Option<Arc<str>>)>;

#[derive(Default)]
struct Builder {
    names: parser_names::Names,
    reference_target: Option<String>,
    declarations: Option<Arc<dtd::AttributeLists>>,
    element_only: std::collections::HashSet<String>,
    stack: Vec<(Id, NamespaceScope)>,
    scopes: HashMap<String, Arc<str>>,
}

impl Builder {
    fn accept(
        &mut self,
        tree: &mut Tree,
        event: &XmlEvent,
        flags: i32,
        byte_input: bool,
    ) -> fastxml::Result<()> {
        let aware = flags & doc::PARSE_NAMESPACES != 0;
        let coalesce = flags & doc::PARSE_COALESCE != 0;
        let Self {
            stack,
            scopes,
            declarations,
            element_only,
            ..
        } = self;
        let parent = stack.last().map_or(0, |entry| entry.0);
        match event {
            XmlEvent::StartElement {
                name,
                prefix,
                attributes,
                namespace_decls,
                ..
            } => {
                let mut valid = true;
                let mut restore = Vec::with_capacity(namespace_decls.len());
                for ns in namespace_decls {
                    let prefix = self.names.original(ns.prefix()).to_owned();
                    let old = scopes.insert(prefix.clone(), Arc::from(ns.uri()));
                    restore.push((prefix, old));
                }
                let qualified: Arc<str> = match prefix {
                    Some(prefix) => format!(
                        "{}:{}",
                        self.names.original(prefix),
                        self.names.original(name)
                    )
                    .into(),
                    None => self.names.element(name),
                };
                let mut make_name = |qualified: Arc<str>, attribute: bool| {
                    if !aware {
                        return Name::plain(qualified);
                    }
                    let (prefix, _) = split_name(&qualified);
                    let ns = match prefix {
                        Some("xml") => Some(Arc::from(XML_NS)),
                        Some("xmlns") => Some(Arc::from(XMLNS_NS)),
                        None if attribute && qualified.as_ref() == "xmlns" => {
                            Some(Arc::from(XMLNS_NS))
                        }
                        None if attribute => None,
                        _ => scopes
                            .get(prefix.unwrap_or(""))
                            .filter(|uri| !uri.is_empty())
                            .cloned(),
                    };
                    valid &= prefix.is_none() || ns.is_some();
                    Name::namespaced(qualified, ns)
                };
                let rules = declarations
                    .as_ref()
                    .and_then(|lists| lists.get(qualified.as_ref()));
                let name = make_name(qualified, false);
                let id = tree.add(Kind::Element(name, Vec::new()));
                let mut values = Vec::with_capacity(attributes.len() + namespace_decls.len());
                values.extend(attributes.iter().map(|(name, value)| {
                    tree.add(Kind::Attribute(Attribute::new(
                        make_name(self.names.attribute(name.as_str()), true),
                        Some(value.encode_utf16().collect()),
                        Some(id),
                    )))
                }));
                values.extend(namespace_decls.iter().map(|ns| {
                    let name = make_name(
                        if ns.prefix().is_empty() {
                            Arc::from("xmlns")
                        } else {
                            format!("xmlns:{}", self.names.original(ns.prefix())).into()
                        },
                        true,
                    );
                    tree.add(Kind::Attribute(Attribute::new(
                        name,
                        Some(ns.uri().encode_utf16().collect()),
                        Some(id),
                    )))
                }));
                if let Some(rules) = rules {
                    tree.apply_declarations(
                        id,
                        &mut values,
                        rules,
                        flags & doc::PARSE_LS == 0,
                        make_name,
                    );
                }
                if !valid {
                    return Err(fastxml::Error::InvalidOperation(
                        "unbound XML prefix".into(),
                    ));
                }
                // XSLTC consumes SAX attributes in source order. This tree
                // belongs exclusively to the stylesheet evaluation.
                if flags & doc::PARSE_XSLT_STREAM != 0 {
                    let Kind::Element(_, attrs) = &mut tree.nodes[id].kind else {
                        unreachable!()
                    };
                    *attrs = values;
                } else {
                    tree.set_parsed_attributes(id, values);
                }
                tree.insert(parent, id, None);
                stack.push((id, restore));
            }
            XmlEvent::EndElement { .. } => {
                let Some((_, restore)) = stack.pop() else {
                    return Err(fastxml::Error::InvalidOperation(
                        "unexpected XML end tag".into(),
                    ));
                };
                for (prefix, old) in restore {
                    if let Some(uri) = old {
                        scopes.insert(prefix, uri);
                    } else {
                        scopes.remove(&prefix);
                    }
                }
            }
            XmlEvent::Text(text)
                if !text.is_empty()
                    && element_only.contains(tree.nodes[parent].node_name())
                    && text
                        .bytes()
                        .all(|b| matches!(b, b' ' | b'\n' | b'\r' | b'\t')) =>
            {
                if flags & doc::PARSE_SKIP_ELEMENT_SPACE == 0 {
                    let id = tree.add(Kind::Characters(
                        doc::XML_TEXT_NODE,
                        text.encode_utf16().collect(),
                    ));
                    tree.nodes[id].ignorable_space = true;
                    tree.insert(parent, id, None);
                }
            }
            XmlEvent::Comment(_) if flags & doc::PARSE_SKIP_COMMENTS != 0 => {}
            XmlEvent::Text(text) | XmlEvent::CData(text)
                if parent != 0 && (coalesce || matches!(event, XmlEvent::Text(_))) =>
            {
                if text.is_empty() {
                    return Ok(());
                }
                let last = tree.nodes[parent].last;
                if let Some(last) = last
                    && let Kind::Characters(doc::XML_TEXT_NODE, previous) =
                        &mut tree.nodes[last].kind
                {
                    previous.extend(text.encode_utf16());
                } else {
                    let id = tree.add(Kind::Characters(
                        doc::XML_TEXT_NODE,
                        text.encode_utf16().collect(),
                    ));
                    tree.insert(parent, id, None);
                }
            }
            XmlEvent::CData(text) | XmlEvent::Comment(text) => {
                let code = if matches!(event, XmlEvent::CData(_)) {
                    doc::XML_CDATA
                } else {
                    doc::XML_COMMENT
                };
                let id = tree.add(Kind::Characters(code, text.encode_utf16().collect()));
                tree.insert(parent, id, None);
            }
            XmlEvent::Declaration {
                version,
                encoding,
                standalone,
            } => {
                if let Some(version) = version {
                    tree.metadata.version = version.clone();
                    tree.metadata.declared_version = true;
                }
                if byte_input
                    && let Some(encoding) = &encoding
                    && tree.metadata.input_encoding.as_deref() == Some("UTF-8")
                {
                    tree.metadata.input_encoding = Some(encoding.clone());
                }
                tree.metadata.encoding = encoding.clone();
                tree.metadata.standalone = *standalone;
            }
            XmlEvent::ProcessingInstruction {
                target,
                content: Some(name),
            } if self.reference_target.as_ref() == Some(target) => {
                let node = dtd::Declaration::new(doc::XML_ENTITY_REFERENCE, name.clone());
                let id = tree.add(Kind::Dtd(Box::new(node)));
                tree.insert(parent, id, None);
            }
            XmlEvent::ProcessingInstruction { target, content } => {
                let id = tree.add(Kind::Instruction(
                    Arc::from(target.as_str()),
                    content
                        .as_deref()
                        .unwrap_or_default()
                        .encode_utf16()
                        .collect(),
                ));
                tree.insert(parent, id, None);
            }
            _ => {}
        }
        Ok(())
    }
}

fn parse_xml_with_subset(
    bytes: &[u8],
    flags: i32,
    initial: Option<&str>,
    external: Option<dtd::External<'_>>,
) -> Option<Xml> {
    let mut tree = Tree::new();
    tree.metadata.input_encoding = initial
        .or_else(|| (flags & doc::PARSE_LS != 0).then_some("UTF-16"))
        .map(str::to_owned);
    let mut original = super::validation::locations::Original::default();
    let tracked = flags & doc::PARSE_SCHEMA_LOCATIONS != 0;
    // fastxml has no EntityReference event. Reserve a PI target absent from
    // this input so application instructions always round-trip unchanged.
    let reference_target = if flags & doc::PARSE_PRESERVE_ENTITIES != 0 {
        let text = std::str::from_utf8(bytes).ok()?;
        let occupied: std::collections::HashSet<_> = text
            .split("<?unjw-ref-")
            .skip(1)
            .filter_map(|tail| {
                tail.split([' ', '\t', '\r', '\n', '?'])
                    .next()?
                    .parse::<usize>()
                    .ok()
            })
            .collect();
        let id = (0..).find(|n| !occupied.contains(n))?;
        Some(format!("unjw-ref-{id}"))
    } else {
        None
    };
    let (input, mut doctype) = dtd::prepare(
        bytes,
        flags & doc::PARSE_SKIP_COMMENTS != 0,
        external,
        tracked.then_some(&mut original),
        reference_target.as_deref(),
    )
    .ok()?;
    let mut builder = Builder {
        reference_target,
        declarations: doctype.as_ref().map(|(info, _)| info.attributes.clone()),
        element_only: doctype
            .as_mut()
            .map(|(info, _)| std::mem::take(&mut info.element_only))
            .unwrap_or_default(),
        ..Builder::default()
    };
    let input = builder.names.prepare(input.as_ref())?;
    let ls = flags & doc::PARSE_LS != 0;
    tree.schema_locations = original.spans;
    let parsed = if tracked && tree.schema_locations.is_empty() {
        let mut spans = Vec::new();
        let result = super::validation::locations::track(input.as_ref(), &mut spans, |event| {
            builder.accept(&mut tree, event, flags, false)
        });
        tree.schema_locations = spans;
        result
    } else {
        // The byte-slice API sniffs the declaration again using WHATWG labels.
        // The reader API accepts the UTF-8 already produced by the Java decoder.
        Parser::from_reader(input.as_ref())
            .for_each_event(|event| builder.accept(&mut tree, event, flags, false))
    };
    let stack = builder.stack;
    if parsed.is_err() || !stack.is_empty() || tree.root(0).is_none() {
        if !ls || flags & doc::PARSE_LS_FILTERED == 0 {
            return None;
        }
        // A filter may interrupt before the failure. Preserve the valid
        // prefix, including comments preceding a malformed document element.
        tree.ls_incomplete = std::iter::once(0)
            .chain(stack.into_iter().map(|(id, _)| id))
            .collect();
    }
    if let Some((declaration, position)) = doctype {
        let before = tree.children(0).nth(position).or_else(|| tree.root(0));
        let id = tree.add(Kind::Dtd(Box::new(declaration)));
        tree.insert(0, id, before);
    }
    Some(Xml::document(tree))
}

impl Xml {
    pub fn same_node(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.location, &other.location)
    }

    pub fn into_document(self) -> unjw_host_wasmtime::DocumentHandle {
        unjw_host_wasmtime::document(Node::Xml(self))
    }


    pub(super) fn set_document_uri(&self, uri: Option<String>) {
        self.with_tree(|_, tree| tree.metadata.uri = uri);
    }

    pub(super) fn from_input_encoding(&self, encoding: String) {
        self.with_tree(|_, tree| tree.metadata.input_encoding = Some(encoding));
    }

    fn document(tree: Tree) -> Self {
        let tree = Arc::new(Mutex::new(tree));
        let document = tree.lock_unpoisoned().handle(&tree, 0);
        document
    }

    #[cfg(test)]
    fn at(&self, id: Id) -> Self {
        self.with_tree(|at, tree| tree.handle(&at.tree, id))
    }

    pub fn location(&self) -> Location {
        self.location.lock_unpoisoned().clone()
    }

    pub fn at_location(&self, at: &Location, tree: &Tree) -> bool {
        tree.nodes[at.id].handle.as_ptr() == Arc::as_ptr(&self.location)
    }

    pub fn with_tree<R>(&self, access: impl FnOnce(&Location, &mut Tree) -> R) -> R {
        loop {
            let at = self.location();
            let mut tree = at.tree.lock_unpoisoned();
            if self.at_location(&at, &tree) {
                return access(&at, &mut tree);
            }
        }
    }

    pub fn tag_and_id(&self) -> (i32, Id) {
        self.with_tree(|at, tree| (tree.nodes[at.id].code(), at.id))
    }

    pub(super) fn kind(&self) -> i32 {
        self.tag_and_id().0
    }

    pub(super) fn select(
        &self,
        op: i32,
        name: Option<&str>,
        namespace: Option<&str>,
    ) -> Option<Node> {
        self.select_node(op, name, namespace, 0)
    }

    fn select_node(
        &self,
        op: i32,
        name: Option<&str>,
        namespace: Option<&str>,
        index: i32,
    ) -> Option<Node> {
        self.with_tree(|at, tree| {
            let read = match op {
                doc::FIRST_CHILD
                | doc::LAST_CHILD
                | doc::FIRST_ELEMENT_CHILD
                | doc::LAST_ELEMENT_CHILD
                | doc::ATTRIBUTE_CHILD_ITEM => tree.copy_children(at.id),
                doc::ATTRIBUTE_NODE | doc::ATTRIBUTE_NODE_NS | doc::ATTRIBUTE_ITEM => {
                    tree.copy_attributes(at.id)
                }
                _ => at.id,
            };
            if matches!(op, doc::FIRST_CHILD | doc::LAST_CHILD)
                || op == doc::ATTRIBUTE_CHILD_ITEM && index == 0
            {
                tree.materialize_attribute(read);
            }
            let entry = &tree.nodes[read];
            let id = match op {
                doc::ROOT => tree.root(at.id),
                doc::XML_DOCTYPE => tree
                    .children(at.id)
                    .find(|&id| tree.nodes[id].code() == doc::XML_DOCTYPE),
                doc::XML_ENTITY | doc::XML_NOTATION if namespace.is_none() => {
                    tree.declaration(at.id, op, name, index)
                }
                doc::FIRST_ELEMENT_CHILD => tree.element_from(entry.first, false),
                doc::LAST_ELEMENT_CHILD => tree.element_from(entry.last, true),
                doc::PREVIOUS_ELEMENT_SIBLING => tree.element_from(entry.previous, true),
                doc::NEXT_ELEMENT_SIBLING => tree.element_from(entry.next, false),
                doc::FIRST_CHILD => entry.first,
                doc::LAST_CHILD => entry.last,
                doc::PARENT => entry.parent,
                doc::PREVIOUS_SIBLING => entry.previous,
                doc::NEXT_SIBLING => entry.next,
                doc::ATTRIBUTE_NODE | doc::ATTRIBUTE_NODE_NS => {
                    tree.find_attribute(read, name?, namespace, op == doc::ATTRIBUTE_NODE_NS)
                }
                doc::ATTRIBUTE_ITEM => entry
                    .attributes()
                    .get(usize::try_from(index).ok()?)
                    .copied(),
                doc::ATTRIBUTE_OWNER => entry.attribute()?.owner,
                doc::ATTRIBUTE_CHILD_ITEM => tree.children(read).nth(usize::try_from(index).ok()?),
                doc::CHILDREN => {
                    return Some(Node::XmlChildren(List::new(
                        self.clone(),
                        Selector::Children,
                    )));
                }
                doc::ELEMENTS => {
                    return Some(Node::XmlChildren(List::new(
                        self.clone(),
                        Selector::Tag(name?.into()),
                    )));
                }
                doc::ELEMENTS_NS => {
                    return Some(Node::XmlChildren(List::new(
                        self.clone(),
                        Selector::Namespace(
                            namespace
                                .filter(|namespace| !namespace.is_empty())
                                .map(Into::into),
                            name?.into(),
                        ),
                    )));
                }
                _ => None,
            }?;
            Some(Node::Xml(tree.handle(&at.tree, id)))
        })
    }

    fn element_by_id(&self, value: &[u16]) -> Option<Node> {
        self.with_tree(|at, tree| {
            let id = tree.element_by_id(at.id, value)?;
            Some(Node::Xml(tree.handle(&at.tree, id)))
        })
    }

    pub(super) fn text(
        &self,
        op: i32,
        name: Option<&str>,
        namespace: Option<&str>,
    ) -> Option<Vec<u16>> {
        self.with_tree(|at, tree| {
            let entry = &tree.nodes[at.id];
            let name_data = entry.name();
            let text = match op {
                doc::DOM_INPUT_ENCODING => tree.metadata.input_encoding.as_deref()?,
                doc::DOM_XML_ENCODING => tree.metadata.encoding.as_deref()?,
                doc::DOM_VERSION => tree.metadata.version.as_str(),
                doc::DOM_URI => tree.metadata.uri.as_deref()?,
                doc::DOM_BASE_URI => return Some(tree.base_uri(at.id)?.encode_utf16().collect()),
                doc::DOM_TYPE_NAME if entry.schema_type.is_some() => {
                    let name = &entry.schema_type.as_ref()?.name.local_name;
                    if name.is_empty() {
                        return None;
                    }
                    name.as_ref()
                }
                doc::DOM_TYPE_NAMESPACE if entry.schema_type.is_some() => {
                    let uri = &entry.schema_type.as_ref()?.name.namespace_uri;
                    if uri.is_empty() {
                        return None;
                    }
                    uri.as_ref()
                }
                doc::DOM_TYPE_NAME => entry.attribute()?.type_name?,
                doc::DOM_TYPE_NAMESPACE => {
                    entry.attribute()?.type_name?;
                    "http://www.w3.org/TR/REC-xml"
                }
                doc::NAME => entry.node_name(),
                doc::DTD_PUBLIC | doc::DTD_SYSTEM | doc::DTD_SUBSET | doc::DTD_NOTATION => {
                    let Kind::Dtd(info) = &entry.kind else {
                        return None;
                    };
                    info.field(op)?
                }
                doc::LOCAL_NAME => name_data?.local()?,
                doc::PREFIX => name_data?.prefix()?,
                doc::NAMESPACE => name_data?.namespace.as_deref()?,
                doc::LOOKUP_NAMESPACE => return tree.namespace_for(at.id, name),
                doc::LOOKUP_PREFIX => return tree.prefix_for(at.id, name?),
                doc::WHOLE_TEXT => {
                    return Some(
                        tree.text_run(at.id)
                            .into_iter()
                            .filter_map(|id| tree.nodes[id].value())
                            .flatten()
                            .copied()
                            .collect(),
                    );
                }
                doc::NODE_VALUE if entry.attribute().is_some() => {
                    return Some(tree.attribute_value(tree.copy_source(at.id)));
                }
                doc::NODE_VALUE => return entry.value().map(<[u16]>::to_vec),
                doc::TEXT => return tree.text(tree.copy_children(at.id)),
                doc::ATTRIBUTE | doc::ATTRIBUTE_NS => {
                    let namespace_aware = op == doc::ATTRIBUTE_NS;
                    return Some(
                        name.and_then(|name| {
                            tree.find_attribute(
                                tree.copy_attributes(at.id),
                                name,
                                namespace,
                                namespace_aware,
                            )
                        })
                        .map(|id| tree.attribute_value(id))
                        .unwrap_or_default(),
                    );
                }
                _ => return None,
            };
            Some(text.encode_utf16().collect())
        })
    }

    pub(super) fn int(&self, op: i32) -> i32 {
        self.with_tree(|at, tree| {
        let read = match op {
            doc::COPY_OWNER_SLOT => return tree.copy_owners.get(&at.id).copied().unwrap_or(0),
            doc::HAS_ATTRIBUTES | doc::ATTRIBUTE_COUNT | doc::ATTRIBUTE_MAP_ALLOCATED => tree.copy_attributes(at.id),
            _ => tree.copy_children(at.id),
        };
        let entry = &tree.nodes[read];
        match op {
            doc::NODE_TYPE => entry.node_type(),
            doc::DTD_ATTACHED => i32::from(matches!(&entry.kind, Kind::Dtd(info) if info.attached)),
            doc::XML_ENTITY | doc::XML_NOTATION => match &entry.kind {
                Kind::Dtd(info) => info.count(op),
                _ => 0,
            },
            doc::CHILD_ELEMENT_COUNT => tree.children(read)
                .filter(|&id| tree.nodes[id].code() == doc::ELEMENT).count() as i32,
            doc::DOM_STANDALONE => i32::from(tree.metadata.standalone.unwrap_or(false)),
            doc::STRICT_ERROR_CHECKING => i32::from(tree.metadata.strict),
            doc::HAS_CHILDREN => i32::from(
                entry.count != 0
                    || entry.attribute().is_some_and(Attribute::has_inline_value),
            ),
            doc::HAS_ATTRIBUTES => i32::from(!entry.attributes().is_empty()),
            doc::ATTRIBUTE_COUNT => entry.attributes().len() as i32,
            doc::ELEMENT_CONTENT_WHITESPACE => i32::from(entry.ignorable_space),
            doc::ATTRIBUTE_SPECIFIED => i32::from(entry.attribute().is_some_and(|attr| attr.specified)),
            doc::ATTRIBUTE_IS_ID => i32::from(entry.attribute().is_some_and(|attr| attr.is_id)),
            doc::ATTRIBUTE_CHILD_COUNT => entry
                .attribute()
                .map_or(0, |attr| attr.child_list_len(entry.count) as i32),
            doc::ATTRIBUTE_MAP_ALLOCATED => i32::from(
                matches!(&entry.kind, Kind::Element(_, attributes) if attributes.capacity() != 0),
            ),
            doc::CHARACTER_LENGTH => entry.value().map_or(0, |data| data.len() as i32),
            _ => 0,
        }
        })
    }

    fn create(
        &self,
        kind: i32,
        primary: Option<Vec<u16>>,
        extra: Option<Vec<u16>>,
    ) -> DomResult<Id> {
        let value = primary.unwrap_or_default();
        let convert =
            |text: &[u16]| String::from_utf16(text).map_err(|_| doc::DOM_INVALID_CHARACTER_ERR);
        let kind = match kind {
            doc::ELEMENT => {
                Kind::Element(Name::checked(convert(&value)?, None, false)?, Vec::new())
            }
            doc::DOM_CREATE_ELEMENT_NS => {
                let ns = extra.as_deref().map(convert).transpose()?;
                Kind::Element(
                    Name::checked(convert(&value)?, ns.as_deref(), true)?,
                    Vec::new(),
                )
            }
            doc::XML_ATTRIBUTE | doc::DOM_CREATE_ATTRIBUTE_NS => {
                let ns = extra.as_deref().map(convert).transpose()?;
                Kind::Attribute(Attribute::new(
                    Name::checked(
                        convert(&value)?,
                        ns.as_deref(),
                        kind == doc::DOM_CREATE_ATTRIBUTE_NS,
                    )?,
                    None,
                    None,
                ))
            }
            doc::XML_TEXT_NODE | doc::XML_CDATA | doc::XML_COMMENT => Kind::Characters(kind, value),
            doc::XML_INSTRUCTION => {
                let target = convert(&value)?;
                if !valid_name(&target) {
                    return Err(doc::DOM_INVALID_CHARACTER_ERR);
                }
                Kind::Instruction(target.into(), extra.unwrap_or_default())
            }
            doc::XML_FRAGMENT => Kind::Fragment,
            doc::XML_ENTITY_REFERENCE => {
                let name = convert(&value)?;
                if !valid_name(&name) {
                    return Err(doc::DOM_INVALID_CHARACTER_ERR);
                }
                Kind::Dtd(Box::new(dtd::Declaration::new(kind, name)))
            }
            _ => return Err(doc::DOM_HIERARCHY_ERR),
        };
        Ok(self.with_tree(|_, tree| {
            let element = matches!(kind, Kind::Element(..));
            let id = tree.add(kind);
            if element {
                tree.restore_defaults(id, None);
            }
            id
        }))
    }

    fn mutate(&self, op: i32, child: &Self, reference: Option<&Self>) -> DomResult<()> {
        self.mutate_tracking(op, child, reference, false).map(drop)
    }

    fn mutate_tracking(
        &self,
        op: i32,
        child: &Self,
        reference: Option<&Self>,
        track: bool,
    ) -> DomResult<Option<range::Change>> {
        let check_only = op & doc::DOM_CHECK_ONLY != 0;
        let op = op & !doc::DOM_CHECK_ONLY;
        self.with_tree(|at, tree| {
            let child = child.location();
            if !Arc::ptr_eq(&at.tree, &child.tree) {
                return Err(if op == doc::DOM_REMOVE {
                    doc::DOM_NOT_FOUND_ERR
                } else {
                    doc::DOM_WRONG_DOCUMENT_ERR
                });
            }
            let reference = reference.map(Xml::location);
            if reference
                .as_ref()
                .is_some_and(|reference| !Arc::ptr_eq(&at.tree, &reference.tree))
            {
                return Err(doc::DOM_NOT_FOUND_ERR);
            }
            let reference = reference.map(|node| node.id);
            if check_only {
                tree.validate_child_edit(at.id, op, child.id, reference)?;
                // Removal listeners see repaired range endpoints while the
                // removed child is still linked to its original parent.
                return Ok(track.then(|| range::Change::capture(tree, at, op, child.id, reference)));
            }
            let change = track.then(|| range::Change::capture(tree, at, op, child.id, reference));
            tree.mutate(at.id, op, child.id, reference)?;
            Ok(change)
        })
    }

    fn set(
        &self,
        op: i32,
        name: Option<&str>,
        namespace: Option<&str>,
        value: Option<Vec<u16>>,
    ) -> DomResult<i32> {
        self.with_tree(|at, tree| {
            match op {
                doc::DOM_COPY_HANDLER => {
                    tree.has_copy_handlers = true;
                    tree.nodes[at.id].copy_handler = true;
                    return Ok(0);
                }
                doc::DOM_URI => {
                    tree.metadata.uri = name.map(str::to_owned);
                    return Ok(0);
                }
                doc::DOM_VERSION => {
                    let version = name
                        .filter(|v| matches!(*v, "1.0" | "1.1"))
                        .ok_or(doc::DOM_NOT_SUPPORTED_ERR)?;
                    tree.metadata.version = version.into();
                    tree.metadata.declared_version = true;
                    return Ok(0);
                }
                doc::DOM_STANDALONE_ON | doc::DOM_STANDALONE_OFF => {
                    tree.metadata.standalone = Some(op == doc::DOM_STANDALONE_ON);
                    return Ok(0);
                }
                doc::DOM_RENAME => {
                    let new = Name::checked(name.unwrap_or_default().to_owned(), namespace, true)?;
                    match &mut tree.nodes[at.id].kind {
                        Kind::Element(old, _) => *old = new,
                        Kind::Attribute(attr) => attr.name = new,
                        _ => return Err(doc::DOM_NOT_SUPPORTED_ERR),
                    }
                    tree.revision += 1;
                    return Ok(0);
                }
                _ => {}
            }
            if op == doc::DOM_SET_PREFIX {
                tree.set_prefix(at.id, name)?;
                return Ok(0);
            }
            if op == doc::DOM_IS_DEFAULT_NAMESPACE {
                let ns = name.map(|uri| uri.encode_utf16().collect::<Vec<_>>());
                return Ok(i32::from(tree.namespace_for(at.id, None) == ns));
            }
            if op == doc::DOM_REPLACE_WHOLE {
                return Ok(tree.bulk(at.id, op, value, None));
            }
            if matches!(op, doc::DOM_STRICT_ON | doc::DOM_STRICT_OFF) {
                tree.metadata.strict = op == doc::DOM_STRICT_ON;
                return Ok(0);
            }
            if matches!(
                op,
                doc::DOM_NORMALIZE | doc::DOM_SET_TEXT | doc::DOM_SET_NODE_VALUE
            ) || (doc::DOM_NORMALIZE_DOCUMENT..=doc::DOM_NORMALIZE_DOCUMENT + 3).contains(&op)
            {
                return Ok(tree.bulk(at.id, op, value, None));
            }
            if tree.nodes[at.id].code() != doc::ELEMENT {
                return Ok(0);
            }
            let aware = matches!(
                op,
                doc::DOM_SET_ATTRIBUTE_NS
                    | doc::DOM_REMOVE_ATTRIBUTE_NS
                    | doc::DOM_HAS_ATTRIBUTE_NS
            );
            let setting = matches!(op, doc::DOM_SET_ATTRIBUTE | doc::DOM_SET_ATTRIBUTE_NS);
            let Some(name) = name else {
                return if setting {
                    Err(doc::DOM_INVALID_CHARACTER_ERR)
                } else {
                    Ok(0)
                };
            };
            if setting {
                let name = Name::checked(name.into(), namespace, aware)?;
                tree.set_named_attribute(tree.copy_attributes(at.id), name, value, aware);
            } else {
                if matches!(op, doc::DOM_HAS_ATTRIBUTE | doc::DOM_HAS_ATTRIBUTE_NS) {
                    return Ok(i32::from(
                        tree.find_attribute(tree.copy_attributes(at.id), name, namespace, aware)
                            .is_some(),
                    ));
                }
                let owner = tree.copy_attributes(at.id);
                if let Some(attribute) = tree.find_attribute(owner, name, namespace, aware) {
                    tree.remove_attribute(owner, attribute, true);
                }
            }
            Ok(0)
        })
    }

    fn edit_attributes(
        &self,
        op: i32,
        attribute: Option<&Self>,
        name: Option<&str>,
        namespace: Option<&str>,
        is_id: bool,
    ) -> DomResult<Option<Id>> {
        self.with_tree(|at, tree| {
            let attribute = attribute.map(Xml::location);
            if attribute
                .as_ref()
                .is_some_and(|attr| !Arc::ptr_eq(&at.tree, &attr.tree))
            {
                return Err(
                    if matches!(op, doc::DOM_ATTACH_ATTRIBUTE | doc::DOM_ATTACH_ATTRIBUTE_NS) {
                        doc::DOM_WRONG_DOCUMENT_ERR
                    } else {
                        doc::DOM_NOT_FOUND_ERR
                    },
                );
            }
            tree.edit_attributes(
                tree.copy_attributes(at.id),
                op,
                attribute.map(|attr| attr.id),
                name,
                namespace,
                is_id,
            )
        })
    }
}

impl List {
    fn new(root: Xml, selector: Selector) -> Self {
        Self {
            root,
            selector,
            cached: Mutex::new(None),
        }
    }

    fn with_items<R>(&self, at: &Location, tree: &Tree, access: impl FnOnce(&[Id]) -> R) -> R {
        let mut cached = self.cached.lock_unpoisoned();
        if let Some(items) = &*cached
            && items.revision == tree.revision
            && items.tree.as_ptr() == Arc::as_ptr(&at.tree)
        {
            return access(&items.nodes);
        }
        let items: Vec<Id> = match &self.selector {
            Selector::Children => tree.children(tree.copy_children(at.id)).collect(),
            selector => tree
                .descendants(tree.copy_children(at.id))
                .filter(|&id| {
                    let Some(name) = tree.nodes[id].name() else {
                        return false;
                    };
                    match selector {
                        Selector::Tag(tag) => tag == "*" || name.qualified.as_ref() == tag,
                        Selector::Namespace(namespace, local) => {
                            (namespace.as_deref() == Some("*")
                                || namespace.as_deref() == name.namespace.as_deref())
                                && (local == "*" || name.local() == Some(local))
                        }
                        Selector::Snapshot(_) | Selector::Children => {
                            unreachable!("child selection")
                        }
                    }
                })
                .collect(),
        };
        let result = access(&items);
        *cached = Some(CachedItems {
            tree: Arc::downgrade(&at.tree),
            revision: tree.revision,
            nodes: items,
        });
        result
    }

    pub(super) fn item(&self, index: i32) -> Option<Node> {
        let index = usize::try_from(index).ok()?;
        if let Selector::Snapshot(nodes) = &self.selector {
            return nodes.get(index).cloned().map(Node::Xml);
        }
        self.root.with_tree(|at, tree| {
            let id = self.with_items(at, tree, |items| items.get(index).copied())?;
            Some(Node::Xml(tree.handle(&at.tree, id)))
        })
    }

    pub(super) fn len(&self) -> i32 {
        if let Selector::Snapshot(nodes) = &self.selector {
            return nodes.len() as i32;
        }
        self.root.with_tree(|at, tree| {
            if matches!(self.selector, Selector::Children) {
                tree.nodes[at.id].count as i32
            } else {
                self.with_items(at, tree, |items| items.len() as i32)
            }
        })
    }
}

pub fn xml<'a, T>(caller: &'a Caller<'_, T>, handle: &Handle) -> Result<&'a Xml> {
    match unjw_host_wasmtime::document_ref::<Node, _>(caller, handle)?
        .context("invalid document reference")?
    {
        Node::Xml(xml) => Ok(xml),
        _ => wasmtime::bail!("expected DOM node"),
    }
}

fn input<T>(caller: &mut Caller<'_, T>, value: Option<GuestArray>) -> Result<Option<Vec<u16>>> {
    value.map(|value| units(caller, &value)).transpose()
}

pub fn link<T: 'static>(linker: &mut Linker<T>, services: crate::DomServices<T>) -> Result<()> {
    copy::link(linker)?;
    schema_event::link(linker)?;
    ls_stream::link(linker)?;
    xpath::link(linker)?;
    dtd::link(linker)?;
    linker.func_wrap(
        abi::MODULE,
        Import::DomFeatures.name(),
        |mut caller: Caller<'_, T>,
         features: Option<GuestArray>,
         version: Option<GuestArray>,
         multiple: i32|
         -> Result<i32> {
            let features = input(&mut caller, features)?
                .map(|v| String::from_utf16_lossy(&v))
                .unwrap_or_default();
            let version = input(&mut caller, version)?
                .map(|v| String::from_utf16_lossy(&v))
                .unwrap_or_default();
            Ok(features_mask(&features, &version, multiple != 0))
        },
    )?;
    iterator::link(linker)?;
    range::link(linker)?;
    adopt::link(linker)?;
    transform::link(linker, services)?;
    linker.func_wrap(
        abi::MODULE,
        Import::DomNew.name(),
        |mut caller: Caller<'_, T>| {
            ExternRef::new(
                &mut caller,
                unjw_host_wasmtime::document(Node::Xml(Xml::document(Tree::new()))),
            )
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DomCreate.name(),
        |mut caller: Caller<'_, T>,
         document: Handle,
         kind: i32,
         name: Option<GuestArray>,
         extra: Option<GuestArray>| {
            let name = input(&mut caller, name)?;
            let extra = input(&mut caller, extra)?;
            let document = xml(&caller, &document)?;
            ensure!(
                document.location().id == 0,
                "node must be created by its document"
            );
            Ok(match document.create(kind, name, extra) {
                Ok(id) => (0, i32::try_from(id)?),
                Err(code) => (code, 0),
            })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DomSelect.name(),
        |mut caller: Caller<'_, T>,
         node: Handle,
         op: i32,
         name: Option<GuestArray>,
         ns: Option<GuestArray>,
         index: i32| {
            if op == doc::LS_FILTER_BEGIN {
                let cursor = ls_filter::Cursor::new(xml(&caller, &node)?.clone())?;
                return Ok((0, 0, Some(ExternRef::new(&mut caller, Mutex::new(cursor))?)));
            }
            if op == doc::LS_FILTER_NEXT {
                let cursor = data::<Mutex<ls_filter::Cursor>, _>(&caller, &node)?;
                let (kind, id) = cursor.lock_unpoisoned().next(index)?;
                return Ok((kind, id, None));
            }
            let name = input(&mut caller, name)?;
            let ns = input(&mut caller, ns)?.and_then(|value| String::from_utf16(&value).ok());
            let selected = match unjw_host_wasmtime::document_ref::<Node, _>(&caller, &node)?
                .context("invalid document reference")?
            {
                Node::Xml(xml) if op == doc::ELEMENT_BY_ID => {
                    name.as_deref().and_then(|value| xml.element_by_id(value))
                }
                Node::Xml(xml) => {
                    let name = name.and_then(|value| String::from_utf16(&value).ok());
                    xml.select_node(op, name.as_deref(), ns.as_deref(), index)
                }
                Node::XmlChildren(children) if op == doc::ITEM => children.item(index),
                _ => None,
            };
            match selected {
                Some(Node::Xml(node)) => {
                    let (kind, id) = node.tag_and_id();
                    Ok((kind, i32::try_from(id)?, None))
                }
                Some(list @ Node::XmlChildren(_)) => Ok((
                    doc::NODE_LIST,
                    0,
                    Some(ExternRef::new(
                        &mut caller,
                        unjw_host_wasmtime::document(list),
                    )?),
                )),
                _ => Ok((0, 0, None)),
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DomHandle.name(),
        |mut caller: Caller<'_, T>, document: Handle, id: i32| {
            let owner = xml(&caller, &document)?;
            let id = usize::try_from(id)?;
            let node = owner.with_tree(|at, tree| {
                ensure!(
                    at.id == 0
                        && tree
                            .nodes
                            .get(id)
                            .is_some_and(|entry| !matches!(entry.kind, Kind::Vacant)),
                    "unknown DOM node"
                );
                Ok(Node::Xml(tree.handle(&at.tree, id)))
            })?;
            ExternRef::new(&mut caller, unjw_host_wasmtime::document(node))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DomCompare.name(),
        |caller: Caller<'_, T>, left: Handle, right: Handle, position: i32| -> Result<i32> {
            Ok(xml(&caller, &left)?.compare(xml(&caller, &right)?, position != 0))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DomMutate.name(),
        |caller: Caller<'_, T>,
         parent: Handle,
         op: i32,
         child: Handle,
         reference: Option<Handle>| {
            let child = xml(&caller, &child)?;
            let reference = reference
                .as_ref()
                .map(|reference| xml(&caller, reference))
                .transpose()?;
            Ok(xml(&caller, &parent)?
                .mutate(op, child, reference)
                .err()
                .unwrap_or(0))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DomDerived.name(),
        |mut caller: Caller<'_, T>,
         node: Handle,
         ns: Option<GuestArray>,
         name: Option<GuestArray>,
         mask: i32| {
            let ns = input(&mut caller, ns)?.and_then(|v| String::from_utf16(&v).ok());
            let name = input(&mut caller, name)?.and_then(|v| String::from_utf16(&v).ok());
            Ok(xml(&caller, &node)?.with_tree(|at, tree| {
                i32::from(tree.nodes[at.id].schema_type.as_ref().is_some_and(|info| {
                    info.derived(ns.as_deref().unwrap_or(""), name.as_deref(), mask)
                }))
            }))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DomSet.name(),
        |mut caller: Caller<'_, T>,
         node: Handle,
         op: i32,
         name: Option<GuestArray>,
         ns: Option<GuestArray>,
         value: Option<GuestArray>| {
            let name = input(&mut caller, name)?.and_then(|value| String::from_utf16(&value).ok());
            let ns = input(&mut caller, ns)?.and_then(|value| String::from_utf16(&value).ok());
            let value = input(&mut caller, value)?;
            Ok(xml(&caller, &node)?
                .set(op, name.as_deref(), ns.as_deref(), value)
                .unwrap_or_else(|code| -code))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DomAttribute.name(),
        |mut caller: Caller<'_, T>,
         element: Handle,
         op: i32,
         node: Option<Handle>,
         name: Option<GuestArray>,
         ns: Option<GuestArray>,
         is_id: i32| {
            let name = input(&mut caller, name)?.and_then(|value| String::from_utf16(&value).ok());
            let ns = input(&mut caller, ns)?.and_then(|value| String::from_utf16(&value).ok());
            let node = node.as_ref().map(|node| xml(&caller, node)).transpose()?;
            Ok(
                match xml(&caller, &element)?.edit_attributes(
                    op,
                    node,
                    name.as_deref(),
                    ns.as_deref(),
                    is_id != 0,
                ) {
                    Ok(id) => (0, i32::try_from(id.unwrap_or_default())?),
                    Err(code) => (code, 0),
                },
            )
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DomText.name(),
        |mut caller: Caller<'_, T>,
         node: Handle,
         op: i32,
         name: Option<GuestArray>,
         ns: Option<GuestArray>,
         template: GuestArray| {
            let name = input(&mut caller, name)?.and_then(|value| String::from_utf16(&value).ok());
            let ns = input(&mut caller, ns)?.and_then(|value| String::from_utf16(&value).ok());
            let result = xml(&caller, &node)?.text(op, name.as_deref(), ns.as_deref());
            result
                .map(|text| char_array(&mut caller, &template, text.into_iter()))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DomCharacters.name(),
        |mut caller: Caller<'_, T>,
         node: Handle,
         op: i32,
         start: i32,
         count: i32,
         argument: Option<GuestArray>,
         template: GuestArray| {
            let argument = input(&mut caller, argument)?;
            let node = xml(&caller, &node)?;
            let result =
                node.with_tree(|at, tree| tree.characters(at.id, op, start, count, argument));
            match result {
                Ok(CharacterResult::Edited) => Ok((0, 0, None)),
                Ok(CharacterResult::Slice(text)) => {
                    let chars = char_array(&mut caller, &template, text.into_iter())?;
                    Ok((0, 0, Some(chars)))
                }
                Ok(CharacterResult::Split(id)) => Ok((0, i32::try_from(id)?, None)),
                Err(error) => Ok((error, 0, None)),
            }
        },
    )?;
    Ok(())
}

// Bit order follows the built-in Xerces source order (core, DOM, PSVI, XS).
fn features_mask(features: &str, version: &str, multiple: bool) -> i32 {
    fn supported(name: &str, version: &str) -> i32 {
        let name = name.strip_prefix('+').unwrap_or(name);
        match name.to_ascii_lowercase().as_str() {
            "core" | "xml" if matches!(version, "" | "1.0" | "2.0" | "3.0") => 15,
            "ls" if matches!(version, "" | "3.0") => 15,
            "events" | "mutationevents" | "traversal" | "range"
                if matches!(version, "" | "2.0") =>
            {
                6
            }
            _ => 0,
        }
    }
    if !multiple {
        return supported(features, version);
    }
    let mut tokens = features.split_ascii_whitespace().peekable();
    let mut mask = 15;
    while let Some(feature) = tokens.next() {
        let version = tokens
            .next_if(|s| s.as_bytes()[0].is_ascii_digit())
            .unwrap_or("");
        mask &= supported(feature, version);
    }
    mask
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_intersects_features_and_versions() {
        assert_eq!(features_mask("XML 3.0 +LS 3.0", "", true), 15);
        assert_eq!(features_mask("Events 2.0 XML 3.0", "", true), 6);
        assert_eq!(features_mask("Range 3.0", "", true), 0);
        assert_eq!(features_mask("ls", "2.0", false), 0);
        assert_eq!(features_mask("Views", "", false), 0);
    }

    #[test]
    fn an_import_copies_materialized_attribute_children_and_only_changes_the_target() {
        let source = parse(
            br#"<root xmlns:p="urn:test" p:id="old"><child/></root>"#,
            true,
        )
        .unwrap();
        let target = Xml::document(Tree::new());
        let selected = |node: &Xml, op, name, ns| match node.select(op, name, ns) {
            Some(Node::Xml(result)) => result,
            _ => panic!("expected DOM node"),
        };
        let root = selected(&source, doc::ROOT, None, None);
        let attribute = selected(&root, doc::ATTRIBUTE_NODE_NS, Some("id"), Some("urn:test"));
        root.edit_attributes(doc::DOM_MARK_ID_NODE, Some(&attribute), None, None, true)
            .unwrap();
        let original_text = selected(&attribute, doc::FIRST_CHILD, None, None);

        let imported = root.copy(Some(&target), false).unwrap();
        let imported_attr = selected(
            &imported,
            doc::ATTRIBUTE_NODE_NS,
            Some("id"),
            Some("urn:test"),
        );
        let imported_text = selected(&imported_attr, doc::FIRST_CHILD, None, None);
        imported_text
            .set(
                doc::DOM_SET_NODE_VALUE,
                None,
                None,
                Some("new".encode_utf16().collect()),
            )
            .unwrap();
        target.mutate(doc::DOM_APPEND, &imported, None).unwrap();

        assert!(imported.select(doc::FIRST_CHILD, None, None).is_none());
        assert_eq!(
            selected(&imported_attr, doc::ATTRIBUTE_OWNER, None, None)
                .location()
                .id,
            imported.location().id
        );
        assert_eq!(imported_attr.int(doc::ATTRIBUTE_IS_ID), 0);
        assert_eq!(attribute.int(doc::ATTRIBUTE_IS_ID), 1);
        assert_eq!(
            original_text.text(doc::NODE_VALUE, None, None).unwrap(),
            "old".encode_utf16().collect::<Vec<_>>()
        );
        assert_eq!(
            imported
                .text(doc::ATTRIBUTE_NS, Some("id"), Some("urn:test"))
                .unwrap(),
            "new".encode_utf16().collect::<Vec<_>>()
        );
    }

    #[test]
    fn rejects_a_fragment_with_a_second_root_before_changing_any_links() {
        let document = Xml::document(Tree::new());
        let fragment = document.at(document.create(doc::XML_FRAGMENT, None, None).unwrap());
        let element = |name: &str| {
            document.at(document
                .create(doc::ELEMENT, Some(name.encode_utf16().collect()), None)
                .unwrap())
        };
        let first = element("first");
        let second = element("second");
        fragment.mutate(doc::DOM_APPEND, &first, None).unwrap();
        fragment.mutate(doc::DOM_APPEND, &second, None).unwrap();
        let children = List::new(fragment.clone(), Selector::Children);

        assert_eq!(
            document.mutate(doc::DOM_APPEND, &fragment, None),
            Err(doc::DOM_HIERARCHY_ERR)
        );
        assert_eq!(children.len(), 2);
        assert!(document.select(doc::ROOT, None, None).is_none());

        fragment.mutate(doc::DOM_REMOVE, &second, None).unwrap();
        document.mutate(doc::DOM_APPEND, &fragment, None).unwrap();
        assert_eq!(children.len(), 0);
        let Node::Xml(root) = document.select(doc::ROOT, None, None).unwrap() else {
            panic!("element")
        };
        assert_eq!(root.location().id, first.location().id);
    }
}
