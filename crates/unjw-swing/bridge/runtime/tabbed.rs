//! The pane owns the page array, visible child and property names. No guest
//! references are retained by Rust after a callback returns.
use super::super::object::RootedGcExt;
use super::*;
use unjw_swing::choice::tabs::{Field, Operation, TabRuntime};
use wasmtime::{EqRef, Func, TypedFunc};
mod measured;
type Node = Rooted<EqRef>;
type Object = Option<Node>;
type Array = Rooted<ArrayRef>;

fn value(o: Object) -> Val {
    Val::AnyRef(o.map(|n| n.to_anyref().into()))
}
fn element<T: 'static>(c: &mut Caller<'_, T>, a: Array, i: u32) -> Result<Object> {
    match a.get(&mut *c, i)?.anyref().flatten() {
        Some(v) => v.rooted_eqref(c),
        None => Ok(None),
    }
}
fn required(o: Object) -> Result<Node> {
    o.ok_or_else(|| wasmtime::Error::msg("missing tab record"))
}
struct Tabs<'a, T: 'static> {
    c: Caller<'a, T>,
    pane: Object,
    state: Array,
    pre: ArrayRefPre,
    equals: TypedFunc<(Object, Object), i32>,
    attach: TypedFunc<(Object, Object), ()>,
    detach: TypedFunc<(Object, Object), i32>,
    selected: TypedFunc<Object, i32>,
    select: TypedFunc<(Object, i32), ()>,
    changed: TypedFunc<Object, ()>,
    show: TypedFunc<(Object, i32), ()>,
    property: TypedFunc<(Object, Object, i32, i32), ()>,
    refresh: TypedFunc<Object, ()>,
}

impl<T: 'static> Tabs<'_, T> {
    fn pages(&mut self) -> Result<Array> {
        required(element(&mut self.c, self.state, 0)?)?
            .to_anyref()
            .unwrap_rooted_array(&mut self.c)
    }
    fn page(&mut self, index: i32) -> Result<Array> {
        let pages = self.pages()?;
        required(element(&mut self.c, pages, index as u32)?)?
            .to_anyref()
            .unwrap_rooted_array(&mut self.c)
    }
    fn splice(&mut self, index: i32, new: Object) -> Result<()> {
        let pages = self.pages()?;
        let count = pages.len(&self.c)?;
        if index < 0 || index as u32 > count || new.is_none() && index as u32 == count {
            wasmtime::bail!("tab index changed during model callback");
        }
        let mut records = Vec::with_capacity(count as usize + 1);
        for i in 0..count {
            records.push(value(element(&mut self.c, pages, i)?));
        }
        if new.is_some() {
            records.insert(index as usize, value(new));
        } else {
            records.remove(index as usize);
        }
        let updated = ArrayRef::new_fixed(&mut self.c, &self.pre, &records)?;
        self.state
            .set(&mut self.c, 0, value(Some(updated.to_eqref())))
    }
}

impl<T: 'static> TabRuntime for Tabs<'_, T> {
    type Object = Node;
    type Error = wasmtime::Error;
    fn count(&mut self) -> Result<i32> {
        Ok(self.pages()?.len(&self.c)? as i32)
    }
    fn get(&mut self, index: i32, field: Field) -> Result<Object> {
        let page = self.page(index)?;
        element(&mut self.c, page, field as u32)
    }
    fn put(&mut self, index: i32, field: Field, item: Object) -> Result<()> {
        let page = self.page(index)?;
        page.set(&mut self.c, field as u32, value(item))
    }
    fn same(&self, a: Object, b: Object) -> Result<bool> {
        match (a, b) {
            (Some(a), Some(b)) => Rooted::ref_eq(&self.c, &a, &b),
            (None, None) => Ok(true),
            _ => Ok(false),
        }
    }
    fn equals(&mut self, left: Node, right: Object) -> Result<bool> {
        Ok(self.equals.call(&mut self.c, (Some(left), right))? != 0)
    }
    fn insert_page(&mut self, index: i32, page: Node) -> Result<()> {
        self.splice(index, Some(page))
    }
    fn remove_page(&mut self, index: i32) -> Result<()> {
        self.splice(index, None)
    }
    fn attach(&mut self, c: Node) -> Result<()> {
        self.attach.call(&mut self.c, (self.pane, Some(c)))
    }
    fn detach(&mut self, c: Node) -> Result<bool> {
        Ok(self.detach.call(&mut self.c, (self.pane, Some(c)))? != 0)
    }
    fn selected(&mut self) -> Result<i32> {
        self.selected.call(&mut self.c, self.pane)
    }
    fn select(&mut self, i: i32) -> Result<()> {
        self.select.call(&mut self.c, (self.pane, i))
    }
    fn changed(&mut self) -> Result<()> {
        self.changed.call(&mut self.c, self.pane)
    }
    fn visible(&mut self) -> Result<Object> {
        element(&mut self.c, self.state, 1)
    }
    fn remember(&mut self, c: Object) -> Result<()> {
        self.state.set(&mut self.c, 1, value(c))
    }
    fn show(&mut self, c: Node, visible: bool) -> Result<()> {
        self.show.call(&mut self.c, (Some(c), i32::from(visible)))
    }
    fn property(&mut self, key: &'static str, index: i32) -> Result<()> {
        let slot = match key {
            "indexForNullComponent" => 2,
            "indexForRemovedNullComponent" => 3,
            "indexForTabComponent" => 4,
            _ => wasmtime::bail!("unknown tab property"),
        };
        let name = element(&mut self.c, self.state, slot)?;
        self.property
            .call(&mut self.c, (self.pane, name, -1, index))
    }
    fn refresh(&mut self) -> Result<()> {
        self.refresh.call(&mut self.c, self.pane)
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn edit<T: 'static>(
    mut c: Caller<'_, T>,
    pane: Object,
    state: Array,
    op: i32,
    index: i32,
    arg: Object,
    component: Object,
    equals: Option<Func>,
    attach: Option<Func>,
    detach: Option<Func>,
    selected: Option<Func>,
    select: Option<Func>,
    changed: Option<Func>,
    show: Option<Func>,
    property: Option<Func>,
    refresh: Option<Func>,
) -> Result<i32> {
    let cb = |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing tab callback"));
    let ty = state.ty(&c)?;
    let mut t = Tabs {
        pane,
        state,
        pre: ArrayRefPre::new(&mut c, ty),
        equals: cb(equals)?.typed(&c)?,
        attach: cb(attach)?.typed(&c)?,
        detach: cb(detach)?.typed(&c)?,
        selected: cb(selected)?.typed(&c)?,
        select: cb(select)?.typed(&c)?,
        changed: cb(changed)?.typed(&c)?,
        show: cb(show)?.typed(&c)?,
        property: cb(property)?.typed(&c)?,
        refresh: cb(refresh)?.typed(&c)?,
        c,
    };
    let Some(&op) = Operation::ALL.get(op as usize) else {
        wasmtime::bail!("invalid tab operation")
    };
    use unjw_swing::choice::tabs::{EditResult::*, edit};
    match edit(&mut t, op, index, arg, component)? {
        Done => Ok(0),
        Found(i) => Ok(i),
        InvalidIndex => Ok(-2),
        HeaderIsContent => Ok(-3),
        MissingPage => wasmtime::bail!("missing tab record"),
        InvalidField => wasmtime::bail!("unknown tab field"),
    }
}

pub(super) fn accessible_value<T: 'static>(
    mut c: Caller<'_, T>,
    pane: Object,
    index: i32,
    selected: i32,
    value: i32,
    select: Option<Func>,
) -> Result<i32> {
    let select = select
        .ok_or_else(|| wasmtime::Error::msg("missing tab selection callback"))?
        .typed::<(Object, i32), ()>(&c)?;
    unjw_swing::choice::tabs::set_accessible_value(index, selected, value, |next| {
        select.call(&mut c, (pane, next))
    })
    .map(i32::from)
}

pub(super) fn mnemonic<T: 'static>(mut c: Caller<'_, T>, text: Array, key: i32) -> Result<i32> {
    let units = super::super::http::units(&mut c, &text)?;
    Ok(
        unjw_swing::utilities::SwingUtilities::mnemonic_in_units(units, key)
            .map_or(-1, |i| i as i32),
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn layout<T: 'static>(
    mut c: Caller<'_, T>,
    pane: Object,
    metrics: Object,
    data: Array,
    read_title: Option<Func>,
    read_icon: Option<Func>,
    read_header: Option<Func>,
    read_child: Option<Func>,
    text_width: Option<Func>,
    icon_width: Option<Func>,
    icon_height: Option<Func>,
    preferred: Option<Func>,
    minimum: Option<Func>,
    place: Option<Func>,
) -> Result<(i32, i32, i32, i32)> {
    use super::super::object::Payload;
    use unjw_swing::{
        border::Insets,
        choice::{
            Placement,
            tabs::layout::{TabLayout, TabMeasure},
        },
        panes::Dimension,
    };
    let callback =
        |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing tab layout callback"));
    let at = |f| callback(f)?.typed::<(Object, i32), Object>(&c);
    let title = at(read_title)?;
    let icon = at(read_icon)?;
    let header = at(read_header)?;
    let child = at(read_child)?;
    let width = callback(text_width)?.typed::<(Object, Object), i32>(&c)?;
    let iw = callback(icon_width)?.typed::<Object, i32>(&c)?;
    let ih = callback(icon_height)?.typed::<Object, i32>(&c)?;
    let pref = callback(preferred)?.typed::<Object, Object>(&c)?;
    let min = callback(minimum)?.typed::<Object, Object>(&c)?;
    let place = callback(place)?.typed::<(Object, i32, i32, i32, i32), ()>(&c)?;
    let mut info = [0; 18];
    for (i, x) in info.iter_mut().enumerate() {
        *x = data.get(&mut c, i as u32)?.unwrap_i32();
    }
    let [
        op,
        x,
        y,
        theme,
        placement,
        scroll,
        rtl,
        selected,
        w,
        h,
        top,
        left,
        bottom,
        right,
        font_height,
        count,
        dw,
        dh,
    ] = info;
    let layout = TabLayout {
        metal: theme == 1,
        nimbus: theme == 2,
        placement: match placement {
            2 => Placement::Left,
            3 => Placement::Bottom,
            4 => Placement::Right,
            _ => Placement::Top,
        },
        scroll: scroll != 0,
        rtl: rtl != 0,
        selected,
        font_height,
        size: Dimension::new(w, h),
        border: Insets {
            top,
            left,
            bottom,
            right,
        },
    };
    let measure = |c: &mut Caller<'_, T>, d: Object| -> Result<Dimension> {
        let Some(n) = d else {
            return Ok(Dimension::default());
        };
        let obj = n.unwrap_rooted_struct(&mut *c)?;
        Ok(Dimension::new(
            obj.payload_field(&mut *c, dw as usize)?.unwrap_i32(),
            obj.payload_field(c, dh as usize)?.unwrap_i32(),
        ))
    };
    // Archives built before UI delegate sizing passed only the header.
    let measured = if data.len(&c)? == 33 + (count as u32) * (if op <= 3 { 5 } else { 1 }) {
        Some(measured::read(&mut c, data, count)?)
    } else {
        None
    };
    let mut tabs = Vec::new();
    for i in 0..count {
        let mut tab = TabMeasure::default();
        if measured.is_none() {
            if let Some(v) = header.call(&mut c, (pane, i))? {
                let size = pref.call(&mut c, Some(v))?;
                tab.header = Some(measure(&mut c, size)?);
            } else {
                if let Some(s) = title.call(&mut c, (pane, i))? {
                    tab.title_width = width.call(&mut c, (metrics, Some(s)))?;
                }
                if let Some(v) = icon.call(&mut c, (pane, i))? {
                    tab.icon = Some(Dimension::new(
                        iw.call(&mut c, Some(v))?,
                        ih.call(&mut c, Some(v))?,
                    ));
                }
            }
        }
        if matches!(op, 4 | 5)
            && let Some(v) = child.call(&mut c, (pane, i))?
        {
            let size = (if op == 4 { &pref } else { &min }).call(&mut c, Some(v))?;
            tab.content = measure(&mut c, size)?;
        }
        tabs.push(tab);
    }
    let (bounds, starts, max) = layout.calculate_measured(&tabs, op == 5, measured.as_ref());
    if op <= 3 {
        let selected_run = starts
            .iter()
            .enumerate()
            .filter(|(_, s)| **s <= selected)
            .max_by_key(|(_, s)| **s)
            .map_or(-1, |(i, _)| i as i32);
        let mut pos = 18;
        let mut write = |v| -> Result<()> {
            data.set(&mut c, pos, Val::I32(v))?;
            pos += 1;
            Ok(())
        };
        for v in [bounds.runs as i32, max.width, max.height, selected_run] {
            write(v)?;
        }
        for (i, r) in bounds.tabs.iter().enumerate() {
            for v in [
                starts.get(i).copied().unwrap_or(0),
                r.x,
                r.y,
                r.width,
                r.height,
            ] {
                write(v)?;
            }
        }
    }
    match op {
        0 => Ok((bounds.runs as i32, 0, 0, 0)),
        1 => Ok((bounds.index_at(x, y), 0, 0, 0)),
        2 => {
            let r = bounds.tabs.get(x as usize).copied().unwrap_or_default();
            Ok((r.x, r.y, r.width, r.height))
        }
        3 => {
            let r = bounds.content;
            for i in 0..count {
                if let Some(v) = child.call(&mut c, (pane, i))? {
                    place.call(&mut c, (Some(v), r.x, r.y, r.width, r.height))?;
                }
            }
            Ok((0, 0, 0, 0))
        }
        _ => Ok((bounds.preferred.width, bounds.preferred.height, 0, 0)),
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn tooltip<T: 'static>(
    mut c: Caller<'_, T>,
    pane: Object,
    ui: Object,
    event: Object,
    state: Array,
    hit: Option<Func>,
    x: Option<Func>,
    y: Option<Func>,
    fallback: Option<Func>,
) -> Result<Object> {
    let cb = |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing tooltip callback"));
    let index = if ui.is_some() {
        let x = cb(x)?.typed::<Object, i32>(&c)?.call(&mut c, event)?;
        let y = cb(y)?.typed::<Object, i32>(&c)?.call(&mut c, event)?;
        Some(
            cb(hit)?
                .typed::<(Object, Object, i32, i32), i32>(&c)?
                .call(&mut c, (ui, pane, x, y))?,
        )
    } else {
        None
    };
    unjw_swing::choice::tabs::tool_tip(
        &mut c,
        index,
        |c, i| {
            let pages = required(element(c, state, 0)?)?
                .to_anyref()
                .unwrap_rooted_array(&mut *c)?;
            let page = required(element(c, pages, i as u32)?)?
                .to_anyref()
                .unwrap_rooted_array(&mut *c)?;
            element(c, page, Field::ToolTipText as u32)
        },
        |c| cb(fallback)?.typed::<Object, Object>(&*c)?.call(c, pane),
    )
}
