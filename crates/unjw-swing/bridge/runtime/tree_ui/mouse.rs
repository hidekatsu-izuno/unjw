use super::*;
use unjw_swing::tree_view::ui::mouse::{self, Change, Query, Send, View};
type PathFn = TypedFunc<(Object, Object), ()>;
type RangeFn = TypedFunc<(Object, i32, i32), ()>;
type Op = TypedFunc<(Object, Object, Object, i32), i32>;
struct Click<'a, T: 'static> {
    c: Caller<'a, T>,
    ui: Object,
    tree: Object,
    event: Object,
    query: Op,
    send: Op,
    closest: TypedFunc<(Object, i32, i32), Object>,
    anchor: TypedFunc<Object, Object>,
    set_anchor: PathFn,
    set_lead: PathFn,
    change: [PathFn; 3],
    interval: [RangeFn; 3],
}
impl<T: 'static> View for Click<'_, T> {
    type Path = Object;
    type Error = wasmtime::Error;
    fn query(&mut self, p: Object, q: Query) -> Result<i32> {
        self.query
            .call(&mut self.c, (self.ui, self.event, p, q as i32))
    }
    fn send(&mut self, p: Object, s: Send) -> Result<bool> {
        Ok(self
            .send
            .call(&mut self.c, (self.ui, self.event, p, s as i32))?
            != 0)
    }
    fn closest(&mut self, x: i32, y: i32) -> Result<Option<Object>> {
        Ok(self.closest.call(&mut self.c, (self.tree, x, y))?.map(Some))
    }
    fn anchor(&mut self) -> Result<Option<Object>> {
        Ok(self.anchor.call(&mut self.c, self.tree)?.map(Some))
    }
    fn set_anchor(&mut self, p: Object) -> Result<()> {
        self.set_anchor.call(&mut self.c, (self.tree, p))
    }
    fn set_lead(&mut self, p: Object) -> Result<()> {
        self.set_lead.call(&mut self.c, (self.tree, p))
    }
    fn change(&mut self, p: Object, how: Change) -> Result<()> {
        self.change[how as usize].call(&mut self.c, (self.tree, p))
    }
    fn interval(&mut self, a: i32, b: i32, how: Change) -> Result<()> {
        self.interval[how as usize].call(&mut self.c, (self.tree, a, b))
    }
}
#[allow(clippy::too_many_arguments)]
pub(in super::super) fn mouse<T: 'static>(
    c: Caller<'_, T>,
    ui: Object,
    tree: Object,
    event: Object,
    path: Object,
    op: i32,
    query: Option<Func>,
    send: Option<Func>,
    closest: Option<Func>,
    anchor: Option<Func>,
    set_anchor: Option<Func>,
    set_lead: Option<Func>,
    set: Option<Func>,
    add: Option<Func>,
    remove: Option<Func>,
    range: Option<Func>,
    extend: Option<Func>,
    drop_range: Option<Func>,
) -> Result<i32> {
    let f = |v: Option<Func>| v.ok_or_else(|| wasmtime::Error::msg("missing tree mouse callback"));
    let mut view = Click {
        ui,
        tree,
        event,
        query: f(query)?.typed(&c)?,
        send: f(send)?.typed(&c)?,
        closest: f(closest)?.typed(&c)?,
        anchor: f(anchor)?.typed(&c)?,
        set_anchor: f(set_anchor)?.typed(&c)?,
        set_lead: f(set_lead)?.typed(&c)?,
        change: [
            f(set)?.typed(&c)?,
            f(add)?.typed(&c)?,
            f(remove)?.typed(&c)?,
        ],
        interval: [
            f(range)?.typed(&c)?,
            f(extend)?.typed(&c)?,
            f(drop_range)?.typed(&c)?,
        ],
        c,
    };
    mouse::perform(&mut view, path, op != 0)?;
    Ok(0)
}
