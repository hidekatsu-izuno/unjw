//! Springs share their operands. Setting a sum distributes strain back
//! through the same operands used by other constraints.
use std::{cell::Cell, rc::Rc};
pub const UNSET: i32 = i32::MIN;
#[derive(Clone)]
pub struct Spring(Rc<Node>);
struct Node {
    kind: Kind,
    values: [Cell<i32>; 4],
}
enum Kind {
    Static([i32; 3]),
    Component(Box<dyn Fn() -> [i32; 3]>),
    Negative(Spring),
    Scale(Spring, f32),
    Sum(Spring, Spring),
    Max(Spring, Spring),
}
fn round(x: f32) -> i32 {
    (f64::from(x) + 0.5).floor() as i32
}
impl Spring {
    fn new(kind: Kind) -> Self {
        Self(Rc::new(Node {
            kind,
            values: std::array::from_fn(|_| Cell::new(UNSET)),
        }))
    }
    pub fn constant(value: i32) -> Self {
        Self::range(value, value, value)
    }
    pub fn range(min: i32, pref: i32, max: i32) -> Self {
        Self::new(Kind::Static([min, pref, max]))
    }
    pub fn width(sizes: impl Fn() -> [(i32, i32); 3] + 'static) -> Self {
        Self::new(Kind::Component(Box::new(move || sizes().map(|s| s.0))))
    }
    pub fn height(sizes: impl Fn() -> [(i32, i32); 3] + 'static) -> Self {
        Self::new(Kind::Component(Box::new(move || sizes().map(|s| s.1))))
    }
    pub fn minus(s: Self) -> Self {
        Self::new(Kind::Negative(s))
    }
    pub fn scale(s: Self, factor: f32) -> Self {
        Self::new(Kind::Scale(s, factor))
    }
    pub fn sum(a: Self, b: Self) -> Self {
        Self::new(Kind::Sum(a, b))
    }
    pub fn difference(a: Self, b: Self) -> Self {
        Self::sum(a, Self::minus(b))
    }
    pub fn max(a: Self, b: Self) -> Self {
        Self::new(Kind::Max(a, b))
    }
    pub fn min(a: Self, b: Self) -> Self {
        Self::minus(Self::max(Self::minus(a), Self::minus(b)))
    }
    fn read(&self, i: usize) -> i32 {
        use Kind::*;
        let cache = &self.0.values[i];
        if cache.get() != UNSET {
            return cache.get();
        }
        let opposite = if i < 3 { 2 - i } else { i };
        match &self.0.kind {
            Static(v) => v[if i == 3 { 1 } else { i }],
            Component(get) => {
                let v = get();
                if i == 2 {
                    v[2].min(i16::MAX as i32)
                } else {
                    v[i.min(1)]
                }
            }
            Negative(s) => s.read(opposite).wrapping_neg(),
            Scale(s, k) => round(s.read(if *k < 0.0 { opposite } else { i }) as f32 * k),
            Sum(a, b) | Max(a, b) => {
                let (x, y) = (a.read(i), b.read(i));
                let value = if matches!(&self.0.kind, Sum(..)) {
                    x.wrapping_add(y)
                } else {
                    x.max(y)
                };
                cache.set(value);
                value
            }
        }
    }
    pub fn minimum_value(&self) -> i32 {
        self.read(0)
    }
    pub fn preferred_value(&self) -> i32 {
        self.read(1)
    }
    pub fn maximum_value(&self) -> i32 {
        self.read(2)
    }
    pub fn value(&self) -> i32 {
        self.read(3)
    }
    fn span(&self, contract: bool) -> f64 {
        f64::from(if contract {
            self.read(1).wrapping_sub(self.read(0))
        } else {
            self.read(2).wrapping_sub(self.read(1))
        })
    }
    pub fn strain(&self) -> f64 {
        let delta = self.value().wrapping_sub(self.preferred_value());
        f64::from(delta) / self.span(self.value() < self.preferred_value())
    }
    pub fn set_strain(&self, strain: f64) {
        self.set_value(
            self.preferred_value()
                .wrapping_add((strain * self.span(strain < 0.0)) as i32),
        )
    }
    pub fn set_value(&self, size: i32) {
        use Kind::*;
        match &self.0.kind {
            Negative(s) => s.set_value(size.wrapping_neg()),
            Scale(s, k) => s.set_value(if size == UNSET {
                UNSET
            } else {
                round(size as f32 / k)
            }),
            Static(_) | Component(_) => self.0.values[3].set(size),
            Sum(a, b) | Max(a, b) => {
                if self.0.values[3].replace(size) == size {
                    return;
                }
                if size == UNSET {
                    for slot in &self.0.values[..3] {
                        slot.set(UNSET);
                    }
                    a.set_value(UNSET);
                    b.set_value(UNSET);
                } else if matches!(&self.0.kind, Sum(..)) {
                    a.set_strain(self.strain());
                    b.set_value(size.wrapping_sub(a.value()));
                } else {
                    a.set_value(size);
                    b.set_value(size);
                }
            }
        }
    }
}

use crate::{LayoutChild, Rectangle, border::Insets, panes::Dimension};
use std::collections::{HashMap, HashSet};
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Edge {
    West,
    North,
    East,
    South,
    Width,
    Height,
    HorizontalCenter,
    VerticalCenter,
    Baseline,
}
impl Edge {
    fn vertical(self) -> bool {
        matches!(
            self,
            Self::North | Self::South | Self::Height | Self::VerticalCenter | Self::Baseline
        )
    }
}
type Target = (usize, Edge);
#[derive(Clone)]
enum Binding {
    Direct(Spring),
    Relative(Target, Spring),
}
pub struct Constraints {
    axes: [Vec<(Edge, Binding)>; 2],
    pub baseline: Rc<dyn Fn(Spring) -> Spring>,
    pub height_from_baseline: Rc<dyn Fn(Spring) -> Spring>,
}
impl Constraints {
    pub fn new(x: Spring, y: Spring, width: Spring, height: Spring) -> Self {
        use Edge::*;
        Self {
            axes: [
                vec![(West, Binding::Direct(x)), (Width, Binding::Direct(width))],
                vec![
                    (North, Binding::Direct(y)),
                    (Height, Binding::Direct(height)),
                ],
            ],
            baseline: Rc::new(|_| Spring::constant(-1)),
            height_from_baseline: Rc::new(|_| Spring::constant(UNSET)),
        }
    }
    pub fn for_child(c: LayoutChild) -> Self {
        let span = |s: crate::SizeRequirements| {
            Spring::range(s.minimum, s.preferred, s.maximum.min(32767))
        };
        Self::new(
            Spring::constant(0),
            Spring::constant(0),
            span(c.x),
            span(c.y),
        )
    }
    fn bind(&mut self, edge: Edge, value: Binding) {
        let axis = &mut self.axes[edge.vertical() as usize];
        axis.retain(|(e, _)| *e != edge);
        if axis.len() == 2 {
            axis.remove(0);
        }
        axis.push((edge, value))
    }
    pub fn set_constraint(&mut self, edge: Edge, spring: Spring) {
        self.bind(edge, Binding::Direct(spring))
    }
}
#[derive(Default)]
pub struct SpringLayout {
    pub children: HashMap<usize, Constraints>,
}
impl SpringLayout {
    pub fn put_constraint(&mut self, dependent: Target, pad: Spring, anchor: Target) -> bool {
        let Some(c) = self.children.get_mut(&dependent.0) else {
            return false;
        };
        c.bind(dependent.1, Binding::Relative(anchor, pad));
        true
    }
    pub fn constraint(&self, target: Target) -> Option<Spring> {
        self.resolve(target, &mut HashSet::new(), &mut HashMap::new())
    }
    fn resolve(
        &self,
        target: Target,
        path: &mut HashSet<Target>,
        cache: &mut HashMap<Target, Spring>,
    ) -> Option<Spring> {
        use Edge::*;
        if let Some(s) = cache.get(&target) {
            return Some(s.clone());
        }
        if !path.insert(target) {
            return None;
        }
        let (id, edge) = target;
        let child = self.children.get(&id)?;
        let axis = &child.axes[edge.vertical() as usize];
        let has = |e| axis.iter().any(|p| p.0 == e);
        let (start, end, size, center) = if edge.vertical() {
            (North, South, Height, VerticalCenter)
        } else {
            (West, East, Width, HorizontalCenter)
        };
        let mut get = |e| self.resolve((id, e), path, cache);
        let result = if let Some((_, binding)) = axis.iter().find(|p| p.0 == edge) {
            match binding {
                Binding::Direct(s) => s.clone(),
                Binding::Relative(anchor, pad) => {
                    Spring::sum(pad.clone(), self.resolve(*anchor, path, cache)?)
                }
            }
        } else if edge == end {
            Spring::sum(get(start)?, get(size)?)
        } else if edge == center {
            Spring::sum(get(start)?, Spring::scale(get(size)?, 0.5))
        } else if edge == Baseline {
            Spring::sum(get(start)?, (child.baseline)(get(size)?))
        } else if edge == start {
            if has(end) && has(size) {
                Spring::difference(get(end)?, get(size)?)
            } else if has(center) && has(size) {
                Spring::difference(get(center)?, Spring::scale(get(size)?, 0.5))
            } else if has(center) && has(end) {
                Spring::difference(Spring::scale(get(center)?, 2.), get(end)?)
            } else if has(Baseline) && has(size) {
                Spring::difference(get(Baseline)?, (child.baseline)(get(size)?))
            } else if has(Baseline) && has(end) {
                Spring::scale(
                    Spring::difference(get(Baseline)?, (child.baseline)(get(end)?)),
                    2.,
                )
            } else {
                return None;
            }
        } else if has(end) {
            Spring::difference(get(end)?, get(start)?)
        } else if has(center) {
            Spring::scale(Spring::difference(get(center)?, get(start)?), 2.)
        } else if has(Baseline) {
            (child.height_from_baseline)(Spring::difference(get(Baseline)?, get(start)?))
        } else {
            return None;
        };
        path.remove(&target);
        cache.insert(target, result.clone());
        Some(result)
    }
    pub fn layout_container(
        &self,
        parent: usize,
        size: Dimension,
        insets: Insets,
    ) -> Option<HashMap<usize, Rectangle>> {
        use Edge::*;
        let mut cache = HashMap::new();
        for &id in self.children.keys() {
            for edge in [West, North, Width, Height] {
                self.resolve((id, edge), &mut HashSet::new(), &mut cache)?
                    .set_value(UNSET);
            }
        }
        let r = insets.interior(Rectangle::new(0, 0, size.width, size.height));
        for (edge, value) in [(West, 0), (North, 0), (Width, r.width), (Height, r.height)] {
            cache.get(&(parent, edge))?.set_value(value)
        }
        Some(
            self.children
                .keys()
                .filter(|&&id| id != parent)
                .map(|&id| {
                    let value = |edge| cache[&(id, edge)].value();
                    (
                        id,
                        Rectangle::new(
                            value(West).wrapping_add(r.x),
                            value(North).wrapping_add(r.y),
                            value(Width),
                            value(Height),
                        ),
                    )
                })
                .collect(),
        )
    }
}
