use super::super::object::RootedGcExt;
use super::*;
use unjw_swing::spring::{ConstraintRuntime, ConstraintStore, Edge, History};
use wasmtime::{EqRef, Func, TypedFunc};
type Node = Rooted<EqRef>;
type Object = Option<Node>;
type Array = Rooted<ArrayRef>;
fn node(n: Object) -> Result<Node> {
    n.ok_or_else(|| wasmtime::Error::msg("missing Spring"))
}
fn callback(f: Option<Func>) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing spring factory"))
}
struct Constraints<'a, T: 'static> {
    c: Caller<'a, T>,
    edges: Array,
    history: History,
    component: Object,
    constant: TypedFunc<i32, Object>,
    component_size: [TypedFunc<Object, Object>; 2],
    sum: TypedFunc<(Object, Object), Object>,
    minus: TypedFunc<Object, Object>,
    scale: TypedFunc<(Object, f32), Object>,
    map: TypedFunc<(Object, Object, i32), Object>,
}
impl<T: 'static> ConstraintRuntime for Constraints<'_, T> {
    type Error = wasmtime::Error;
    type Node = Node;
    fn history(&self) -> History {
        self.history
    }
    fn lookup(&mut self, e: Edge) -> Result<Object> {
        match self.edges.get(&mut self.c, e as u32)?.anyref().flatten() {
            Some(v) => v.rooted_eqref(&mut self.c),
            None => Ok(None),
        }
    }
    fn remember(&mut self, e: Edge, n: &Node) -> Result<()> {
        self.write(e, Some(*n))
    }
    fn combine(&mut self, a: Node, b: Node, subtract: bool) -> Result<Node> {
        let b = if subtract {
            self.minus.call(&mut self.c, Some(b))?
        } else {
            Some(b)
        };
        node(self.sum.call(&mut self.c, (Some(a), b))?)
    }
    fn scaled(&mut self, s: Node, factor: f32) -> Result<Node> {
        node(self.scale.call(&mut self.c, (Some(s), factor))?)
    }
    fn baseline(&mut self, s: Node, inverse: bool) -> Result<Node> {
        node(
            self.map
                .call(&mut self.c, (Some(s), self.component, i32::from(inverse)))?,
        )
    }
}
impl<T: 'static> ConstraintStore for Constraints<'_, T> {
    fn write(&mut self, e: Edge, v: Object) -> Result<()> {
        self.edges.set(
            &mut self.c,
            e as u32,
            Val::AnyRef(v.map(|n| n.to_anyref().into())),
        )
    }
    fn save_history(&mut self, h: History) -> Result<()> {
        self.history = h;
        Ok(())
    }
    fn default_spring(&mut self, e: Edge) -> Result<Node> {
        node(if e == e.pair().0 {
            self.constant.call(&mut self.c, 0)?
        } else {
            self.component_size[e.axis()].call(&mut self.c, self.component)?
        })
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn constraints<T: 'static>(
    mut c: Caller<'_, T>,
    edges: Array,
    order: Array,
    component: Object,
    op: i32,
    index: i32,
    name: Object,
    value: Object,
    constant: Option<Func>,
    width: Option<Func>,
    height: Option<Func>,
    sum: Option<Func>,
    minus: Option<Func>,
    scale: Option<Func>,
    map: Option<Func>,
) -> Result<Object> {
    let mut history = History::default();
    for (i, e) in history.0.iter_mut().enumerate() {
        let n = order.get(&mut c, i as u32)?.unwrap_i32();
        *e = Edge::ALL.get((n - 1) as usize).copied();
    }
    let edge = if let Some(name) = name {
        let units = name.to_anyref().unwrap_rooted_array(&mut c)?;
        let s = String::from_utf16_lossy(&super::super::http::units(&mut c, &units)?);
        Edge::ALL.into_iter().find(|e| e.name() == s)
    } else {
        Edge::ALL.get(index as usize).copied()
    };
    let mut host = Constraints {
        constant: callback(constant)?.typed(&c)?,
        component_size: [callback(width)?.typed(&c)?, callback(height)?.typed(&c)?],
        sum: callback(sum)?.typed(&c)?,
        minus: callback(minus)?.typed(&c)?,
        scale: callback(scale)?.typed(&c)?,
        map: callback(map)?.typed(&c)?,
        c,
        edges,
        history,
        component,
    };
    match (op, edge) {
        (0, Some(e)) => return host.resolve_edge(e),
        (1, Some(e)) => host.assign_edge(e, value)?,
        (2, _) => host.apply_defaults()?,
        _ => return Ok(None),
    }
    for (i, e) in host.history.0.iter().enumerate() {
        order.set(
            &mut host.c,
            i as u32,
            Val::I32(e.map_or(0, |e| e as i32 + 1)),
        )?;
    }
    Ok(None)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn map<T: 'static>(
    mut c: Caller<'_, T>,
    child: Object,
    spring: Object,
    inverse: i32,
    query: i32,
    v: i32,
    width: i32,
    height: i32,
    read: Option<Func>,
    write: Option<Func>,
    pref: Option<Func>,
    baseline: Option<Func>,
    behavior: Option<Func>,
    ordinal: Option<Func>,
) -> Result<i32> {
    let set = query == 4;
    let n = if set {
        v
    } else {
        callback(read)?
            .typed::<Object, i32>(&c)?
            .call(&mut c, spring)?
    };
    let mapped = if set && n == unjw_swing::spring::UNSET {
        n
    } else {
        let size = node(
            callback(pref)?
                .typed::<Object, Object>(&c)?
                .call(&mut c, child)?,
        )?
        .unwrap_rooted_struct(&mut c)?;
        use super::super::object::Payload;
        let w = size.payload_field(&mut c, width as usize)?.unwrap_i32();
        let baseline = callback(baseline)?.typed::<(Object, i32, i32), i32>(&c)?;
        if (inverse != 0) ^ set {
            let h = size.payload_field(&mut c, height as usize)?.unwrap_i32();
            let b = baseline.call(&mut c, (child, w, h))?;
            if b == n {
                h
            } else {
                let mode = callback(behavior)?
                    .typed::<Object, Object>(&c)?
                    .call(&mut c, child)?;
                let ordinal = callback(ordinal)?
                    .typed::<Object, i32>(&c)?
                    .call(&mut c, mode)?;
                unjw_swing::spring::height_from_baseline(h, b, n, ordinal)
            }
        } else {
            let b = baseline.call(&mut c, (child, w, n.wrapping_abs()))?;
            if n < 0 { b.wrapping_neg() } else { b }
        }
    };
    if set {
        callback(write)?
            .typed::<(Object, i32), ()>(&c)?
            .call(&mut c, (spring, mapped))?;
        Ok(0)
    } else if query == 2 {
        Ok(mapped.min(i16::MAX as i32))
    } else {
        Ok(mapped)
    }
}
