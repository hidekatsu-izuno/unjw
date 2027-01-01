//! Intrinsic AWT sizes, independent of the browser's current viewport.
use crate::runtime_cli::archive::object::RootedGcExt as _;
use super::{Object, http::GuestArray, object::Payload};
use unjw::wasm::archive_runtime::{self as abi, Import, awt_layout::*};
use wasmtime::{Caller, Linker, Result, ensure, error::Context};

mod baseline;
mod bounds;
type Size = [i32; 2];

pub(super) fn link<T: 'static>(l: &mut Linker<T>) -> Result<()> {
    l.func_wrap(abi::MODULE, Import::AwtLayoutSize.name(), measure::<T>)?;
    l.func_wrap(
        abi::MODULE,
        Import::AwtLayoutBounds.name(),
        bounds::arrange::<T>,
    )?;
    Ok(())
}

fn int<T>(c: &mut Caller<'_, T>, obj: &Object, i: usize) -> Result<i32> {
    obj.payload_field(c, i)?.i32().context("AWT integer field")
}

fn object<T>(c: &mut Caller<'_, T>, a: &GuestArray, i: u32) -> Result<Option<Object>> {
    let value = a.get(&mut *c, i)?;
    let Some(v) = value.anyref().flatten() else {
        return Ok(None);
    };
    v.rooted_struct(&mut *c)
}

// GridLayout uses Java int arithmetic even when an axis is negative.
fn grid_tracks(n: u32, rows: i32, cols: i32) -> Option<(i32, i32)> {
    let count = |d: i32| (n as i32).wrapping_add(d).wrapping_sub(1).wrapping_div(d);
    if rows > 0 {
        Some((rows, count(rows)))
    } else if cols != 0 {
        Some((count(cols), cols))
    } else {
        None
    }
}

fn measure<T>(
    mut caller: Caller<'_, T>,
    kind: i32,
    manager: Object,
    sizes: GuestArray,
    tags: GuestArray,
    constraints: GuestArray,
) -> Result<(i32, i32)> {
    let c = &mut caller;
    let n = sizes.len(&*c)?;
    ensure!(
        Some(tags.len(&*c)?) == n.checked_mul(if kind == BAG { 3 } else { 1 })
            && (kind != BAG || constraints.len(&*c)? == n),
        "inconsistent layout snapshot"
    );
    let (h, v) = if kind == BAG {
        (0, 0)
    } else {
        (int(c, &manager, 0)?, int(c, &manager, 1)?)
    };
    let mut extent = [0i32; 2];
    let mut regions = [None; 5];
    let mut cells = Vec::new();
    let baseline = matches!(kind, FLOW | FLOW_MINIMUM) && int(c, &manager, 3)? != 0;
    let (mut ascent, mut descent, mut visible) = (0, 0, 0);
    for i in 0..n {
        let tag = tags.get(&mut *c, i)?.i32().context("layout tag")?;
        let size = object(c, &sizes, i)?
            .map(|d| -> Result<Size> { Ok([int(c, &d, 0)?, int(c, &d, 1)?]) })
            .transpose()?;
        if kind == BORDER {
            *regions.get_mut(tag as usize).context("border region")? = size;
            continue;
        }
        let Some([w, ht]) = size else { continue };
        match kind {
            FLOW | FLOW_MINIMUM => {
                if visible != 0 {
                    extent[0] = extent[0].wrapping_add(h);
                }
                extent[0] = extent[0].wrapping_add(w);
                extent[1] = extent[1].max(ht);
                if baseline && tag >= 0 {
                    ascent = ascent.max(tag);
                    // OpenJDK uses the running maximum height for minimumLayoutSize.
                    let h = if kind == FLOW_MINIMUM { extent[1] } else { ht };
                    descent = descent.max(h.wrapping_sub(tag));
                }
            }
            CARD | GRID => {
                extent[0] = extent[0].max(w);
                extent[1] = extent[1].max(ht);
            }
            BAG => {
                let cell = object(c, &constraints, i)?.context("missing GridBagConstraints")?;
                cells.push(Cell::read(c, &cell, [w, ht], &tags, i)?);
            }
            _ => wasmtime::bail!("unknown AWT layout"),
        }
        visible += 1;
    }
    match kind {
        FLOW | FLOW_MINIMUM | CARD => {
            extent[0] = extent[0].wrapping_add(h.wrapping_mul(2));
            extent[1] = extent[1]
                .max(ascent.wrapping_add(descent))
                .wrapping_add(v.wrapping_mul(2));
        }
        GRID => {
            let (rows, cols) = grid_tracks(n, int(c, &manager, 2)?, int(c, &manager, 3)?)
                .context("invalid grid dimensions")?;
            for (axis, tracks, gap) in [(0, cols, h), (1, rows, v)] {
                extent[axis] = extent[axis]
                    .wrapping_mul(tracks)
                    .wrapping_add(tracks.wrapping_sub(1).wrapping_mul(gap));
            }
        }
        BORDER => {
            for i in [1, 2, 0, 3, 4] {
                let Some([w, ht]) = regions[i] else { continue };
                if i < 3 {
                    extent[0] = extent[0]
                        .wrapping_add(w)
                        .wrapping_add(if i == 0 { 0 } else { h });
                    extent[1] = extent[1].max(ht);
                } else {
                    extent[0] = extent[0].max(w);
                    extent[1] = extent[1].wrapping_add(ht).wrapping_add(v);
                }
            }
        }
        BAG => extent = grid_bag(c, &manager, &mut cells)?.size,
        _ => wasmtime::bail!("unknown AWT layout"),
    }
    Ok((extent[0], extent[1]))
}

struct Cell {
    grid: Size,
    span: Size,
    pos: Size,
    end: Size,
    weight: [f64; 2],
    needed: Size,
    alignment: baseline::Alignment,
}
impl Cell {
    fn read<T>(
        c: &mut Caller<'_, T>,
        obj: &Object,
        mut needed: Size,
        tags: &GuestArray,
        index: u32,
    ) -> Result<Self> {
        let min_height = needed[1];
        let margins = obj
            .payload_field(&mut *c, 8)?
            .anyref()
            .flatten()
            .context("GridBag insets")?
            .rooted_struct(&mut *c)?
            .context("GridBag insets")?;
        let mut weight = [0.; 2];
        for a in 0..2 {
            weight[a] = obj
                .payload_field(&mut *c, 4 + a)?
                .f64()
                .context("GridBag weight")?;
            needed[a] = needed[a]
                .wrapping_add(int(c, obj, 9 + a)?)
                .wrapping_add(int(c, &margins, 1 - a)?)
                .wrapping_add(int(c, &margins, 3 - a)?);
        }
        let vertical = [int(c, &margins, 0)?, int(c, &margins, 2)?];
        let anchor = int(c, obj, 6)?;
        let alignment =
            baseline::Alignment::read(c, tags, index, anchor, needed[1], min_height, vertical)?;
        Ok(Self {
            alignment,
            grid: [int(c, obj, 0)?, int(c, obj, 1)?],
            span: [int(c, obj, 2)?, int(c, obj, 3)?],
            pos: [0; 2],
            end: [0; 2],
            weight,
            needed,
        })
    }
}

// Match the browser grid's track limit. First find the occupied area,
// then resolve RELATIVE and REMAINDER spans against that area.
const LIMIT: i32 = TRACK_LIMIT;
fn place(cells: &mut [Cell], limits: Option<Size>) -> Result<Size> {
    let mut extent = [0; 2];
    let mut edges = [vec![0i32; LIMIT as usize], vec![0i32; LIMIT as usize]];
    let mut next = [-1, -1];
    for cell in cells {
        let mut pos = cell.grid;
        if pos[0] < 0 && pos[1] < 0 {
            if next[0] >= 0 {
                pos[0] = next[0];
            } else {
                pos[1] = next[1].max(0);
            }
        }
        let end = |a: usize, start: i32| -> Result<i32> {
            let span = cell.span[a];
            let len = if span <= 0
                && let Some(l) = limits
            {
                l[a].saturating_sub(start).saturating_add(span).max(1)
            } else {
                span.max(1)
            };
            let stop = start.saturating_add(len);
            ensure!(
                start >= 0 && stop <= LIMIT,
                "GridBagLayout exceeds {LIMIT} tracks"
            );
            Ok(stop)
        };
        for a in 0..2 {
            let b = 1 - a;
            if pos[a] < 0 {
                let stop = end(b, pos[b])?;
                let edge = edges[a][pos[b] as usize..stop as usize]
                    .iter()
                    .copied()
                    .max()
                    .unwrap_or(0);
                pos[a] = edge.saturating_sub(pos[a]) - 1;
            }
            cell.end[a] = end(a, pos[a])?;
            extent[a] = extent[a].max(cell.end[a]);
        }
        for a in 0..2 {
            edges[1 - a][pos[a] as usize..cell.end[a] as usize].fill(cell.end[1 - a]);
        }
        cell.pos = pos;
        if cell.span == [0, 0] {
            next = [-1, -1];
        } else if cell.span[1] == 0 && next[1] < 0 {
            next[0] = cell.end[0];
        } else if cell.span[0] == 0 && next[0] < 0 {
            next[1] = cell.end[1];
        }
    }
    Ok(extent)
}

struct Grid {
    size: Size,
    rows: Vec<baseline::Row>,
    tracks: [Vec<i32>; 2],
    weights: [Vec<f64>; 2],
}

fn grid_bag<T>(c: &mut Caller<'_, T>, manager: &Object, cells: &mut [Cell]) -> Result<Grid> {
    let mut axis_weights = [Vec::new(), Vec::new()];
    let mut extent = place(cells, None)?;
    let mut tracks = [Vec::new(), Vec::new()];
    for a in 0..2 {
        if let Some(v) = manager.payload_field(&mut *c, a)?.anyref().flatten() {
            let arr = v.rooted_array(&mut *c)?.context("GridBag track sizes")?;
            let n = arr.len(&*c)?;
            ensure!(n <= LIMIT as u32, "GridBagLayout exceeds {LIMIT} tracks");
            for i in 0..n {
                tracks[a].push(arr.get(&mut *c, i)?.i32().context("track length")?);
            }
            extent[a] = extent[a].max(n as i32);
        }
    }
    let resolved = place(cells, Some(extent))?;
    let rows = baseline::collect(cells, extent[1].max(resolved[1]) as usize);
    let mut result = [0; 2];
    for a in 0..2 {
        let n = extent[a].max(resolved[a]) as usize;
        let pixels = &mut tracks[a];
        pixels.resize(n, 0);
        let mut weights = vec![0.; n];
        if let Some(v) = manager.payload_field(&mut *c, a + 2)?.anyref().flatten() {
            let arr = v.rooted_array(&mut *c)?.context("GridBag weights")?;
            for i in 0..arr.len(&*c)?.min(n as u32) {
                weights[i as usize] = arr.get(&mut *c, i)?.f64().context("track weight")?;
            }
        }
        // Handle shorter spans first. Preserve insertion order on ties.
        let mut sorted: Vec<_> = cells.iter().collect();
        sorted.sort_by_key(|cell| cell.end[a] - cell.pos[a]);
        for cell in sorted {
            let range = cell.pos[a] as usize..cell.end[a] as usize;
            let w = &mut weights[range.clone()];
            let p = &mut pixels[range];
            let mut total = w.iter().sum::<f64>();
            let mut delta = cell.weight[a] - total;
            if delta > 0. {
                for item in w.iter_mut() {
                    if total <= 0. {
                        break;
                    }
                    let part = *item * delta / total;
                    total -= *item;
                    *item += part;
                    delta -= part;
                }
                w[w.len() - 1] += delta;
            }
            let required = if a == 1 {
                cell.alignment.required(cell, &rows)
            } else {
                cell.needed[a]
            };
            let mut missing = p.iter().copied().fold(required, i32::wrapping_sub);
            if missing > 0 {
                let mut total = w.iter().sum::<f64>();
                for (item, &weight) in p.iter_mut().zip(w.iter()) {
                    if total <= 0. {
                        break;
                    }
                    let part = (weight * missing as f64 / total) as i32;
                    total -= weight;
                    *item = item.wrapping_add(part);
                    missing = missing.wrapping_sub(part);
                }
                p[p.len() - 1] = p[p.len() - 1].wrapping_add(missing);
            }
        }
        result[a] = pixels.iter().copied().fold(0, i32::wrapping_add);
        axis_weights[a] = weights;
    }
    Ok(Grid {
        rows,
        size: result,
        tracks,
        weights: axis_weights,
    })
}
