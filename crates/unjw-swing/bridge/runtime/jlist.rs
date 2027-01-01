use super::*;
use unjw_swing::choice::runtime::ListRuntime;
use wasmtime::{EqRef, Func, TypedFunc};
type Node = Rooted<EqRef>;
type Object = Option<Node>;
fn callback(f: Option<Func>) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing list model callback"))
}
struct Model<'a, T: 'static> {
    c: Caller<'a, T>,
    model: Object,
    selection: Object,
    items: Object,
    at: TypedFunc<(Object, i32), Object>,
    equals: TypedFunc<(Object, Object), i32>,
    string: TypedFunc<Object, Object>,
    upper: TypedFunc<Object, Object>,
    prefix: TypedFunc<(Object, Object), i32>,
    select: TypedFunc<(Object, i32, i32), ()>,
    append: TypedFunc<(Object, Object), i32>,
}
impl<T: 'static> ListRuntime for Model<'_, T> {
    type Error = wasmtime::Error;
    type Object = Node;
    fn at(&mut self, index: i32) -> Result<Object> {
        self.at.call(&mut self.c, (self.model, index))
    }
    fn equals(&mut self, value: Node, item: Object) -> Result<bool> {
        Ok(self.equals.call(&mut self.c, (Some(value), item))? != 0)
    }
    fn starts_with(&mut self, value: Node, prefix: Node) -> Result<bool> {
        let s = self.string.call(&mut self.c, Some(value))?;
        if s.is_none() {
            return Ok(false);
        }
        let folded = self.upper.call(&mut self.c, s)?;
        Ok(self.prefix.call(&mut self.c, (folded, Some(prefix)))? != 0)
    }
    fn select(&mut self, index: i32) -> Result<()> {
        self.select
            .call(&mut self.c, (self.selection, index, index))
    }
    fn append(&mut self, item: Object) -> Result<()> {
        self.append.call(&mut self.c, (self.items, item))?;
        Ok(())
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn query<T: 'static>(
    c: Caller<'_, T>,
    op: i32,
    model: Object,
    selection: Object,
    items: Object,
    indices: Rooted<ArrayRef>,
    len: i32,
    start: i32,
    forward: i32,
    at: Option<Func>,
    equals: Option<Func>,
    string: Option<Func>,
    upper: Option<Func>,
    prefix: Option<Func>,
    select: Option<Func>,
    append: Option<Func>,
) -> Result<i32> {
    let mut m = Model {
        model,
        selection,
        items,
        at: callback(at)?.typed(&c)?,
        equals: callback(equals)?.typed(&c)?,
        string: callback(string)?.typed(&c)?,
        upper: callback(upper)?.typed(&c)?,
        prefix: callback(prefix)?.typed(&c)?,
        select: callback(select)?.typed(&c)?,
        append: callback(append)?.typed(&c)?,
        c,
    };
    if op < 2 {
        let mut selected = vec![];
        for i in 0..indices.len(&m.c)? {
            selected.push(indices.get(&mut m.c, i)?.unwrap_i32());
        }
        if op == 0 {
            m.select_indices(len, selected)?;
        } else {
            m.collect_selected(len, selected)?;
        }
        return Ok(0);
    }
    let Some(value) = items else { return Ok(-1) };
    if op == 2 {
        return m.find_value(len, value);
    }
    let prefix = m
        .upper
        .call(&mut m.c, Some(value))?
        .ok_or_else(|| wasmtime::Error::msg("null prefix"))?;
    m.next_match(len, prefix, start, forward != 0)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn geometry<T: 'static>(
    mut c: Caller<'_, T>,
    data: Rooted<ArrayRef>,
    list: Object,
    model: Object,
    renderer: Object,
    get: Option<Func>,
    render: Option<Func>,
    measure: Option<Func>,
) -> Result<(i32, i32, i32, i32)> {
    use super::super::object::{Payload, RootedGcExt};
    use unjw_swing::{
        Rectangle,
        border::{EmptyBorder, Insets},
        choice::{JList, ListOrientation},
        controls::Orientation,
        panes::{Dimension, Point, Scrollable},
        plaf::basic::ListGeometry,
    };
    let mut v = [0; 24];
    for (i, item) in v.iter_mut().enumerate() {
        *item = data.get(&mut c, i as u32)?.unwrap_i32();
    }
    let [
        op,
        n,
        orientation,
        rows,
        fw,
        fh,
        width,
        height,
        rtl,
        top,
        left,
        bottom,
        right,
        w,
        h,
        x,
        y,
        rw,
        rh,
        axis,
        direction,
        ew,
        eh,
        font,
    ] = v;
    let n = n.max(0) as usize;
    let mut widget = JList::new(vec![(); n]);
    widget.component.bounds = Rectangle::new(0, 0, width, height);
    widget.component.border = Some(std::rc::Rc::new(EmptyBorder(Insets {
        top,
        left,
        bottom,
        right,
    })));
    widget.component.right_to_left = rtl != 0;
    widget.layout_orientation = match orientation {
        1 => ListOrientation::VerticalWrap,
        2 => ListOrientation::HorizontalWrap,
        _ => ListOrientation::Vertical,
    };
    widget.visible_row_count = rows.max(0) as usize;
    widget.fixed_cell_width = fw;
    widget.fixed_cell_height = fh;
    let mut sizes = vec![];
    if op <= 3 {
        // BasicListUI passes the cached heights instead of a cell renderer.
        if let Some(heights) = renderer {
            let heights = heights.to_anyref().unwrap_rooted_array(&mut c)?;
            for i in 0..heights.len(&c)?.min(n as u32) {
                sizes.push(Dimension::new(fw, heights.get(&mut c, i)?.unwrap_i32()));
            }
        }
    } else if renderer.is_some() && (fw < 0 || fh < 0) {
        let get = callback(get)?.typed::<(Object, i32), Object>(&c)?;
        let render =
            callback(render)?.typed::<(Object, Object, Object, i32, i32, i32), Object>(&c)?;
        let measure = callback(measure)?.typed::<Object, Object>(&c)?;
        for i in 0..n as i32 {
            let item = get.call(&mut c, (model, i))?;
            let component = render.call(&mut c, (renderer, list, item, i, 0, 0))?;
            let d = measure
                .call(&mut c, component)?
                .ok_or_else(|| wasmtime::Error::msg("missing list renderer size"))?
                .unwrap_rooted_struct(&mut c)?;
            sizes.push(Dimension::new(
                d.payload_field(&mut c, w as usize)?.unwrap_i32(),
                d.payload_field(&mut c, h as usize)?.unwrap_i32(),
            ));
        }
    }
    let g = ListGeometry::new(widget, &sizes);
    // Reuse the request slot for the delegate's most recent layout.
    data.set(&mut c, 0, wasmtime::Val::I32(g.column_count()))?;
    let view = g.viewport(Dimension::new(ew, eh), (font > 0).then_some(font));
    let r = Rectangle::new(x, y, rw, rh);
    let axis = if axis == 1 {
        Orientation::Vertical
    } else {
        Orientation::Horizontal
    };
    let index = |i: Option<usize>| i.map_or(-1, |x| x as i32);
    let result = match op {
        0 | 4 => {
            let size = if op == 0 {
                g.preferred()
            } else {
                view.preferred_scrollable_viewport_size()
            };
            return Ok((size.width, size.height, 0, 0));
        }
        1 => index(g.index(Point { x, y })),
        2 | 3 => {
            if let Some(r) = g
                .bounds(x as usize, y as usize)
                .filter(|_| x >= 0 && y >= 0)
            {
                return Ok((r.x, r.y, r.width, r.height));
            }
            return Ok((0, 0, 0, -1));
        }
        5 => index(view.first_visible_index(r)),
        6 => index(view.last_visible_index(r)),
        7 => view.unit_increment(r, axis, direction),
        8 => view.block_increment(r, axis, direction),
        9 => i32::from(view.tracks_viewport_width()),
        10 => i32::from(view.tracks_viewport_height()),
        _ => unreachable!(),
    };
    Ok((result, 0, 0, 0))
}
