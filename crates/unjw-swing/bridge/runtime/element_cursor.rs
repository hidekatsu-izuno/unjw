use super::super::object::RootedGcExt;
use super::*;
use unjw_swing::text::element_cursor::{Elements, Step, step};
use wasmtime::{EqRef, Func, TypedFunc};
type Object = Option<Rooted<EqRef>>;
struct View<'a, T: 'static> {
    c: Caller<'a, T>,
    count: TypedFunc<Object, i32>,
    child: TypedFunc<(Object, i32), Object>,
    leaf: TypedFunc<Object, i32>,
}
impl<T: 'static> Elements for View<'_, T> {
    type Node = Object;
    type Error = wasmtime::Error;
    fn count(&mut self, n: Object) -> Result<i32> {
        self.count.call(&mut self.c, n)
    }
    fn child(&mut self, n: Object, i: i32) -> Result<Object> {
        self.child.call(&mut self.c, (n, i))
    }
    fn leaf(&mut self, n: Object) -> Result<bool> {
        Ok(self.leaf.call(&mut self.c, n)? != 0)
    }
}
type Stack = Rooted<ArrayRef>;
#[allow(clippy::too_many_arguments)]
pub(super) fn traverse<T: 'static>(
    mut c: Caller<'_, T>,
    op: i32,
    root: Object,
    nodes: Stack,
    indices: Stack,
    count: Option<Func>,
    child: Option<Func>,
    leaf: Option<Func>,
) -> Result<(Object, Stack, Stack)> {
    let op = match op {
        0 => Step::First,
        1 => Step::Current,
        2 => Step::Next,
        _ => Step::Previous,
    };
    let mut path = vec![];
    for i in 0..nodes.len(&c)? {
        let item = nodes.get(&mut c, i)?;
        let node = match item.anyref().flatten() {
            Some(v) => v.rooted_eqref(&mut c)?,
            None => None,
        };
        path.push((node, indices.get(&mut c, i)?.unwrap_i32()));
    }
    let cb = |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing Element callback"));
    let mut view = View {
        count: cb(count)?.typed(&c)?,
        child: cb(child)?.typed(&c)?,
        leaf: cb(leaf)?.typed(&c)?,
        c,
    };
    let result = step(&mut view, root, &mut path, op)?.flatten();
    if matches!(op, Step::Current | Step::Previous) {
        return Ok((result, nodes, indices));
    }
    // Each mutation publishes a new path. Clones share their previous snapshots.
    let mut c = view.c;
    let make = |c: &mut Caller<'_, T>, old: Stack, data: Vec<Val>| {
        let ty = old.ty(&*c)?;
        let pre = ArrayRefPre::new(&mut *c, ty);
        ArrayRef::new_fixed(&mut *c, &pre, &data)
    };
    let (items, offsets) = path
        .into_iter()
        .map(|(node, index)| {
            (
                Val::AnyRef(node.map(|v| v.to_anyref().into())),
                Val::I32(index),
            )
        })
        .unzip();
    Ok((
        result,
        make(&mut c, nodes, items)?,
        make(&mut c, indices, offsets)?,
    ))
}
