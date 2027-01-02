use unjw_host_wasmtime::MutexExt;
use super::{Handle, Node, abi, data, xml};
use std::sync::{Arc, Mutex};
use wasmtime::{Caller, ExternRef, Linker, Result};

use super::{DomResult, Entry, Id, Kind, Tree, Xml, doc};

enum Link {
    Root,
    Child(usize),
    Attribute(usize),
}

struct Record {
    schema_type: Option<Arc<super::schema::Info>>,
    kind: Kind,
    ignorable_space: bool,
    link: Link,
}

impl Entry {
    fn copied_kind(&self, retain_ids: bool, root: bool) -> Kind {
        match &self.kind {
            Kind::Vacant => unreachable!("vacant DOM node"),
            Kind::Document => Kind::Document,
            Kind::Fragment => Kind::Fragment,
            Kind::Dtd(info) => Kind::Dtd(Box::new(info.copy())),
            Kind::Element(name, attributes) => {
                let capacity = attributes
                    .len()
                    .max(usize::from(attributes.capacity() != 0));
                Kind::Element(name.clone(), Vec::with_capacity(capacity))
            }
            Kind::Attribute(attr) => {
                let mut copied = attr.detached_copy(retain_ids);
                if root {
                    copied.specified = true;
                }
                Kind::Attribute(copied)
            }
            Kind::Characters(kind, data) => Kind::Characters(*kind, data.clone()),
            Kind::Instruction(target, data) => Kind::Instruction(Arc::clone(target), data.clone()),
        }
    }
}

impl Xml {
    pub(super) fn copy(&self, target: Option<&Self>, deep: bool) -> DomResult<Self> {
        let (is_document, records) = self.with_tree(|at, source| {
            let is_document = source.nodes[at.id].code() == doc::DOCUMENT;
            if is_document && target.is_some() {
                return Err(doc::DOM_NOT_SUPPORTED_ERR);
            }
            Ok((
                is_document,
                source.snapshot(at.id, deep, target.is_none() && !is_document),
            ))
        })?;
        if is_document {
            let mut tree = Tree::new();
            tree.restore(records, true, true);
            return Ok(Self::document(tree));
        }
        Ok(target.unwrap_or(self).with_tree(|at, tree| {
            let id = tree.restore(records, false, target.is_some());
            tree.handle(&at.tree, id)
        }))
    }

    pub(super) fn transform_copy(
        &self,
        target: &Self,
        next: Option<&Self>,
        new_document: bool,
        validated: bool,
    ) -> DomResult<()> {
        let (metadata, snapshots) = self.with_tree(|at, source| {
            let is_document = source.nodes[at.id].code() == doc::DOCUMENT;
            let snapshots = if is_document {
                source
                    .children(at.id)
                    .map(|id| source.snapshot_inner(id, true, true, validated))
                    .collect()
            } else {
                vec![source.snapshot_inner(at.id, true, true, validated)]
            };
            (is_document.then(|| source.metadata.clone()), snapshots)
        });
        target.with_tree(|at, tree| {
            let before = if let Some(next) = next {
                let location = next.location();
                if !Arc::ptr_eq(&location.tree, &at.tree) || !next.at_location(&location, tree) {
                    return Err(doc::DOM_NOT_FOUND_ERR);
                }
                Some(location.id)
            } else {
                None
            };
            let fragment = tree.add(Kind::Fragment);
            for snapshot in snapshots {
                let node = tree.restore(snapshot, false, false);
                if let Err(error) = tree.mutate(fragment, doc::DOM_APPEND, node, None) {
                    tree.discard(node);
                    tree.discard(fragment);
                    return Err(error);
                }
                if matches!(tree.nodes[node].kind, Kind::Fragment) {
                    tree.discard(node);
                }
            }
            let result = tree.mutate(at.id, doc::DOM_INSERT, fragment, before);
            tree.discard(fragment);
            if result.is_ok()
                && new_document
                && let Some(metadata) = metadata
            {
                tree.metadata = metadata;
            }
            result
        })
    }
}

impl Tree {
    // A source can be adopted by another document during the callback.
    // Verify that the original slot still refers to this node before reading.
    pub(super) fn copy_source(&self, id: Id) -> Id {
        let Some(source) = self.copy_views.get(&id).and_then(|weak| weak.upgrade()) else {
            return id;
        };
        let index = source.lock_unpoisoned().id;
        if self
            .nodes
            .get(index)
            .is_some_and(|n| n.handle.as_ptr() == Arc::as_ptr(&source))
        {
            index
        } else {
            id
        }
    }

    // ParentNode and ElementImpl share their non-null child pointer and
    // attribute map with the original until the handler returns. Empty
    // fields can be populated independently on the provisional clone.
    pub(super) fn copy_children(&self, id: Id) -> Id {
        let source = self.copy_source(id);
        if self.nodes[source].first.is_some() {
            source
        } else {
            id
        }
    }

    pub(super) fn copy_attributes(&self, id: Id) -> Id {
        let source = self.copy_source(id);
        match &self.nodes[source].kind {
            Kind::Element(_, attrs) if attrs.capacity() != 0 => source,
            _ => id,
        }
    }

    // Temporary subtrees have no published handles, so their slots can be reused.
    pub(super) fn discard(&mut self, root: Id) {
        self.unlink(root);
        let mut pending = vec![root];
        while let Some(node) = pending.pop() {
            pending.extend(self.children(node));
            pending.extend_from_slice(self.nodes[node].attributes());
            self.nodes[node] = Entry::new(Kind::Vacant);
            self.free.push(node);
        }
    }

    pub(super) fn copy_subtree_from(&mut self, source: &Tree, id: Id) -> Id {
        self.restore(source.snapshot(id, true, true), false, false)
    }

    pub(super) fn range_copy(&mut self, id: Id, deep: bool) -> Id {
        let records = self.snapshot(id, deep, true);
        self.restore(records, false, false)
    }

    fn snapshot(&self, root: Id, deep: bool, retain_ids: bool) -> Vec<Record> {
        self.snapshot_inner(root, deep, retain_ids, false)
    }

    fn snapshot_inner(&self, root: Id, deep: bool, retain_ids: bool, validated: bool) -> Vec<Record> {
        self.snapshot_excluding(root, deep, retain_ids, validated, None)
    }

    pub(super) fn copy_subtree_excluding(
        &mut self,
        source: &Tree,
        root: Id,
        omitted: &std::collections::HashSet<Id>,
    ) -> Id {
        if omitted.is_empty() {
            return self.copy_subtree_from(source, root);
        }
        let records = source.snapshot_excluding(root, true, true, false, Some(omitted));
        self.restore(records, false, false)
    }

    fn snapshot_excluding(
        &self,
        root: Id,
        deep: bool,
        retain_ids: bool,
        validated: bool,
        omitted: Option<&std::collections::HashSet<Id>>,
    ) -> Vec<Record> {
        let mut records = Vec::new();
        let mut pending = vec![(root, Link::Root)];
        while let Some((id, link)) = pending.pop() {
            let entry = &self.nodes[id];
            let index = records.len();
            let mut kind = entry.copied_kind(retain_ids, matches!(link, Link::Root));
            // A validated DOMResult installs ID attributes in its destination
            // document. A detached clone must not participate in ID lookup.
            if validated && matches!(link, Link::Attribute(_))
                && let Kind::Attribute(attr) = &mut kind
            {
                attr.id_registered = attr.is_id;
            }
            let attributes = entry
                .attributes()
                .iter()
                .rev()
                .filter(|&&id| retain_ids || self.attribute(id).specified)
                .map(|&id| (id, Link::Attribute(index)));
            pending.extend(attributes);
            // A shallow copy includes the element's attributes and their value nodes.
            if deep || entry.code() == doc::XML_ATTRIBUTE {
                let mut child = entry.last;
                while let Some(id) = child {
                    if omitted.is_none_or(|excluded| !excluded.contains(&id)) {
                        pending.push((id, Link::Child(index)));
                    }
                    child = self.nodes[id].previous;
                }
            }
            records.push(Record {
                schema_type: if validated { entry.schema_type.clone() } else { None },
                kind,
                link,
                ignorable_space: retain_ids && entry.ignorable_space,
            });
        }
        records
    }

    fn restore(&mut self, records: Vec<Record>, document: bool, importing: bool) -> Id {
        let mut nodes = Vec::with_capacity(records.len());
        self.nodes.reserve(
            records
                .len()
                .saturating_sub(self.free.len() + usize::from(document)),
        );
        for Record { kind, link, ignorable_space, schema_type } in records {
            if matches!(kind, Kind::Document) {
                debug_assert!(document && matches!(link, Link::Root));
                nodes.push(0);
                continue;
            }
            let id = self.add(kind);
            self.nodes[id].ignorable_space = ignorable_space;
            self.nodes[id].schema_type = schema_type;
            match link {
                Link::Root => {}
                Link::Child(parent) => self.insert(nodes[parent], id, None),
                Link::Attribute(element) => self.append_copied_attribute(nodes[element], id),
            }
            nodes.push(id);
        }
        if importing {
            // Only explicit attributes are imported. Supply defaults from
            // the destination document after attaching those attributes.
            for &id in &nodes {
                if matches!(self.nodes[id].kind, Kind::Element(..)) {
                    self.restore_defaults(id, None);
                }
            }
        }
        nodes[0]
    }
}

// Xerces reads the next sibling after the entire previous node has been
// copied. Callbacks may change the source, including the next sibling.
enum Phase {
    Attributes(usize),
    Notify,
    Children(Option<Xml>),
    Finish,
}

struct Frame {
    source: Xml,
    target: Xml,
    phase: Phase,
    importing: bool,
    attribute: bool,
}

impl Frame {
    fn new(source: Xml, destination: &Arc<Mutex<Tree>>, importing: bool, root: bool) -> Self {
        let (kind, ignorable_space) = source.with_tree(|at, tree| {
            let node = &tree.nodes[at.id];
            (node.copied_kind(!importing, root), !importing && node.ignorable_space)
        });
        let attribute = matches!(kind, Kind::Attribute(_));
        let phase = if importing && matches!(kind, Kind::Element(..)) {
            Phase::Attributes(0)
        } else {
            Phase::Notify
        };
        let target = {
            let mut tree = destination.lock_unpoisoned();
            let id = if matches!(kind, Kind::Document) {
                0
            } else {
                tree.add(kind)
            };
            tree.nodes[id].ignorable_space = ignorable_space;
            tree.handle(destination, id)
        };
        Self {
            source,
            target,
            phase,
            importing,
            attribute,
        }
    }

    fn attach(&self, child: Frame) -> DomResult<()> {
        self.target.with_tree(|at, tree| {
            let location = child.target.location();
            if !Arc::ptr_eq(&location.tree, &at.tree) || !child.target.at_location(&location, tree)
            {
                return Err(doc::DOM_WRONG_DOCUMENT_ERR);
            }
            if child.attribute {
                tree.attach_attribute(at.id, location.id, false)?;
            } else {
                tree.mutate(at.id, doc::DOM_APPEND, location.id, None)?;
            }
            Ok(())
        })
    }
}

struct Cursor {
    stack: Vec<Frame>,
    origin: Arc<Mutex<Tree>>,
    destination: Arc<Mutex<Tree>>,
    deep: bool,
    active: Option<Id>,
}

impl Cursor {
    fn start(source: &Xml, target: Option<&Xml>, deep: bool) -> DomResult<(Xml, Self)> {
        let (document, handlers) =
            source.with_tree(|at, tree| (at.id == 0, tree.has_copy_handlers));
        if document && target.is_some() {
            return Err(doc::DOM_NOT_SUPPORTED_ERR);
        }
        let origin = source.location().tree;
        let mut cursor = Self {
            stack: Vec::new(),
            origin: origin.clone(),
            destination: origin,
            deep,
            active: None,
        };
        // The common case retains the bulk snapshot path without per-node handles.
        if !handlers {
            return Ok((source.copy(target, deep)?, cursor));
        }
        if document {
            cursor.destination = Arc::new(Mutex::new(Tree::new()));
        } else if let Some(target) = target {
            cursor.destination = target.location().tree;
        }
        let root = Frame::new(source.clone(), &cursor.destination, target.is_some(), true);
        let result = root.target.clone();
        cursor.stack.push(root);
        Ok((result, cursor))
    }

    fn next(&mut self, stop: bool) -> Result<(i32, i32, i32, i32)> {
        if let Some(id) = self.active.take() {
            let mut tree = self.destination.lock_unpoisoned();
            if tree.copy_views.remove(&id).is_some() {
                tree.copy_owners.remove(&id);
                if !stop && matches!(tree.nodes[id].kind, Kind::Element(..) | Kind::Fragment) {
                    // ParentNode.cloneNode clears the provisional list before
                    // traversing the original children, even for shallow copies.
                    while let Some(child) = tree.nodes[id].first {
                        tree.unlink(child);
                    }
                }
                tree.revision += 1;
            }
        }
        if stop {
            self.stack.clear();
        }
        while let Some(frame) = self.stack.last_mut() {
            let dest = frame.target.location();
            match &mut frame.phase {
                Phase::Attributes(index) => {
                    let attribute = frame.source.with_tree(|at, tree| {
                        while let Some(&id) = tree.nodes[at.id].attributes().get(*index) {
                            *index += 1;
                            if !frame.importing || tree.attribute(id).specified {
                                return Some(tree.handle(&at.tree, id));
                            }
                        }
                        None
                    });
                    if let Some(source) = attribute {
                        let next = Frame::new(source, &self.destination, frame.importing, false);
                        self.stack.push(next);
                    } else if frame.importing {
                        frame
                            .target
                            .with_tree(|at, tree| tree.restore_defaults(at.id, None));
                        frame.phase = Phase::Notify;
                    } else {
                        frame.phase = Phase::Finish;
                    }
                }
                Phase::Notify => {
                    frame.phase = Phase::Children(None);
                    let Some((kind, source)) = frame.source.with_tree(|at, tree| {
                        (tree.nodes[at.id].copy_handler && Arc::ptr_eq(&at.tree, &self.origin))
                            .then(|| (tree.nodes[at.id].code(), at.id))
                    }) else {
                        continue;
                    };
                    // A shallow clone initially exposes the source's children
                    // and attributes. Imports already own their copied attributes.
                    if !frame.importing && kind != doc::DOCUMENT {
                        let mut tree = self.destination.lock_unpoisoned();
                        tree.copy_views
                            .insert(dest.id, Arc::downgrade(&frame.source.location));
                        tree.revision += 1;
                        self.active = Some(dest.id);
                    }
                    return Ok((
                        if frame.importing { 2 } else { 1 },
                        kind,
                        source.try_into()?,
                        dest.id.try_into()?,
                    ));
                }
                Phase::Children(previous) => {
                    let child = if self.deep || frame.attribute {
                        frame.source.with_tree(|at, tree| {
                            let id = match previous {
                                None => tree.nodes[at.id].first,
                                Some(prev) => {
                                    let location = prev.location();
                                    if !Arc::ptr_eq(&location.tree, &at.tree)
                                        || !prev.at_location(&location, tree)
                                    {
                                        return None;
                                    }
                                    tree.nodes[location.id].next
                                }
                            }?;
                            Some(tree.handle(&at.tree, id))
                        })
                    } else {
                        None
                    };
                    if let Some(source) = child {
                        if !frame.importing
                            && dest.id != 0
                            && source.with_tree(|at, tree| tree.copy_owners.contains_key(&at.id))
                        {
                            return Ok((-doc::DOM_WRONG_DOCUMENT_ERR, 0, 0, 0));
                        }
                        *previous = Some(source.clone());
                        let next = Frame::new(
                            source,
                            &self.destination,
                            frame.importing || dest.id == 0,
                            false,
                        );
                        self.stack.push(next);
                    } else if !frame.importing && frame.target.tag_and_id().0 == doc::ELEMENT {
                        frame.phase = Phase::Attributes(0);
                    } else {
                        frame.phase = Phase::Finish;
                    }
                }
                Phase::Finish => {
                    let child = self.stack.pop().unwrap();
                    if let Some(parent) = self.stack.last()
                        && let Err(code) = parent.attach(child)
                    {
                        return Ok((-code, 0, 0, 0));
                    }
                }
            }
        }
        Ok((0, 0, 0, 0))
    }
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        abi::Import::DomCopyStart.name(),
        |mut caller: Caller<'_, T>, source: Handle, target: Option<Handle>, deep: i32| {
            let target = target.as_ref().map(|h| xml(&caller, h)).transpose()?;
            let source = xml(&caller, &source)?;
            Ok(match Cursor::start(source, target, deep != 0) {
                Ok((copy, cursor)) => {
                    let (kind, id) = copy.tag_and_id();
                    let document = if kind == doc::DOCUMENT {
                        Some(ExternRef::new(&mut caller, unjw_host_wasmtime::document(Node::Xml(copy.clone())))?)
                    } else {
                        None
                    };
                    (
                        0,
                        kind,
                        i32::try_from(id)?,
                        document,
                        Some(ExternRef::new(&mut caller, Mutex::new(cursor))?),
                    )
                }
                Err(code) => (code, 0, 0, None, None),
            })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        abi::Import::DomCopyNext.name(),
        |caller: Caller<'_, T>, cursor: Handle, stop: i32| {
            data::<Mutex<Cursor>, _>(&caller, &cursor)?
                .lock_unpoisoned()
                .next(stop != 0)
        },
    )?;
    Ok(())
}
