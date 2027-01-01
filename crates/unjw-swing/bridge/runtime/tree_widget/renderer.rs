use super::*;
use unjw_swing::tree_view::editing::{Cell, NodeIcon, Render};
struct Label<'a, T: 'static> {
    c: Caller<'a, T>,
    renderer: Object,
    tree: Object,
    value: Object,
    text: TypedFunc<(Object, Object, i32, i32, i32, i32, i32), Object>,
    set_text: TypedFunc<(Object, Object, Object, i32), ()>,
    selected: TypedFunc<Object, Object>,
    normal: TypedFunc<Object, Object>,
    leaf: TypedFunc<Object, Object>,
    open: TypedFunc<Object, Object>,
    closed: TypedFunc<Object, Object>,
    configure: TypedFunc<(Object, Object, Object, Object, i32), ()>,
}
impl<T: 'static> Render for Label<'_, T> {
    type Resource = Object;
    type Error = wasmtime::Error;
    fn text(&mut self, cell: Cell) -> Result<Object> {
        self.text.call(
            &mut self.c,
            (
                self.tree,
                self.value,
                i32::from(cell.selected),
                i32::from(cell.expanded),
                i32::from(cell.leaf),
                cell.row,
                i32::from(cell.focus),
            ),
        )
    }
    fn set_text(&mut self, text: Object, focus: bool) -> Result<()> {
        self.set_text.call(
            &mut self.c,
            (self.renderer, self.tree, text, i32::from(focus)),
        )
    }
    fn foreground(&mut self, selected: bool) -> Result<Object> {
        let f = if selected {
            &self.selected
        } else {
            &self.normal
        };
        f.call(&mut self.c, self.renderer)
    }
    fn icon(&mut self, kind: NodeIcon) -> Result<Object> {
        let f = match kind {
            NodeIcon::Leaf => &self.leaf,
            NodeIcon::Open => &self.open,
            NodeIcon::Closed => &self.closed,
        };
        f.call(&mut self.c, self.renderer)
    }
    fn configure(&mut self, color: Object, icon: Object, sel: bool) -> Result<()> {
        self.configure.call(
            &mut self.c,
            (self.renderer, self.tree, color, icon, i32::from(sel)),
        )
    }
}
#[allow(clippy::too_many_arguments)]
pub(in super::super) fn render<T: 'static>(
    c: Caller<'_, T>,
    renderer: Object,
    tree: Object,
    value: Object,
    sel: i32,
    expanded: i32,
    is_leaf: i32,
    row: i32,
    focus: i32,
    text: Option<Func>,
    set_text: Option<Func>,
    selected: Option<Func>,
    normal: Option<Func>,
    leaf: Option<Func>,
    open: Option<Func>,
    closed: Option<Func>,
    configure: Option<Func>,
) -> Result<Object> {
    Label {
        renderer,
        tree,
        value,
        text: callback(text)?.typed(&c)?,
        set_text: callback(set_text)?.typed(&c)?,
        selected: callback(selected)?.typed(&c)?,
        normal: callback(normal)?.typed(&c)?,
        leaf: callback(leaf)?.typed(&c)?,
        open: callback(open)?.typed(&c)?,
        closed: callback(closed)?.typed(&c)?,
        configure: callback(configure)?.typed(&c)?,
        c,
    }
    .render(Cell {
        selected: sel != 0,
        expanded: expanded != 0,
        leaf: is_leaf != 0,
        row,
        focus: focus != 0,
    })?;
    Ok(renderer)
}
