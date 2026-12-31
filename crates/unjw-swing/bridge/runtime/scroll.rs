use super::super::object::{Payload, RootedGcExt};
use super::*;
use unjw_swing::{
    Rectangle,
    border::Insets,
    panes::{
        Dimension, ScrollBarPolicy,
        scroll::{Measures, Part},
    },
};
use wasmtime::{EqRef, Func};
type Object = Option<Rooted<EqRef>>;
fn callback(f: Option<Func>) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing scroll pane callback"))
}

pub(super) fn part<T: 'static>(
    mut c: Caller<'_, T>,
    name: Rooted<ArrayRef>,
    ltr: i32,
) -> Result<i32> {
    let key = String::from_utf16_lossy(&super::super::http::units(&mut c, &name)?);
    Ok(Part::resolve(&key, (ltr >= 0).then_some(ltr != 0)).map_or(-1, |part| part as i32))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn layout<T: 'static>(
    mut c: Caller<'_, T>,
    op: i32,
    info: Rooted<ArrayRef>,
    children: Rooted<ArrayRef>,
    view: Object,
    scrollable: i32,
    measure: Option<Func>,
    pref: Option<Func>,
    visible: Option<Func>,
    set_visible: Option<Func>,
    bounds: Option<Func>,
    track_x: Option<Func>,
    track_y: Option<Func>,
) -> Result<(i32, i32, i32, i32)> {
    use Part::*;
    let measure = callback(measure)?.typed::<Object, Object>(&c)?;
    let pref = callback(pref)?.typed::<Object, Object>(&c)?;
    let visible = callback(visible)?.typed::<Object, i32>(&c)?;
    let set_visible = callback(set_visible)?.typed::<(Object, i32), ()>(&c)?;
    let bounds = callback(bounds)?.typed::<(Object, i32, i32, i32, i32), ()>(&c)?;
    let track_x = callback(track_x)?.typed::<Object, i32>(&c)?;
    let track_y = callback(track_y)?.typed::<Object, i32>(&c)?;
    let mut data = [0; 15];
    for (i, n) in data.iter_mut().enumerate() {
        *n = info.get(&mut c, i as u32)?.unwrap_i32();
    }
    let inset = |i: usize| Insets {
        left: data[i],
        top: data[i + 1],
        right: data[i + 2],
        bottom: data[i + 3],
    };
    let outer = inset(2);
    let area = Rectangle::new(
        outer.left,
        outer.top,
        data[0].wrapping_sub(outer.left).wrapping_sub(outer.right),
        data[1].wrapping_sub(outer.top).wrapping_sub(outer.bottom),
    );
    let ltr = data[12] != 0;
    let dimensions = |c: &mut Caller<'_, T>, v: Object| -> Result<Dimension> {
        let Some(size) = v else {
            return Ok(Dimension::default());
        };
        let d = size.unwrap_rooted_struct(&mut *c)?;
        Ok(Dimension::new(
            d.payload_field(&mut *c, data[13] as usize)?.unwrap_i32(),
            d.payload_field(c, data[14] as usize)?.unwrap_i32(),
        ))
    };
    let mut nodes = [None; 9];
    for (i, node) in nodes.iter_mut().enumerate() {
        if let Some(v) = children.get(&mut c, i as u32)?.anyref().flatten() {
            *node = v.rooted_eqref(&mut c)?;
        }
    }
    let child = |part: Part| nodes[part as usize];
    let mut m = Measures {
        border: inset(6),
        vertical_policy: ScrollBarPolicy::from_code(data[10], true).unwrap_or_default(),
        horizontal_policy: ScrollBarPolicy::from_code(data[11], false).unwrap_or_default(),
        ..Default::default()
    };
    let mut size = |part, check| -> Result<Option<Dimension>> {
        let object = child(part);
        if object.is_none() || (check && visible.call(&mut c, object)? == 0) {
            return Ok(None);
        }
        let d = measure.call(&mut c, object)?;
        Ok(Some(dimensions(&mut c, d)?))
    };
    if op < 2 {
        m.viewport = size(Viewport, false)?.unwrap_or_default();
    }
    m.row = size(Row, true)?;
    m.column = size(Column, true)?;
    m.vertical = size(Vertical, op == 3)?;
    m.horizontal = size(Horizontal, op == 3)?;
    if op == 3 {
        let r = m.border_bounds(area, ltr);
        return Ok((r.x, r.y, r.width, r.height));
    }
    if op != 0 && view.is_some() {
        let d = pref.call(&mut c, view)?;
        m.view = dimensions(&mut c, d)?;
        if scrollable != 0 {
            m.tracks_x = track_x.call(&mut c, view)? != 0;
            m.tracks_y = track_y.call(&mut c, view)? != 0;
        }
    }
    if op < 2 {
        let d = m.size(outer, op == 0);
        return Ok((0, 0, d.width, d.height));
    }
    let set = |c: &mut Caller<'_, T>, part, r: Rectangle| -> Result<()> {
        if let Some(n) = child(part) {
            bounds.call(c, (Some(n), r.x, r.y, r.width, r.height))?;
        }
        Ok(())
    };
    let mut layout = m.place(area, ltr);
    set(&mut c, Viewport, layout.viewport)?;
    if scrollable != 0 {
        m.tracks_x = track_x.call(&mut c, view)? != 0;
        m.tracks_y = track_y.call(&mut c, view)? != 0;
        let adjusted = m.place(area, ltr);
        if layout.viewport != adjusted.viewport {
            set(&mut c, Viewport, adjusted.viewport)?;
        }
        layout = adjusted;
    }
    for (part, r) in [
        (Row, layout.row_header),
        (Column, layout.column_header),
        (Vertical, layout.vertical),
        (Horizontal, layout.horizontal),
    ] {
        if matches!(part, Vertical | Horizontal) && child(part).is_some() {
            set_visible.call(&mut c, (child(part), i32::from(r.is_some())))?;
        }
        if let Some(r) = r {
            set(&mut c, part, r)?;
        }
    }
    for (part, r) in [
        (LowerLeft, layout.lower_left),
        (LowerRight, layout.lower_right),
        (UpperLeft, layout.upper_left),
        (UpperRight, layout.upper_right),
    ] {
        set(&mut c, part, r)?;
    }
    Ok((0, 0, 0, 0))
}

use unjw_swing::panes::{
    Point,
    scroll::{ScrollRuntime, ScrollSync},
};
use wasmtime::TypedFunc;
type Getter = TypedFunc<Object, Object>;
struct SyncHost<'a, T: 'static> {
    c: Caller<'a, T>,
    parts: [Object; 5],
    slots: [usize; 4],
    data: Rooted<ArrayRef>,
    ltr: bool,
    position: Getter,
    move_view: TypedFunc<(Object, Object), ()>,
    extent: Getter,
    size: Getter,
    value: TypedFunc<Object, i32>,
    range: TypedFunc<(Object, i32, i32, i32, i32), ()>,
}
impl<T: 'static> SyncHost<'_, T> {
    fn dimensions(&mut self, size: bool) -> Result<Dimension> {
        let f = if size { &self.size } else { &self.extent };
        let d = f
            .call(&mut self.c, self.parts[0])?
            .ok_or_else(|| wasmtime::Error::msg("missing viewport dimension"))?
            .unwrap_rooted_struct(&mut self.c)?;
        Ok(Dimension::new(
            d.payload_field(&mut self.c, self.slots[2])?.unwrap_i32(),
            d.payload_field(&mut self.c, self.slots[3])?.unwrap_i32(),
        ))
    }
}
impl<T: 'static> ScrollRuntime for SyncHost<'_, T> {
    type Error = wasmtime::Error;
    fn ltr(&self) -> bool {
        self.ltr
    }
    fn state(&mut self) -> Result<ScrollSync> {
        Ok(ScrollSync {
            old_extent: self.data.get(&mut self.c, 0)?.unwrap_i32(),
            value_set: self.data.get(&mut self.c, 1)?.unwrap_i32() != 0,
        })
    }
    fn save(&mut self, s: ScrollSync) -> Result<()> {
        self.data.set(&mut self.c, 0, Val::I32(s.old_extent))?;
        self.data
            .set(&mut self.c, 1, Val::I32(i32::from(s.value_set)))
    }
    fn position(&mut self) -> Result<Point> {
        let p = self
            .position
            .call(&mut self.c, self.parts[0])?
            .ok_or_else(|| wasmtime::Error::msg("missing view position"))?
            .unwrap_rooted_struct(&mut self.c)?;
        Ok(Point {
            x: p.payload_field(&mut self.c, self.slots[0])?.unwrap_i32(),
            y: p.payload_field(&mut self.c, self.slots[1])?.unwrap_i32(),
        })
    }
    fn move_view(&mut self, part: Part, p: Point) -> Result<()> {
        let Some(view) = self.parts[part as usize] else {
            return Ok(());
        };
        let pos = self
            .position
            .call(&mut self.c, Some(view))?
            .ok_or_else(|| wasmtime::Error::msg("missing view position"))?;
        let d = pos.unwrap_rooted_struct(&mut self.c)?;
        d.set_payload_field(&mut self.c, self.slots[0], Val::I32(p.x))?;
        d.set_payload_field(&mut self.c, self.slots[1], Val::I32(p.y))?;
        self.move_view.call(&mut self.c, (Some(view), Some(pos)))
    }
    fn extent(&mut self) -> Result<Dimension> {
        self.dimensions(false)
    }
    fn view_size(&mut self) -> Result<Dimension> {
        self.dimensions(true)
    }
    fn value(&mut self, part: Part) -> Result<i32> {
        let Some(bar) = self.parts[part as usize] else {
            return Ok(0);
        };
        self.value.call(&mut self.c, Some(bar))
    }
    fn range(&mut self, part: Part, n: i32, extent: i32, max: i32) -> Result<()> {
        let Some(bar) = self.parts[part as usize] else {
            return Ok(());
        };
        self.range.call(&mut self.c, (Some(bar), n, extent, 0, max))
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn sync<T: 'static>(
    mut c: Caller<'_, T>,
    children: Rooted<ArrayRef>,
    data: Rooted<ArrayRef>,
    source: Object,
    ltr: i32,
    position: Option<Func>,
    move_view: Option<Func>,
    size: Option<Func>,
    extent: Option<Func>,
    model: Option<Func>,
    value: Option<Func>,
    range: Option<Func>,
) -> Result<()> {
    let mut parts = [None; 5];
    for (i, v) in parts.iter_mut().enumerate() {
        if let Some(r) = children.get(&mut c, i as u32)?.anyref().flatten() {
            *v = r.rooted_eqref(&mut c)?;
        }
    }
    let Some(viewport) = parts[0] else {
        return Ok(());
    };
    let mut part = Part::Viewport;
    if let Some(source) = source
        && !Rooted::ref_eq(&c, &source, &viewport)?
    {
        let model = callback(model)?.typed::<Object, Object>(&c)?;
        for p in [Part::Horizontal, Part::Vertical] {
            if let Some(node) = parts[p as usize]
                && let Some(m) = model.call(&mut c, Some(node))?
                && Rooted::ref_eq(&c, &m, &source)?
            {
                part = p;
                break;
            }
        }
        if part == Part::Viewport {
            return Ok(());
        }
    }
    let mut slots = [0; 4];
    for (i, slot) in slots.iter_mut().enumerate() {
        *slot = data.get(&mut c, i as u32 + 2)?.unwrap_i32() as usize;
    }
    let mut host = SyncHost {
        position: callback(position)?.typed(&c)?,
        move_view: callback(move_view)?.typed(&c)?,
        size: callback(size)?.typed(&c)?,
        extent: callback(extent)?.typed(&c)?,
        value: callback(value)?.typed(&c)?,
        range: callback(range)?.typed(&c)?,
        c,
        parts,
        slots,
        data,
        ltr: ltr != 0,
    };
    host.changed(part)
}
