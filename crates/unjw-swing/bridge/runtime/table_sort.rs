//! Sorter callbacks can reenter JTable while the model notification is still
//! in flight. Keep the guard on that table and restore it on every exit.
use super::super::object::{Payload, RootedGcExt};
use super::*;
use unjw_swing::table_view::{
    selection::{Rows, rows_changed},
    sorting::Selection,
};
use wasmtime::{EqRef, Func};
type Object = Option<Rooted<EqRef>>;
type Ints = Rooted<ArrayRef>;
macro_rules! typed {
    ($c:expr,$fn:expr,$arg:ty,$res:ty) => {
        $fn.ok_or_else(|| wasmtime::Error::msg("missing sorter callback"))?
            .typed::<$arg, $res>(&$c)?
    };
}
fn ints<T: 'static>(c: &mut Caller<'_, T>, a: &Ints) -> Result<Vec<i32>> {
    (0..a.len(&*c)?)
        .map(|i| Ok(a.get(&mut *c, i)?.unwrap_i32()))
        .collect()
}
fn make<T: 'static>(
    c: &mut Caller<'_, T>,
    a: &Ints,
    v: impl IntoIterator<Item = i32>,
) -> Result<Object> {
    let ty = a.ty(&*c)?;
    let pre = ArrayRefPre::new(&mut *c, ty);
    let data = v.into_iter().map(Val::I32).collect::<Vec<_>>();
    Ok(Some(ArrayRef::new_fixed(&mut *c, &pre, &data)?.to_eqref()))
}
fn pack<T: 'static>(c: &mut Caller<'_, T>, a: &Ints, v: Selection) -> Result<Object> {
    make(c, a, [v.anchor, v.lead].into_iter().chain(v.rows))
}
#[allow(clippy::too_many_arguments)]
pub(super) fn remap<T: 'static>(
    mut c: Caller<'_, T>,
    table: Object,
    event: Object,
    change: Object,
    sorter: Object,
    current: Ints,
    saved: Object,
    anchor: i32,
    lead: i32,
    update: i32,
    filtered: i32,
    sync: i32,
    prev_count: Option<Func>,
    previous: Option<Func>,
    model: Option<Func>,
    view: Option<Func>,
    notify: Option<Func>,
    restore: Option<Func>,
) -> Result<Object> {
    let object = table
        .ok_or_else(|| wasmtime::Error::msg("missing table"))?
        .unwrap_rooted_struct(&mut c)?;
    let old = object.payload_field(&mut c, sync as usize)?;
    object.set_payload_field(&mut c, sync as usize, Val::I32(1))?;
    let result = (|| {
        // A filtered table retains the model selection until a user edit.
        // Disabling future snapshots does not discard this existing one.
        let retain = saved.is_some() || filtered != 0;
        let mut selection = if let Some(saved) = saved {
            let array = saved.unwrap_rooted_array(&mut c)?;
            let values = ints(&mut c, &array)?;
            wasmtime::ensure!(values.len() >= 2, "invalid model selection");
            Some(Selection {
                anchor: values[0],
                lead: values[1],
                rows: values[2..].to_vec(),
            })
        } else if update == 0 {
            None
        } else {
            let current = Selection {
                anchor,
                lead,
                rows: ints(&mut c, &current)?,
            };
            if event.is_some() {
                let n = typed!(c, prev_count, Object, i32).call(&mut c, event)?;
                let previous = typed!(c, previous, (Object, i32), i32);
                Some(if n == 0 {
                    current
                } else {
                    current.map(|i| previous.call(&mut c, (event, i)))?
                })
            } else {
                let model = typed!(c, model, (Object, i32), i32);
                Some(current.map(|i| model.call(&mut c, (sorter, i)))?)
            }
        };
        if change.is_some() {
            let data = typed!(c, notify, (Object, Object), Object).call(&mut c, (table, change))?;
            if let (Some(data), Some(selected)) = (data, selection.as_ref()) {
                let a = data.unwrap_rooted_array(&mut c)?;
                let info = ints(&mut c, &a)?;
                let [first, last, kind] = info[..] else {
                    wasmtime::bail!("invalid model change")
                };
                let effect = rows_changed(first, last, kind, 0);
                selection = Some(selected.adjust(&effect));
            }
        }
        if let Some(selected) = selection {
            let view = typed!(c, view, (Object, i32), i32);
            let visible = selected.map(|i| view.call(&mut c, (sorter, i)))?;
            let rows = pack(&mut c, &current, visible)?;
            typed!(c, restore, (Object, Object), ()).call(&mut c, (table, rows))?;
            if retain {
                pack(&mut c, &current, selected)
            } else {
                Ok(None)
            }
        } else {
            Ok(None)
        }
    })();
    object.set_payload_field(&mut c, sync as usize, old)?;
    result
}
#[allow(clippy::too_many_arguments)]
pub(super) fn restore<T: 'static>(
    mut c: Caller<'_, T>,
    model: Object,
    indices: Ints,
    adjust: Option<Func>,
    clear: Option<Func>,
    add: Option<Func>,
    remove: Option<Func>,
    anchor: Option<Func>,
    lead: Option<Func>,
    selected: Option<Func>,
) -> Result<()> {
    let values = ints(&mut c, &indices)?;
    let [a, b, ref rows @ ..] = values[..] else {
        wasmtime::bail!("invalid sorted selection")
    };
    let adjust = typed!(c, adjust, (Object, i32), ());
    let add = typed!(c, add, (Object, i32, i32), ());
    let anchor = typed!(c, anchor, (Object, i32), ());
    adjust.call(&mut c, (model, 1))?;
    let result = (|| -> Result<()> {
        typed!(c, clear, Object, ()).call(&mut c, model)?;
        for &i in rows {
            add.call(&mut c, (model, i, i))?;
        }
        if b < 0 {
            anchor.call(&mut c, (model, -1))?;
            typed!(c, lead, (Object, i32), ()).call(&mut c, (model, -1))?;
        } else {
            if typed!(c, selected, (Object, i32), i32).call(&mut c, (model, b))? != 0 {
                add.call(&mut c, (model, b, b))?;
            } else {
                typed!(c, remove, (Object, i32, i32), ()).call(&mut c, (model, b, b))?;
            }
            anchor.call(&mut c, (model, if a < 0 { b } else { a }))?;
        }
        Ok(())
    })();
    adjust.call(&mut c, (model, 0))?;
    result
}
#[allow(clippy::too_many_arguments)]
pub(super) fn notify<T: 'static>(
    mut c: Caller<'_, T>,
    sorter: Object,
    template: Ints,
    first: i32,
    last: i32,
    kind: i32,
    col: i32,
    structure: Option<Func>,
    all: Option<Func>,
    insert: Option<Func>,
    delete: Option<Func>,
    update: Option<Func>,
    cell: Option<Func>,
) -> Result<Object> {
    match rows_changed(first, last, kind, 0) {
        Rows::Structure => typed!(c, structure, Object, ()).call(&mut c, sorter)?,
        Rows::All => typed!(c, all, Object, ()).call(&mut c, sorter)?,
        Rows::Insert(..) => {
            typed!(c, insert, (Object, i32, i32), ()).call(&mut c, (sorter, first, last))?
        }
        Rows::Delete(..) => {
            typed!(c, delete, (Object, i32, i32), ()).call(&mut c, (sorter, first, last))?
        }
        Rows::Update if col < 0 => {
            typed!(c, update, (Object, i32, i32), ()).call(&mut c, (sorter, first, last))?
        }
        Rows::Update => {
            typed!(c, cell, (Object, i32, i32, i32), ()).call(&mut c, (sorter, first, last, col))?
        }
    }
    make(&mut c, &template, [first, last, kind])
}
