//! Shared menu paths for JMenu.doClick and the two AccessibleSelection views.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Bar,
    Menu,
    Popup,
    Item,
    Accessible,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Click,
    Count,
    Selected,
    IsSelected,
    Add,
    Remove,
    Clear,
    Children,
    Child,
}

pub trait MenuAccess {
    type Node: Copy;
    type Error;
    fn owner(&self) -> Self::Node;
    fn same(&mut self, a: Self::Node, b: Self::Node) -> Result<bool, Self::Error>;
    fn is(&mut self, n: Self::Node, k: Kind) -> Result<bool, Self::Error>;
    fn popup(&mut self, n: Self::Node) -> Result<Self::Node, Self::Error>;
    fn invoker(&mut self, n: Self::Node) -> Result<Option<Self::Node>, Self::Error>;
    fn parent(&mut self, n: Self::Node) -> Result<Option<Self::Node>, Self::Error>;
    fn children(&mut self) -> Result<Vec<Self::Node>, Self::Error>;
    fn item(&mut self, i: i32) -> Result<Option<Self::Node>, Self::Error>;
    fn count(&mut self) -> Result<i32, Self::Error>;
    fn path(&mut self) -> Result<Vec<Self::Node>, Self::Error>;
    fn set_path(&mut self, path: &[Self::Node]) -> Result<(), Self::Error>;
    fn index(&mut self) -> Result<i32, Self::Error>;
    fn select(&mut self, i: i32) -> Result<(), Self::Error>;
    fn selected(&mut self) -> Result<bool, Self::Error>;
    fn bar_child(&mut self, i: i32) -> Result<Option<Self::Node>, Self::Error>;

    fn open(&mut self, menu: Self::Node) -> Result<(), Self::Error> {
        let mut current = Some(self.popup(menu)?);
        let mut path = Vec::new();
        while let Some(node) = current {
            for &seen in &path {
                if self.same(node, seen)? {
                    return Ok(());
                }
            }
            if self.is(node, Kind::Popup)? {
                current = self.invoker(node)?;
            } else if self.is(node, Kind::Menu)? {
                current = self.parent(node)?;
            } else if self.is(node, Kind::Bar)? {
                current = None;
            } else {
                break;
            }
            path.push(node);
        }
        path.reverse();
        self.set_path(&path)
    }
    fn bar_access(
        &mut self,
        op: Operation,
        i: i32,
    ) -> Result<(i32, Option<Self::Node>), Self::Error> {
        use Operation::*;
        match op {
            Count => return Ok((i32::from(self.selected()?), None)),
            Selected => {
                if self.selected()? && i == 0 {
                    let index = self.index()?;
                    if let Some(child) = self.bar_child(index)?
                        && self.is(child, Kind::Accessible)?
                    {
                        return Ok((0, Some(child)));
                    }
                }
            }
            IsSelected => return Ok((i32::from(self.index()? == i), None)),
            Add | Remove | Clear => {
                let old = if op == Remove { i } else { self.index()? };
                if op == Add && old == i {
                    return Ok((0, None));
                }
                if old >= 0 && old < self.count()? {
                    if self.item(old)?.is_some() {
                        self.set_path(&[])?;
                    }
                } else if op == Remove {
                    return Ok((0, None));
                }
                self.select(if op == Add { i } else { -1 })?;
                if op == Add
                    && let Some(menu) = self.item(i)?
                {
                    let popup = self.popup(menu)?;
                    self.set_path(&[self.owner(), menu, popup])?;
                }
            }
            _ => (),
        }
        Ok((0, None))
    }
    fn access(&mut self, op: Operation, i: i32) -> Result<(i32, Option<Self::Node>), Self::Error> {
        use Operation::*;
        let menu = self.owner();
        if self.is(menu, Kind::Bar)? {
            return self.bar_access(op, i);
        }
        match op {
            Click => self.open(menu)?,
            Child | Children => {
                let mut count = 0;
                for child in self.children()? {
                    if self.is(child, Kind::Accessible)? {
                        if op == Child && count == i {
                            return Ok((0, Some(child)));
                        }
                        count += 1;
                    }
                }
                return Ok((count, None));
            }
            Count | Selected => {
                if (op == Count || i == 0) && self.count()? != 0 {
                    let mut found = false;
                    for element in self.path()? {
                        if found && self.is(element, Kind::Item)? {
                            return Ok((1, Some(element)));
                        }
                        found |= self.same(menu, element)?;
                    }
                }
            }
            Add | Remove | IsSelected => {
                if op != IsSelected && (i < 0 || i >= self.count()?) {
                    return Ok((0, None));
                }
                if let Some(item) = self.item(i)? {
                    if op == Add {
                        if self.is(item, Kind::Menu)? {
                            self.open(item)?
                        } else {
                            self.set_path(&[])?
                        }
                    } else {
                        let path = self.path()?;
                        for (j, &child) in path.iter().enumerate() {
                            if self.same(child, item)? {
                                if op == Remove {
                                    self.set_path(&path[..j])?;
                                }
                                return Ok((1, None));
                            }
                        }
                    }
                }
            }
            Clear => {
                let path = self.path()?;
                for (j, &child) in path.iter().enumerate() {
                    if self.same(menu, child)? {
                        let mut end = j + 1;
                        if let Some(&next) = path.get(end)
                            && self.is(next, Kind::Popup)?
                        {
                            let popup = self.popup(menu)?;
                            if self.same(next, popup)? {
                                end += 1;
                            }
                        }
                        if end < path.len() {
                            self.set_path(&path[..end])?;
                        }
                        break;
                    }
                }
            }
        }
        Ok((0, None))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::convert::Infallible;
    // Bar 0 contains menu 1. Its popup 2 contains a separator 7,
    // a plain child 8 and menu 3 with popup 4 and item 5.
    #[derive(Default)]
    struct Tree {
        root: u8,
        selected: Option<i32>,
        path: Vec<u8>,
    }
    impl MenuAccess for Tree {
        type Node = u8;
        type Error = Infallible;
        fn owner(&self) -> u8 {
            self.root
        }
        fn same(&mut self, a: u8, b: u8) -> Result<bool, Infallible> {
            Ok(a == b)
        }
        fn is(&mut self, n: u8, k: Kind) -> Result<bool, Infallible> {
            Ok(match k {
                Kind::Bar => n == 0,
                Kind::Menu => matches!(n, 1 | 3),
                Kind::Popup => matches!(n, 2 | 4),
                Kind::Item => matches!(n, 1 | 3 | 5),
                Kind::Accessible => n != 8,
            })
        }
        fn popup(&mut self, n: u8) -> Result<u8, Infallible> {
            Ok(n + 1)
        }
        fn invoker(&mut self, n: u8) -> Result<Option<u8>, Infallible> {
            Ok(Some(n - 1))
        }
        fn parent(&mut self, n: u8) -> Result<Option<u8>, Infallible> {
            Ok(Some(n - 1))
        }
        fn children(&mut self) -> Result<Vec<u8>, Infallible> {
            Ok(match self.root {
                0 => vec![1],
                1 => vec![7, 8, 3],
                _ => vec![5],
            })
        }
        fn item(&mut self, i: i32) -> Result<Option<u8>, Infallible> {
            Ok(self.children()?.get(i as usize).copied().filter(|&n| n < 7))
        }
        fn count(&mut self) -> Result<i32, Infallible> {
            Ok(self.children()?.len() as i32)
        }
        fn path(&mut self) -> Result<Vec<u8>, Infallible> {
            Ok(self.path.clone())
        }
        fn set_path(&mut self, path: &[u8]) -> Result<(), Infallible> {
            self.path = path.into();
            Ok(())
        }
        fn index(&mut self) -> Result<i32, Infallible> {
            Ok(self.selected.unwrap_or(-1))
        }
        fn select(&mut self, i: i32) -> Result<(), Infallible> {
            self.selected = Some(i);
            Ok(())
        }
        fn selected(&mut self) -> Result<bool, Infallible> {
            Ok(self.index()? != -1)
        }
        fn bar_child(&mut self, i: i32) -> Result<Option<u8>, Infallible> {
            self.item(i)
        }
    }
    #[test]
    fn accessible_menu_selection_keeps_ancestor_popups() {
        use Operation::*;
        let mut t = Tree::default();
        t.access(Add, 0).unwrap();
        assert_eq!(t.path, [0, 1, 2]);
        assert_eq!(t.access(Selected, 0).unwrap().1, Some(1));
        t.root = 1;
        assert_eq!(t.access(Children, 0).unwrap().0, 2);
        assert_eq!(t.access(Child, 1).unwrap().1, Some(3));
        t.access(Add, 2).unwrap();
        assert_eq!(t.path, [0, 1, 2, 3, 4]);
        assert_eq!(t.access(Selected, 0).unwrap().1, Some(3));
        assert_eq!(t.access(IsSelected, 2).unwrap().0, 1);
        t.access(Clear, 0).unwrap();
        assert_eq!(t.path, [0, 1, 2]);
        t.open(3).unwrap();
        t.access(Remove, 2).unwrap();
        assert_eq!(t.path, [0, 1, 2]);
        t.root = 0;
        t.access(Clear, 0).unwrap();
        assert!(t.path.is_empty());
        assert_eq!(t.index(), Ok(-1));
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    Armed,
    Focused,
    Pressed,
    Checked,
}

/// Read each property after notifying about the previous one. The application
/// can change the model or move focus during a property change callback.
pub trait StateChanges {
    type Error;
    fn visible_data(&mut self) -> Result<(), Self::Error>;
    fn current(&mut self, state: State) -> Result<bool, Self::Error>;
    fn previous(&mut self, state: State) -> Result<bool, Self::Error>;
    fn remember(&mut self, state: State, b: bool) -> Result<(), Self::Error>;
    fn announce(&mut self, state: State, b: bool) -> Result<(), Self::Error>;
    fn at_end_of_path(&mut self) -> Result<bool, Self::Error>;
    fn state_changed(&mut self) -> Result<(), Self::Error> {
        use State::*;
        self.visible_data()?;
        for state in [Armed, Focused, Pressed, Checked] {
            let value = self.current(state)?;
            if value != self.previous(state)? {
                self.remember(state, value)?;
                self.announce(state, value)?;
                if value && matches!(state, Armed | Checked) && self.at_end_of_path()? {
                    self.announce(Focused, true)?;
                }
            }
        }
        Ok(())
    }
}
