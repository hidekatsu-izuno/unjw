//! Dispatch over application-supplied MenuElement implementations. Keep
//! callbacks synchronous so a listener can inspect an intermediate path.
pub trait Selection {
    type Element: Copy;
    type Error;
    fn len(&mut self) -> Result<i32, Self::Error>;
    fn element(&mut self, index: i32) -> Result<Self::Element, Self::Error>;
    fn requested(&mut self, index: i32) -> Result<Option<Self::Element>, Self::Error>;
    fn same(&mut self, a: Self::Element, b: Self::Element) -> Result<bool, Self::Error>;
    fn remove(&mut self, index: i32) -> Result<Self::Element, Self::Error>;
    fn add(&mut self, value: Self::Element) -> Result<(), Self::Error>;
    fn changed(&mut self, value: Self::Element, selected: bool) -> Result<(), Self::Error>;
    fn notify(&mut self) -> Result<(), Self::Error>;
    fn snapshot(&mut self) -> Result<Vec<Self::Element>, Self::Error> {
        (0..self.len()?).map(|i| self.element(i)).collect()
    }
    fn replace(&mut self, count: i32) -> Result<(), Self::Error> {
        let size = self.len()?;
        let mut common = 0;
        while common < size.min(count) {
            let old = self.element(common)?;
            let Some(new) = self.requested(common)? else {
                break;
            };
            if !self.same(old, new)? {
                break;
            }
            common += 1;
        }
        for i in (common..size).rev() {
            let removed = self.remove(i)?;
            self.changed(removed, false)?;
        }
        for i in common..count {
            if let Some(new) = self.requested(i)? {
                self.add(new)?;
                self.changed(new, true)?;
            }
        }
        self.notify()
    }
}

pub trait Routing {
    type Node: Copy;
    type Path: Copy;
    type Error;
    fn same(&mut self, a: Self::Node, b: Self::Node) -> Result<bool, Self::Error>;
    fn component(&mut self, e: Self::Node) -> Result<Option<Self::Node>, Self::Error>;
    fn children(&mut self, e: Self::Node) -> Result<Vec<Self::Node>, Self::Error>;
    fn showing(&mut self, c: Self::Node) -> Result<bool, Self::Error>;
    fn enabled(&mut self, c: Self::Node) -> Result<bool, Self::Error>;
    fn path(&mut self, prefix: &[Self::Node], extra: bool) -> Result<Self::Path, Self::Error>;
    fn send(
        &mut self,
        target: Self::Node,
        path: Self::Path,
        append: bool,
    ) -> Result<bool, Self::Error>;
    fn contains(
        &mut self,
        root: Self::Node,
        component: Option<Self::Node>,
    ) -> Result<bool, Self::Error> {
        let mut stack = vec![root];
        let mut visited = vec![];
        while let Some(next) = stack.pop() {
            let mut seen = false;
            for &node in &visited {
                if self.same(node, next)? {
                    seen = true;
                    break;
                }
            }
            if seen {
                continue;
            }
            visited.push(next);
            match (self.component(next)?, component) {
                (None, None) => return Ok(true),
                (Some(a), Some(b)) if self.same(a, b)? => return Ok(true),
                _ => (),
            }
            stack.extend(self.children(next)?.into_iter().rev());
        }
        Ok(false)
    }
    fn route(&mut self, selection: &[Self::Node]) -> Result<(), Self::Error> {
        let Some(&root) = selection.first() else {
            return Ok(());
        };
        for (i, &element) in selection.iter().enumerate().rev() {
            let mut path = None;
            for child in self.children(element)? {
                let Some(component) = self.component(child)? else {
                    continue;
                };
                if !self.showing(component)? {
                    continue;
                }
                let Some(component) = self.component(child)? else {
                    continue;
                };
                if !self.enabled(component)? {
                    continue;
                }
                let p = match path {
                    Some(p) => p,
                    None => {
                        let p = self.path(&selection[..=i], true)?;
                        path = Some(p);
                        p
                    }
                };
                if self.send(child, p, true)? {
                    return Ok(());
                }
            }
        }
        let path = self.path(&[root], false)?;
        self.send(root, path, false)?;
        Ok(())
    }
}

/// Menu shortcuts also apply inside a closed popup. Skip disabled branches
/// and invisible ordinary components. A successful binding consumes the search.
pub trait MenuBindings {
    type Node: Copy;
    type Error;
    fn children(&mut self, node: Self::Node) -> Result<Vec<Self::Node>, Self::Error>;
    fn component(&mut self, node: Self::Node) -> Result<Option<Self::Node>, Self::Error>;
    fn visible(&mut self, node: Self::Node) -> Result<bool, Self::Error>;
    fn popup(&mut self, node: Self::Node) -> Result<bool, Self::Error>;
    fn enabled(&mut self, node: Self::Node) -> Result<bool, Self::Error>;
    fn swing(&mut self, node: Self::Node) -> Result<bool, Self::Error>;
    fn process(&mut self, node: Self::Node) -> Result<bool, Self::Error>;
    fn search(&mut self, bar: Self::Node) -> Result<bool, Self::Error> {
        let mut pending = self.children(bar)?;
        pending.reverse();
        while let Some(element) = pending.pop() {
            let Some(child) = self.component(element)? else {
                continue;
            };
            if !(self.visible(child)? || self.popup(child)?) || !self.enabled(child)? {
                continue;
            }
            if self.swing(child)? && self.process(child)? {
                return Ok(true);
            }
            pending.extend(self.children(element)?.into_iter().rev());
        }
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::convert::Infallible;
    #[derive(Default)]
    struct Path {
        current: Vec<i32>,
        requested: Vec<i32>,
        events: Vec<(i32, Vec<i32>)>,
    }
    impl Selection for Path {
        type Element = i32;
        type Error = Infallible;
        fn len(&mut self) -> Result<i32, Infallible> {
            Ok(self.current.len() as i32)
        }
        fn element(&mut self, i: i32) -> Result<i32, Infallible> {
            Ok(self.current[i as usize])
        }
        fn requested(&mut self, i: i32) -> Result<Option<i32>, Infallible> {
            Ok(self.requested.get(i as usize).copied().filter(|&n| n != 0))
        }
        fn same(&mut self, a: i32, b: i32) -> Result<bool, Infallible> {
            Ok(a == b)
        }
        fn remove(&mut self, i: i32) -> Result<i32, Infallible> {
            Ok(self.current.remove(i as usize))
        }
        fn add(&mut self, n: i32) -> Result<(), Infallible> {
            self.current.push(n);
            Ok(())
        }
        fn changed(&mut self, n: i32, b: bool) -> Result<(), Infallible> {
            self.events
                .push((if b { n } else { -n }, self.current.clone()));
            Ok(())
        }
        fn notify(&mut self) -> Result<(), Infallible> {
            self.events.push((0, self.current.clone()));
            Ok(())
        }
    }
    #[test]
    fn selection_callbacks_see_intermediate_paths() {
        let mut p = Path {
            current: vec![1, 2, 3],
            requested: vec![1, 0, 4, 5],
            ..Path::default()
        };
        p.replace(4).unwrap();
        assert_eq!(
            p.events,
            [
                (-3, vec![1, 2]),
                (-2, vec![1]),
                (4, vec![1, 4]),
                (5, vec![1, 4, 5]),
                (0, vec![1, 4, 5])
            ]
        );
    }
    #[test]
    fn closed_popups_allow_shortcuts_but_disabled_items_do_not() {
        struct Bar(Vec<u8>);
        impl MenuBindings for Bar {
            type Node = u8;
            type Error = Infallible;
            fn children(&mut self, n: u8) -> Result<Vec<u8>, Infallible> {
                Ok(match n {
                    0 => vec![1, 2],
                    2 => vec![3, 4, 5, 6],
                    _ => vec![],
                })
            }
            fn component(&mut self, n: u8) -> Result<Option<u8>, Infallible> {
                Ok(Some(n))
            }
            fn enabled(&mut self, n: u8) -> Result<bool, Infallible> {
                Ok(n != 4)
            }
            fn visible(&mut self, n: u8) -> Result<bool, Infallible> {
                Ok(n > 2)
            }
            fn popup(&mut self, n: u8) -> Result<bool, Infallible> {
                Ok(n == 2)
            }
            fn swing(&mut self, _: u8) -> Result<bool, Infallible> {
                Ok(true)
            }
            fn process(&mut self, n: u8) -> Result<bool, Infallible> {
                self.0.push(n);
                Ok(n == 5)
            }
        }
        let mut bar = Bar(vec![]);
        assert_eq!(bar.search(0), Ok(true));
        assert_eq!(bar.0, [2, 3, 5]);
    }
}

/// The search starts at the active leaf. Each candidate uses the original
/// screen position, even though convertPointFromScreen mutates the point.
pub trait MouseRouting {
    type Node: Copy;
    type Path: Copy;
    type Error;
    fn path(&mut self) -> Result<Vec<Self::Node>, Self::Error>;
    fn children(&mut self, n: Self::Node) -> Result<Vec<Self::Node>, Self::Error>;
    fn component(&mut self, n: Self::Node) -> Result<Self::Node, Self::Error>;
    fn showing(&mut self, c: Self::Node) -> Result<bool, Self::Error>;
    fn dimensions(&mut self, c: Self::Node) -> Result<(i32, i32), Self::Error>;
    fn screen(&mut self, source: Option<Self::Node>) -> Result<(i32, i32), Self::Error>;
    fn local(&mut self, c: Self::Node, p: (i32, i32)) -> Result<(i32, i32), Self::Error>;
    fn same(&mut self, a: Self::Node, b: Self::Node) -> Result<bool, Self::Error>;
    fn make_path(
        &mut self,
        parents: &[Self::Node],
        n: Self::Node,
    ) -> Result<Self::Path, Self::Error>;
    fn send(
        &mut self,
        n: Self::Node,
        c: Self::Node,
        id: i32,
        path: Self::Path,
        p: (i32, i32),
    ) -> Result<(), Self::Error>;
    fn consume(&mut self) -> Result<(), Self::Error>;

    fn hit(
        &mut self,
        source: Option<Self::Node>,
        event: Option<(i32, i32)>,
    ) -> Result<Option<Self::Node>, Self::Error> {
        if let Some((id, modifiers)) = event {
            if let Some(c) = source
                && !self.showing(c)?
            {
                return Ok(None);
            }
            const BUTTON_MASK: i32 = 16 | 8 | 4;
            if matches!(id, 504 | 505) && modifiers & BUTTON_MASK != 0 {
                return Ok(None);
            }
        }
        let screen = self.screen(source)?;
        let selection = self.path()?;
        for (i, &parent) in selection.iter().enumerate().rev() {
            for element in self.children(parent)? {
                let c = self.component(element)?;
                if !self.showing(c)? {
                    continue;
                }
                let (w, h) = self.dimensions(c)?;
                let p = self.local(c, screen)?;
                if !(0..w).contains(&p.0) || !(0..h).contains(&p.1) {
                    continue;
                }
                if let Some((id, _)) = event {
                    let path = self.make_path(&selection[..=i], element)?;
                    let current = self.path()?;
                    if let Some((&last, ancestors)) = current.split_last()
                        && !self.same(last, element)?
                        && match ancestors.last() {
                            Some(&prev) => !self.same(prev, element)?,
                            None => true,
                        }
                    {
                        let old = self.component(last)?;
                        self.send(last, old, 505, path, p)?;
                        self.send(element, c, 504, path, p)?;
                    }
                    self.send(element, c, id, path, p)?;
                    self.consume()?;
                }
                return Ok(Some(c));
            }
        }
        Ok(None)
    }
}
