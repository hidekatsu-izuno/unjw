//! Keep attribute identities in the guest, using Rust to edit UTF-16 runs.
use super::*;
use unjw_swing::text::styled::runs::{self, Span};
use wasmtime::{EqRef, Func};
type Object = Option<Rooted<EqRef>>;
type Create = (Object, Object, Object, i32, i32, i32, i32);
#[allow(clippy::too_many_arguments)]
pub(super) fn update<T: 'static>(
    mut c: Caller<'_, T>,
    doc: Object,
    root: Object,
    attrs: Object,
    op: i32,
    start: i32,
    len: i32,
    replace: i32,
    units: Rooted<ArrayRef>,
    count: Option<Func>,
    child: Option<Func>,
    end: Option<Func>,
    copy: Option<Func>,
    equal: Option<Func>,
    merge: Option<Func>,
    create: Option<Func>,
) -> Result<()> {
    let cb =
        |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing styled document callback"));
    let count = cb(count)?.typed::<Object, i32>(&c)?;
    let child = cb(child)?.typed::<(Object, i32), Object>(&c)?;
    let end = cb(end)?.typed::<Object, i32>(&c)?;
    let copy = cb(copy)?.typed::<Object, Object>(&c)?;
    let equal = cb(equal)?.typed::<(Object, Object), i32>(&c)?;
    let merge = cb(merge)?.typed::<(Object, Object, Object, i32), Object>(&c)?;
    let create = cb(create)?.typed::<Create, Object>(&c)?;
    let mut paragraphs = vec![];
    let mut runs = vec![];
    if op == 0 {
        paragraphs.push(Span { end: 1, attrs });
        runs.push(Span {
            end: 1,
            attrs: merge.call(&mut c, (doc, None, None, 1))?,
        });
    } else {
        for p in 0..count.call(&mut c, root)? {
            let para = child.call(&mut c, (root, p))?;
            paragraphs.push(Span {
                end: end.call(&mut c, para)?,
                attrs: copy.call(&mut c, para)?,
            });
            for i in 0..count.call(&mut c, para)? {
                let run = child.call(&mut c, (para, i))?;
                runs.push(Span {
                    end: end.call(&mut c, run)?,
                    attrs: copy.call(&mut c, run)?,
                });
            }
        }
        let total = units.len(&c)? as i32;
        if paragraphs.is_empty()
            || runs.is_empty()
            || start < 0
            || len < 0
            || op == 1 && (start > total || len > total - start)
        {
            return Ok(());
        }
        match op {
            1 => {
                let value = merge.call(&mut c, (doc, None, attrs, 1))?;
                let mut added = Vec::with_capacity(len as usize);
                for i in start..start + len {
                    added.push(units.get(&mut c, i as u32)?.unwrap_i32() as u16);
                }
                runs::insert(&mut paragraphs, &mut runs, start, &added, value);
            }
            2 => runs::remove(&mut paragraphs, &mut runs, start, len),
            3 | 4 => runs::apply(
                if op == 3 { &mut runs } else { &mut paragraphs },
                start,
                len,
                op == 4,
                |old| merge.call(&mut c, (doc, old, attrs, replace)),
            )?,
            // Detach the paragraph being restyled from the previous history entry.
            5 => {}
            6 => runs::apply(&mut runs, start, len, false, Ok::<_, wasmtime::Error>)?,
            _ => return Err(wasmtime::Error::msg("invalid styled document operation")),
        }
        if matches!(op, 1 | 2) {
            runs::join(
                &paragraphs,
                &mut runs,
                start,
                if op == 1 { len } else { 0 },
                |a, b| equal.call(&mut c, (a, b)).map(|v| v != 0),
            )?;
        }
    }
    let last = paragraphs.last().unwrap().end;
    create.call(
        &mut c,
        (doc, root, None, 0, last, paragraphs.len() as i32, -1),
    )?;
    let mut index = 0;
    let mut offset = 0;
    for (p, para) in paragraphs.into_iter().enumerate() {
        let first = index;
        while index < runs.len() && runs[index].end <= para.end {
            index += 1;
        }
        let parent = create.call(
            &mut c,
            (
                doc,
                root,
                para.attrs,
                offset,
                para.end,
                (index - first) as i32,
                p as i32,
            ),
        )?;
        for (i, r) in runs[first..index].iter().enumerate() {
            create.call(&mut c, (doc, parent, r.attrs, offset, r.end, -1, i as i32))?;
            offset = r.end;
        }
    }
    Ok(())
}
