//! Placement for explicit layoutContainer calls, including undisplayed panels.
use super::*;
use wasmtime::Val;

type Rect = [i64; 4];

#[allow(clippy::too_many_arguments)]
pub(super) fn arrange<T>(
    mut caller: Caller<'_, T>,
    kind: i32,
    manager: Object,
    sizes: GuestArray,
    tags: GuestArray,
    output: GuestArray,
    insets: Object,
    width: i32,
    height: i32,
    ltr: i32,
    constraints: GuestArray,
    report: GuestArray,
) -> Result<i32> {
    let c = &mut caller;
    let n = sizes.len(&*c)?;
    let stride = if matches!(kind, BAG | BAG_MINIMUM) {
        GRID_BAG_RECORD as u32
    } else {
        5
    };
    ensure!(
        Some(tags.len(&*c)?)
            == n.checked_mul(if matches!(kind, BAG | BAG_MINIMUM) {
                3
            } else {
                1
            })
            && n.checked_mul(stride) == Some(output.len(&*c)?),
        "inconsistent layout bounds"
    );
    if n == 0 {
        return Ok(0);
    }
    let x = i64::from(int(c, &insets, 1)?);
    let y = i64::from(int(c, &insets, 0)?);
    let w = i64::from(width) - x - i64::from(int(c, &insets, 3)?);
    let h = i64::from(height) - y - i64::from(int(c, &insets, 2)?);
    let (dx, dy) = if matches!(kind, BAG | BAG_MINIMUM) {
        (0, 0)
    } else {
        (
            i64::from(int(c, &manager, 0)?),
            i64::from(int(c, &manager, 1)?),
        )
    };
    let mut bounds = vec![None; n as usize];
    match kind {
        BAG | BAG_MINIMUM => {
            if bag(
                c,
                &manager,
                &sizes,
                &tags,
                &constraints,
                &report,
                &output,
                &mut bounds,
                [x, y, w, h],
                ltr != 0,
                kind == BAG,
            )? {
                return Ok(1);
            }
        }
        CARD => bounds.fill(Some([x + dx, y + dy, w - 2 * dx, h - 2 * dy])),
        GRID => {
            // Empty containers returned above. A zero divisor during placement
            // must be reported to the guest even if the other axis is negative.
            let Some((rows, cols)) = grid_tracks(n, int(c, &manager, 2)?, int(c, &manager, 3)?) else {
                return Ok(1);
            };
            if cols == 0 || rows == 0 {
                return Ok(1);
            }
            if cols < 0 || rows < 0 {
                return Ok(0);
            }
            let (rows, cols) = (i64::from(rows), i64::from(cols));
            let axis = |space, tracks, gap| {
                let available: i64 = space - (tracks - 1) * gap;
                (available / tracks, (available % tracks) / 2)
            };
            let (cw, mx) = axis(w, cols, dx);
            let (ch, my) = axis(h, rows, dy);
            for (i, b) in bounds.iter_mut().enumerate() {
                let offset = mx + (i as i64 % cols) * (cw + dx);
                let left = if ltr != 0 {
                    x + offset
                } else {
                    x + w - cw - offset
                };
                *b = Some([left, y + my + (i as i64 / cols) * (ch + dy), cw, ch]);
            }
        }
        FLOW | BORDER => {
            let mut regions = [None; 5];
            let mut items = Vec::new();
            let baseline = kind == FLOW && int(c, &manager, 3)? != 0;
            for i in 0..n {
                let tag = tags.get(&mut *c, i)?.i32().context("layout tag")?;
                let size = object(c, &sizes, i)?;
                if kind == BORDER {
                    *regions.get_mut(tag as usize).context("border region")? = match size {
                        Some(d) => Some((
                            i as usize,
                            i64::from(int(c, &d, 0)?),
                            i64::from(int(c, &d, 1)?),
                        )),
                        None => None,
                    };
                } else if let Some(d) = size {
                    items.push(Item {
                        index: i as usize,
                        w: int(c, &d, 0)?.into(),
                        h: int(c, &d, 1)?.into(),
                        baseline: if baseline { tag.into() } else { -1 },
                    });
                }
            }
            if kind == FLOW {
                flow(
                    &items,
                    &mut bounds,
                    [x + dx, y + dy, w - 2 * dx, i64::from(width)],
                    [dx, dy],
                    int(c, &manager, 2)?,
                    ltr != 0,
                );
            } else {
                let (mut left, mut top, mut right, mut bottom) = (x, y, x + w, y + h);
                if let Some((i, _, a)) = regions[3] {
                    bounds[i] = Some([x, top, w, a]);
                    top += a + dy;
                }
                if let Some((i, _, a)) = regions[4] {
                    bounds[i] = Some([x, bottom - a, w, a]);
                    bottom -= a + dy;
                }
                if let Some((i, a, _)) = regions[1] {
                    bounds[i] = Some([right - a, top, a, bottom - top]);
                    right -= a + dx;
                }
                if let Some((i, a, _)) = regions[2] {
                    bounds[i] = Some([left, top, a, bottom - top]);
                    left += a + dx;
                }
                if let Some((i, _, _)) = regions[0] {
                    bounds[i] = Some([left, top, right - left, bottom - top]);
                }
            }
        }
        _ => wasmtime::bail!("unknown AWT layout"),
    }
    for (i, rect) in bounds.into_iter().enumerate() {
        if let Some([x, y, w, h]) = rect {
            for (j, v) in [1, x, y, w, h].into_iter().enumerate() {
                output.set(&mut *c, i as u32 * stride + j as u32, Val::I32(v as i32))?;
            }
        }
    }
    Ok(0)
}

struct Item {
    index: usize,
    w: i64,
    h: i64,
    baseline: i64,
}

fn flow(
    mut items: &[Item],
    bounds: &mut [Option<Rect>],
    [left, mut y, available, width]: Rect,
    [dx, dy]: [i64; 2],
    align: i32,
    ltr: bool,
) {
    while !items.is_empty() {
        let (mut used, mut ascent, mut descent, mut other, mut count) = (0, 0, 0, 0, 0);
        for item in items {
            // FlowLayout tests the next width before adding the inter-item gap.
            if used != 0 && used + item.w > available {
                break;
            }
            if used > 0 {
                used += dx;
            }
            used += item.w;
            if item.baseline >= 0 {
                ascent = ascent.max(item.baseline);
                descent = descent.max(item.h - item.baseline);
            } else {
                other = other.max(item.h);
            }
            count += 1;
        }
        let height = other.max(ascent + descent);
        let slack = available - used;
        let mut x = left
            + match (align, ltr) {
                (0, false) | (2, true) | (4, _) => slack,
                (1, _) => slack / 2,
                _ => 0,
            };
        for item in &items[..count] {
            let top = if item.baseline >= 0 {
                y + (height - ascent - descent) / 2 + ascent - item.baseline
            } else {
                y + (height - item.h) / 2
            };
            bounds[item.index] = Some([
                if ltr { x } else { width - x - item.w },
                top,
                item.w,
                item.h,
            ]);
            x += item.w + dx;
        }
        items = &items[count..];
        y += height + dy;
    }
}

#[allow(clippy::too_many_arguments)]
fn bag<T>(
    c: &mut Caller<'_, T>,
    manager: &Object,
    sizes: &GuestArray,
    tags: &GuestArray,
    constraints: &GuestArray,
    report: &GuestArray,
    output: &GuestArray,
    bounds: &mut [Option<Rect>],
    [x, y, w, h]: Rect,
    ltr: bool,
    preferred: bool,
) -> Result<bool> {
    let mut cells = Vec::new();
    let mut children = Vec::new();
    for i in 0..bounds.len() as u32 {
        let Some(d) = object(c, sizes, i)? else {
            continue;
        };
        let obj = object(c, constraints, i)?.context("missing GridBagConstraints")?;
        let size = [int(c, &d, 0)?, int(c, &d, 1)?];
        cells.push(Cell::read(c, &obj, size, tags, i)?);
        children.push((i as usize, obj));
    }
    let mut grid = grid_bag(c, manager, &mut cells)?;
    if preferred && (w < i64::from(grid.size[0]) || h < i64::from(grid.size[1])) {
        return Ok(true);
    }
    let mut origin = [x, y];
    let mut offsets = [vec![0i64], vec![0i64]];
    for (a, space) in [w, h].into_iter().enumerate() {
        let delta = space - i64::from(grid.size[a]);
        let total = grid.weights[a].iter().sum::<f64>();
        let mut used = 0i64;
        for (pixels, weight) in grid.tracks[a].iter_mut().zip(&grid.weights[a]) {
            if total > 0. {
                let extra = (delta as f64 * weight / total) as i32;
                *pixels = pixels.saturating_add(extra).max(0);
            }
            used += i64::from(*pixels);
            offsets[a].push(used);
        }
        origin[a] += (space - used) / 2;
    }
    // Use the same little-endian report format as the WebSocket measurement pass.
    let mut words = vec![0u16; 2];
    let mut append = |value: i64| words.extend([value as u16, (value >> 16) as u16]);
    append(origin[0]);
    append(origin[1]);
    words.extend([
        (!ltr) as u16,
        grid.tracks[0].len() as u16,
        grid.tracks[1].len() as u16,
    ]);
    for a in 0..2 {
        for (&pixels, weight) in grid.tracks[a].iter().zip(&grid.weights[a]) {
            words.extend([pixels as u16, (pixels >> 16) as u16]);
            for shift in [0, 16, 32, 48] {
                words.push((weight.to_bits() >> shift) as u16);
            }
        }
    }
    for (i, word) in words.into_iter().enumerate() {
        report.set(&mut *c, i as u32, Val::I32(word.into()))?;
    }
    'child: for (cell, (index, obj)) in cells.iter().zip(children) {
        let margins = obj
            .payload_field(&mut *c, 8)?
            .anyref()
            .flatten()
            .context("GridBag insets")?
            .rooted_struct(&mut *c)?
            .context("GridBag insets")?;
        let anchor = int(c, &obj, 6)?;
        let fill = int(c, &obj, 7)?;
        let mut rect = [0; 4];
        for a in 0..2 {
            let start = offsets[a][cell.pos[a] as usize];
            let stop = offsets[a][cell.end[a] as usize];
            let first = i64::from(int(c, &margins, 1 - a)?);
            let last = i64::from(int(c, &margins, 3 - a)?);
            let mut pos = if a == 0 && !ltr {
                x + w - (origin[0] - x) - stop
            } else {
                origin[a] + start
            };
            let space = stop - start;
            let spare = if fill == 1 || fill == a as i32 + 2 {
                0
            } else {
                (space - i64::from(cell.needed[a])).max(0)
            };
            let shift = match (a, anchor) {
                (0, 16..=18) | (1, 11 | 12 | 18 | 19 | 23 | 24) => 0,
                (0, 12..=14) | (1, 14..=16 | 20 | 25 | 26) => spare,
                (0, 21 | 23 | 25 | 512 | 1280 | 2048) => {
                    if ltr {
                        0
                    } else {
                        spare
                    }
                }
                (0, 22 | 24 | 26 | 768 | 1536 | 2304) => {
                    if ltr {
                        spare
                    } else {
                        0
                    }
                }
                _ => spare / 2,
            };
            // OTHER requires a virtual callback at the actual proposed size.
            // Leave y at the row baseline until the guest has measured it.
            if a == 1
                && let Some([base, limit, below, top]) =
                    cell.alignment.query(cell, &grid.rows, space, first, last)
            {
                let flag = if matches!(fill, 1 | 3) {
                    STRETCH_BASELINE
                } else {
                    CHECK_BASELINE
                };
                let proposal = [
                    i64::from(flag),
                    rect[0],
                    pos + top + limit,
                    rect[2],
                    space - first - last - spare,
                    base,
                    limit,
                    below,
                    top,
                ];
                for (j, v) in proposal.into_iter().enumerate() {
                    output.set(
                        &mut *c,
                        index as u32 * GRID_BAG_RECORD as u32 + j as u32,
                        Val::I32(v as i32),
                    )?;
                }
                continue 'child;
            }
            let aligned = if a == 1 {
                cell.alignment
                    .place(cell, &grid.rows, space, first, last, matches!(fill, 1 | 3))
            } else {
                None
            };
            let (offset, len) = aligned.unwrap_or((first + shift, space - first - last - spare));
            pos += offset;
            rect[a] = pos.max(0);
            rect[a + 2] = len + pos.min(0);
        }
        bounds[index] = Some(if rect[2] <= 0 || rect[3] <= 0 {
            [0; 4]
        } else {
            rect
        });
    }
    Ok(false)
}
