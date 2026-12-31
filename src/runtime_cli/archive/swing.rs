//! Guest tables use a flat array of GC references. Keep references in the
//! caller's store and copy them directly between arrays during a reshape.
use super::*;
use unjw_swing::{TableChange, TableEdit, TableModelEvent};
use wasmtime::{ArrayRef, ArrayRefPre, Caller, Rooted, Val};

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::SwingPosition.name(),
        unjw_swing::shift_position,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingLines.name(),
        |mut caller: Caller<'_, T>,
         data: Rooted<ArrayRef>,
         sample: Rooted<ArrayRef>,
         old: Rooted<ArrayRef>,
         offset: i32,
         inserted: i32|
         -> Result<(Rooted<ArrayRef>, Rooted<ArrayRef>)> {
            let doc =
                unjw_swing::PlainDocument::from_units(super::http::units(&mut caller, &data)?);
            let edges: Vec<_> = doc.element_boundaries().collect();
            let n = edges.len() - 1;
            let previous = old.len(&caller)? as usize;
            let changed = unjw_swing::replacement_lines(&edges, previous, offset, inserted);
            let ty = sample.ty(&caller)?;
            let pre = ArrayRefPre::new(&mut caller, ty);
            let values: Vec<_> = edges.into_iter().map(Val::I32).collect();
            let bounds = ArrayRef::new_fixed(&mut caller, &pre, &values)?;
            if changed.is_empty() {
                return Ok((bounds, old));
            }
            let ty = old.ty(&caller)?;
            let pre = ArrayRefPre::new(&mut caller, ty);
            let children = ArrayRef::new(&mut caller, &pre, &Val::AnyRef(None), n as u32)?;
            for i in (0..changed.start).chain(changed.end..n) {
                let src = if i < changed.start {
                    i
                } else {
                    i + previous - n
                };
                let mut scope = wasmtime::RootScope::new(&mut caller);
                let mut child = old.get(&mut scope, src as u32)?;
                child.ensure_rooted(&mut scope)?;
                children.set(&mut scope, i as u32, child)?;
            }
            Ok((bounds, children))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingParagraph.name(),
        |mut caller: Caller<'_, T>, edges: Rooted<ArrayRef>, offset: i32| -> Result<i32> {
            unjw_swing::paragraph_index(edges.len(&caller)? as i32 - 1, offset, |i| {
                let Val::I32(bound) = edges.get(&mut caller, i as u32)? else {
                    wasmtime::bail!("invalid line boundary")
                };
                Ok(bound)
            })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingHistory.name(),
        |mut caller: Caller<'_, T>,
         old: Rooted<ArrayRef>,
         cursor: i32,
         limit: i32,
         addition: Option<Rooted<ArrayRef>>,
         discard: i32|
         -> Result<(Rooted<ArrayRef>, i32, Rooted<ArrayRef>)> {
            let size = old.len(&caller)? as usize;
            let (keep, index, dead) = unjw_swing::history_transition(
                size,
                cursor as usize,
                limit,
                addition.is_some(),
                discard != 0,
            );
            let ty = old.ty(&caller)?;
            let pre = ArrayRefPre::new(&mut caller, ty);
            let mut copy = |indices: Vec<usize>| -> Result<Rooted<ArrayRef>> {
                let dst =
                    ArrayRef::new(&mut caller, &pre, &Val::AnyRef(None), indices.len() as u32)?;
                for (i, src) in indices.into_iter().enumerate() {
                    let mut scope = wasmtime::RootScope::new(&mut caller);
                    let mut edit = if src == size {
                        addition.as_ref().unwrap().get(&mut scope, 0)?
                    } else {
                        old.get(&mut scope, src as u32)?
                    };
                    edit.ensure_rooted(&mut scope)?;
                    dst.set(&mut scope, i as u32, edit)?;
                }
                Ok(dst)
            };
            Ok((copy(keep)?, index as i32, copy(dead)?))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingCaret.name(),
        unjw_swing::update_caret,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingText.name(),
        |mut caller: Caller<'_, T>,
         data: Rooted<ArrayRef>,
         op: i32,
         offset: i32,
         length: i32,
         addition: Option<Rooted<ArrayRef>>,
         filter: i32|
         -> Result<(Rooted<ArrayRef>, i32, i32)> {
            use super::http::{char_array, units};
            let previous = units(&mut caller, &data)?;
            let added = addition
                .as_ref()
                .map(|a| units(&mut caller, a))
                .transpose()?
                .unwrap_or_default();
            match unjw_swing::document_operation(previous, op, offset, length, &added, filter != 0)
            {
                Ok(result) => {
                    let snapshot = match result.units {
                        Some(text) => char_array(&mut caller, &data, text)?,
                        None => data,
                    };
                    Ok((snapshot, result.value, 0))
                }
                Err(requested) => Ok((data, requested, 1)),
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingResource.name(),
        |mut caller: Caller<'_, T>,
         key: Rooted<ArrayRef>,
         locale: Rooted<ArrayRef>,
         synth: i32|
         -> Result<Option<Rooted<ArrayRef>>> {
            use super::http::{char_array, units};
            use unjw_swing::Theme;
            let name = String::from_utf16_lossy(&units(&mut caller, &key)?);
            let language = String::from_utf16_lossy(&units(&mut caller, &locale)?);
            let theme = if synth != 0 {
                Theme::Nimbus
            } else {
                Theme::Metal
            };
            theme
                .string(&language, &name)
                .map(|value| char_array(&mut caller, &key, value.encode_utf16()))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingButton.name(),
        unjw_swing::update_button,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingRectangle.name(),
        unjw_swing::rectangle_operation,
    )?;
    linker.func_wrap(abi::MODULE, Import::SwingSize.name(), size::<T>)?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingSelection.name(),
        |mut caller: Caller<'_, T>,
         data: Rooted<ArrayRef>,
         op: i32,
         a: i32,
         b: i32,
         c: i32|
         -> Result<(Rooted<ArrayRef>, i32, i32, i32, i32)> {
            let mut state = Vec::new();
            for i in 0..data.len(&caller)? {
                let Val::I32(value) = data.get(&mut caller, i)? else {
                    wasmtime::bail!("invalid list selection");
                };
                state.push(value);
            }
            let Some(update) = unjw_swing::selection_update(&state, op, a, b, c) else {
                wasmtime::bail!("invalid list selection state");
            };
            let result = if let Some(runs) = update.indices {
                let ty = data.ty(&caller)?;
                let pre = ArrayRefPre::new(&mut caller, ty);
                let array = ArrayRef::new(&mut caller, &pre, &Val::I32(0), update.result as u32)?;
                for (i, value) in runs.into_iter().flat_map(|(x, y)| x..=y).enumerate() {
                    array.set(&mut caller, i as u32, Val::I32(value))?;
                }
                array
            } else if state == update.state {
                data
            } else {
                let ty = data.ty(&caller)?;
                let pre = ArrayRefPre::new(&mut caller, ty);
                let values: Vec<_> = update.state.into_iter().map(Val::I32).collect();
                ArrayRef::new_fixed(&mut caller, &pre, &values)?
            };
            Ok((
                result,
                update.result,
                update.first,
                update.last,
                update.adjusting,
            ))
        },
    )?;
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
                    // Array reads yield unrooted values. Keep each reference live
                    // only until the destination array takes ownership.
                    let mut scope = wasmtime::RootScope::new(&mut caller);
                    let mut val = if let Some(src) = change.source(row, col) {
                        cells.get(&mut scope, src as u32)?
                    } else if let Some(input) = &insert
                        && row == a
                        && (col as u32) < supplied
                    {
                        input.get(&mut scope, col as u32)?
                    } else {
                        continue;
                    };
                    val.ensure_rooted(&mut scope)?;
                    result.set(&mut scope, dst, val)?;
                }
            }
            Ok((result, change.rows, change.columns, kind, first, last))
        },
    )?;
    Ok(())
}

// The guest supplies resolved field slots, including inherited object fields.
// Keep the actual arithmetic shared with Rust BoxLayout and OverlayLayout.
fn size<T: 'static>(
    mut caller: Caller<'_, T>,
    mode: i32,
    allocated: i32,
    alignment: f32,
    normal: i32,
    children: Rooted<ArrayRef>,
    offsets: Option<Rooted<ArrayRef>>,
    spans: Option<Rooted<ArrayRef>>,
    min: i32,
    pref: i32,
    max: i32,
    align: i32,
) -> Result<(i32, i32, i32, f32, i32)> {
    use super::object::{Payload as _, RootedGcExt as _};
    use unjw_swing::SizeRequirements as Size;
    let count = children.len(&caller)?;
    let mut sizes = Vec::new();
    for i in 0..count {
        let mut scope = wasmtime::RootScope::new(&mut caller);
        let child = children.get(&mut scope, i)?;
        let Some(value) = child.unwrap_anyref() else {
            return Ok((0, 0, 0, 0., 1));
        };
        let obj = value.unwrap_rooted_struct(&mut scope)?;
        let (Val::I32(minimum), Val::I32(preferred), Val::I32(maximum), Val::F32(bits)) = (
            obj.payload_field(&mut scope, min as usize)?,
            obj.payload_field(&mut scope, pref as usize)?,
            obj.payload_field(&mut scope, max as usize)?,
            obj.payload_field(&mut scope, align as usize)?,
        ) else {
            wasmtime::bail!("invalid size requirements");
        };
        sizes.push(Size {
            minimum,
            preferred,
            maximum,
            alignment: f32::from_bits(bits),
        });
    }
    if mode < 2 {
        let total = if mode == 0 {
            Size::tiled(&sizes)
        } else {
            Size::aligned(&sizes)
        };
        return Ok((
            total.minimum,
            total.preferred,
            total.maximum,
            total.alignment,
            0,
        ));
    }
    let (Some(offsets), Some(spans)) = (offsets, spans) else {
        return Ok((0, 0, 0, 0., 1));
    };
    let n = if mode == 2 {
        spans.len(&caller)?
    } else {
        count
    };
    if n > count || n > offsets.len(&caller)? || n > spans.len(&caller)? {
        return Ok((0, 0, 0, 0., 2));
    }
    let positions = if mode == 2 {
        Size::tiled_positions(allocated, &sizes, normal != 0)
    } else {
        Size {
            minimum: 0,
            preferred: 0,
            maximum: 0,
            alignment,
        }
        .aligned_positions(allocated, &sizes, normal != 0)
    };
    for (i, p) in positions.into_iter().take(n as usize).enumerate() {
        offsets.set(&mut caller, i as u32, Val::I32(p.offset))?;
        spans.set(&mut caller, i as u32, Val::I32(p.span))?;
    }
    Ok((0, 0, 0, 0., 0))
}
