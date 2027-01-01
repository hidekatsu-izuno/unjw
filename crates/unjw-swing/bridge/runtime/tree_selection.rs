use super::super::object::RootedGcExt;
use super::*;
use unjw_swing::TreeSelectionEdit as Edit;
use wasmtime::{EqRef, Func};
type Array = Rooted<ArrayRef>;
type Object = Option<Rooted<EqRef>>;
fn object<T: 'static>(caller: &mut Caller<'_, T>, array: &Array, i: usize) -> Result<Object> {
    let item = array.get(&mut *caller, i as u32)?;
    let Some(value) = item.anyref().flatten() else {
        return Ok(None);
    };
    value.rooted_eqref(caller)
}
fn callback(f: Option<Func>) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing selection table callback"))
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(abi::MODULE, Import::SwingTreeSelection.name(), edit::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingVisibleRows.name(), visible::<T>)?;
    Ok(())
}
fn ints<T: 'static>(caller: &mut Caller<'_, T>, a: &Array) -> Result<Vec<i32>> {
    (0..a.len(&*caller)?)
        .map(|i| {
            let Val::I32(v) = a.get(&mut *caller, i)? else {
                wasmtime::bail!("expected integer array")
            };
            Ok(v)
        })
        .collect()
}
fn paths<T: 'static>(caller: &mut Caller<'_, T>, pool: &Array, indices: &[usize]) -> Result<Array> {
    let ty = pool.ty(&*caller)?;
    let pre = ArrayRefPre::new(&mut *caller, ty);
    let result = ArrayRef::new(&mut *caller, &pre, &Val::AnyRef(None), indices.len() as u32)?;
    for (i, &p) in indices.iter().enumerate() {
        let mut scope = wasmtime::RootScope::new(&mut *caller);
        let mut v = pool.get(&mut scope, p as u32)?;
        v.ensure_rooted(&mut scope)?;
        result.set(&mut scope, i as u32, v)?;
    }
    Ok(result)
}
#[allow(clippy::too_many_arguments)]
fn edit<T: 'static>(
    mut caller: Caller<'_, T>,
    pool: Array,
    requested: Array,
    rows: Option<Array>,
    flags: Array,
    op: i32,
    mode: i32,
    previous: i32,
    lead: i32,
    unique: Object,
    last: Object,
    clear: Option<Func>,
    put: Option<Func>,
    remove: Option<Func>,
    keys: Option<Func>,
    next: Option<Func>,
) -> Result<(Array, Array, Array, i32)> {
    let Some(&op) = [
        Edit::Replace,
        Edit::Add,
        Edit::Remove,
        Edit::Clear,
        Edit::Reset,
    ]
    .get(op as usize) else {
        wasmtime::bail!("invalid tree selection operation")
    };
    let rows = rows.map(|a| ints(&mut caller, &a)).transpose()?;
    let requested: Vec<_> = ints(&mut caller, &requested)?
        .into_iter()
        .map(|v| usize::try_from(v).ok())
        .collect();
    let count = pool.len(&caller)? as usize;
    wasmtime::ensure!(
        previous as usize <= count && requested.iter().flatten().all(|&p| p < count),
        "invalid tree selection"
    );
    let change = unjw_swing::tree_selection(
        op,
        mode,
        previous as usize,
        usize::try_from(lead).ok(),
        &requested,
        rows.as_deref(),
    );
    let mut index = change
        .lead
        .and_then(|p| change.paths.iter().position(|&x| x == p))
        .map_or(-1, |i| i as i32);
    let selected = paths(&mut caller, &pool, &change.paths)?;
    // The JDK enumerates the surviving keys after removal and the new
    // keys of a partial addition. Use the guest Hashtable so overridden
    // TreePath.hashCode and the table's rehash history remain observable.
    if op == Edit::Replace || !change.changed.is_empty() {
        let clear = callback(clear)?.typed::<Object, ()>(&caller)?;
        let put = callback(put)?.typed::<(Object, Object, Object), Object>(&caller)?;
        let remove = callback(remove)?.typed::<(Object, Object), Object>(&caller)?;
        let keys = callback(keys)?.typed::<Object, Object>(&caller)?;
        let next = callback(next)?.typed::<Object, Object>(&caller)?;
        let append = op == Edit::Add
            && change.paths.len() == previous as usize + change.changed.len()
            && mode != 1;
        let mut enumerate = None;
        if op == Edit::Remove {
            for &(p, _) in &change.changed {
                let key = object(&mut caller, &pool, p)?;
                remove.call(&mut caller, (unique, key))?;
            }
            enumerate = Some((unique, 0));
            index = change.paths.len() as i32 - 1;
        } else if op == Edit::Clear {
            clear.call(&mut caller, unique)?;
        } else if append {
            clear.call(&mut caller, last)?;
            for &(p, _) in &change.changed {
                let key = object(&mut caller, &pool, p)?;
                put.call(&mut caller, (unique, key, key))?;
                put.call(&mut caller, (last, key, key))?;
            }
            if change.changed.len() != requested.len() {
                enumerate = Some((last, previous as usize));
            }
        } else {
            clear.call(&mut caller, last)?;
            clear.call(&mut caller, unique)?;
            for &p in &change.paths {
                let key = object(&mut caller, &pool, p)?;
                put.call(&mut caller, (unique, key, key))?;
            }
        }
        if let Some((table, start)) = enumerate {
            let lead = match change.lead {
                Some(p) if append => object(&mut caller, &pool, p)?,
                _ => None,
            };
            let entries = keys.call(&mut caller, table)?;
            for i in start..change.paths.len() {
                let path = next.call(&mut caller, entries)?;
                if let (Some(a), Some(b)) = (lead, path)
                    && Rooted::ref_eq(&caller, &a, &b)?
                {
                    index = i as i32;
                }
                selected.set(
                    &mut caller,
                    i as u32,
                    Val::AnyRef(path.map(|v| v.to_anyref().into())),
                )?;
            }
        }
    }
    let (ids, bits): (Vec<_>, Vec<_>) = change
        .changed
        .into_iter()
        .map(|(p, added)| (p, Val::I32(i32::from(added))))
        .unzip();
    let changes = paths(&mut caller, &pool, &ids)?;
    let ty = flags.ty(&caller)?;
    let pre = ArrayRefPre::new(&mut caller, ty);
    let added = ArrayRef::new_fixed(&mut caller, &pre, &bits)?;
    Ok((selected, changes, added, index))
}
fn visible<T: 'static>(mut caller: Caller<'_, T>, rows: Array) -> Result<Option<Array>> {
    let all = ints(&mut caller, &rows)?;
    if !all.contains(&-1) {
        return Ok(Some(rows));
    }
    // The local model compacts partially visible selections in reverse.
    let values: Vec<_> = all
        .into_iter()
        .rev()
        .filter(|&r| r != -1)
        .map(Val::I32)
        .collect();
    if values.is_empty() {
        return Ok(None);
    }
    let ty = rows.ty(&caller)?;
    let pre = ArrayRefPre::new(&mut caller, ty);
    Ok(Some(ArrayRef::new_fixed(&mut caller, &pre, &values)?))
}
