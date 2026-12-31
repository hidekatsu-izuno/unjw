//! Springs share their operands. Setting a sum distributes strain back
//! through the same operands used by other constraints.
pub mod layout;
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
        let Ok(value) = Local(&self.0).read(i);
        value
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
    pub fn strain(&self) -> f64 {
        let Ok(v) = Local(&self.0).strain();
        v
    }
    pub fn set_strain(&self, strain: f64) {
        let Ok(value) = Local(&self.0).strained_value(Operand::This, strain);
        self.set_value(value)
    }
    pub fn set_value(&self, size: i32) {
        let Ok(()) = Local(&self.0).assign(size);
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Operation {
    Constant,
    Component,
    Negative,
    Scale(f32),
    Sum,
    Maximum,
}
#[derive(Clone, Copy)]
pub enum Operand {
    This,
    First,
    Second,
}

/// A spring may have application-defined operands. Only read the requested
/// bound, and write caches before calling a setter on an operand.
pub trait SpringRuntime {
    type Error;
    fn operation(&self) -> Operation;
    fn cached(&mut self, i: usize) -> Result<i32, Self::Error>;
    fn cache(&mut self, i: usize, n: i32) -> Result<(), Self::Error>;
    fn bound(&mut self, i: usize) -> Result<i32, Self::Error>;
    fn get(&mut self, operand: Operand, i: usize) -> Result<i32, Self::Error>;
    fn set(&mut self, operand: Operand, size: i32) -> Result<(), Self::Error>;

    fn read(&mut self, i: usize) -> Result<i32, Self::Error> {
        use Operand::*;
        use Operation::*;
        let cached = self.cached(i)?;
        if cached != UNSET {
            return Ok(cached);
        }
        let opposite = if i < 3 { 2 - i } else { i };
        let op = self.operation();
        Ok(match op {
            Constant | Component => {
                let bound = self.bound(if i == 3 { 1 } else { i })?;
                if op == Component && i == 2 {
                    bound.min(i16::MAX as i32)
                } else {
                    bound
                }
            }
            Negative => self.get(First, opposite)?.wrapping_neg(),
            Scale(k) => round(self.get(First, if k < 0.0 { opposite } else { i })? as f32 * k),
            Sum | Maximum => {
                let x = self.get(First, i)?;
                let y = self.get(Second, i)?;
                let n = if op == Sum {
                    x.wrapping_add(y)
                } else {
                    x.max(y)
                };
                self.cache(i, n)?;
                n
            }
        })
    }
    fn span(&mut self, operand: Operand, contract: bool) -> Result<f64, Self::Error> {
        let index = if contract { 1 } else { 2 };
        Ok(f64::from(
            self.get(operand, index)?
                .wrapping_sub(self.get(operand, index - 1)?),
        ))
    }
    fn strain(&mut self) -> Result<f64, Self::Error> {
        use Operand::This;
        let delta = self.get(This, 3)?.wrapping_sub(self.get(This, 1)?);
        let contract = self.get(This, 3)? < self.get(This, 1)?;
        Ok(f64::from(delta) / self.span(This, contract)?)
    }
    fn strained_value(&mut self, operand: Operand, strain: f64) -> Result<i32, Self::Error> {
        let pref = self.get(operand, 1)?;
        Ok(pref.wrapping_add((strain * self.span(operand, strain < 0.0)?) as i32))
    }
    fn assign(&mut self, size: i32) -> Result<(), Self::Error> {
        use Operand::*;
        use Operation::*;
        let op = self.operation();
        match op {
            Negative => return self.set(First, size.wrapping_neg()),
            Scale(k) => {
                return self.set(
                    First,
                    if size == UNSET {
                        UNSET
                    } else {
                        round(size as f32 / k)
                    },
                );
            }
            _ => (),
        }
        if self.cached(3)? == size {
            return Ok(());
        }
        self.cache(3, size)?;
        if matches!(op, Constant | Component) {
            return Ok(());
        }
        if size == UNSET {
            for i in 0..3 {
                self.cache(i, UNSET)?;
            }
        } else if op == Sum {
            let strain = self.strain()?;
            let first = self.strained_value(First, strain)?;
            self.set(First, first)?;
            let remainder = size.wrapping_sub(self.get(First, 3)?);
            return self.set(Second, remainder);
        }
        self.set(First, size)?;
        self.set(Second, size)
    }
}

struct Local<'a>(&'a Node);
impl Local<'_> {
    fn operand(&self, which: Operand) -> &Spring {
        match (which, &self.0.kind) {
            (
                Operand::First,
                Kind::Negative(a) | Kind::Scale(a, _) | Kind::Sum(a, _) | Kind::Max(a, _),
            ) => a,
            (Operand::Second, Kind::Sum(_, b) | Kind::Max(_, b)) => b,
            _ => unreachable!(),
        }
    }
}
impl SpringRuntime for Local<'_> {
    type Error = std::convert::Infallible;
    fn operation(&self) -> Operation {
        match &self.0.kind {
            Kind::Static(_) => Operation::Constant,
            Kind::Component(_) => Operation::Component,
            Kind::Scale(_, k) => Operation::Scale(*k),
            Kind::Negative(_) => Operation::Negative,
            Kind::Sum(..) => Operation::Sum,
            Kind::Max(..) => Operation::Maximum,
        }
    }
    fn cached(&mut self, i: usize) -> Result<i32, Self::Error> {
        Ok(self.0.values[i].get())
    }
    fn cache(&mut self, i: usize, n: i32) -> Result<(), Self::Error> {
        self.0.values[i].set(n);
        Ok(())
    }
    fn bound(&mut self, i: usize) -> Result<i32, Self::Error> {
        Ok(match &self.0.kind {
            Kind::Static(v) => v[i],
            Kind::Component(f) => f()[i],
            _ => unreachable!(),
        })
    }
    fn get(&mut self, which: Operand, i: usize) -> Result<i32, Self::Error> {
        if matches!(which, Operand::This) {
            return self.read(i);
        }
        Ok(self.operand(which).read(i))
    }
    fn set(&mut self, which: Operand, n: i32) -> Result<(), Self::Error> {
        self.operand(which).set_value(n);
        Ok(())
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
impl Edge {
    pub const ALL: [Self; 9] = [
        Self::West,
        Self::North,
        Self::East,
        Self::South,
        Self::Width,
        Self::Height,
        Self::HorizontalCenter,
        Self::VerticalCenter,
        Self::Baseline,
    ];
    pub fn name(self) -> &'static str {
        [
            "West",
            "North",
            "East",
            "South",
            "Width",
            "Height",
            "HorizontalCenter",
            "VerticalCenter",
            "Baseline",
        ][self as usize]
    }
    pub fn axis(self) -> usize {
        self.vertical() as usize
    }
    pub fn pair(self) -> (Self, Self) {
        if self.vertical() {
            (Self::North, Self::Height)
        } else {
            (Self::West, Self::Width)
        }
    }
}

/// Last two explicit constraints per axis. Derived springs are invalidated
/// together whenever an explicit constraint is displaced or removed.
#[derive(Default, Clone, Copy)]
pub struct History(pub [Option<Edge>; 4]);
impl History {
    pub fn edges(&self, edge: Edge) -> &[Option<Edge>] {
        let i = 2 * edge.axis();
        &self.0[i..i + 2]
    }
    pub fn push(&mut self, edge: Edge, present: bool) -> bool {
        let i = 2 * edge.axis();
        let [mut a, mut b] = [self.0[i], self.0[i + 1]];
        let invalidate = if a == Some(edge) || (b.is_some() && b != Some(edge) && present) {
            a = b;
            b = None;
            true
        } else if b == Some(edge) {
            b = None;
            true
        } else {
            false
        };
        if present {
            if a.is_none() {
                a = Some(edge)
            } else {
                b = Some(edge)
            }
        }
        self.0[i] = a;
        self.0[i + 1] = b;
        invalidate
    }
    pub fn rotate(&mut self, edge: Edge) {
        let i = 2 * edge.axis();
        self.0.swap(i, i + 1);
    }
}

/// Build derived constraints from the caller's own spring objects. A guest
/// implementation caches these objects to preserve reference identity.
pub trait ConstraintRuntime {
    type Error;
    type Node;
    fn history(&self) -> History;
    fn lookup(&mut self, edge: Edge) -> Result<Option<Self::Node>, Self::Error>;
    fn remember(&mut self, edge: Edge, node: &Self::Node) -> Result<(), Self::Error>;
    fn combine(
        &mut self,
        a: Self::Node,
        b: Self::Node,
        subtract: bool,
    ) -> Result<Self::Node, Self::Error>;
    fn scaled(&mut self, s: Self::Node, factor: f32) -> Result<Self::Node, Self::Error>;
    fn baseline(&mut self, s: Self::Node, inverse: bool) -> Result<Self::Node, Self::Error>;

    fn resolve_edge(&mut self, edge: Edge) -> Result<Option<Self::Node>, Self::Error> {
        use Edge::*;
        if let Some(node) = self.lookup(edge)? {
            return Ok(Some(node));
        }
        let history = self.history();
        let has = |e| history.edges(edge).contains(&Some(e));
        let (start, size) = edge.pair();
        let (end, center) = if edge.vertical() {
            (South, VerticalCenter)
        } else {
            (East, HorizontalCenter)
        };
        macro_rules! get {
            ($e:expr) => {{
                let Some(node) = self.resolve_edge($e)? else {
                    return Ok(None);
                };
                node
            }};
        }
        let node = if edge == end || edge == center || edge == Baseline {
            let a = get!(start);
            let b = get!(size);
            let b = if edge == center {
                self.scaled(b, 0.5)?
            } else if edge == Baseline {
                self.baseline(b, false)?
            } else {
                b
            };
            self.combine(a, b, false)?
        } else if edge == start {
            if has(end) && has(size) {
                let a = get!(end);
                let b = get!(size);
                self.combine(a, b, true)?
            } else if has(center) && has(size) {
                let a = get!(center);
                let b = get!(size);
                let b = self.scaled(b, 0.5)?;
                self.combine(a, b, true)?
            } else if has(center) && has(end) {
                let a = get!(center);
                let b = get!(end);
                let a = self.scaled(a, 2.0)?;
                self.combine(a, b, true)?
            } else if has(Baseline) && (has(size) || has(end)) {
                let a = get!(Baseline);
                let b = get!(if has(size) { size } else { end });
                let b = self.baseline(b, false)?;
                let s = self.combine(a, b, true)?;
                if has(size) { s } else { self.scaled(s, 2.0)? }
            } else {
                return Ok(None);
            }
        } else {
            let anchor = if has(end) {
                end
            } else if has(center) {
                center
            } else if has(Baseline) {
                Baseline
            } else {
                return Ok(None);
            };
            let a = get!(anchor);
            let b = get!(start);
            let s = self.combine(a, b, true)?;
            if anchor == center {
                self.scaled(s, 2.0)?
            } else if anchor == Baseline {
                self.baseline(s, true)?
            } else {
                s
            }
        };
        self.remember(edge, &node)?;
        Ok(Some(node))
    }
}
pub trait ConstraintStore: ConstraintRuntime {
    fn write(&mut self, edge: Edge, node: Option<Self::Node>) -> Result<(), Self::Error>;
    fn save_history(&mut self, history: History) -> Result<(), Self::Error>;
    fn default_spring(&mut self, edge: Edge) -> Result<Self::Node, Self::Error>;

    fn assign_edge(&mut self, edge: Edge, node: Option<Self::Node>) -> Result<(), Self::Error> {
        let mut h = self.history();
        let invalid = h.push(edge, node.is_some());
        self.write(edge, node)?;
        if invalid {
            for e in Edge::ALL {
                if e.axis() == edge.axis() && !h.edges(edge).contains(&Some(e)) {
                    self.write(e, None)?;
                }
            }
        }
        self.save_history(h)
    }
    fn apply_defaults(&mut self) -> Result<(), Self::Error> {
        for start in [Edge::West, Edge::North] {
            let (_, size) = start.pair();
            let history = self.history();
            match history.edges(start) {
                [None, None] => {
                    let origin = self.default_spring(start)?;
                    self.assign_edge(start, Some(origin))?;
                    let span = self.default_spring(size)?;
                    self.assign_edge(size, Some(span))?;
                }
                [Some(_), None] => {
                    let edge = if self.resolve_edge(size)?.is_none() {
                        size
                    } else {
                        start
                    };
                    let node = self.default_spring(edge)?;
                    self.assign_edge(edge, Some(node))?;
                    let mut h = self.history();
                    h.rotate(edge);
                    self.save_history(h)?;
                }
                _ => (),
            }
        }
        Ok(())
    }
}

pub fn height_from_baseline(preferred: i32, baseline: i32, target: i32, behavior: i32) -> i32 {
    if baseline == target {
        return preferred;
    }
    let delta = target.wrapping_sub(baseline);
    match behavior {
        1 => preferred.wrapping_add(delta),
        2 => preferred.wrapping_add(delta.wrapping_mul(2)),
        _ => UNSET,
    }
}

struct ChildResolver<'a> {
    layout: &'a SpringLayout,
    id: usize,
    child: &'a Constraints,
    path: &'a mut HashSet<Target>,
    cache: &'a mut HashMap<Target, Spring>,
}
impl ConstraintRuntime for ChildResolver<'_> {
    type Node = Spring;
    type Error = ();
    fn history(&self) -> History {
        let mut h = History::default();
        for (edge, _) in self.child.axes.iter().flatten() {
            h.push(*edge, true);
        }
        h
    }
    fn lookup(&mut self, edge: Edge) -> Result<Option<Spring>, ()> {
        if let Some(s) = self.cache.get(&(self.id, edge)) {
            return Ok(Some(s.clone()));
        }
        let Some((_, binding)) = self.child.axes[edge.axis()].iter().find(|p| p.0 == edge) else {
            return Ok(None);
        };
        let s = match binding {
            Binding::Direct(s) => s.clone(),
            Binding::Relative(anchor, pad) => Spring::sum(
                pad.clone(),
                self.layout
                    .resolve(*anchor, self.path, self.cache)
                    .ok_or(())?,
            ),
        };
        self.remember(edge, &s)?;
        Ok(Some(s))
    }
    fn remember(&mut self, edge: Edge, node: &Spring) -> Result<(), ()> {
        self.cache.insert((self.id, edge), node.clone());
        Ok(())
    }
    fn combine(&mut self, a: Spring, b: Spring, subtract: bool) -> Result<Spring, ()> {
        Ok(if subtract {
            Spring::difference(a, b)
        } else {
            Spring::sum(a, b)
        })
    }
    fn scaled(&mut self, s: Spring, factor: f32) -> Result<Spring, ()> {
        Ok(Spring::scale(s, factor))
    }
    fn baseline(&mut self, s: Spring, inverse: bool) -> Result<Spring, ()> {
        Ok(if inverse {
            (self.child.height_from_baseline)(s)
        } else {
            (self.child.baseline)(s)
        })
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
        if let Some(s) = cache.get(&target) {
            return Some(s.clone());
        }
        let (id, edge) = target;
        let child = self.children.get(&id)?;
        if !path.insert(target) {
            return None;
        }
        let result = ChildResolver {
            layout: self,
            id,
            child,
            path,
            cache,
        }
        .resolve_edge(edge);
        path.remove(&target);
        result.ok().flatten()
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
