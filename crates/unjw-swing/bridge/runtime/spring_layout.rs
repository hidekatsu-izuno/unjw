use super::super::object::{Payload, RootedGcExt};
use super::*;
use unjw_swing::{
    Rectangle,
    border::Insets,
    panes::Dimension,
    spring::{
        Edge, UNSET,
        layout::{LayoutRuntime, RESET_ORDER},
    },
};
use wasmtime::{EqRef, Func, TypedFunc};
type Node = Rooted<EqRef>;
type Object = Option<Node>;
type Array = Rooted<ArrayRef>;
type Getter = TypedFunc<(Object, Object), Object>;
fn node(v: Object) -> Result<Node> {
    v.ok_or_else(|| wasmtime::Error::msg("missing layout constraint"))
}
fn callback(f: Option<Func>) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing SpringLayout callback"))
}
fn item<T: 'static>(c: &mut Caller<'_, T>, a: &Array, index: u32) -> Result<Object> {
    match a.get(&mut *c, index)?.anyref().flatten() {
        Some(v) => v.rooted_eqref(c),
        None => Ok(None),
    }
}
struct Host<'a, T: 'static> {
    c: Caller<'a, T>,
    layout: Object,
    parent: Object,
    names: Array,
    edges: usize,
    constraints: Getter,
    get: Getter,
    put: TypedFunc<(Object, Object, Object), ()>,
    constant: TypedFunc<(i32, i32, i32), Object>,
    delegate: TypedFunc<(Object, Object, i32), i32>,
    dependency: TypedFunc<(Object, i32), Object>,
    read: TypedFunc<Object, i32>,
    assign: TypedFunc<(Object, i32), ()>,
    bounds: TypedFunc<(Object, i32, i32, i32, i32), ()>,
}
impl<T: 'static> LayoutRuntime for Host<'_, T> {
    type Error = wasmtime::Error;
    type Object = Node;
    fn constraints(&mut self, child: Node) -> Result<Node> {
        node(
            self.constraints
                .call(&mut self.c, (self.layout, Some(child)))?,
        )
    }
    fn reset(&mut self, constraints: Node) -> Result<()> {
        let a = constraints
            .unwrap_rooted_struct(&mut self.c)?
            .payload_field(&mut self.c, self.edges)?
            .anyref()
            .flatten()
            .ok_or_else(|| wasmtime::Error::msg("missing constraint array"))?
            .unwrap_rooted_array(&mut self.c)?;
        for edge in RESET_ORDER {
            if let Some(v) = item(&mut self.c, &a, edge as u32)? {
                self.assign(v, UNSET)?;
            }
        }
        Ok(())
    }
    fn get(&mut self, c: Node, edge: Edge) -> Result<Node> {
        let key = item(&mut self.c, &self.names, edge as u32)?;
        node(self.get.call(&mut self.c, (Some(c), key))?)
    }
    fn put(&mut self, c: Node, edge: Edge, s: Node) -> Result<()> {
        let key = item(&mut self.c, &self.names, edge as u32)?;
        self.put.call(&mut self.c, (Some(c), key, Some(s)))
    }
    fn constant(&mut self, max: i32) -> Result<Node> {
        node(self.constant.call(&mut self.c, (0, 0, max))?)
    }
    fn delegates_to_parent(&mut self, s: Node, e: Edge) -> Result<bool> {
        Ok(self
            .delegate
            .call(&mut self.c, (Some(s), self.parent, e.axis() as i32))?
            != 0)
    }
    fn dependency(&mut self, s: Node, which: i32) -> Result<Object> {
        self.dependency.call(&mut self.c, (Some(s), which))
    }
    fn same(&mut self, a: Node, b: Node) -> Result<bool> {
        Rooted::ref_eq(&self.c, &a, &b)
    }
    fn read(&mut self, s: Node) -> Result<i32> {
        self.read.call(&mut self.c, Some(s))
    }
    fn assign(&mut self, s: Node, size: i32) -> Result<()> {
        self.assign.call(&mut self.c, (Some(s), size))
    }
    fn bounds(&mut self, child: Node, r: Rectangle) -> Result<()> {
        self.bounds
            .call(&mut self.c, (Some(child), r.x, r.y, r.width, r.height))
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn layout<T: 'static>(
    mut c: Caller<'_, T>,
    layout: Object,
    parent: Object,
    fallback: Object,
    children: Object,
    info: Array,
    names: Array,
    edges: i32,
    constraints: Option<Func>,
    get: Option<Func>,
    put: Option<Func>,
    constant: Option<Func>,
    delegate: Option<Func>,
    dependency: Option<Func>,
    read: Option<Func>,
    assign: Option<Func>,
    bounds: Option<Func>,
) -> Result<(i32, i32)> {
    let mut val = |i| -> Result<i32> { Ok(info.get(&mut c, i)?.unwrap_i32()) };
    let insets = Insets {
        left: val(0)?,
        top: val(1)?,
        right: val(2)?,
        bottom: val(3)?,
    };
    let size = Dimension::new(val(4)?, val(5)?);
    let mut child_list = Vec::new();
    if let Some(array) = children {
        let array = array.unwrap_rooted_array(&mut c)?;
        for i in 0..array.len(&c)? {
            child_list.push(node(item(&mut c, &array, i)?)?);
        }
    }
    let mut host = Host {
        constraints: callback(constraints)?.typed(&c)?,
        get: callback(get)?.typed(&c)?,
        put: callback(put)?.typed(&c)?,
        constant: callback(constant)?.typed(&c)?,
        delegate: callback(delegate)?.typed(&c)?,
        dependency: callback(dependency)?.typed(&c)?,
        read: callback(read)?.typed(&c)?,
        assign: callback(assign)?.typed(&c)?,
        bounds: callback(bounds)?.typed(&c)?,
        c,
        layout,
        parent,
        names,
        edges: edges as usize,
    };
    let d = host.layout(
        node(parent)?,
        node(fallback)?,
        insets,
        children.map(|_| (size, child_list.as_slice())),
    )?;
    Ok((d.width, d.height))
}
