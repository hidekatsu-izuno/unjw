use super::*;
use unjw_swing::tree_view::editing::{Editing, Finish, Request};
type Node = Rooted<EqRef>;
struct Editor<'a, T: 'static> {
    c: Caller<'a, T>,
    tree: Object,
    show: TypedFunc<(Object, Object), ()>,
    visible: TypedFunc<(Object, Object), i32>,
    editing: TypedFunc<Object, Object>,
    stop_first: TypedFunc<Object, i32>,
    editor: TypedFunc<Object, Object>,
    stop: TypedFunc<Object, i32>,
    finish: TypedFunc<(Object, Object, i32), ()>,
    editable: TypedFunc<(Object, Object), i32>,
    row: TypedFunc<(Object, Object), i32>,
    event: Object,
    accept: TypedFunc<(Object, Object, i32), i32>,
    prepare: TypedFunc<(Object, Object, Object, i32), Object>,
    install: TypedFunc<(Object, Object, Object, Object, i32), ()>,
    select: TypedFunc<(Object, i32), ()>,
}
impl<T: 'static> Editing for Editor<'_, T> {
    type Object = Node;
    type Error = wasmtime::Error;
    fn make_visible(&mut self, p: Node) -> Result<()> {
        self.show.call(&mut self.c, (self.tree, Some(p)))
    }
    fn visible(&mut self, p: Node) -> Result<bool> {
        Ok(self.visible.call(&mut self.c, (self.tree, Some(p)))? != 0)
    }
    fn editing(&mut self) -> Result<Object> {
        self.editing.call(&mut self.c, self.tree)
    }
    fn invokes_stop(&mut self) -> Result<bool> {
        Ok(self.stop_first.call(&mut self.c, self.tree)? != 0)
    }
    fn editor(&mut self) -> Result<Object> {
        self.editor.call(&mut self.c, self.tree)
    }
    fn stop(&mut self, e: Node) -> Result<bool> {
        Ok(self.stop.call(&mut self.c, Some(e))? != 0)
    }
    fn finish(&mut self, p: Node, action: Finish) -> Result<()> {
        self.finish
            .call(&mut self.c, (self.tree, Some(p), action as i32))
    }
    fn editable(&mut self, p: Node) -> Result<bool> {
        Ok(self.editable.call(&mut self.c, (self.tree, Some(p)))? != 0)
    }
    fn row(&mut self, p: Node) -> Result<i32> {
        self.row.call(&mut self.c, (self.tree, Some(p)))
    }
    fn accepts(&mut self, e: Node) -> Result<bool> {
        Ok(self.accept.call(&mut self.c, (Some(e), self.event, 0))? != 0)
    }
    fn prepare(&mut self, e: Node, p: Node, row: i32) -> Result<Object> {
        self.prepare
            .call(&mut self.c, (self.tree, Some(e), Some(p), row))
    }
    fn install(&mut self, e: Node, p: Node, component: Node, row: i32) -> Result<()> {
        self.install.call(
            &mut self.c,
            (self.tree, Some(e), Some(p), Some(component), row),
        )
    }
    fn should_select(&mut self, e: Node) -> Result<bool> {
        Ok(self.accept.call(&mut self.c, (Some(e), self.event, 1))? != 0)
    }
    fn select(&mut self, row: i32) -> Result<()> {
        self.select.call(&mut self.c, (self.tree, row))
    }
}

#[allow(clippy::too_many_arguments)]
pub(in super::super) fn edit<T: 'static>(
    c: Caller<'_, T>,
    tree: Object,
    path: Object,
    event: Object,
    op: i32,
    show: Option<Func>,
    visible: Option<Func>,
    editing: Option<Func>,
    stop_first: Option<Func>,
    editor: Option<Func>,
    stop: Option<Func>,
    finish: Option<Func>,
    editable: Option<Func>,
    row: Option<Func>,
    accept: Option<Func>,
    prepare: Option<Func>,
    install: Option<Func>,
    select: Option<Func>,
) -> Result<i32> {
    let op = Request::ALL
        .get(op as usize)
        .copied()
        .ok_or_else(|| wasmtime::Error::msg("invalid tree editing operation"))?;
    Editor {
        tree,
        show: callback(show)?.typed(&c)?,
        visible: callback(visible)?.typed(&c)?,
        editing: callback(editing)?.typed(&c)?,
        stop_first: callback(stop_first)?.typed(&c)?,
        editor: callback(editor)?.typed(&c)?,
        stop: callback(stop)?.typed(&c)?,
        finish: callback(finish)?.typed(&c)?,
        editable: callback(editable)?.typed(&c)?,
        row: callback(row)?.typed(&c)?,
        accept: callback(accept)?.typed(&c)?,
        prepare: callback(prepare)?.typed(&c)?,
        install: callback(install)?.typed(&c)?,
        event,
        select: callback(select)?.typed(&c)?,
        c,
    }
    .request(op, path)
    .map(i32::from)
}
