use unjw_host_wasmtime::object::RootedGcExt as _;
use unjw_host_wasmtime::MutexExt;
use unjw_host_wasmtime::object::Payload as _;

use std::{collections::HashMap, mem, sync::Arc};

use wasmtime::{
    ArrayRef, ArrayRefPre, Caller, Linker, Result, Rooted, StructRef, Val, ensure, error::Context,
};

use super::{Entry, Id, Kind, Location, Tree, Xml, abi, doc, xml};
use unjw::wasm::archive_runtime::Import;

impl Xml {
    fn adopt(
        &self,
        destination: &Self,
        relocate_wrappers: impl FnOnce(&[(Id, Id)]) -> Result<()>,
    ) -> Result<i32> {
        let target = destination.location();
        ensure!(target.id == 0, "DOM adoption target must be a document");
        loop {
            let origin = self.location();
            if Arc::ptr_eq(&origin.tree, &target.tree) {
                let mut tree = origin.tree.lock_unpoisoned();
                if !self.at_location(&origin, &tree) {
                    continue;
                }
                if origin.id == 0 {
                    return Ok(doc::DOM_NOT_SUPPORTED_ERR);
                }
                tree.detach_for_adoption(origin.id);
                return Ok(0);
            }
            if origin.id == 0 {
                return Ok(doc::DOM_NOT_SUPPORTED_ERR);
            }

            // Both arenas stay locked during the transfer. Acquire them in address order.
            let (mut source, mut destination) =
                if Arc::as_ptr(&origin.tree) < Arc::as_ptr(&target.tree) {
                    let source = origin.tree.lock_unpoisoned();
                    let destination = target.tree.lock_unpoisoned();
                    (source, destination)
                } else {
                    let destination = target.tree.lock_unpoisoned();
                    let source = origin.tree.lock_unpoisoned();
                    (source, destination)
                };
            if !self.at_location(&origin, &source) {
                continue;
            }

            let subtree = source.subtree(origin.id);
            let slots = destination
                .free
                .iter()
                .rev()
                .copied()
                .chain(destination.nodes.len()..);
            let moves: Vec<_> = subtree.into_iter().zip(slots).collect();
            let remap: HashMap<_, _> = moves.iter().copied().collect();
            let registered: Vec<_> = moves
                .iter()
                .copied()
                .filter(|&(id, _)| source.nodes[id].handle.strong_count() != 0)
                .collect();
            let extra_slots = moves.len().saturating_sub(destination.free.len());
            destination.nodes.try_reserve(extra_slots)?;
            source.free.try_reserve(moves.len())?;

            // Prepare and move guest cache entries before changing the native tree.
            // In particular, Wasm GC allocation may trap.
            relocate_wrappers(&registered)?;
            source.detach_for_adoption(origin.id);
            // Iterators belong to the creating document. Do not leave
            // registrations pointing at slots that are about to be reused.
            source.forget_adopted_iterators(&remap);
            for (old, new) in moves {
                let mut entry = mem::replace(&mut source.nodes[old], Entry::new(Kind::Vacant));
                source.free.push(old);
                entry.remap(&remap);
                destination.has_copy_handlers |= entry.copy_handler;
                source.copy_views.remove(&old);
                source.copy_owners.remove(&old);
                if let Some(handle) = entry.handle.upgrade() {
                    *handle.lock_unpoisoned() = Location {
                        tree: Arc::clone(&target.tree),
                        id: new,
                    };
                }
                let inserted = destination.insert_entry(entry);
                debug_assert_eq!(inserted, new);
            }
            source.revision += 1;
            destination.revision += 1;
            return Ok(0);
        }
    }
}

impl Tree {
    fn detach_for_adoption(&mut self, id: Id) {
        if let Some(owner) = self.nodes[id].attribute().and_then(|attr| attr.owner) {
            self.remove_attribute(owner, id, true);
        } else {
            self.unlink(id);
        }
    }

    fn subtree(&self, id: Id) -> Vec<Id> {
        let mut nodes = vec![id];
        let mut cursor = 0;
        while let Some(&id) = nodes.get(cursor) {
            nodes.extend_from_slice(self.nodes[id].attributes());
            nodes.extend(self.children(id));
            cursor += 1;
        }
        nodes
    }
}

impl Entry {
    fn remap(&mut self, ids: &HashMap<Id, Id>) {
        let remap = |id: Option<Id>| id.map(|id| ids[&id]);
        self.parent = remap(self.parent);
        self.previous = remap(self.previous);
        self.next = remap(self.next);
        self.first = remap(self.first);
        self.last = remap(self.last);
        match &mut self.kind {
            Kind::Element(_, attributes) => {
                for attr in attributes {
                    *attr = ids[attr];
                }
            }
            Kind::Attribute(attr) => {
                attr.owner = remap(attr.owner);
                attr.id_registered = false;
            }
            _ => {}
        }
    }
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::DomAdopt.name(),
        |mut caller: Caller<'_, T>, target: Rooted<StructRef>, source: Rooted<StructRef>| {
            let target_handle = target.payload_field(&mut caller, doc::DOM_HANDLE_FIELD)?;
            let target_handle = target_handle
                .externref()
                .flatten()
                .context("DOM document handle")?
                .to_rooted(&mut caller)?;
            let source_handle = source.payload_field(&mut caller, doc::DOM_HANDLE_FIELD)?;
            let source_handle = source_handle
                .externref()
                .flatten()
                .context("DOM node handle")?
                .to_rooted(&mut caller)?;
            let destination = xml(&caller, &target_handle)?.clone();
            let node = xml(&caller, &source_handle)?.clone();
            if adopt_provisional(&mut caller, &node, &source, &target)? {
                return Ok(0);
            }
            node.adopt(&destination, |moves| {
                relocate(&mut caller, &source, &target, moves)
            })
        },
    )?;
    Ok(())
}

fn cache<T>(caller: &mut Caller<'_, T>, document: &Rooted<StructRef>) -> Result<super::GuestArray> {
    let field = document.payload_field(&mut *caller, doc::DOM_CACHE_FIELD)?;
    field
        .anyref()
        .flatten()
        .context("DOM wrapper cache")?
        .rooted_array(caller)?
        .context("DOM wrapper cache array")
}

// A ParentNode clone still shares its child list during user-data callbacks.
// Xerces propagates setOwnerDocument into that list, then resets the clone's
// own owner on return. Keep the original links and wrapper cache intact. The
// foreign document references must stay in the GC heap, not in the Rust arena.
fn adopt_provisional<T>(
    caller: &mut Caller<'_, T>,
    node: &Xml,
    source: &Rooted<StructRef>,
    target: &Rooted<StructRef>,
) -> Result<bool> {
    node.with_tree(|at, tree| {
        if !tree.copy_views.contains_key(&at.id)
            || !matches!(tree.nodes[at.id].kind, Kind::Element(..) | Kind::Fragment)
        {
            return Ok(false);
        }
        let owner = source
            .payload_field(&mut *caller, doc::DOM_OWNER_FIELD)?
            .anyref()
            .flatten()
            .context("clone document")?
            .rooted_struct(&mut *caller)?
            .context("clone document struct")?;
        let slot = if Rooted::ref_eq(&*caller, &owner, target)? {
            0
        } else {
            owner_slot(caller, &owner, target, tree)?
        };
        let shared = tree.copy_children(at.id);
        let mut parents = vec![at.id];
        parents.extend(
            tree.descendants(shared).filter(|&child| {
                matches!(tree.nodes[child].kind, Kind::Element(..) | Kind::Fragment)
            }),
        );
        for id in parents {
            if slot == 0 {
                tree.copy_owners.remove(&id);
            } else {
                tree.copy_owners.insert(id, slot);
            }
        }
        Ok(true)
    })
}

fn owner_slot<T>(
    caller: &mut Caller<'_, T>,
    owner: &Rooted<StructRef>,
    target: &Rooted<StructRef>,
    tree: &Tree,
) -> Result<i32> {
    let field = owner.payload_field(&mut *caller, doc::DOM_COPY_OWNERS_FIELD)?;
    let existing = field
        .anyref()
        .flatten()
        .map(|r| r.rooted_array(&mut *caller))
        .transpose()?
        .flatten();
    let length = if let Some(array) = &existing {
        let len = array.len(&*caller)?;
        for index in 0..len {
            let slot = i32::try_from(index + 1)?;
            if !tree.copy_owners.values().any(|&v| v == slot) {
                array.set(&mut *caller, index, Val::AnyRef(Some(target.to_anyref().into())))?;
                return Ok(slot);
            }
            let value = array.get(&mut *caller, index)?;
            if let Some(doc) = value.anyref().flatten()
                && unjw_host_wasmtime::object::ref_eq(
                    &*caller,
                    doc,
                    &target.to_anyref().into(),
                )?
            {
                return Ok(slot);
            }
        }
        len
    } else {
        0
    };
    let ty = cache(caller, owner)?.ty(&*caller)?;
    let allocator = ArrayRefPre::new(&mut *caller, ty);
    let array = ArrayRef::new(&mut *caller, &allocator, &Val::AnyRef(None), length + 1)?;
    if let Some(old) = existing {
        for index in 0..length {
            let value = old.get(&mut *caller, index)?;
            array.set(&mut *caller, index, value)?;
        }
    }
    array.set(&mut *caller, length, Val::AnyRef(Some(target.to_anyref().into())))?;
    owner.set_payload_field(
        &mut *caller,
        doc::DOM_COPY_OWNERS_FIELD,
        Val::AnyRef(Some(array.to_anyref().into())),
    )?;
    Ok(i32::try_from(length + 1)?)
}

fn relocate<T>(
    caller: &mut Caller<'_, T>,
    source: &Rooted<StructRef>,
    target: &Rooted<StructRef>,
    moves: &[(Id, Id)],
) -> Result<()> {
    let old_owner = source.payload_field(&mut *caller, doc::DOM_OWNER_FIELD)?;
    let old_owner = old_owner
        .anyref()
        .flatten()
        .context("source DOM document")?
        .rooted_struct(&mut *caller)?
        .context("source DOM document struct")?;
    let old_cache = cache(caller, &old_owner)?;
    let capacity = old_cache.len(&*caller)? as usize;
    let mut wrappers = Vec::new();
    let mut required = 0;
    for &(old, new) in moves {
        if old < capacity {
            let field = old_cache.get(&mut *caller, old as u32)?;
            if let Some(wrapper) = field.anyref().flatten() {
                let node = wrapper.rooted_struct(&mut *caller)?.context("cached DOM node")?;
                let new = i32::try_from(new)? as u32;
                required = required.max(new + 1);
                wrappers.push((old as u32, new, node));
            }
        }
    }
    let target_cache = cache(caller, target)?;
    let length = target_cache.len(&*caller)?;
    let target_cache = if required > length {
        let size = required.max(length.saturating_mul(2));
        let ty = target_cache.ty(&*caller)?;
        let allocator = ArrayRefPre::new(&mut *caller, ty);
        let new_cache = ArrayRef::new(&mut *caller, &allocator, &Val::AnyRef(None), size)?;
        for index in 0..length {
            let previous = target_cache.get(&mut *caller, index)?;
            new_cache.set(&mut *caller, index, previous)?;
        }
        target.set_payload_field(
            &mut *caller,
            doc::DOM_CACHE_FIELD,
            Val::AnyRef(Some(new_cache.to_anyref().into())),
        )?;
        new_cache
    } else {
        target_cache
    };
    for (old, new, node) in wrappers {
        node.set_payload_field(
            &mut *caller,
            doc::DOM_OWNER_FIELD,
            Val::AnyRef(Some(target.to_anyref().into())),
        )?;
        target_cache.set(&mut *caller, new, Val::AnyRef(Some(node.to_anyref().into())))?;
        old_cache.set(&mut *caller, old, Val::AnyRef(None))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::{Node, parse};
    use super::*;

    #[test]
    fn failing_to_prepare_guest_wrappers_leaves_both_arenas_unchanged() {
        let source = parse(b"<root><moved><child/></moved></root>", true).unwrap();
        let target = Xml::document(Tree::new());
        let Some(Node::Xml(root)) = source.select(doc::ROOT, None, None) else {
            panic!("document root");
        };
        let Some(Node::Xml(moved)) = root.select(doc::FIRST_CHILD, None, None) else {
            panic!("node to adopt");
        };
        let Some(Node::Xml(child)) = moved.select(doc::FIRST_CHILD, None, None) else {
            panic!("child node");
        };
        let before = moved.location();
        let result = moved.adopt(&target, |_| {
            wasmtime::bail!("guest cache allocation failed")
        });
        assert!(result.is_err());
        assert!(Arc::ptr_eq(&moved.location().tree, &before.tree));
        assert_eq!(moved.location().id, before.id);
        assert!(root.select(doc::FIRST_CHILD, None, None).is_some());
        assert_eq!(target.with_tree(|_, tree| tree.nodes.len()), 1);

        assert_eq!(
            moved
                .adopt(&target, |moves| {
                    assert_eq!(moves.len(), 2);
                    Ok(())
                })
                .unwrap(),
            0
        );
        assert!(root.select(doc::FIRST_CHILD, None, None).is_none());
        assert!(moved.select(doc::PARENT, None, None).is_none());
        assert!(Arc::ptr_eq(&target.location().tree, &child.location().tree));
        let reused = source
            .create(doc::ELEMENT, Some("reuse".encode_utf16().collect()), None)
            .unwrap();
        assert_eq!(reused, before.id + 1);
        let Some(Node::Xml(selected)) = moved.select(doc::FIRST_CHILD, None, None) else {
            panic!("moved child");
        };
        assert!(Arc::ptr_eq(&selected.location, &child.location));
    }
}
