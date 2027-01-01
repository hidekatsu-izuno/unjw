//! Compute model ranges in UTF-16 units. The guest applies edits on Document
//! and caret movement on JTextComponent, preserving application overrides.
use super::COMMANDS;

fn boundary(units: &[u16], at: usize, forward: bool) -> usize {
    if forward {
        if at >= units.len() {
            return units.len();
        }
        at + 1
            + usize::from(
                (0xd800..=0xdbff).contains(&units[at])
                    && units
                        .get(at + 1)
                        .is_some_and(|u| (0xdc00..=0xdfff).contains(u)),
            )
    } else {
        if at == 0 {
            return 0;
        }
        at - 1
            - usize::from(
                at > 1
                    && (0xdc00..=0xdfff).contains(&units[at - 1])
                    && (0xd800..=0xdbff).contains(&units[at - 2]),
            )
    }
}
fn mark(unit: u16) -> bool {
    matches!(unit,0x0300..=0x036f|0x1ab0..=0x1aff|0x1dc0..=0x1dff|0x20d0..=0x20ff|0x3099..=0x309a|0xfe00..=0xfe0f|0xfe20..=0xfe2f)
}
fn character(units: &[u16], at: usize, forward: bool) -> usize {
    let mut i = boundary(units, at, forward);
    while i > 0 && i < units.len() && mark(units[i]) {
        i = boundary(units, i, forward);
    }
    i
}
fn kind(u: u16) -> u8 {
    match char::from_u32(u as u32) {
        Some(c) if c.is_whitespace() => 0,
        Some(c) if !c.is_alphanumeric() && c != '_' && !mark(u) => 2,
        _ => 1,
    }
}
fn word(units: &[u16], pos: usize) -> (usize, usize) {
    if units.is_empty() {
        return (0, 0);
    }
    let mut i = pos.min(units.len() - 1);
    let k = kind(units[i]);
    let mut j = i + 1;
    if k != 2 {
        while i > 0 && kind(units[i - 1]) == k {
            i -= 1;
        }
        while j < units.len() && kind(units[j]) == k {
            j += 1;
        }
    }
    (i, j)
}
fn line(units: &[u16], pos: usize) -> (usize, usize) {
    (
        units[..pos]
            .iter()
            .rposition(|&u| u == 10)
            .map_or(0, |i| i + 1),
        units[pos..]
            .iter()
            .position(|&u| u == 10)
            .map_or(units.len(), |i| pos + i),
    )
}
pub fn range(units: &[u16], index: i32, dot: i32, mark: i32) -> (i32, i32) {
    let n = units.len();
    let dot = (dot.max(0) as usize).min(n);
    let mark = (mark.max(0) as usize).min(n);
    let Some(&(_, name)) = COMMANDS.get(index as usize) else {
        return (dot as i32, dot as i32);
    };
    let pos = if name.starts_with("delete-") {
        dot.min(mark)
    } else {
        dot
    };
    let (start, end) = line(units, pos);
    let para = (end + 1).min(n);
    let (a, b) = word(units, pos);
    let edge = match name
        .strip_prefix("selection-")
        .or_else(|| name.strip_prefix("caret-"))
        .unwrap_or(name)
    {
        "delete-previous" | "delete-next" if dot != mark => dot.max(mark),
        "delete-previous" | "backward" => character(units, pos, false),
        "delete-next" | "forward" => character(units, pos, true),
        "next-word" | "delete-next-word" => {
            let mut i = if pos >= n { n } else { b };
            let max = if name.starts_with("delete-") && pos != end {
                end
            } else {
                n
            };
            while i < max && kind(units[i]) == 0 {
                i += 1;
            }
            i.min(max)
        }
        "previous-word" | "delete-previous-word" => {
            let mut i = pos;
            let min = if name.starts_with("delete-") && pos != start {
                start
            } else {
                0
            };
            while i > min && kind(units[i - 1]) == 0 {
                i -= 1;
            }
            if i == min {
                min
            } else {
                word(units, i - 1).0.max(min)
            }
        }
        "begin-word" => a,
        "end-word" => b,
        "begin-line" | "begin-paragraph" | "page-left" => start,
        "end-line" | "page-right" => end,
        "end-paragraph" => para,
        "up" | "page-up" | "begin-line-and-up" => {
            if name.ends_with("and-up") && pos != start {
                start
            } else if start == 0 {
                0
            } else {
                (line(units, start - 1).0 + (pos - start)).min(start - 1)
            }
        }
        "down" | "page-down" | "end-line-and-down" => {
            if name.ends_with("and-down") && pos != end {
                end
            } else {
                (para + (pos - start)).min(line(units, para).1)
            }
        }
        "begin" => 0,
        "end" => n,
        "select-word" => return (a as i32, b as i32),
        "select-line" => return (start as i32, end as i32),
        "select-paragraph" => return (start as i32, para as i32),
        "select-all" => return (0, n as i32),
        _ => pos,
    };
    if name.starts_with("delete-") {
        (pos.min(edge) as i32, pos.max(edge) as i32)
    } else {
        (edge as i32, i32::from(name.starts_with("selection-")))
    }
}
