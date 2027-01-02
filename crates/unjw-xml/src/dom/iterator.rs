//! NodeIterator removal notifications run before the old sibling links
//! disappear. Java filters run later, outside the arena lock.
use unjw_host_wasmtime::MutexExt;
use super::*;

pub(super) struct Cursor {
    tree: Weak<Mutex<Tree>>,
    root: Id,
    reference: Id,
    before: bool,
    pending: Option<Xml>,
}

type Shared = Arc<Mutex<Cursor>>;

impl Tree {
    fn following(&self, mut id: Id, root: Id) -> Option<Id> {
        while id != root {
            if let Some(next) = self.nodes[id].next {
                return Some(next);
            }
            id = self.nodes[id].parent?;
        }
        None
    }

    fn preceding(&self, id: Id) -> Id {
        let Some(mut previous) = self.nodes[id].previous else {
            return self.nodes[id].parent.expect("attached child");
        };
        while let Some(last) = self.nodes[previous].last {
            previous = last;
        }
        previous
    }

    pub(super) fn forget_adopted_iterators(&mut self, moved: &HashMap<Id, Id>) {
        self.iterators.retain(|weak| {
            weak.upgrade().is_some_and(|shared| {
                let cursor = shared.lock_unpoisoned();
                !moved.contains_key(&cursor.root) && !moved.contains_key(&cursor.reference)
            })
        });
    }

    pub(super) fn repair_iterators(&mut self, removed: Id) {
        let mut iterators = std::mem::take(&mut self.iterators);
        iterators.retain(|weak| {
            let Some(shared) = weak.upgrade() else {
                return false;
            };
            let mut cursor = shared.lock_unpoisoned();
            let inside = std::iter::successors(Some(cursor.reference), |&id| self.nodes[id].parent)
                .take_while(|&id| id != cursor.root)
                .any(|id| id == removed);
            if inside {
                let next = cursor
                    .before
                    .then(|| self.following(removed, cursor.root))
                    .flatten();
                cursor.before = next.is_some();
                cursor.reference = next.unwrap_or_else(|| self.preceding(removed));
                // Retain the location, not a slot number that adoption can recycle.
                let Some(tree) = cursor.tree.upgrade() else {
                    return false;
                };
                cursor.pending = Some(self.handle(&tree, cursor.reference));
            }
            true
        });
        self.iterators = iterators;
    }
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::DomIteratorNew.name(),
        |mut caller: Caller<'_, T>, root: Handle| {
            let shared = xml(&caller, &root)?.with_tree(|at, tree| {
                let cursor = Arc::new(Mutex::new(Cursor {
                    tree: Arc::downgrade(&at.tree),
                    root: at.id,
                    reference: at.id,
                    before: true,
                    pending: None,
                }));
                if tree.iterators.len() == tree.iterators.capacity() {
                    tree.iterators.retain(|weak| weak.strong_count() != 0);
                }
                tree.iterators.push(Arc::downgrade(&cursor));
                cursor
            });
            ExternRef::new(&mut caller, shared)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DomIteratorPosition.name(),
        |caller: Caller<'_, T>, handle: Handle| -> Result<(i32, i32, i32)> {
            let shared = data::<Shared, _>(&caller, &handle)?;
            let (node, before) = {
                let mut cursor = shared.lock_unpoisoned();
                (cursor.pending.take(), cursor.before)
            };
            if let Some(node) = node {
                let (kind, id) = node.tag_and_id();
                Ok((kind, id as i32, i32::from(before)))
            } else {
                Ok((0, 0, 0))
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DomIteratorAccept.name(),
        |caller: Caller<'_, T>, handle: Handle, node: Handle, before: i32| -> Result<()> {
            let location = xml(&caller, &node)?.location();
            let mut cursor = data::<Shared, _>(&caller, &handle)?
                .lock_unpoisoned();
            if cursor.tree.as_ptr() == Arc::as_ptr(&location.tree) {
                cursor.reference = location.id;
            }
            cursor.before = before != 0;
            cursor.pending = None;
            Ok(())
        },
    )?;
    Ok(())
}
