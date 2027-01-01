use super::*;
use unjw_swing::api::focus::cycle::{self, Tree};
use wasmtime::{EqRef, Func, TypedFunc};
type Node = Rooted<EqRef>;
type Obj = Option<Node>;
type Callback = Option<Func>;
struct View<'a, T: 'static> {
    c: Caller<'a, T>,
    policy: Obj,
    state: TypedFunc<(Obj, Obj, i32), i32>,
    child: TypedFunc<(Obj, Obj, i32), Obj>,
    step: TypedFunc<(Obj, Obj, Obj, i32), Obj>,
    compare: TypedFunc<(Obj, Obj, Obj), i32>,
}
impl<T: 'static> Tree for View<'_, T> {
    type Node = Node;
    type Error = wasmtime::Error;
    fn same(&self, a: Node, b: Node) -> Result<bool> {
        Rooted::ref_eq(&self.c, &a, &b)
    }
    fn state(&mut self, a: Node, key: i32) -> Result<i32> {
        self.state.call(&mut self.c, (self.policy, Some(a), key))
    }
    fn child(&mut self, a: Node, index: i32) -> Result<Obj> {
        self.child.call(&mut self.c, (self.policy, Some(a), index))
    }
    fn compare(&mut self, a: Node, b: Node) -> Result<i32> {
        self.compare
            .call(&mut self.c, (self.policy, Some(a), Some(b)))
    }
    fn step(&mut self, provider: Node, a: Node, reverse: bool) -> Result<Obj> {
        let edge = self.same(provider, a)?;
        self.step.call(
            &mut self.c,
            (
                self.policy,
                Some(provider),
                if edge { None } else { Some(a) },
                reverse.into(),
            ),
        )
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn cycle<T: 'static>(
    c: Caller<'_, T>,
    policy: Obj,
    root: Obj,
    current: Obj,
    reverse: i32,
    implicit: i32,
    state: Callback,
    child: Callback,
    step: Callback,
    compare: Callback,
) -> Result<Obj> {
    let cb = |f: Callback| f.ok_or_else(|| wasmtime::Error::msg("missing traversal callback"));
    let mut view = View {
        policy,
        state: cb(state)?.typed(&c)?,
        child: cb(child)?.typed(&c)?,
        step: cb(step)?.typed(&c)?,
        compare: cb(compare)?.typed(&c)?,
        c,
    };
    cycle::traverse(
        &mut view,
        root.ok_or_else(|| wasmtime::Error::msg("missing root"))?,
        current,
        reverse != 0,
        implicit != 0,
    )
}
