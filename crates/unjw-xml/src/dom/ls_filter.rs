//! Replay the parsed document in input order. Release the arena lock at each
//! callback so Java can inspect and edit the partial document.
use super::*;

const REJECT: i32 = 2;
const SKIP: i32 = 3;
const INTERRUPT: i32 = 4;

struct Frame {
    parent: Id,
    owner: Xml,
    children: std::vec::IntoIter<Id>,
    notify_end: bool,
}

impl Frame {
    fn in_arena(&self, tree: &Tree) -> bool {
        tree.nodes[self.parent].handle.as_ptr() == Arc::as_ptr(&self.owner.location)
    }

    fn take(tree: &mut Tree, arena: &Arc<Mutex<Tree>>, parent: Id, notify_end: bool) -> Self {
        let children = tree.children(parent).collect::<Vec<_>>();
        for &child in &children {
            tree.unlink(child);
        }
        Self {
            parent,
            owner: tree.handle(arena, parent),
            children: children.into_iter(),
            notify_end,
        }
    }
}

enum Callback {
    Start(Frame),
    End(Id, Xml),
}

pub(super) struct Cursor {
    document: Xml,
    frames: Vec<Frame>,
    pending: Option<Callback>,
    incomplete: Box<[Id]>,
}

impl Cursor {
    pub(super) fn new(document: Xml) -> Result<Self> {
        ensure!(document.kind() == doc::DOCUMENT, "expected LS document");
        let (frame, incomplete) = document.with_tree(|at, tree| {
            let frame = Frame::take(tree, &at.tree, at.id, false);
            (frame, std::mem::take(&mut tree.ls_incomplete))
        });
        Ok(Self {
            document,
            frames: vec![frame],
            pending: None,
            incomplete,
        })
    }

    pub(super) fn next(&mut self, decision: i32) -> Result<(i32, i32)> {
        let Self {
            document,
            frames,
            pending,
            incomplete,
        } = self;
        document.with_tree(|at, tree| {
            if decision == INTERRUPT {
                frames.clear();
                *pending = None;
                return Ok((0, 0));
            }
            if let Some(callback) = pending.take() {
                let Some(active) = frames.last() else {
                    return Ok((0, 0));
                };
                let parent = active.parent;
                // A callback can adopt a node into another document, making
                // its old arena slot available for reuse.
                if !active.in_arena(tree) {
                    frames.clear();
                    return Ok((0, 0));
                }
                match callback {
                    Callback::Start(mut frame) => {
                        if decision == SKIP {
                            frame.parent = parent;
                            frame.owner = active.owner.clone();
                            frame.notify_end = false;
                            frames.push(frame);
                        } else if decision != REJECT {
                            let id = frame.parent;
                            if frame.in_arena(tree)
                                && tree.nodes[id].parent.is_none()
                                && tree
                                    .validate_child_edit(parent, doc::DOM_APPEND, id, None)
                                    .is_ok()
                            {
                                tree.insert(parent, id, None);
                                frames.push(frame);
                            }
                        }
                    }
                    Callback::End(id, owner) => {
                        if tree.nodes[id].handle.as_ptr() == Arc::as_ptr(&owner.location)
                            && tree.nodes[id].parent == Some(parent)
                            && matches!(decision, REJECT | SKIP)
                        {
                            if decision == SKIP {
                                while let Some(child) = tree.nodes[id].first {
                                    tree.unlink(child);
                                    tree.insert(parent, child, Some(id));
                                }
                            }
                            tree.unlink(id);
                        }
                    }
                }
            }
            while let Some(frame) = frames.last_mut() {
                let parent = frame.parent;
                if !frame.in_arena(tree) {
                    frames.pop();
                    continue;
                }
                let Some(id) = frame.children.next() else {
                    // The document and open elements form an increasing path
                    // in parse allocation order. Rejection may skip the deepest
                    // frame, but must still fail at the enclosing open element.
                    if incomplete.binary_search(&parent).is_ok() {
                        frames.clear();
                        return Ok((doc::LS_FILTER_ERROR, 0));
                    }
                    let notify = frame.notify_end;
                    frames.pop();
                    if notify {
                        *pending = Some(Callback::End(parent, tree.handle(&at.tree, parent)));
                        return Ok((doc::ELEMENT, i32::try_from(parent)?));
                    }
                    continue;
                };
                if tree.nodes[id].parent.is_some() || matches!(tree.nodes[id].kind, Kind::Vacant) {
                    continue;
                }
                let kind = tree.nodes[id].code();
                if parent == 0 && kind == doc::ELEMENT && tree.root(parent).is_some() {
                    continue;
                }
                if kind == doc::ELEMENT {
                    let root = parent == 0;
                    let child = Frame::take(tree, &at.tree, id, !root);
                    if !root {
                        *pending = Some(Callback::Start(child));
                        return Ok((-kind, i32::try_from(id)?));
                    }
                    tree.insert(parent, id, None);
                    frames.push(child);
                } else {
                    tree.insert(parent, id, None);
                    if kind != doc::XML_DOCTYPE {
                        *pending = Some(Callback::End(id, tree.handle(&at.tree, id)));
                        return Ok((kind, i32::try_from(id)?));
                    }
                }
            }
            Ok((0, 0))
        })
    }
}
