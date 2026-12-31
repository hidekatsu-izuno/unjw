use super::*;
use unjw_swing::text::tabs::Tabs;
use wasmtime::{EqRef, Func, TypedFunc};
type Node = Rooted<EqRef>;
type Object = Option<Node>;
struct Stops<'a, T: 'static> {
    c: Caller<'a, T>,
    this: Object,
    other: Object,
    get: TypedFunc<(Object, i32), Object>,
    pos: TypedFunc<Object, f32>,
    equals: TypedFunc<(Object, Object), i32>,
    hash: TypedFunc<Object, i32>,
}
impl<T: 'static> Tabs for Stops<'_, T> {
    type Tab = Node;
    type Error = wasmtime::Error;
    fn tab(&mut self, other: bool, index: i32) -> Result<Object> {
        self.get.call(
            &mut self.c,
            (if other { self.other } else { self.this }, index),
        )
    }
    fn position(&mut self, index: i32) -> Result<f32> {
        let tab = self.tab(false, index)?;
        self.pos.call(&mut self.c, tab)
    }
    fn same(&mut self, l: Object, r: Object) -> Result<bool> {
        match (l, r) {
            (Some(l), Some(r)) => Rooted::ref_eq(&self.c, &l, &r),
            (None, None) => Ok(true),
            _ => Ok(false),
        }
    }
    fn equal(&mut self, l: Node, r: Object) -> Result<bool> {
        Ok(self.equals.call(&mut self.c, (Some(l), r))? != 0)
    }
    fn hash(&mut self, tab: Node) -> Result<i32> {
        self.hash.call(&mut self.c, Some(tab))
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn query<T: 'static>(
    c: Caller<'_, T>,
    op: i32,
    this: Object,
    other: Object,
    count: i32,
    x: f32,
    get: Option<Func>,
    pos: Option<Func>,
    equals: Option<Func>,
    hash: Option<Func>,
) -> Result<i32> {
    let f = |v: Option<Func>| v.ok_or_else(|| wasmtime::Error::msg("missing tab callback"));
    let mut stops = Stops {
        this,
        other,
        get: f(get)?.typed(&c)?,
        pos: f(pos)?.typed(&c)?,
        equals: f(equals)?.typed(&c)?,
        hash: f(hash)?.typed(&c)?,
        c,
    };
    match op {
        0 => stops.index(count, other),
        1 => stops.after(count, x),
        2 => stops.equal_tabs(count).map(i32::from),
        _ => stops.hash_code(count),
    }
}
