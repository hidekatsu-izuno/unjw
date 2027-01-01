//! Resolve live JTable overrides for the native painting traversal.
use super::super::object::{Payload, RootedGcExt};
use super::*;
use unjw_swing::{
    Rectangle,
    table_view::ui::{Paint, TablePaint},
};
use wasmtime::{EqRef, Func, RootScope, TypedFunc};
type Object = Option<Rooted<EqRef>>;
fn callback(f: Option<Func>) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing table UI callback"))
}
pub(super) mod mouse;
struct Visit<'a, T: 'static> {
    c: Caller<'a, T>,
    ui: Object,
    table: Object,
    g: Object,
    slots: [usize; 4],
    index: TypedFunc<(Object, i32, i32, i32), i32>,
    rect: TypedFunc<(Object, i32, i32, i32), Object>,
    draw: TypedFunc<(Object, Object, i32, i32, i32, i32, i32, i32), ()>,
}
fn rectangle<T: 'static>(
    mut c: impl wasmtime::AsContextMut<Data = T>,
    r: Object,
    slots: [usize; 4],
) -> Result<Rectangle> {
    let obj = r
        .ok_or_else(|| wasmtime::Error::msg("missing JTable rectangle"))?
        .unwrap_rooted_struct(&mut c)?;
    let mut parts = [0; 4];
    for (part, slot) in parts.iter_mut().zip(slots) {
        *part = obj.payload_field(&mut c, slot)?.unwrap_i32();
    }
    Ok(Rectangle::new(parts[0], parts[1], parts[2], parts[3]))
}
impl<T: 'static> TablePaint for Visit<'_, T> {
    type Error = wasmtime::Error;
    fn index(&mut self, x: i32, y: i32, col: bool) -> Result<i32> {
        self.index.call(&mut self.c, (self.ui, x, y, col as i32))
    }
    fn drag(&mut self, columns: i32) -> Result<Option<(i32, i32)>> {
        if self.index.call(&mut self.c, (self.ui, 0, 0, 2))? != 0 {
            for i in 0..columns {
                if self.index.call(&mut self.c, (self.ui, i, 0, 3))? != 0 {
                    let distance = self.index.call(&mut self.c, (self.ui, 0, 0, 4))?;
                    return Ok(Some((i, distance)));
                }
            }
        }
        Ok(None)
    }
    fn rect(&mut self, r: i32, col: i32, spacing: bool) -> Result<Rectangle> {
        let mut scope = RootScope::new(&mut self.c);
        let obj = self
            .rect
            .call(&mut scope, (self.table, r, col, spacing as i32))?;
        rectangle(&mut scope, obj, self.slots)
    }
    fn draw(&mut self, row: i32, col: i32, r: Rectangle) -> Result<()> {
        self.draw.call(
            &mut self.c,
            (self.ui, self.g, row, col, r.x, r.y, r.width, r.height),
        )
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn paint<T: 'static>(
    mut c: Caller<'_, T>,
    ui: Object,
    table: Object,
    g: Object,
    clip: Object,
    indices: Rooted<ArrayRef>,
    rows: i32,
    columns: i32,
    width: i32,
    height: i32,
    ltr: i32,
    flags: i32,
    index: Option<Func>,
    rect: Option<Func>,
    draw: Option<Func>,
) -> Result<()> {
    let mut slots = [0; 4];
    for (i, slot) in slots.iter_mut().enumerate() {
        *slot = indices.get(&mut c, i as u32)?.unwrap_i32() as usize;
    }
    let bounds = Rectangle::new(0, 0, width, height);
    let visible = if clip.is_some() {
        let clip = rectangle(&mut c, clip, slots)?;
        if flags & 4 != 0 {
            clip
        } else {
            bounds.intersection(clip)
        }
    } else {
        bounds
    };
    let mut visit = Visit {
        ui,
        table,
        g,
        slots,
        index: callback(index)?.typed(&c)?,
        rect: callback(rect)?.typed(&c)?,
        draw: callback(draw)?.typed(&c)?,
        c,
    };
    visit.paint(
        Paint {
            rows,
            columns,
            ltr: ltr != 0,
            horizontal: flags & 1 != 0,
            vertical: flags & 2 != 0,
            synth: flags & 4 != 0,
        },
        visible,
    )
}
