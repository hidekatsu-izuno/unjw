//! Splice parser events, keeping the original attribute objects and text.
//! The fragment's implicit document, head and body belong to its parser.
use super::structure::Structure;
use std::ops::Range;

#[derive(Clone)]
pub struct Token<A> {
    pub kind: i32,
    pub tag: String,
    pub end: i32,
    pub value: A,
}

fn closing<A>(events: &[Token<A>], index: usize) -> Option<usize> {
    let item = events.get(index)?;
    if item.kind != 1 {
        return Some(index);
    }
    let mut depth = 0;
    for (i, event) in events.iter().enumerate().skip(index + 1) {
        if event.tag != item.tag {
            continue;
        }
        match event.kind {
            1 => depth += 1,
            2 if depth == 0 => return Some(i),
            2 => depth -= 1,
            _ => {}
        }
    }
    None
}

pub fn edit<A: Copy>(
    events: &mut Vec<Token<A>>,
    fragment: &[Token<A>],
    op: i32,
    name: &str,
    start: i32,
    end: i32,
    len: i32,
) -> bool {
    let mut structure = Structure::<usize>::default();
    for (i, t) in events.iter().enumerate() {
        structure.accept(t.kind, &t.tag, Some(i), t.end);
    }
    let Some(first) = structure
        .finish(len)
        .into_iter()
        .find(|e| e.start == start && e.end == end && e.name == name)
        .and_then(|e| e.attrs)
    else {
        return false;
    };
    let Some(last) = closing(events, first) else {
        return false;
    };
    let region = match op {
        0 if first < last => first + 1..last,
        1 => first..last + 1,
        2 if first < last => first + 1..first + 1,
        3 if first < last => last..last,
        4 => first..first,
        5 => last + 1..last + 1,
        _ => return false,
    };
    let Some(body) = fragment.iter().position(|e| e.kind == 1 && e.tag == "body") else {
        return false;
    };
    let limit = closing(fragment, body).unwrap_or(fragment.len());
    if limit <= body + 1 {
        return false;
    }
    events.splice(region, fragment[body + 1..limit].iter().cloned());
    true
}

/// Preserve document positions outside the changed interval.
pub fn changed(old: &[u16], new: &[u16]) -> (Range<usize>, Range<usize>) {
    let prefix = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let suffix = old[prefix..]
        .iter()
        .rev()
        .zip(new[prefix..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    (prefix..old.len() - suffix, prefix..new.len() - suffix)
}

#[test]
fn nested_replacements_keep_adjacent_blocks() {
    let mut events = vec![];
    for (kind, tag, end) in [
        (1, "head", 0),
        (2, "head", 0),
        (1, "body", 1),
        (1, "div", 1),
        (1, "div", 1),
        (0, "", 2),
        (2, "div", 2),
        (2, "div", 2),
        (1, "p", 2),
        (0, "", 4),
        (2, "p", 4),
        (2, "body", 4),
    ] {
        events.push(Token {
            kind,
            tag: tag.into(),
            end,
            value: events.len(),
        });
    }
    let fragment = [events[2].clone(), events[9].clone(), events[11].clone()];
    assert!(edit(&mut events, &fragment, 0, "div", 1, 3, 4));
    assert_eq!(
        events.iter().map(|e| e.value).collect::<Vec<_>>(),
        [0, 1, 2, 3, 9, 7, 8, 9, 10, 11]
    );
    assert_eq!(
        changed(&[10, 65, 66, 67], &[10, 65, 70, 71, 67]),
        (2..3, 2..4)
    );
}
