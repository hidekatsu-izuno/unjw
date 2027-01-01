//! Forward JTable keyboard operations to the current selection models.
use super::super::object::RootedGcExt;
use super::*;
use unjw_swing::table_view::keys::{self, Command, Key, Navigation};
use wasmtime::{EqRef, Func, TypedFunc};
type Object = Option<Rooted<EqRef>>;
type Callback = Option<Func>;
fn required(f: Callback) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing table key callback"))
}
fn key(id: i32) -> Result<Key> {
    keys::key(id).ok_or_else(|| wasmtime::Error::msg("unknown table key command"))
}
pub(super) fn accept(
    id: i32,
    file_list: i32,
    editing: i32,
    selected: i32,
    rows: i32,
    cols: i32,
    header: i32,
) -> i32 {
    keys::accept(id, file_list, editing, selected, rows, cols, header)
}
#[allow(clippy::too_many_arguments)]
pub(super) fn page(
    vertical: i32,
    dir: i32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    vw: i32,
    vh: i32,
) -> (i32, i32) {
    keys::page(vertical, dir, x, y, w, h, vw, vh)
}

struct Move<'a, T: 'static> {
    c: Caller<'a, T>,
    table: Object,
    models: [Object; 2],
    count: [TypedFunc<Object, i32>; 2],
    lead: TypedFunc<Object, i32>,
    indices: TypedFunc<Object, Object>,
    mode: TypedFunc<Object, i32>,
    allowed: [TypedFunc<Object, i32>; 2],
    stop: TypedFunc<Object, i32>,
    change: TypedFunc<(Object, i32, i32, i32, i32), ()>,
    move_lead: TypedFunc<(Object, i32), ()>,
    preserve: TypedFunc<(Object, i32), ()>,
    page: TypedFunc<(Object, i32, i32, i32), i32>,
    scroll: TypedFunc<(Object, i32, i32), ()>,
}
impl<T: 'static> Navigation for Move<'_, T> {
    type Error = wasmtime::Error;
    fn count(&mut self, i: usize) -> Result<i32> {
        self.count[i].call(&mut self.c, self.table)
    }
    fn lead(&mut self, i: usize) -> Result<i32> {
        self.lead.call(&mut self.c, self.models[i])
    }
    fn page(&mut self, i: usize, dir: i32, lead: i32) -> Result<Option<i32>> {
        let target = self
            .page
            .call(&mut self.c, (self.table, i32::from(i == 0), dir, lead))?;
        Ok((target != i32::MIN).then_some(target))
    }
    fn stop(&mut self) -> Result<bool> {
        Ok(self.stop.call(&mut self.c, self.table)? != 0)
    }
    fn selection(&mut self, i: usize) -> Result<Option<Vec<i32>>> {
        if self.allowed[i].call(&mut self.c, self.table)? == 0 {
            return Ok(None);
        }
        let Some(array) = self.indices.call(&mut self.c, self.models[i])? else {
            return Ok(Some(vec![]));
        };
        let a = array.unwrap_rooted_array(&mut self.c)?;
        let count = self.count(i)?;
        let mut selected = vec![];
        for j in 0..a.len(&self.c)? {
            let idx = a.get(&mut self.c, j)?.unwrap_i32();
            if (0..count).contains(&idx) {
                selected.push(idx);
            }
        }
        Ok(Some(selected))
    }
    fn multiple(&mut self, i: usize) -> Result<bool> {
        Ok(self.mode.call(&mut self.c, self.models[i])? == 2)
    }
    fn change(&mut self, [r, k]: [i32; 2], extend: bool) -> Result<()> {
        self.change
            .call(&mut self.c, (self.table, r, k, 0, i32::from(extend)))
    }
    fn move_lead(&mut self, i: usize, v: i32) -> Result<()> {
        self.move_lead.call(&mut self.c, (self.models[i], v))
    }
    fn preserve(&mut self, i: usize, v: i32) -> Result<()> {
        self.preserve.call(&mut self.c, (self.models[i], v))
    }
    fn scroll(&mut self, [r, k]: [i32; 2]) -> Result<()> {
        self.scroll.call(&mut self.c, (self.table, r, k))
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn navigate<T: 'static>(
    c: Caller<'_, T>,
    id: i32,
    table: Object,
    rows: Object,
    cols: Object,
    row_count: Callback,
    col_count: Callback,
    lead: Callback,
    indices: Callback,
    mode: Callback,
    row_allowed: Callback,
    col_allowed: Callback,
    stop: Callback,
    change: Callback,
    move_lead: Callback,
    preserve: Callback,
    page: Callback,
    scroll: Callback,
) -> Result<()> {
    Move {
        table,
        models: [rows, cols],
        count: [
            required(row_count)?.typed(&c)?,
            required(col_count)?.typed(&c)?,
        ],
        lead: required(lead)?.typed(&c)?,
        indices: required(indices)?.typed(&c)?,
        mode: required(mode)?.typed(&c)?,
        allowed: [
            required(row_allowed)?.typed(&c)?,
            required(col_allowed)?.typed(&c)?,
        ],
        stop: required(stop)?.typed(&c)?,
        change: required(change)?.typed(&c)?,
        move_lead: required(move_lead)?.typed(&c)?,
        preserve: required(preserve)?.typed(&c)?,
        page: required(page)?.typed(&c)?,
        scroll: required(scroll)?.typed(&c)?,
        c,
    }
    .navigate(key(id)?)
}

struct Other<'a, T: 'static> {
    c: Caller<'a, T>,
    table: Object,
    event: Object,
    models: [Object; 2],
    lead: TypedFunc<Object, i32>,
    change: TypedFunc<(Object, i32, i32, i32, i32), ()>,
    selected: TypedFunc<(Object, i32, i32), i32>,
    anchor: TypedFunc<Object, i32>,
    set_anchor: TypedFunc<(Object, i32), ()>,
    adjust: TypedFunc<(Object, i32), ()>,
    all: TypedFunc<Object, ()>,
    clear: TypedFunc<Object, ()>,
    cancel: TypedFunc<Object, ()>,
    start: TypedFunc<(Object, Object, i32, i32), ()>,
    header: TypedFunc<Object, ()>,
}
impl<T: 'static> Command for Other<'_, T> {
    type Error = wasmtime::Error;
    fn lead(&mut self, i: usize) -> Result<i32> {
        self.lead.call(&mut self.c, self.models[i])
    }
    fn selected(&mut self, [r, k]: [i32; 2]) -> Result<bool> {
        Ok(self.selected.call(&mut self.c, (self.table, r, k))? != 0)
    }
    fn change(&mut self, [r, k]: [i32; 2], toggle: bool, extend: bool) -> Result<()> {
        self.change.call(
            &mut self.c,
            (self.table, r, k, i32::from(toggle), i32::from(extend)),
        )
    }
    fn anchor(&mut self, i: usize) -> Result<i32> {
        self.anchor.call(&mut self.c, self.models[i])
    }
    fn set_anchor(&mut self, i: usize, v: i32) -> Result<()> {
        self.set_anchor.call(&mut self.c, (self.models[i], v))
    }
    fn adjusting(&mut self, i: usize, b: bool) -> Result<()> {
        self.adjust
            .call(&mut self.c, (self.models[i], i32::from(b)))
    }
    fn all(&mut self) -> Result<()> {
        self.all.call(&mut self.c, self.table)
    }
    fn clear(&mut self) -> Result<()> {
        self.clear.call(&mut self.c, self.table)
    }
    fn cancel(&mut self) -> Result<()> {
        self.cancel.call(&mut self.c, self.table)
    }
    fn start(&mut self, [r, k]: [i32; 2]) -> Result<()> {
        self.start.call(&mut self.c, (self.table, self.event, r, k))
    }
    fn header(&mut self) -> Result<()> {
        self.header.call(&mut self.c, self.table)
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn command<T: 'static>(
    c: Caller<'_, T>,
    id: i32,
    table: Object,
    event: Object,
    rows: Object,
    cols: Object,
    lead: Callback,
    change: Callback,
    selected: Callback,
    anchor: Callback,
    set_anchor: Callback,
    adjust: Callback,
    all: Callback,
    clear: Callback,
    cancel: Callback,
    start: Callback,
    header: Callback,
) -> Result<()> {
    Other {
        table,
        event,
        models: [rows, cols],
        lead: required(lead)?.typed(&c)?,
        change: required(change)?.typed(&c)?,
        selected: required(selected)?.typed(&c)?,
        anchor: required(anchor)?.typed(&c)?,
        set_anchor: required(set_anchor)?.typed(&c)?,
        adjust: required(adjust)?.typed(&c)?,
        all: required(all)?.typed(&c)?,
        clear: required(clear)?.typed(&c)?,
        cancel: required(cancel)?.typed(&c)?,
        start: required(start)?.typed(&c)?,
        header: required(header)?.typed(&c)?,
        c,
    }
    .command(key(id)?)
}
