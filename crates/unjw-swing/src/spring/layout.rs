//! Layout with live component constraints. A proxy can point to a constraint
//! that has been replaced since the proxy was created.
use super::{Dimension, Edge, Insets, Rectangle};
use Edge::*;

pub trait LayoutRuntime {
    type Object: Copy;
    type Error;
    fn constraints(&mut self, child: Self::Object) -> Result<Self::Object, Self::Error>;
    fn reset(&mut self, constraints: Self::Object) -> Result<(), Self::Error>;
    fn get(&mut self, constraints: Self::Object, edge: Edge) -> Result<Self::Object, Self::Error>;
    fn put(
        &mut self,
        constraints: Self::Object,
        edge: Edge,
        spring: Self::Object,
    ) -> Result<(), Self::Error>;
    fn constant(&mut self, max: i32) -> Result<Self::Object, Self::Error>;
    fn delegates_to_parent(
        &mut self,
        spring: Self::Object,
        edge: Edge,
    ) -> Result<bool, Self::Error>;
    fn dependency(
        &mut self,
        spring: Self::Object,
        which: i32,
    ) -> Result<Option<Self::Object>, Self::Error>;
    fn same(&mut self, a: Self::Object, b: Self::Object) -> Result<bool, Self::Error>;
    fn read(&mut self, spring: Self::Object) -> Result<i32, Self::Error>;
    fn assign(&mut self, spring: Self::Object, size: i32) -> Result<(), Self::Error>;
    fn bounds(&mut self, child: Self::Object, r: Rectangle) -> Result<(), Self::Error>;

    fn cyclic(
        &mut self,
        s: Self::Object,
        path: &mut Vec<Self::Object>,
        checked: &mut Vec<Self::Object>,
    ) -> Result<bool, Self::Error> {
        for &other in path.iter() {
            if self.same(s, other)? {
                return Ok(true);
            }
        }
        for &other in checked.iter() {
            if self.same(s, other)? {
                return Ok(false);
            }
        }
        path.push(s);
        for i in 0..2 {
            let Some(dep) = self.dependency(s, i)? else {
                break;
            };
            if self.cyclic(dep, path, checked)? {
                return Ok(true);
            }
        }
        path.pop();
        checked.push(s);
        Ok(false)
    }
    fn safe(
        &mut self,
        c: Self::Object,
        edge: Edge,
        fallback: Self::Object,
    ) -> Result<Self::Object, Self::Error> {
        let s = self.get(c, edge)?;
        Ok(if self.cyclic(s, &mut vec![], &mut vec![])? {
            fallback
        } else {
            s
        })
    }
    fn layout(
        &mut self,
        parent: Self::Object,
        fallback: Self::Object,
        insets: Insets,
        container: Option<(Dimension, &[Self::Object])>,
    ) -> Result<Dimension, Self::Error> {
        let pc = self.constraints(parent)?;
        for edge in [West, North] {
            let zero = self.constant(0)?;
            self.put(pc, edge, zero)?;
        }
        for edge in [Width, Height] {
            let s = self.get(pc, edge)?;
            if self.delegates_to_parent(s, edge)? {
                let span = self.constant(i32::MAX)?;
                self.put(pc, edge, span)?;
            }
        }
        let dx = insets.left.wrapping_add(insets.right);
        let dy = insets.top.wrapping_add(insets.bottom);
        let Some((size, children)) = container else {
            let w = self.safe(pc, Width, fallback)?;
            let w = self.read(w)?;
            let h = self.safe(pc, Height, fallback)?;
            let h = self.read(h)?;
            return Ok(Dimension::new(w.wrapping_add(dx), h.wrapping_add(dy)));
        };
        self.reset(pc)?;
        for &child in children {
            let c = self.constraints(child)?;
            self.reset(c)?;
        }
        for (edge, n) in [
            (West, 0),
            (North, 0),
            (Width, size.width.wrapping_sub(dx)),
            (Height, size.height.wrapping_sub(dy)),
        ] {
            let s = self.safe(pc, edge, fallback)?;
            self.assign(s, n)?;
        }
        for &child in children {
            let c = self.constraints(child)?;
            let mut value = |e| {
                let s = self.safe(c, e, fallback)?;
                self.read(s)
            };
            let x = value(West)?.wrapping_add(insets.left);
            let y = value(North)?.wrapping_add(insets.top);
            let r = Rectangle::new(x, y, value(Width)?, value(Height)?);
            self.bounds(child, r)?;
        }
        Ok(size)
    }
}

pub const RESET_ORDER: [Edge; 9] = [
    West,
    North,
    Width,
    Height,
    East,
    South,
    HorizontalCenter,
    VerticalCenter,
    Baseline,
];
