use super::*;
use unjw_swing::text::view::flow;
use wasmtime::{EqRef, Func, TypedFunc};
type Obj = Option<Rooted<EqRef>>;
type Node = Rooted<EqRef>;
struct Row<'a, T: 'static> {
    caller: Caller<'a, T>,
    strategy: Obj,
    parent: Obj,
    row: Obj,
    index: i32,
    axis: i32,
    create: TypedFunc<(Obj, Obj, i32, i32, i32), Obj>,
    child: TypedFunc<(Obj, i32), Obj>,
    offset: TypedFunc<(Obj, i32), i32>,
    weight: TypedFunc<(Obj, i32, f32, f32), i32>,
    width: TypedFunc<(Obj, Obj, i32, f32), f32>,
    split: TypedFunc<(Obj, i32, i32, f32, f32), Obj>,
    commit: TypedFunc<(Obj, Obj, i32, Obj), Obj>,
}
impl<T: 'static> flow::Source for Row<'_, T> {
    type View = Node;
    type Error = wasmtime::Error;
    fn create(&mut self, pos: i32, left: i32) -> Result<Obj> {
        self.create.call(
            &mut self.caller,
            (self.strategy, self.parent, pos, left, self.index),
        )
    }
    fn existing(&mut self, index: i32) -> Result<Obj> {
        self.child.call(&mut self.caller, (self.row, index))
    }
    fn offset(&mut self, v: Node, end: bool) -> Result<i32> {
        self.offset
            .call(&mut self.caller, (Some(v), i32::from(end)))
    }
    fn weight(&mut self, v: Node, x: f32, left: f32) -> Result<i32> {
        self.weight
            .call(&mut self.caller, (Some(v), self.axis, x, left))
    }
    fn width(&mut self, v: Node, x: f32) -> Result<f32> {
        self.width
            .call(&mut self.caller, (Some(v), self.parent, self.axis, x))
    }
    fn split(&mut self, v: Node, pos: i32, x: f32, left: f32) -> Result<Obj> {
        self.split
            .call(&mut self.caller, (Some(v), self.axis, pos, x, left))
    }
    fn replace(&mut self, views: &[Node]) -> Result<()> {
        let buffer = self
            .commit
            .call(&mut self.caller, (self.row, None, views.len() as i32, None))?;
        for (index, &view) in views.iter().enumerate() {
            self.commit.call(
                &mut self.caller,
                (self.row, buffer, index as i32, Some(view)),
            )?;
        }
        self.commit
            .call(&mut self.caller, (self.row, buffer, 0, None))?;
        Ok(())
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn row<T: 'static>(
    c: Caller<'_, T>,
    strategy: Obj,
    parent: Obj,
    row: Obj,
    index: i32,
    pos: i32,
    end: i32,
    axis: i32,
    x: i32,
    span: i32,
    create: Option<Func>,
    child: Option<Func>,
    offset: Option<Func>,
    weight: Option<Func>,
    width: Option<Func>,
    split: Option<Func>,
    commit: Option<Func>,
) -> Result<i32> {
    let cb = |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing flow row callback"));
    let mut host = Row {
        strategy,
        parent,
        row,
        index,
        axis,
        create: cb(create)?.typed(&c)?,
        child: cb(child)?.typed(&c)?,
        offset: cb(offset)?.typed(&c)?,
        weight: cb(weight)?.typed(&c)?,
        width: cb(width)?.typed(&c)?,
        split: cb(split)?.typed(&c)?,
        commit: cb(commit)?.typed(&c)?,
        caller: c,
    };
    flow::row(&mut host, pos, end, x as f32, span as f32)
}
