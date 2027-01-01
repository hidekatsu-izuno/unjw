//! UTF-16 stream produced by HTMLReader callbacks. Paragraph termination
//! is delayed until another block or a visible inline item arrives.
use super::Tag;
const HIDDEN: i32 = 1;
const PRE: i32 = 2;
const PENDING: i32 = 4;
const BODY: i32 = 8;
const VISIBLE: i32 = 16;
pub const TITLE: i32 = 32;
pub const STYLE: i32 = 64;
const SCRIPT: i32 = 128;
pub fn accept(units: &[u16], op: i32, mut state: i32) -> (Vec<u16>, i32) {
    if op == 4 {
        return (units.to_vec(), state);
    }
    let mut out = vec![];
    if op == 0 && state & (TITLE | HIDDEN | STYLE | SCRIPT) != 0 {
        return (out, state);
    }
    let tag = Tag(if op == 0 {
        String::new()
    } else {
        String::from_utf16_lossy(units)
    });
    match (op, tag.0.as_str()) {
        (1, "head") => state |= HIDDEN,
        (2, "head") => state &= !HIDDEN,
        (1, "style") => state |= STYLE,
        (2, "style") => state &= !STYLE,
        (1, "script") => state |= SCRIPT,
        (2, "script") => state &= !SCRIPT,
        (1, "title") => {
            state |= TITLE;
            out.push(32);
        }
        (2, "title") => {
            state &= !TITLE;
            out.push(32);
        }
        (1, "body") => {
            state |= BODY;
            state &= !HIDDEN;
            out.push(10);
        }
        (1, "pre") => {
            state |= PRE;
            if state & VISIBLE != 0 {
                state |= PENDING;
            }
        }
        (2, "pre") => {
            state &= !PRE;
            state |= PENDING;
        }
        (1 | 2, _) if tag.is_block() && state & VISIBLE != 0 => state |= PENDING,
        // These empty tags update metadata without occupying a document position.
        (3, "area" | "base" | "param" | "map" | "option") => {}
        // A special element, including a preserved unknown tag, occupies one position.
        (0 | 3, _) => {
            if state & BODY == 0 && state & HIDDEN == 0 {
                out.push(10);
                state |= BODY;
            }
            if state & PENDING != 0 {
                out.push(10);
                state &= !PENDING;
            }
            if op == 0 {
                out.extend_from_slice(units);
            } else {
                out.push(32);
            }
            state |= VISIBLE;
        }
        _ => {}
    }
    (out, state)
}
#[test]
fn reader_keeps_one_paragraph_break_and_no_trailing_newline() {
    let mut state = 0;
    let mut result = vec![];
    for (op, s) in [
        (1, "head"),
        (2, "head"),
        (1, "body"),
        (1, "p"),
        (0, "one"),
        (2, "p"),
        (1, "p"),
        (0, "two"),
        (2, "p"),
    ] {
        let (u, next) = accept(&s.encode_utf16().collect::<Vec<_>>(), op, state);
        state = next;
        result.extend(u);
    }
    assert_eq!(String::from_utf16(&result).unwrap(), "\none\ntwo");
}
