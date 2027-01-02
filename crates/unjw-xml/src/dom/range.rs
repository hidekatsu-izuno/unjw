//! Range boundaries count UTF-16 units in character data and child nodes
//! elsewhere. A boundary after the last child is outside the entire subtree.
use unjw_host_wasmtime::MutexExt;
use super::*;

impl Tree {
    fn after_subtree(&self, mut id: Id) -> Option<Id> {
        loop {
            let node = &self.nodes[id];
            if let Some(next) = node.next {
                return Some(next);
            }
            id = node.parent?;
        }
    }

    fn boundary(&self, id: Id, offset: usize) -> (Option<Id>, usize) {
        let node = &self.nodes[id];
        if node.value().is_some() {
            (Some(id), offset)
        } else {
            (
                self.children(id)
                    .nth(offset)
                    .or_else(|| self.after_subtree(id)),
                0,
            )
        }
    }

    fn range_text(&mut self, start: (Id, usize), end: (Id, usize)) -> Vec<u16> {
        self.materialize_attribute(start.0);
        self.materialize_attribute(end.0);
        let (mut cursor, mut from) = self.boundary(start.0, start.1);
        let (stop, to) = self.boundary(end.0, end.1);
        let mut text = Vec::new();
        while let Some(id) = cursor {
            let node = &self.nodes[id];
            if matches!(node.code(), doc::XML_TEXT_NODE | doc::XML_CDATA) {
                let value = node.value().expect("text node");
                let until = if cursor == stop {
                    to.min(value.len())
                } else {
                    value.len()
                };
                if from < until {
                    text.extend_from_slice(&value[from..until]);
                }
            }
            if cursor == stop {
                break;
            }
            from = 0;
            cursor = node.first.or_else(|| self.after_subtree(id));
        }
        text
    }
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::DomRangeMutate.name(),
        |mut caller: Caller<'_, T>,
         parent: Handle,
         op: i32,
         child: Handle,
         reference: Option<Handle>,
         track: i32|
         -> Result<(i32, Option<Handle>)> {
            let child = xml(&caller, &child)?;
            let reference = reference.as_ref().map(|h| xml(&caller, h)).transpose()?;
            match xml(&caller, &parent)?.mutate_tracking(op, child, reference, track != 0) {
                Ok(change) => Ok((
                    0,
                    change
                        .map(|v| ExternRef::new(&mut caller, Adjustment::Child(v)))
                        .transpose()?,
                )),
                Err(status) => Ok((status, None)),
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DomRangeBulk.name(),
        |mut caller: Caller<'_, T>,
         node: Handle,
         op: i32,
         value: Option<GuestArray>,
         track: i32|
         -> Result<(i32, Option<Handle>)> {
            let value = input(&mut caller, value)?;
            let (result, change) = xml(&caller, &node)?.with_tree(|at, tree| {
                let mut edits = (track != 0).then(Vec::new);
                let result = tree.bulk(at.id, op, value, edits.as_mut());
                (
                    result,
                    edits.map(|edits| Adjustment::Bulk(at.clone(), edits)),
                )
            });
            Ok((
                result,
                change.map(|v| ExternRef::new(&mut caller, v)).transpose()?,
            ))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DomRangeAdjust.name(),
        |caller: Caller<'_, T>,
         change: Handle,
         container: Handle,
         offset: i32|
         -> Result<(i32, i32, i32)> {
            let change = data::<Adjustment, _>(&caller, &change)?;
            Ok(xml(&caller, &container)?.with_tree(|at, tree| {
                let point = (at.id, offset as usize);
                if !Arc::ptr_eq(&at.tree, &change.location().tree) {
                    return (0, 0, offset);
                }
                let (id, pos) = change.adjust(tree, point);
                if id == at.id {
                    (0, 0, pos as i32)
                } else {
                    (tree.nodes[id].code(), id as i32, pos as i32)
                }
            }))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DomRangeCompare.name(),
        |caller: Caller<'_, T>, start: Handle, from: i32, end: Handle, to: i32| -> Result<i32> {
            let a = xml(&caller, &start)?.location();
            let b = xml(&caller, &end)?.location();
            if !Arc::ptr_eq(&a.tree, &b.tree) {
                return Ok(-2);
            }
            let tree = a.tree.lock_unpoisoned();
            Ok(tree.compare_points((a.id, from as usize), (b.id, to as usize)))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DomRangeEdit.name(),
        |caller: Caller<'_, T>,
         start: Handle,
         from: i32,
         end: Handle,
         to: i32,
         op: i32,
         arg: Option<Handle>|
         -> Result<EditResult> {
            perform_edit(&caller, &start, from, &end, to, op, arg, false, &mut None)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DomRangeEditTracked.name(),
        |mut caller: Caller<'_, T>,
         start: Handle,
         from: i32,
         end: Handle,
         to: i32,
         op: i32,
         arg: Option<Handle>,
         track: i32|
         -> Result<TrackedResult> {
            let mut log = None;
            let (status, fragment, sk, si, so, ek, ei, eo) = perform_edit(
                &caller,
                &start,
                from,
                &end,
                to,
                op,
                arg,
                track != 0,
                &mut log,
            )?;
            let handle = log
                .filter(|log| !log.edits.is_empty())
                .map(|log| ExternRef::new(&mut caller, Adjustment::Bulk(log.origin, log.edits)))
                .transpose()?;
            Ok((status, fragment, sk, si, so, ek, ei, eo, handle))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DomRangeText.name(),
        |mut caller: Caller<'_, T>,
         start: Handle,
         from: i32,
         end: Handle,
         to: i32,
         template: GuestArray| {
            let a = xml(&caller, &start)?.location();
            let b = xml(&caller, &end)?.location();
            let result = if Arc::ptr_eq(&a.tree, &b.tree) {
                a.tree
                    .lock_unpoisoned()
                    .range_text((a.id, from as usize), (b.id, to as usize))
            } else {
                Vec::new()
            };
            char_array(&mut caller, &template, result.into_iter())
        },
    )?;
    Ok(())
}

// Status, fragment ID, then the two updated (kind, node ID, offset) triples.
type EditResult = (i32, i32, i32, i32, i32, i32, i32, i32);
type Point = (Id, usize);

type TrackedResult = (i32, i32, i32, i32, i32, i32, i32, i32, Option<Handle>);

struct Log {
    origin: Location,
    edits: Vec<Edit>,
}

fn perform_edit<T>(
    caller: &Caller<'_, T>,
    start: &Handle,
    from: i32,
    end: &Handle,
    to: i32,
    op: i32,
    arg: Option<Handle>,
    track: bool,
    log: &mut Option<Log>,
) -> Result<EditResult> {
    let a = xml(caller, start)?.location();
    let b = xml(caller, end)?.location();
    let arg = arg
        .as_ref()
        .map(|h| xml(caller, h).map(Xml::location))
        .transpose()?;
    if !Arc::ptr_eq(&a.tree, &b.tree)
        || arg.as_ref().is_some_and(|n| !Arc::ptr_eq(&a.tree, &n.tree))
    {
        return Ok((doc::DOM_WRONG_DOCUMENT_ERR, 0, 0, 0, 0, 0, 0, 0));
    }
    if track {
        *log = Some(Log {
            origin: a.clone(),
            edits: Vec::new(),
        });
    }
    let mut tree = a.tree.lock_unpoisoned();
    Ok(
        match tree.edit_range(
            (a.id, from as usize),
            (b.id, to as usize),
            op,
            arg.map(|n| n.id),
            log.as_mut(),
        ) {
            Ok((fragment, (s, x), (e, y))) => (
                0,
                fragment as i32,
                tree.nodes[s].code(),
                s as i32,
                x as i32,
                tree.nodes[e].code(),
                e as i32,
                y as i32,
            ),
            Err(status) => (status, 0, 0, 0, 0, 0, 0, 0),
        },
    )
}

impl Tree {
    fn range_path(&self, node: Id) -> Vec<Id> {
        let mut path: Vec<_> =
            std::iter::successors(Some(node), |&n| self.nodes[n].parent).collect();
        path.reverse();
        path
    }

    pub(super) fn child_number(&self, id: Id) -> usize {
        std::iter::successors(self.nodes[id].previous, |&n| self.nodes[n].previous).count()
    }

    fn compare_points(&self, a: Point, b: Point) -> i32 {
        if a.0 == b.0 {
            return a.1.cmp(&b.1) as i32;
        }
        let left = self.range_path(a.0);
        let right = self.range_path(b.0);
        let depth = left.iter().zip(&right).take_while(|(x, y)| x == y).count();
        if depth == 0 {
            return -2;
        }
        match (left.get(depth), right.get(depth)) {
            (None, Some(&y)) => {
                if a.1 <= self.child_number(y) {
                    -1
                } else {
                    1
                }
            }
            (Some(&x), None) => {
                if self.child_number(x) < b.1 {
                    -1
                } else {
                    1
                }
            }
            (Some(&x), Some(&y)) => self.child_number(x).cmp(&self.child_number(y)) as i32,
            _ => unreachable!(),
        }
    }

    fn insert_range(
        &mut self,
        a: Point,
        mut b: Point,
        node: Id,
        mut log: Option<&mut Log>,
    ) -> DomResult<(Point, Point)> {
        if matches!(
            self.nodes[node].kind,
            Kind::Attribute(_) | Kind::Dtd(_) | Kind::Document
        ) {
            return Err(-2);
        }
        let split = self.nodes[a.0].code() == doc::XML_TEXT_NODE;
        let parent = if split {
            self.nodes[a.0].parent.ok_or(doc::DOM_HIERARCHY_ERR)?
        } else {
            a.0
        };
        let before = if split {
            self.nodes[a.0].next
        } else {
            self.children(parent).nth(a.1)
        };
        let count = self.nodes[parent].count;
        if node == a.0 {
            return Err(doc::DOM_HIERARCHY_ERR);
        }
        let change = log.as_ref().map(|log| {
            let at = Location {
                tree: Arc::clone(&log.origin.tree),
                id: parent,
            };
            Change::capture(self, &at, doc::DOM_INSERT, node, before)
        });
        self.mutate(parent, doc::DOM_INSERT, node, before)?;
        if let (Some(log), Some(change)) = (&mut log, change) {
            log.edits.push(Edit::Move(Box::new(change)));
        }
        if split {
            let Kind::Characters(_, value) = &mut self.nodes[a.0].kind else {
                unreachable!()
            };
            let tail = value.split_off(a.1);
            let id = self.add(Kind::Characters(doc::XML_TEXT_NODE, tail));
            self.insert(parent, id, before);
            if let Some(log) = log {
                log.edits.push(Edit::Insert(parent, self.child_number(id)));
                log.edits.push(Edit::Split(a.0, id, a.1));
            }
            if b.0 == a.0 {
                b = (id, b.1.saturating_sub(a.1));
            }
        }
        if b.0 == parent && (split || b.1 != 0) {
            b.1 += self.nodes[parent].count.saturating_sub(count);
        }
        Ok((a, b))
    }

    fn edit_range(
        &mut self,
        a: Point,
        b: Point,
        op: i32,
        arg: Option<Id>,
        mut log: Option<&mut Log>,
    ) -> DomResult<(Id, Point, Point)> {
        for (id, offset) in [a, b] {
            // Inline Attr values count as one child in the Java NodeList.
            self.materialize_attribute(id);
            let entry = &self.nodes[id];
            if offset > entry.value().map_or(entry.count, <[u16]>::len) {
                return Err(doc::DOM_INDEX_SIZE_ERR);
            }
        }
        if op == doc::RANGE_INSERT {
            let (a, b) = self.insert_range(a, b, arg.ok_or(doc::DOM_HIERARCHY_ERR)?, log)?;
            return Ok((0, a, b));
        }
        if op == doc::RANGE_SURROUND {
            let id = arg.ok_or(doc::DOM_HIERARCHY_ERR)?;
            if matches!(
                self.nodes[id].kind,
                Kind::Attribute(_) | Kind::Dtd(_) | Kind::Document | Kind::Fragment
            ) {
                return Err(-2);
            }
            let parent = |id: Id| {
                if self.nodes[id].code() == doc::XML_TEXT_NODE {
                    self.nodes[id].parent
                } else {
                    Some(id)
                }
            };
            if parent(a.0) != parent(b.0) {
                return Err(-1);
            }
            if self.range_path(a.0).contains(&id) || self.range_path(b.0).contains(&id) {
                return Err(doc::DOM_HIERARCHY_ERR);
            }
        }
        let left = self.range_path(a.0);
        let right = self.range_path(b.0);
        let depth = left.iter().zip(&right).take_while(|(x, y)| x == y).count();
        if depth == 0 {
            return Err(doc::DOM_WRONG_DOCUMENT_ERR);
        }
        let common = left[depth - 1];
        let collapsed = if let Some(&child) = left.get(depth) {
            (common, self.child_number(child) + 1)
        } else {
            a
        };
        let clone = op == doc::RANGE_CLONE;
        let keep = op != doc::RANGE_DELETE;
        let fragment = if keep { self.add(Kind::Fragment) } else { 0 };
        // Only the two boundary paths need partial copies. Move complete
        // subtrees on extraction to retain existing Java node identities.
        let mut pending = vec![(common, fragment, depth, true, true)];
        while let Some((id, out, d, start, end)) = pending.pop() {
            if !start && !end {
                if !clone {
                    if let Some(log) = &mut log {
                        let parent = self.nodes[id].parent.ok_or(doc::DOM_HIERARCHY_ERR)?;
                        log.edits
                            .push(Edit::Detach(parent, id, self.child_number(id)));
                    }
                    self.unlink(id);
                }
                if keep {
                    let selected = if clone { self.range_copy(id, true) } else { id };
                    self.insert(out, selected, None);
                }
                continue;
            }
            if let Some(value) = self.nodes[id].value() {
                // Only Text is split at a partial boundary. Other leaf
                // kinds retain their full value on both sides of a copy.
                if self.nodes[id].code() != doc::XML_TEXT_NODE && start != end {
                    if keep {
                        let copy = self.range_copy(id, false);
                        self.insert(out, copy, None);
                    }
                    continue;
                }
                let from = if start { a.1 } else { 0 };
                let to = if end { b.1 } else { value.len() };
                // A partial text boundary contributes a Text node even if
                // the selected prefix or suffix is empty. A collapsed range
                // within one container still produces an empty fragment.
                if from < to || (start != end && self.nodes[id].code() == doc::XML_TEXT_NODE) {
                    let selected = value[from..to].to_vec();
                    if keep {
                        let copy = self.range_copy(id, false);
                        self.set_text(copy, Some(selected), false);
                        self.insert(out, copy, None);
                    }
                    if !clone {
                        let remaining = self.nodes[id].value().unwrap();
                        let remaining = [&remaining[..from], &remaining[to..]].concat();
                        self.set_text(id, Some(remaining), false);
                        if let Some(log) = &mut log
                            && self.nodes[id].code() == doc::XML_TEXT_NODE
                        {
                            // Xerces deletes a substring for a single text container,
                            // but replaces the text on partially selected branches.
                            log.edits.push(if a.0 == b.0 {
                                Edit::Delete(id, from, to)
                            } else {
                                Edit::Reset(id)
                            });
                        }
                    }
                }
                continue;
            }
            let target = if keep && id != common {
                let n = self.range_copy(id, false);
                self.insert(out, n, None);
                n
            } else {
                out
            };
            let first = if start {
                left.get(d).map_or(a.1, |&n| self.child_number(n))
            } else {
                0
            };
            let last = if end {
                right.get(d).map_or(b.1, |&n| self.child_number(n) + 1)
            } else {
                self.nodes[id].count
            };
            let base = pending.len();
            for child in self.children(id).take(last).skip(first) {
                pending.push((
                    child,
                    target,
                    d + 1,
                    start && left.get(d) == Some(&child),
                    end && right.get(d) == Some(&child),
                ));
            }
            pending[base..].reverse();
        }
        if clone {
            return Ok((fragment, a, b));
        }
        // Xerces collapses a cross-branch edit with setStartAfter or
        // setEndBefore. These require a legal root, even after removal.
        if a.0 != b.0
            && !matches!(
                self.nodes[left[0]].code(),
                doc::DOCUMENT | doc::XML_ATTRIBUTE | doc::XML_FRAGMENT
            )
        {
            // Extracted nodes may already have published Java handles.
            // They retain the fragment as their parent after this error.
            return Err(-2);
        }
        if op == doc::RANGE_SURROUND {
            let wrapper = arg.unwrap();
            self.insert_range(collapsed, collapsed, wrapper, log)?;
            self.mutate(wrapper, doc::DOM_APPEND, fragment, None)?;
            self.discard(fragment);
            let parent = self.nodes[wrapper].parent.ok_or(doc::DOM_HIERARCHY_ERR)?;
            let index = self.child_number(wrapper);
            return Ok((0, (parent, index), (parent, index + 1)));
        }
        Ok((fragment, collapsed, collapsed))
    }
}

// Replay the OpenJDK order: detach the incoming node, insert it before
// the reference, then remove the old child for replaceChild. The arena
// performs these steps atomically, so retain the original sibling positions.
pub(super) struct Change {
    parent: Location,
    source: Option<Point>,
    child: Id,
    fragment: Option<std::collections::HashSet<Id>>,
    insert: Option<usize>,
    replaced: Option<Id>,
}

impl Change {
    pub(super) fn capture(
        tree: &Tree,
        at: &Location,
        op: i32,
        child: Id,
        reference: Option<Id>,
    ) -> Self {
        let fragment = (op != doc::DOM_REMOVE && tree.nodes[child].code() == doc::XML_FRAGMENT)
            .then(|| tree.children(child).collect());
        let source = tree.nodes[child]
            .parent
            .map(|parent| (parent, tree.child_number(child)));
        let insert = (op != doc::DOM_REMOVE).then(|| {
            let index = reference.map_or(tree.nodes[at.id].count, |id| tree.child_number(id));
            index - usize::from(source.is_some_and(|(parent, old)| parent == at.id && old < index))
        });
        Self {
            parent: at.clone(),
            source,
            child,
            fragment,
            insert,
            replaced: reference.filter(|&id| op == doc::DOM_REPLACE && id != child),
        }
    }

    fn adjust(&self, tree: &Tree, mut point: Point) -> Point {
        let ancestors = |id: Id| std::iter::successors(Some(id), |&id| tree.nodes[id].parent);
        let remove = |point: &mut Point, child, (parent, index): Point| {
            if point.0 == parent {
                if point.1 > index {
                    point.1 -= 1;
                }
            } else if ancestors(point.0).any(|id| id == child) {
                *point = (parent, index);
            }
        };
        if let Some(children) = &self.fragment {
            // Draining the first child repeatedly collapses every boundary
            // in the fragment to the start of that fragment.
            if point.0 == self.child || ancestors(point.0).any(|id| children.contains(&id)) {
                point = (self.child, 0);
            }
        } else if let Some(source) = self.source {
            remove(&mut point, self.child, source);
        }
        if let Some(index) = self.insert {
            let count = self.fragment.as_ref().map_or(1, |children| children.len());
            if point.0 == self.parent.id && point.1 > index {
                point.1 += count;
            }
            if let Some(old) = self.replaced {
                remove(&mut point, old, (self.parent.id, index + count));
            }
        }
        point
    }
}

enum Adjustment {
    Child(Change),
    Bulk(Location, Vec<Edit>),
}

pub(super) enum Edit {
    Reset(Id),
    Move(Box<Change>),
    Detach(Id, Id, usize),
    Insert(Id, usize),
    Split(Id, Id, usize),
    Delete(Id, usize, usize),
    Prepend(Id, usize),
    Remove { parent: Id, child: Id, index: usize },
    Replace { parent: Id, child: Id, index: usize },
    Clear(Id, std::collections::HashSet<Id>),
}

impl Adjustment {
    fn location(&self) -> &Location {
        match self {
            Self::Child(change) => &change.parent,
            Self::Bulk(at, _) => at,
        }
    }

    fn adjust(&self, tree: &Tree, mut point: Point) -> Point {
        let edits = match self {
            Self::Child(change) => return change.adjust(tree, point),
            Self::Bulk(_, edits) => edits,
        };
        for edit in edits {
            match *edit {
                Edit::Reset(id) if point.0 == id => point.1 = 0,
                Edit::Move(ref change) => point = change.adjust(tree, point),
                Edit::Detach(parent, child, index) => {
                    if point.0 == parent {
                        if point.1 > index {
                            point.1 -= 1;
                        }
                    } else if std::iter::successors(Some(point.0), |&id| tree.nodes[id].parent)
                        .any(|id| id == child)
                    {
                        point = (parent, index);
                    }
                }
                Edit::Insert(parent, index) if point.0 == parent && point.1 > index => point.1 += 1,
                Edit::Split(source, tail, index) if point.0 == source && point.1 > index => {
                    point = (tail, point.1 - index);
                }
                Edit::Delete(id, from, to) if point.0 == id && point.1 > from => {
                    point.1 = from + point.1.saturating_sub(to);
                }
                Edit::Prepend(id, len) if point.0 == id && point.1 > 0 => point.1 += len,
                Edit::Remove {
                    parent,
                    child,
                    index,
                } => {
                    // Normalization removes leaf nodes only.
                    if point.0 == child {
                        point = (parent, index);
                    } else if point.0 == parent && point.1 > index {
                        point.1 -= 1;
                    }
                }
                Edit::Replace {
                    parent,
                    child,
                    index,
                } if point.0 == child => {
                    point = (parent, index + 1);
                }
                Edit::Clear(parent, ref roots) => {
                    if point.0 == parent
                        || std::iter::successors(Some(point.0), |&id| tree.nodes[id].parent)
                            .any(|id| roots.contains(&id))
                    {
                        point = (parent, 0);
                    }
                }
                _ => {}
            }
        }
        point
    }
}
