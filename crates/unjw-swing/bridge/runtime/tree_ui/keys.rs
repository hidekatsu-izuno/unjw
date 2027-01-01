use super::*;
use unjw_swing::tree_view::ui::keys::{self, BINDINGS, Effect, Query};
type Row = TypedFunc<(Object, i32), ()>;
type SetPath = TypedFunc<(Object, Object), ()>;
struct View<'a, T: 'static> {
    c: Caller<'a, T>,
    tree: Object,
    query: TypedFunc<(Object, i32, i32), i32>,
    path: TypedFunc<(Object, i32), Object>,
    interval: TypedFunc<(Object, i32, i32), ()>,
    lead: SetPath,
    anchor: SetPath,
    open: Row,
    close: Row,
    add: Row,
    remove: Row,
    clear: TypedFunc<Object, ()>,
    reveal: Row,
    edit: SetPath,
    cancel: TypedFunc<Object, ()>,
    closest: TypedFunc<(Object, i32, i32), i32>,
    scroll: TypedFunc<(Object, i32, i32, i32, i32), ()>,
}
impl<T: 'static> keys::Tree for View<'_, T> {
    type Path = Object;
    type Error = wasmtime::Error;
    fn query(&mut self, q: Query, row: i32) -> Result<i32> {
        self.query.call(&mut self.c, (self.tree, q as i32, row))
    }
    fn path(&mut self, row: i32) -> Result<Object> {
        self.path.call(&mut self.c, (self.tree, row))
    }
    fn closest(&mut self, x: i32, y: i32) -> Result<i32> {
        self.closest.call(&mut self.c, (self.tree, x, y))
    }
    fn apply(&mut self, e: Effect<Object>) -> Result<()> {
        use Effect::*;
        let t = self.tree;
        let c = &mut self.c;
        match e {
            Interval(a, b) => self.interval.call(c, (t, a, b)),
            LeadPath(p) => self.lead.call(c, (t, p)),
            AnchorPath(p) => self.anchor.call(c, (t, p)),
            Open(i) => self.open.call(c, (t, i)),
            Close(i) => self.close.call(c, (t, i)),
            AddRow(i) => self.add.call(c, (t, i)),
            RemoveRow(i) => self.remove.call(c, (t, i)),
            ClearRows => self.clear.call(c, t),
            Reveal(i) => self.reveal.call(c, (t, i)),
            Edit(p) => self.edit.call(c, (t, p)),
            CancelEdit => self.cancel.call(c, t),
            ScrollRect(x, y, w, h) => self.scroll.call(c, (t, x, y, w, h)),
        }
    }
}
#[allow(clippy::too_many_arguments)]
pub(in super::super) fn key<T: 'static>(
    c: Caller<'_, T>,
    tree: Object,
    id: i32,
    query: Option<Func>,
    path: Option<Func>,
    interval: Option<Func>,
    lead: Option<Func>,
    anchor: Option<Func>,
    open: Option<Func>,
    close: Option<Func>,
    add: Option<Func>,
    remove: Option<Func>,
    clear: Option<Func>,
    reveal: Option<Func>,
    edit: Option<Func>,
    cancel: Option<Func>,
    closest: Option<Func>,
    scroll: Option<Func>,
) -> Result<()> {
    let Some(&(_, action, _)) = BINDINGS.get(id as usize) else {
        return Ok(());
    };
    let f = |v: Option<Func>| v.ok_or_else(|| wasmtime::Error::msg("missing tree action callback"));
    let mut view = View {
        tree,
        query: f(query)?.typed(&c)?,
        path: f(path)?.typed(&c)?,
        interval: f(interval)?.typed(&c)?,
        lead: f(lead)?.typed(&c)?,
        anchor: f(anchor)?.typed(&c)?,
        open: f(open)?.typed(&c)?,
        close: f(close)?.typed(&c)?,
        add: f(add)?.typed(&c)?,
        remove: f(remove)?.typed(&c)?,
        clear: f(clear)?.typed(&c)?,
        reveal: f(reveal)?.typed(&c)?,
        edit: f(edit)?.typed(&c)?,
        cancel: f(cancel)?.typed(&c)?,
        closest: f(closest)?.typed(&c)?,
        scroll: f(scroll)?.typed(&c)?,
        c,
    };
    keys::perform(&mut view, action)
}
