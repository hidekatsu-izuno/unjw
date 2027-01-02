//! Mutable Java paths share the segment representation used by Java2D clips.
mod area;
mod region;
mod stroke;

use super::{
    clip::path::{Path, Segment},
    *,
};
use unjw_host_wasmtime::MutexExt;
use std::sync::Mutex;

// Combine an outline and its decorations using the same non-zero fill
// operation as Area.add. Normalize overlapping lines even on empty glyphs.
pub(super) fn union_outline(ink: &mut Path, lines: &Path) {
    if ink.commands.is_empty() {
        ink.commands.clone_from(&lines.commands);
        area::apply(ink, None, 0);
    } else {
        area::apply(ink, Some(lines), 1);
    }
}

fn current(path: &Path) -> Option<[f64; 2]> {
    let seg = path.commands.last()?;
    if seg.kind == 4 {
        return path
            .commands
            .iter()
            .rev()
            .find(|s| s.kind == 0)
            .map(|s| s.points[0]);
    }
    Some(seg.points[seg.count() - 1])
}

fn round(single: bool, xy: [f64; 2]) -> [f64; 2] {
    if single {
        xy.map(|v| v as f32 as f64)
    } else {
        xy
    }
}

fn edit(path: &mut Path, op: i32, flags: i32, args: [f64; 6]) -> i32 {
    let single = flags & 1 != 0;
    let [x, y, u, v, a, b] = args;
    let mut kind = op;
    match op {
        5 => {
            path.commands.clear();
            return 0;
        }
        6 => {
            path.rule = flags;
            return 0;
        }
        7 => {
            path.commands.shrink_to_fit();
            return 0;
        }
        8 => {
            for seg in &mut path.commands {
                let n = seg.count();
                for p in &mut seg.points[..n] {
                    let [px, py] = *p;
                    *p = round(single, [x * px + u * py + a, y * px + v * py + b]);
                }
            }
            return 0;
        }
        0..=4 => {}
        _ => return 0,
    }
    let points = [[x, y], [u, v], [a, b]].map(|p| round(single, p));
    if let Some(last) = path.commands.last() {
        if kind == 0 && flags & 2 != 0 {
            if last.kind != 4 && current(path) == Some(points[0]) {
                return 0;
            }
            kind = 1;
        }
        if kind == 0 && last.kind == 0 {
            path.commands.pop();
        } else if kind == 4 && last.kind == 4 {
            return 0;
        }
    } else if kind != 0 {
        return 1;
    }
    path.commands.push(Segment { kind, points });
    0
}

pub fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    stroke::link(linker)?;
    linker.func_wrap(
        abi::MODULE,
        Import::AreaOperation.name(),
        |c: Caller<'_, T>, left: Handle, right: Option<Handle>, op: i32| -> Result<_> {
            // Snapshot the operand before locking the receiver. The operands
            // can refer to the very same object.
            let rhs = right
                .map(|h| get::<Mutex<Path>, _>(&c, &h).map(|p| p.lock_unpoisoned().clone()))
                .transpose()?;
            let mut lhs = get::<Mutex<Path>, _>(&c, &left)?.lock_unpoisoned();
            Ok(i32::from(area::apply(&mut lhs, rhs.as_ref(), op)))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::PathEdit.name(),
        |c: Caller<'_, T>,
         h: Handle,
         op: i32,
         flags: i32,
         x: f64,
         y: f64,
         u: f64,
         v: f64,
         a: f64,
         b: f64|
         -> Result<_> {
            let mut path = get::<Mutex<Path>, _>(&c, &h)?.lock_unpoisoned();
            Ok(edit(&mut path, op, flags, [x, y, u, v, a, b]))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::PathInfo.name(),
        |c: Caller<'_, T>, h: Handle, op: i32| -> Result<_> {
            let path = get::<Mutex<Path>, _>(&c, &h)?.lock_unpoisoned();
            Ok(match op {
                0 => (path.rule as f64, 0., 0., 0.),
                1 => current(&path).map_or((0., 0., 0., 0.), |[x, y]| (x, y, 1., 0.)),
                _ => {
                    let mut lo = [f64::INFINITY; 2];
                    let mut hi = [f64::NEG_INFINITY; 2];
                    for p in path.bounds_points() {
                        for i in 0..2 {
                            lo[i] = lo[i].min(p[i]);
                            hi[i] = hi[i].max(p[i]);
                        }
                    }
                    if lo[0] > hi[0] {
                        (0., 0., 0., 0.)
                    } else {
                        (lo[0], lo[1], hi[0] - lo[0], hi[1] - lo[1])
                    }
                }
            })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::PathQuery.name(),
        |c: Caller<'_, T>, h: Handle, op: i32, x: f64, y: f64, w: f64, height: f64| -> Result<_> {
            let path = get::<Mutex<Path>, _>(&c, &h)?.lock_unpoisoned();
            Ok(i32::from(region::query(
                &path.commands,
                path.rule,
                op,
                [x, y, w, height],
            )))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::PathCursor.name(),
        |mut c: Caller<'_, T>, h: Handle| -> Result<_> {
            let path = get::<Mutex<Path>, _>(&c, &h)?.lock_unpoisoned().clone();
            let len = path.commands.len() as i32;
            Ok((ExternRef::new(&mut c, path.commands)?, path.rule, len))
        },
    )?;
    Ok(())
}
