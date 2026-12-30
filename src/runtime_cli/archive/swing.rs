//! Guest tables use a flat array of GC references. Keep references in the
//! caller's store and copy them directly between arrays during a reshape.
use super::*;
use unjw_swing::{TableChange, TableEdit, TableModelEvent};
use wasmtime::{ArrayRef, ArrayRefPre, Caller, Rooted, Val};

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTree.name(),
        unjw_swing::tree_insert_status,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingRange.name(),
        unjw_swing::update_range,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingSingleSelection.name(),
        unjw_swing::update_single_selection,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingList.name(),
        unjw_swing::list_transition,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTable.name(),
        |mut caller: Caller<'_, T>,
         cells: Rooted<ArrayRef>,
         op: i32,
         rows: i32,
         cols: i32,
         a: i32,
         b: i32,
         c: i32,
         insert: Option<Rooted<ArrayRef>>|
         -> Result<(Rooted<ArrayRef>, i32, i32, i32, i32, i32)> {
            let Some(change) = TableChange::new(op, rows, cols, a, b, c) else {
                return Ok((cells, rows, cols, -3, 0, 0));
            };
            wasmtime::ensure!(
                cells.len(&caller)? == (rows * cols) as u32,
                "invalid table dimensions"
            );
            let (kind, first, last) = match change.event {
                None if op != TableEdit::Init as i32 => return Ok((cells, rows, cols, -2, 0, 0)),
                None => (-2, 0, 0),
                Some(TableModelEvent::Structure) => (0, -1, -1),
                Some(TableModelEvent::Insert(x, y)) => (1, x as i32, y as i32),
                Some(TableModelEvent::Delete(x, y)) => (-1, x as i32, y as i32),
                Some(TableModelEvent::Update { first, last, .. }) => (0, first as i32, last as i32),
            };
            let ty = cells.ty(&caller)?;
            let pre = ArrayRefPre::new(&mut caller, ty);
            let n = (change.rows * change.columns) as u32;
            let result = ArrayRef::new(&mut caller, &pre, &Val::AnyRef(None), n)?;
            let supplied = insert
                .as_ref()
                .map(|v| v.len(&caller))
                .transpose()?
                .unwrap_or(0);
            if op != TableEdit::Init as i32 {
                for dst in 0..n {
                    let row = dst as i32 / change.columns;
                    let col = dst as i32 % change.columns;
                    let val = if let Some(src) = change.source(row, col) {
                        cells.get(&mut caller, src as u32)?
                    } else if let Some(input) = &insert
                        && row == a
                        && (col as u32) < supplied
                    {
                        input.get(&mut caller, col as u32)?
                    } else {
                        continue;
                    };
                    result.set(&mut caller, dst, val)?;
                }
            }
            Ok((result, change.rows, change.columns, kind, first, last))
        },
    )?;
    Ok(())
}
