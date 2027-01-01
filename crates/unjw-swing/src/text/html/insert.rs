//! Insert a parsed fragment into a retained HTMLReader event stream. Positions
//! are UTF-16 offsets. A paragraph's initial line break is not part of its text.
use super::edit::Token;

pub fn insert<A: Copy, E>(
    events: &mut Vec<Token<A>>,
    fragment: &[Token<A>],
    tag: &str,
    offset: i32,
    pop: usize,
    push: usize,
    mut split: impl FnMut(A, i32) -> Result<(Option<A>, Option<A>), E>,
) -> Result<bool, E> {
    let Some(body) = fragment.iter().position(|e| e.kind == 1 && e.tag == "body") else {
        return Ok(false);
    };
    let last = fragment
        .iter()
        .rposition(|e| e.kind == 2 && e.tag == "body")
        .unwrap_or(fragment.len());
    if last <= body + 1 {
        return Ok(false);
    }
    let content = &fragment[body + 1..last];
    let Some(first) = content
        .iter()
        .position(|e| tag.is_empty() || matches!(e.kind, 1 | 3) && e.tag == tag)
    else {
        return Ok(false);
    };
    let mut added = Vec::new();
    let mut depth = 0;
    for item in &content[first..] {
        match item.kind {
            1 => depth += 1,
            2 if depth == 0 => continue,
            2 => depth -= 1,
            _ => {}
        }
        added.push(item.clone());
    }
    if events.is_empty() {
        events.extend_from_slice(&fragment[..=body]);
        events.extend(added);
        events.extend_from_slice(&fragment[last..]);
        return Ok(true);
    }
    let mut open = vec![];
    let mut index = events.len();
    let mut after = None;
    let mut at_start = false;
    for (i, item) in events.iter().enumerate() {
        match item.kind {
            1 => open.push(i),
            2 if item.tag == "body" => {
                index = i;
                break;
            }
            2 => {
                open.pop();
            }
            0 | 3 if item.end >= offset => {
                index = i;
                if item.kind == 0 {
                    let (left, right) = split(item.value, item.end - offset)?;
                    at_start = left.is_none();
                    if let Some(value) = left {
                        let mut part = item.clone();
                        part.value = value;
                        part.end = offset;
                        events[i] = part;
                        index += 1;
                    }
                    after = right;
                } else if item.end == offset {
                    index += 1;
                }
                break;
            }
            _ => {}
        }
    }
    if let Some(value) = after {
        if at_start {
            events[index].value = value;
        } else {
            events.insert(
                index,
                Token {
                    kind: 0,
                    tag: String::new(),
                    value,
                    end: offset,
                },
            );
        }
    }
    let mut closes = Vec::new();
    let mut reopens = Vec::new();
    for &i in open.iter().rev().take(pop) {
        let start = &events[i];
        if matches!(start.tag.as_str(), "body" | "html") {
            break;
        }
        if at_start && index == i + 1 {
            index = i;
            continue;
        }
        let mut end = start.clone();
        end.kind = 2;
        closes.push(end);
        reopens.push(start.clone());
    }
    // On a push, enter the next existing branch before inserting the run.
    for _ in 0..push {
        if let Some(next) = events[index..].iter().position(|t| t.kind == 1) {
            index += next + 1;
        } else {
            break;
        }
    }
    events.splice(
        index..index,
        closes
            .into_iter()
            .chain(added)
            .chain(reopens.into_iter().rev()),
    );
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tokens(items: &[(i32, &str, i32, &'static str)]) -> Vec<Token<&'static str>> {
        items
            .iter()
            .map(|&(kind, name, end, value)| Token {
                kind,
                tag: name.into(),
                end,
                value,
            })
            .collect()
    }
    #[test]
    fn paragraph_splits_only_when_text_precedes_the_insertion() {
        let source = tokens(&[
            (1, "body", 1, ""),
            (1, "p", 1, ""),
            (0, "", 5, "abcd"),
            (2, "p", 5, ""),
            (2, "body", 5, ""),
        ]);
        for (offset, expected) in [(1, "[abcd][abcd]"), (3, "[ab][abcd][cd]")] {
            let mut dest = source.clone();
            assert!(
                insert(&mut dest, &source, "p", offset, 1, 0, |text, n| {
                    let (left, right) = text.split_at(text.len() - n as usize);
                    Ok::<_, ()>((
                        (!left.is_empty()).then_some(left),
                        (!right.is_empty()).then_some(right),
                    ))
                })
                .unwrap()
            );
            let actual: String = dest
                .iter()
                .map(|e| match (e.kind, e.tag.as_str()) {
                    (1, "p") => "[",
                    (2, "p") => "]",
                    _ => e.value,
                })
                .collect();
            assert_eq!(actual, expected);
        }
    }
}
