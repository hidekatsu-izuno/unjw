//! Resolve header layout and painting callbacks in the active store.
use super::super::super::object::{Payload, RootedGcExt};
use super::*;
use unjw_swing::{
    Rectangle,
    table_view::header::paint::{HeaderMetrics, HeaderPaint, Layer},
};
use wasmtime::TypedFunc;

struct Visit<'a, T: 'static> {
    c: Caller<'a, T>,
    ui: Object,
    header: Object,
    graphics: Object,
    model: Object,
    dragged: Object,
    slots: [usize; 4],
    count: TypedFunc<Object, i32>,
    hit: TypedFunc<(Object, i32, i32), i32>,
    rect: TypedFunc<(Object, i32), Object>,
    column: TypedFunc<(Object, i32), Object>,
    width: TypedFunc<Object, i32>,
    draw: TypedFunc<(Object, Object, i32, i32, i32, i32, i32), ()>,
    distance: TypedFunc<Object, i32>,
}
impl<T: 'static> Visit<'_, T> {
    fn rectangle(&mut self, r: Object) -> Result<Rectangle> {
        let obj = r
            .ok_or_else(|| wasmtime::Error::msg("missing header rectangle"))?
            .unwrap_rooted_struct(&mut self.c)?;
        let mut parts = [0; 4];
        for (x, index) in parts.iter_mut().zip(self.slots) {
            *x = obj.payload_field(&mut self.c, index)?.unwrap_i32();
        }
        Ok(Rectangle::new(parts[0], parts[1], parts[2], parts[3]))
    }
}
impl<T: 'static> HeaderPaint for Visit<'_, T> {
    type Error = wasmtime::Error;
    fn count(&mut self) -> Result<i32> {
        self.count.call(&mut self.c, self.model)
    }
    fn column_at(&mut self, x: i32, y: i32) -> Result<i32> {
        self.hit.call(&mut self.c, (self.ui, x, y))
    }
    fn rect(&mut self, i: i32) -> Result<Rectangle> {
        let r = self.rect.call(&mut self.c, (self.header, i))?;
        self.rectangle(r)
    }
    fn column(&mut self, i: i32) -> Result<(i32, bool)> {
        let mut scope = wasmtime::RootScope::new(&mut self.c);
        let col = self.column.call(&mut scope, (self.model, i))?;
        let dragged = if let (Some(d), Some(col)) = (self.dragged, col) {
            Rooted::ref_eq(&scope, &d, &col)?
        } else {
            false
        };
        Ok((self.width.call(&mut scope, col)?, dragged))
    }
    fn drag_distance(&mut self) -> Result<i32> {
        self.distance.call(&mut self.c, self.header)
    }
    fn draw(&mut self, layer: Layer, r: Rectangle) -> Result<()> {
        let id = match layer {
            Layer::Cell(i) => i,
            Layer::Gap => -1,
            Layer::DragBackground => -2,
        };
        self.draw.call(
            &mut self.c,
            (self.ui, self.graphics, id, r.x, r.y, r.width, r.height),
        )
    }
}
#[allow(clippy::too_many_arguments)]
pub(in super::super) fn paint<T: 'static>(
    mut c: Caller<'_, T>,
    ui: Object,
    header: Object,
    graphics: Object,
    model: Object,
    dragged: Object,
    clip: Object,
    ltr: i32,
    indices: Rooted<ArrayRef>,
    count: Option<Func>,
    hit: Option<Func>,
    rect: Option<Func>,
    column: Option<Func>,
    width: Option<Func>,
    draw: Option<Func>,
    distance: Option<Func>,
) -> Result<()> {
    let mut slots = [0; 4];
    for (i, slot) in slots.iter_mut().enumerate() {
        *slot = indices.get(&mut c, i as u32)?.unwrap_i32() as usize;
    }
    let mut visit = Visit {
        ui,
        header,
        graphics,
        model,
        dragged,
        slots,
        count: callback(count)?.typed(&c)?,
        hit: callback(hit)?.typed(&c)?,
        rect: callback(rect)?.typed(&c)?,
        column: callback(column)?.typed(&c)?,
        width: callback(width)?.typed(&c)?,
        draw: callback(draw)?.typed(&c)?,
        distance: callback(distance)?.typed(&c)?,
        c,
    };
    let clip = if clip.is_some() {
        Some(visit.rectangle(clip)?)
    } else {
        None
    };
    visit.paint(ltr != 0, clip, dragged.is_some())
}

struct Metrics<'a, T: 'static> {
    c: Caller<'a, T>,
    ui: Object,
    model: Object,
    baseline: bool,
    height: i32,
    count: TypedFunc<Object, i32>,
    column: TypedFunc<(Object, i32), Object>,
    width: TypedFunc<Object, i32>,
    renderer: TypedFunc<Object, Object>,
    measure: TypedFunc<(Object, i32, i32, i32), i32>,
    title: TypedFunc<(Object, Object), i32>,
}
impl<T: 'static> HeaderMetrics for Metrics<'_, T> {
    type Error = wasmtime::Error;
    fn count(&mut self) -> Result<i32> {
        self.count.call(&mut self.c, self.model)
    }
    fn width(&mut self, i: i32) -> Result<i32> {
        let mut scope = wasmtime::RootScope::new(&mut self.c);
        let col = self.column.call(&mut scope, (self.model, i))?;
        self.width.call(&mut scope, col)
    }
    fn default_renderer(&mut self, i: i32) -> Result<bool> {
        let mut scope = wasmtime::RootScope::new(&mut self.c);
        let col = self.column.call(&mut scope, (self.model, i))?;
        Ok(self.renderer.call(&mut scope, col)?.is_none())
    }
    fn measure(&mut self, i: i32) -> Result<i32> {
        self.measure.call(
            &mut self.c,
            (self.ui, i, i32::from(self.baseline), self.height),
        )
    }
    fn has_title(&mut self, i: i32) -> Result<bool> {
        let mut scope = wasmtime::RootScope::new(&mut self.c);
        let col = self.column.call(&mut scope, (self.model, i))?;
        Ok(self.title.call(&mut scope, (self.ui, col))? != 0)
    }
}
#[allow(clippy::too_many_arguments)]
pub(in super::super) fn size<T: 'static>(
    c: Caller<'_, T>,
    ui: Object,
    model: Object,
    baseline: i32,
    left: i32,
    right: i32,
    height: i32,
    count: Option<Func>,
    column: Option<Func>,
    width: Option<Func>,
    renderer: Option<Func>,
    measure: Option<Func>,
    title: Option<Func>,
) -> Result<(i32, i32)> {
    let mut metrics = Metrics {
        ui,
        model,
        baseline: baseline != 0,
        height,
        count: callback(count)?.typed(&c)?,
        column: callback(column)?.typed(&c)?,
        width: callback(width)?.typed(&c)?,
        renderer: callback(renderer)?.typed(&c)?,
        measure: callback(measure)?.typed(&c)?,
        title: callback(title)?.typed(&c)?,
        c,
    };
    if metrics.baseline {
        Ok((metrics.baseline()?, 0))
    } else {
        metrics.size(left, right)
    }
}
