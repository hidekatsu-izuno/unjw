//! Call table and editor overrides on their live guest objects.
use super::*;
use unjw_swing::table_view::editing::{CellBounds, EndEdit, Finish, Start};
use wasmtime::{EqRef, Func, TypedFunc};
type Node = Rooted<EqRef>;
type Object = Option<Node>;
type Callback = Option<Func>;
fn required(f: Callback) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing table editing callback"))
}
struct Begin<'a, T: 'static> {
    c: Caller<'a, T>,
    table: Object,
    event: Object,
    current: TypedFunc<Object, Object>,
    stop: TypedFunc<Object, i32>,
    rows: TypedFunc<Object, i32>,
    columns: TypedFunc<Object, i32>,
    hit: TypedFunc<(Object, i32, i32, Object), i32>,
    editable: TypedFunc<(Object, i32, i32), i32>,
    editor: TypedFunc<(Object, i32, i32), Object>,
    accepts: TypedFunc<(Object, Object), i32>,
    prepare: TypedFunc<(Object, Object, i32, i32), Object>,
    remove: TypedFunc<Object, ()>,
    install: TypedFunc<(Object, Object, Object, i32, i32), ()>,
    listen: TypedFunc<(Object, Object), ()>,
}
impl<T: 'static> Start for Begin<'_, T> {
    type Handle = Node;
    type Error = wasmtime::Error;
    fn current(&mut self) -> Result<Object> {
        self.current.call(&mut self.c, self.table)
    }
    fn stop(&mut self, e: Node) -> Result<bool> {
        Ok(self.stop.call(&mut self.c, Some(e))? != 0)
    }
    fn rows(&mut self) -> Result<i32> {
        self.rows.call(&mut self.c, self.table)
    }
    fn columns(&mut self) -> Result<i32> {
        self.columns.call(&mut self.c, self.table)
    }
    fn hit(&mut self, r: i32, k: i32) -> Result<bool> {
        Ok(self.hit.call(&mut self.c, (self.table, r, k, self.event))? != 0)
    }
    fn editable(&mut self, r: i32, k: i32) -> Result<bool> {
        Ok(self.editable.call(&mut self.c, (self.table, r, k))? != 0)
    }
    fn editor(&mut self, r: i32, k: i32) -> Result<Object> {
        self.editor.call(&mut self.c, (self.table, r, k))
    }
    fn accepts(&mut self, e: Node) -> Result<bool> {
        Ok(self.accepts.call(&mut self.c, (Some(e), self.event))? != 0)
    }
    fn prepare(&mut self, e: Node, r: i32, k: i32) -> Result<Object> {
        self.prepare.call(&mut self.c, (self.table, Some(e), r, k))
    }
    fn remove(&mut self) -> Result<()> {
        self.remove.call(&mut self.c, self.table)
    }
    fn install(&mut self, e: Node, component: Node, r: i32, k: i32) -> Result<()> {
        self.install
            .call(&mut self.c, (self.table, Some(e), Some(component), r, k))
    }
    fn listen(&mut self, e: Node) -> Result<()> {
        self.listen.call(&mut self.c, (Some(e), self.table))
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn start<T: 'static>(
    c: Caller<'_, T>,
    table: Object,
    row: i32,
    col: i32,
    event: Object,
    current: Callback,
    stop: Callback,
    rows: Callback,
    columns: Callback,
    hit: Callback,
    editable: Callback,
    editor: Callback,
    accepts: Callback,
    prepare: Callback,
    remove: Callback,
    install: Callback,
    listen: Callback,
) -> Result<i32> {
    Begin {
        table,
        event,
        current: required(current)?.typed(&c)?,
        stop: required(stop)?.typed(&c)?,
        rows: required(rows)?.typed(&c)?,
        columns: required(columns)?.typed(&c)?,
        hit: required(hit)?.typed(&c)?,
        editable: required(editable)?.typed(&c)?,
        editor: required(editor)?.typed(&c)?,
        accepts: required(accepts)?.typed(&c)?,
        prepare: required(prepare)?.typed(&c)?,
        remove: required(remove)?.typed(&c)?,
        install: required(install)?.typed(&c)?,
        listen: required(listen)?.typed(&c)?,
        c,
    }
    .edit(row, col)
    .map(i32::from)
}
struct End<'a, T: 'static> {
    c: Caller<'a, T>,
    table: Object,
    editor: TypedFunc<Object, Object>,
    value: TypedFunc<Object, Object>,
    write: TypedFunc<(Object, Object, i32, i32), ()>,
    remove: TypedFunc<Object, ()>,
    stop: TypedFunc<Object, i32>,
    cancel: TypedFunc<Object, ()>,
    unlisten: TypedFunc<(Object, Object), ()>,
    detach: TypedFunc<Object, ()>,
    row: TypedFunc<Object, i32>,
    column: TypedFunc<Object, i32>,
}
impl<T: 'static> Finish for End<'_, T> {
    type Handle = Node;
    type Error = wasmtime::Error;
    fn editor(&mut self) -> Result<Object> {
        self.editor.call(&mut self.c, self.table)
    }
    fn value(&mut self, e: Node) -> Result<Object> {
        self.value.call(&mut self.c, Some(e))
    }
    fn write(&mut self, v: Object, r: i32, k: i32) -> Result<()> {
        self.write.call(&mut self.c, (self.table, v, r, k))
    }
    fn remove(&mut self) -> Result<()> {
        self.remove.call(&mut self.c, self.table)
    }
    fn stop(&mut self, e: Node) -> Result<bool> {
        Ok(self.stop.call(&mut self.c, Some(e))? != 0)
    }
    fn cancel(&mut self, e: Node) -> Result<()> {
        self.cancel.call(&mut self.c, Some(e))
    }
    fn unlisten(&mut self, e: Node) -> Result<()> {
        self.unlisten.call(&mut self.c, (Some(e), self.table))
    }
    fn detach(&mut self) -> Result<()> {
        self.detach.call(&mut self.c, self.table)
    }
    fn row(&mut self) -> Result<i32> {
        self.row.call(&mut self.c, self.table)
    }
    fn column(&mut self) -> Result<i32> {
        self.column.call(&mut self.c, self.table)
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn finish<T: 'static>(
    c: Caller<'_, T>,
    table: Object,
    mode: i32,
    editor: Callback,
    value: Callback,
    write: Callback,
    remove: Callback,
    stop: Callback,
    cancel: Callback,
    unlisten: Callback,
    detach: Callback,
    row: Callback,
    column: Callback,
) -> Result<()> {
    let action = EndEdit::ALL
        .get(mode as usize)
        .copied()
        .ok_or_else(|| wasmtime::Error::msg("unknown table editing action"))?;
    End {
        table,
        editor: required(editor)?.typed(&c)?,
        value: required(value)?.typed(&c)?,
        write: required(write)?.typed(&c)?,
        remove: required(remove)?.typed(&c)?,
        stop: required(stop)?.typed(&c)?,
        cancel: required(cancel)?.typed(&c)?,
        unlisten: required(unlisten)?.typed(&c)?,
        detach: required(detach)?.typed(&c)?,
        row: required(row)?.typed(&c)?,
        column: required(column)?.typed(&c)?,
        c,
    }
    .finish(action)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn cell_bounds<T: 'static>(
    mut c: Caller<'_, T>,
    model: Object,
    row: i32,
    column: i32,
    spacing: i32,
    ltr: i32,
    table_width: i32,
    table_height: i32,
    left: i32,
    right: i32,
    top: i32,
    columns: i32,
    height: i32,
    offset: i32,
    row_margin: i32,
    column_margin: i32,
    at: Callback,
    width: Callback,
) -> Result<(i32, i32, i32, i32)> {
    let at = required(at)?.typed::<(Object, i32), Object>(&c)?;
    let width = required(width)?.typed::<Object, i32>(&c)?;
    let y = if row < 0 {
        0
    } else if height == 0 {
        table_height
    } else {
        top.wrapping_add(offset)
    };
    CellBounds {
        column,
        columns,
        table_width,
        left,
        right,
        left_to_right: ltr != 0,
        y,
        height,
        valid_row: height != 0,
        row_margin,
        column_margin,
    }
    .rect(spacing != 0, |idx| {
        let col = at.call(&mut c, (model, idx))?;
        width.call(&mut c, col)
    })
}

#[allow(clippy::too_many_arguments)]
pub(super) fn value<T: 'static>(
    mut c: Caller<'_, T>,
    kind: i32,
    chars: Rooted<ArrayRef>,
    text: Object,
    byte: Callback,
    short: Callback,
    int: Callback,
    long: Callback,
    float: Callback,
    double: Callback,
) -> Result<(i32, Object)> {
    use unjw_swing::table_view::editing::{Value, convert};
    let units = super::super::http::units(&mut c, &chars)?;
    let Some(value) = convert(kind, &units) else {
        return Ok((0, None));
    };
    let object = match value {
        Value::Text => text,
        Value::Empty => None,
        Value::Byte(v) => required(byte)?
            .typed::<i32, Object>(&c)?
            .call(&mut c, v as i32)?,
        Value::Short(v) => required(short)?
            .typed::<i32, Object>(&c)?
            .call(&mut c, v as i32)?,
        Value::Int(v) => required(int)?.typed::<i32, Object>(&c)?.call(&mut c, v)?,
        Value::Long(v) => required(long)?.typed::<i64, Object>(&c)?.call(&mut c, v)?,
        Value::Float(v) => required(float)?.typed::<f32, Object>(&c)?.call(&mut c, v)?,
        Value::Double(v) => required(double)?
            .typed::<f64, Object>(&c)?
            .call(&mut c, v)?,
    };
    Ok((1, object))
}
