//! Match model events against path snapshots. In particular, removing several
//! siblings must deliver a single selection change. Otherwise a selection
//! listener can make the remaining removed paths visible again.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(i32)]
pub enum Operation {
    RemoveNodes,
    Structure,
    SelectedBelow,
    SelectedAtOrBelow,
    Toggled,
    Expanded,
    RemoveToggled,
}
impl Operation {
    pub const ALL: [Operation; 7] = [
        Self::RemoveNodes,
        Self::Structure,
        Self::SelectedBelow,
        Self::SelectedAtOrBelow,
        Self::Toggled,
        Self::Expanded,
        Self::RemoveToggled,
    ];
}
pub trait Change {
    type Path: Copy;
    type Error;
    fn equal(&mut self, a: Self::Path, b: Self::Path) -> Result<bool, Self::Error>;
    fn identical(&mut self, a: Self::Path, b: Self::Path) -> Result<bool, Self::Error>;
    fn descendant(&mut self, ancestor: Self::Path, p: Self::Path) -> Result<bool, Self::Error>;
    fn expanded(&mut self, path: Self::Path) -> Result<bool, Self::Error>;
    fn forget(&mut self, path: Self::Path) -> Result<(), Self::Error>;
    fn restore_parent(
        &mut self,
        parent: Self::Path,
        structure: bool,
        open: bool,
    ) -> Result<(), Self::Error>;
    fn under_any(&mut self, roots: &[Self::Path], path: Self::Path) -> Result<bool, Self::Error> {
        for &root in roots {
            if self.descendant(root, path)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
    /// The returned paths are either descendants for an enumeration, or
    /// items to remove together from the current selection.
    fn apply(
        &mut self,
        op: Operation,
        parent: Option<Self::Path>,
        removed: &[Self::Path],
        toggled: &[Self::Path],
        selection: &[Self::Path],
    ) -> Result<Vec<Self::Path>, Self::Error> {
        use Operation::*;
        let mut out = vec![];
        if op == RemoveToggled {
            for &path in toggled {
                if self.under_any(removed, path)? {
                    self.forget(path)?;
                }
            }
            return Ok(out);
        }
        let Some(parent) = parent else { return Ok(out) };
        match op {
            Toggled | Expanded => {
                for &path in toggled {
                    if self.descendant(parent, path)?
                        && (op == Toggled
                            || (!self.identical(path, parent)? && self.expanded(path)?))
                    {
                        out.push(path);
                    }
                }
                return Ok(out);
            }
            Structure => {
                let open = self.expanded(parent)?;
                for &path in toggled {
                    if self.descendant(parent, path)? {
                        self.forget(path)?;
                    }
                }
                self.restore_parent(parent, true, open)?;
            }
            RemoveNodes => {
                if removed.is_empty() {
                    return Ok(out);
                }
                for &path in toggled {
                    if self.under_any(removed, path)? {
                        self.forget(path)?;
                    }
                }
                self.restore_parent(parent, false, false)?;
            }
            _ => {}
        }
        for &path in selection {
            let remove = if op == RemoveNodes {
                self.under_any(removed, path)?
            } else {
                self.descendant(parent, path)?
                    && (op == SelectedAtOrBelow || !self.equal(path, parent)?)
            };
            if remove {
                out.push(path);
            }
        }
        Ok(out)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Tree {
        open: Vec<u32>,
        leaf: bool,
    }
    impl Change for Tree {
        type Path = u32;
        type Error = ();
        fn equal(&mut self, a: u32, b: u32) -> Result<bool, ()> {
            Ok(a == b)
        }
        fn identical(&mut self, a: u32, b: u32) -> Result<bool, ()> {
            Ok(a == b)
        }
        fn descendant(&mut self, a: u32, mut b: u32) -> Result<bool, ()> {
            while b > a {
                b /= 10;
            }
            Ok(a == b)
        }
        fn expanded(&mut self, p: u32) -> Result<bool, ()> {
            Ok(self.open.contains(&p))
        }
        fn forget(&mut self, p: u32) -> Result<(), ()> {
            self.open.retain(|&v| v != p);
            Ok(())
        }
        fn restore_parent(&mut self, p: u32, structure: bool, open: bool) -> Result<(), ()> {
            if self.leaf {
                self.forget(p)?;
            } else if structure && open {
                self.open.push(p);
            }
            Ok(())
        }
    }
    #[test]
    fn removing_multiple_branches_preserves_unrelated_paths() {
        let mut tree = Tree {
            open: vec![1, 11, 12, 13, 131],
            leaf: false,
        };
        let toggled = tree.open.clone();
        let lost = tree
            .apply(
                Operation::RemoveNodes,
                Some(1),
                &[11, 13],
                &toggled,
                &[1, 11, 121, 1311],
            )
            .unwrap();
        assert_eq!(lost, [11, 1311]);
        assert_eq!(tree.open, [1, 12]);
    }
    #[test]
    fn structure_keeps_the_parent_and_forgets_descendants() {
        let mut tree = Tree {
            open: vec![1, 11, 111, 112],
            leaf: false,
        };
        let toggled = tree.open.clone();
        let lost = tree
            .apply(
                Operation::Structure,
                Some(11),
                &[],
                &toggled,
                &[11, 111, 12, 1122],
            )
            .unwrap();
        assert_eq!(lost, [111, 1122]);
        assert_eq!(tree.open, [1, 11]);
    }
}
