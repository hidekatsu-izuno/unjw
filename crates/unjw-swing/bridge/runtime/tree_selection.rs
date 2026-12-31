use super::*;
use unjw_swing::TreeSelectionEdit as Edit;
type Array = Rooted<ArrayRef>;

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
    let index = change
        .lead
        .and_then(|p| change.paths.iter().position(|&x| x == p))
        .map_or(-1, |i| i as i32);
    let selected = paths(&mut caller, &pool, &change.paths)?;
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
