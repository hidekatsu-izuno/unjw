use super::super::http::{char_array, units};
use super::*;
use unjw_swing::table_view::component::{CellTips, EnclosingPane};
use wasmtime::{EqRef, Func, TypedFunc};
type Node = Rooted<EqRef>;
type Object = Option<Node>;
type Callback = Option<Func>;
fn callback(f: Callback) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing table component callback"))
}

struct Tips<'a, T: 'static> {
    c: Caller<'a, T>,
    table: Object,
    event: Object,
    point: Object,
    col: TypedFunc<(Object, Object), i32>,
    row: TypedFunc<(Object, Object), i32>,
    renderer: TypedFunc<(Object, i32, i32), Object>,
    prepare: TypedFunc<(Object, Object, i32, i32), Object>,
    cell: TypedFunc<(Object, Object, Object, i32, i32), Object>,
    fallback: TypedFunc<Object, Object>,
}
impl<T: 'static> CellTips for Tips<'_, T> {
    type Object = Node;
    type Error = wasmtime::Error;
    fn column(&mut self) -> Result<i32> {
        self.col.call(&mut self.c, (self.table, self.point))
    }
    fn row(&mut self) -> Result<i32> {
        self.row.call(&mut self.c, (self.table, self.point))
    }
    fn renderer(&mut self, r: i32, k: i32) -> Result<Object> {
        let renderer = self.renderer.call(&mut self.c, (self.table, r, k))?;
        self.prepare.call(&mut self.c, (self.table, renderer, r, k))
    }
    fn cell_tip(&mut self, component: Node, r: i32, k: i32) -> Result<Object> {
        self.cell
            .call(&mut self.c, (self.table, Some(component), self.event, r, k))
    }
    fn table_tip(&mut self) -> Result<Object> {
        self.fallback.call(&mut self.c, self.table)
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn tooltip<T: 'static>(
    c: Caller<'_, T>,
    table: Object,
    event: Object,
    point: Object,
    col: Callback,
    row: Callback,
    renderer: Callback,
    prepare: Callback,
    cell: Callback,
    fallback: Callback,
) -> Result<Object> {
    Tips {
        table,
        event,
        point,
        col: callback(col)?.typed(&c)?,
        row: callback(row)?.typed(&c)?,
        renderer: callback(renderer)?.typed(&c)?,
        prepare: callback(prepare)?.typed(&c)?,
        cell: callback(cell)?.typed(&c)?,
        fallback: callback(fallback)?.typed(&c)?,
        c,
    }
    .tooltip()
}

struct Pane<'a, T: 'static> {
    c: Caller<'a, T>,
    table: Object,
    corner_key: Object,
    border_key: Object,
    component_key: Object,
    pane: TypedFunc<Object, Object>,
    header: TypedFunc<Object, Object>,
    set_header: TypedFunc<(Object, Object), ()>,
    border: TypedFunc<Object, Object>,
    corner: TypedFunc<(Object, Object), Object>,
    resource: TypedFunc<Object, i32>,
    default_border: TypedFunc<Object, Object>,
    default_corner: TypedFunc<Object, Object>,
    set_border: TypedFunc<(Object, Object), ()>,
    set_corner: TypedFunc<(Object, Object, Object), ()>,
}
impl<T: 'static> EnclosingPane for Pane<'_, T> {
    type Object = Node;
    type Error = wasmtime::Error;
    fn pane(&mut self) -> Result<Object> {
        self.pane.call(&mut self.c, self.table)
    }
    fn header(&mut self) -> Result<Object> {
        self.header.call(&mut self.c, self.table)
    }
    fn set_header(&mut self, p: Node, h: Object) -> Result<()> {
        self.set_header.call(&mut self.c, (Some(p), h))
    }
    fn border(&mut self, p: Node) -> Result<Object> {
        self.border.call(&mut self.c, Some(p))
    }
    fn corner(&mut self, p: Node) -> Result<Object> {
        self.corner.call(&mut self.c, (Some(p), self.corner_key))
    }
    fn ui_resource(&mut self, o: Node) -> Result<bool> {
        Ok(self.resource.call(&mut self.c, Some(o))? != 0)
    }
    fn default_border(&mut self) -> Result<Object> {
        self.default_border.call(&mut self.c, self.border_key)
    }
    fn default_corner(&mut self) -> Result<Object> {
        self.default_corner.call(&mut self.c, self.component_key)
    }
    fn set_border(&mut self, p: Node, b: Node) -> Result<()> {
        self.set_border.call(&mut self.c, (Some(p), Some(b)))
    }
    fn set_corner(&mut self, p: Node, v: Object) -> Result<()> {
        self.set_corner
            .call(&mut self.c, (Some(p), self.corner_key, v))
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn configure<T: 'static>(
    c: Caller<'_, T>,
    table: Object,
    op: i32,
    corner_key: Object,
    border_key: Object,
    component_key: Object,
    pane: Callback,
    header: Callback,
    set_header: Callback,
    border: Callback,
    corner: Callback,
    resource: Callback,
    default_border: Callback,
    default_corner: Callback,
    set_border: Callback,
    set_corner: Callback,
) -> Result<()> {
    Pane {
        table,
        corner_key,
        border_key,
        component_key,
        pane: callback(pane)?.typed(&c)?,
        header: callback(header)?.typed(&c)?,
        set_header: callback(set_header)?.typed(&c)?,
        border: callback(border)?.typed(&c)?,
        corner: callback(corner)?.typed(&c)?,
        resource: callback(resource)?.typed(&c)?,
        default_border: callback(default_border)?.typed(&c)?,
        default_corner: callback(default_corner)?.typed(&c)?,
        set_border: callback(set_border)?.typed(&c)?,
        set_corner: callback(set_corner)?.typed(&c)?,
        c,
    }
    .configure(op != 0, op == 2)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn drop_text<T: 'static>(
    mut c: Caller<'_, T>,
    name: Rooted<ArrayRef>,
    point: Rooted<ArrayRef>,
    path: Rooted<ArrayRef>,
    kind: i32,
    row: i32,
    column: i32,
    insert_row: i32,
    insert_column: i32,
) -> Result<Rooted<ArrayRef>> {
    let mut text = units(&mut c, &name)?;
    text.extend("[dropPoint=".encode_utf16());
    text.extend(units(&mut c, &point)?);
    if kind == 3 {
        text.extend(",path=".encode_utf16());
        text.extend(units(&mut c, &path)?);
        text.extend(format!(",childIndex={row}").encode_utf16());
    } else if kind == 2 {
        text.extend(format!(",index={row},insert={}", column != 0).encode_utf16());
    } else if kind == 1 {
        text.extend(
            format!(
                ",row={row},column={column},insertRow={},insertColumn={}",
                insert_row != 0,
                insert_column != 0
            )
            .encode_utf16(),
        );
    }
    text.push(b']' as u16);
    char_array(&mut c, &name, text.into_iter())
}
