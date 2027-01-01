//! JTree operates on path values supplied by a TreeModel. Paths remain
//! distinct when a model uses the same node under several parents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Query {
    Count,
    Path,
    Row,
}
pub trait Model {
    type Node: Copy;
    type Path: Copy;
    type Error;
    fn root(&mut self) -> Result<Option<Self::Node>, Self::Error>;
    fn root_path(&mut self, node: Self::Node) -> Result<Self::Path, Self::Error>;
    fn child_count(&mut self, node: Self::Node) -> Result<i32, Self::Error>;
    fn child(&mut self, node: Self::Node, index: i32) -> Result<Self::Node, Self::Error>;
    fn append(&mut self, path: Self::Path, node: Self::Node) -> Result<Self::Path, Self::Error>;
    fn expanded(&mut self, path: Self::Path) -> Result<bool, Self::Error>;
    fn equal(&mut self, a: Self::Path, b: Self::Path) -> Result<bool, Self::Error>;
    /// Iterative preorder. Only keep ancestors of the current node and
    /// stop reading the model as soon as the requested row is found.
    fn lookup(
        &mut self,
        visible: bool,
        query: Query,
        index: i32,
        target: Option<Self::Path>,
    ) -> Result<(Option<Self::Path>, i32), Self::Error> {
        if (query == Query::Path && index < 0) || (query == Query::Row && target.is_none()) {
            return Ok((None, -1));
        }
        let Some(root) = self.root()? else {
            return Ok((None, if query == Query::Count { 0 } else { -1 }));
        };
        let mut node = root;
        let mut path = self.root_path(root)?;
        let mut row = 0;
        let mut parents = vec![];
        loop {
            if visible || !parents.is_empty() {
                if (query == Query::Path && index == row)
                    || (query == Query::Row && self.equal(path, target.unwrap())?)
                {
                    return Ok((Some(path), row));
                }
                row += 1;
            }
            if self.expanded(path)? {
                let count = self.child_count(node)?;
                if count > 0 {
                    parents.push((node, path, 0, count));
                }
            }
            loop {
                let Some((parent, base, next, count)) = parents.last_mut() else {
                    return Ok((None, if query == Query::Count { row } else { -1 }));
                };
                if *next == *count {
                    parents.pop();
                    continue;
                }
                node = self.child(*parent, *next)?;
                *next += 1;
                path = self.append(*base, node)?;
                break;
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Expansion {
    Expanded,
    Visible,
    Toggled,
    Open,
    Close,
}
pub trait States {
    type Path: Copy;
    type Error;
    fn parent(&mut self, path: Self::Path) -> Result<Option<Self::Path>, Self::Error>;
    fn state(&mut self, path: Self::Path) -> Result<Option<bool>, Self::Error>;
    fn set(&mut self, path: Self::Path, open: bool) -> Result<(), Self::Error>;
    fn will_change(&mut self, path: Self::Path, open: bool) -> Result<bool, Self::Error>;
    fn changed(&mut self, path: Self::Path, open: bool) -> Result<(), Self::Error>;
    fn apply(&mut self, path: Option<Self::Path>, op: Expansion) -> Result<bool, Self::Error> {
        let Some(path) = path else { return Ok(false) };
        if op == Expansion::Toggled {
            return Ok(self.state(path)?.is_some());
        }
        if matches!(op, Expansion::Expanded | Expansion::Visible) {
            let mut cursor = if op == Expansion::Expanded {
                Some(path)
            } else {
                self.parent(path)?
            };
            while let Some(p) = cursor {
                if self.state(p)? != Some(true) {
                    return Ok(false);
                }
                cursor = self.parent(p)?;
            }
            return Ok(true);
        }
        // A collapsed branch remembers expanded descendants. Reopening it
        // must not generate duplicate expansion events for those paths.
        let mut parents = vec![];
        let mut cursor = self.parent(path)?;
        while let Some(p) = cursor {
            parents.push(p);
            cursor = self.parent(p)?;
        }
        for p in parents.into_iter().rev() {
            if self.state(p)? != Some(true) {
                if !self.will_change(p, true)? {
                    return Ok(false);
                }
                self.set(p, true)?;
                self.changed(p, true)?;
            }
        }
        let open = op == Expansion::Open;
        if self.state(path)?.unwrap_or(false) != open {
            if !self.will_change(path, open)? {
                return Ok(false);
            }
            self.set(path, open)?;
            self.changed(path, open)?;
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Tree {
        state: [Option<bool>; 6],
        events: Vec<(usize, bool)>,
        veto: Option<usize>,
    }
    impl Model for Tree {
        type Node = usize;
        type Path = usize;
        type Error = ();
        fn root(&mut self) -> Result<Option<usize>, ()> {
            Ok(Some(1))
        }
        fn root_path(&mut self, n: usize) -> Result<usize, ()> {
            Ok(n)
        }
        fn child_count(&mut self, n: usize) -> Result<i32, ()> {
            Ok(if n <= 2 { 2 } else { 0 })
        }
        fn child(&mut self, n: usize, i: i32) -> Result<usize, ()> {
            Ok(n * 2 + i as usize)
        }
        fn append(&mut self, _: usize, n: usize) -> Result<usize, ()> {
            Ok(n)
        }
        fn expanded(&mut self, p: usize) -> Result<bool, ()> {
            Ok(self.state[p] == Some(true))
        }
        fn equal(&mut self, a: usize, b: usize) -> Result<bool, ()> {
            Ok(a == b)
        }
    }
    impl States for Tree {
        type Path = usize;
        type Error = ();
        fn parent(&mut self, p: usize) -> Result<Option<usize>, ()> {
            Ok((p > 1).then_some(p / 2))
        }
        fn state(&mut self, p: usize) -> Result<Option<bool>, ()> {
            Ok(self.state[p])
        }
        fn set(&mut self, p: usize, open: bool) -> Result<(), ()> {
            self.state[p] = Some(open);
            Ok(())
        }
        fn will_change(&mut self, p: usize, _: bool) -> Result<bool, ()> {
            Ok(self.veto != Some(p))
        }
        fn changed(&mut self, p: usize, open: bool) -> Result<(), ()> {
            self.events.push((p, open));
            Ok(())
        }
    }
    #[test]
    fn expanded_preorder_respects_hidden_root() {
        let mut tree = Tree::default();
        tree.apply(Some(2), Expansion::Open).unwrap();
        assert_eq!(tree.lookup(false, Query::Count, 0, None), Ok((None, 4)));
        for (i, p) in [2, 4, 5, 3].into_iter().enumerate() {
            assert_eq!(
                tree.lookup(false, Query::Path, i as i32, None),
                Ok((Some(p), i as i32))
            );
            assert_eq!(
                tree.lookup(true, Query::Row, 0, Some(p)),
                Ok((Some(p), i as i32 + 1))
            );
        }
        tree.apply(Some(1), Expansion::Close).unwrap();
        assert_eq!(tree.lookup(false, Query::Count, 0, None), Ok((None, 0)));
        assert_eq!(tree.apply(Some(2), Expansion::Expanded), Ok(false));
        assert_eq!(tree.apply(Some(2), Expansion::Toggled), Ok(true));
        tree.apply(Some(2), Expansion::Open).unwrap();
        assert_eq!(tree.events, [(1, true), (2, true), (1, false), (1, true)]);
    }
    #[test]
    fn parent_veto_stops_a_descendant_expansion() {
        let mut tree = Tree {
            veto: Some(2),
            ..Default::default()
        };
        assert_eq!(tree.apply(Some(4), Expansion::Open), Ok(false));
        assert_eq!(tree.events, [(1, true)]);
        assert_eq!(tree.apply(Some(2), Expansion::Visible), Ok(true));
        assert_eq!(tree.apply(Some(4), Expansion::Visible), Ok(false));
    }
}
