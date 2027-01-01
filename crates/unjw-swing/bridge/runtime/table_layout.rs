//! JTable width and scrolling callbacks on the VM's application objects.
use super::super::object::{Payload, RootedGcExt};
use super::*;
use unjw_swing::{
    ColumnWidths,
    table_view::layout::{Columns, Scroll},
};
use wasmtime::{EqRef, Func, TypedFunc};

type Object = Option<Rooted<EqRef>>;
type Callback = Option<Func>;
fn required(f: Callback) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing table layout callback"))
}

struct Model<'a, T: 'static> {
    c: Caller<'a, T>,
    table: Object,
    columns: Object,
    resizing: Object,
    count: TypedFunc<Object, i32>,
    at: TypedFunc<(Object, i32), Object>,
    min: TypedFunc<Object, i32>,
    max: TypedFunc<Object, i32>,
    width: TypedFunc<Object, i32>,
    preferred: TypedFunc<Object, i32>,
    set_width: TypedFunc<(Object, i32), ()>,
    set_preferred: TypedFunc<(Object, i32), ()>,
    space: TypedFunc<Object, i32>,
}
impl<T: 'static> Columns for Model<'_, T> {
    type Error = wasmtime::Error;
    fn count(&mut self) -> Result<usize> {
        Ok(self.count.call(&mut self.c, self.columns)?.max(0) as usize)
    }
    fn resizing(&mut self, i: usize) -> Result<bool> {
        let Some(resizing) = self.resizing else {
            return Ok(false);
        };
        let Some(column) = self.at.call(&mut self.c, (self.columns, i as i32))? else {
            return Ok(false);
        };
        Rooted::ref_eq(&self.c, &resizing, &column)
    }
    fn widths(&mut self, i: usize) -> Result<ColumnWidths> {
        let col = self.at.call(&mut self.c, (self.columns, i as i32))?;
        Ok(ColumnWidths {
            width: self.width.call(&mut self.c, col)?,
            preferred: self.preferred.call(&mut self.c, col)?,
            min: self.min.call(&mut self.c, col)?,
            max: self.max.call(&mut self.c, col)?,
        })
    }
    fn set(&mut self, i: usize, v: i32, preferred: bool) -> Result<()> {
        let col = self.at.call(&mut self.c, (self.columns, i as i32))?;
        let write = if preferred {
            &self.set_preferred
        } else {
            &self.set_width
        };
        write.call(&mut self.c, (col, v))
    }
    fn preferred_space(&mut self) -> Result<i32> {
        self.space.call(&mut self.c, self.table)
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn layout<T: 'static>(
    c: Caller<'_, T>,
    table: Object,
    columns: Object,
    resizing: Object,
    mode: i32,
    index: i32,
    layout: i32,
    width: i32,
    slot: i32,
    count: Callback,
    at: Callback,
    min: Callback,
    max: Callback,
    actual: Callback,
    preferred: Callback,
    set_width: Callback,
    set_preferred: Callback,
    space: Callback,
) -> Result<()> {
    let mut model = Model {
        table,
        columns,
        resizing,
        count: required(count)?.typed(&c)?,
        at: required(at)?.typed(&c)?,
        min: required(min)?.typed(&c)?,
        max: required(max)?.typed(&c)?,
        width: required(actual)?.typed(&c)?,
        preferred: required(preferred)?.typed(&c)?,
        set_width: required(set_width)?.typed(&c)?,
        set_preferred: required(set_preferred)?.typed(&c)?,
        space: required(space)?.typed(&c)?,
        c,
    };
    if layout == 0 || resizing.is_some() {
        return model.resize(mode, width, layout != 0, index);
    }
    // Preserve the guard through nested layout calls and guest exceptions.
    let object = table
        .ok_or_else(|| wasmtime::Error::msg("missing table"))?
        .unwrap_rooted_struct(&mut model.c)?;
    let previous = object.payload_field(&mut model.c, slot as usize)?;
    object.set_payload_field(&mut model.c, slot as usize, Val::I32(1))?;
    let result = model.resize(mode, width, true, index);
    object.set_payload_field(&mut model.c, slot as usize, previous)?;
    result
}

pub(super) fn extent<T: 'static>(
    mut c: Caller<'_, T>,
    model: Object,
    insets: i32,
    count: Callback,
    at: Callback,
    width: Callback,
) -> Result<i32> {
    let n = required(count)?
        .typed::<Object, i32>(&c)?
        .call(&mut c, model)?;
    let at = required(at)?.typed::<(Object, i32), Object>(&c)?;
    let width = required(width)?.typed::<Object, i32>(&c)?;
    unjw_swing::table_view::layout::extent(n, insets, |i| {
        let col = at.call(&mut c, (model, i))?;
        width.call(&mut c, col)
    })
}

#[allow(clippy::too_many_arguments)]
pub(super) fn scroll<T: 'static>(
    c: Caller<'_, T>,
    table: Object,
    block: i32,
    orientation: i32,
    direction: i32,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    ltr: i32,
    row_height: i32,
    rows: i32,
    variable: i32,
    table_width: i32,
    at: Callback,
    bounds: Callback,
) -> Result<i32> {
    let at = required(at)?.typed::<(Object, i32, i32, i32), i32>(&c)?;
    let bounds = required(bounds)?.typed::<(Object, i32, i32), i64>(&c)?;
    let c = std::cell::RefCell::new(c);
    Scroll {
        vertical: orientation == 1,
        direction,
        x,
        y,
        width,
        height,
        left_to_right: ltr != 0,
        row_height,
        rows,
        variable: variable != 0,
        table_width,
    }
    .increment(
        block != 0,
        |x, y, vertical| at.call(&mut *c.borrow_mut(), (table, x, y, i32::from(vertical))),
        |i, vertical| {
            let pair = bounds.call(&mut *c.borrow_mut(), (table, i, i32::from(vertical)))?;
            Ok(((pair >> 32) as i32, pair as i32))
        },
    )
}
