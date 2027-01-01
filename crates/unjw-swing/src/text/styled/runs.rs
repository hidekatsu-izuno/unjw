//! A paragraph and a character run end immediately after their final UTF-16
//! unit. The last unit in the element tree is the document's implicit newline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span<A> {
    pub end: i32,
    pub attrs: A,
}
pub fn at<A>(spans: &[Span<A>], pos: i32) -> usize {
    spans
        .partition_point(|s| s.end <= pos)
        .min(spans.len().saturating_sub(1))
}
fn split<A: Copy>(spans: &mut Vec<Span<A>>, pos: i32) -> usize {
    let i = spans.partition_point(|s| s.end <= pos);
    if i < spans.len() && pos > 0 && (i == 0 || spans[i - 1].end != pos) {
        spans.insert(
            i,
            Span {
                end: pos,
                attrs: spans[i].attrs,
            },
        );
        i + 1
    } else {
        i
    }
}
pub fn apply<A: Copy, E>(
    spans: &mut Vec<Span<A>>,
    start: i32,
    len: i32,
    paragraph: bool,
    mut update: impl FnMut(A) -> Result<A, E>,
) -> Result<(), E> {
    if spans.is_empty() || !paragraph && len <= 0 {
        return Ok(());
    }
    let end = start.saturating_add(len);
    let (a, b) = if paragraph {
        (
            at(spans, start),
            at(spans, end.saturating_sub(1).max(start)) + 1,
        )
    } else {
        (split(spans, start), split(spans, end))
    };
    for span in &mut spans[a..b] {
        span.attrs = update(span.attrs)?;
    }
    Ok(())
}
pub fn insert<A: Copy>(
    paragraphs: &mut Vec<Span<A>>,
    runs: &mut Vec<Span<A>>,
    start: i32,
    units: &[u16],
    attrs: A,
) {
    if units.is_empty() {
        return;
    }
    let len = units.len() as i32;
    let p = at(paragraphs, start);
    let i = split(runs, start);
    for span in paragraphs[p..].iter_mut().chain(&mut runs[i..]) {
        span.end += len;
    }
    let paragraph = paragraphs[p].attrs;
    let mut breaks: Vec<_> = units
        .iter()
        .enumerate()
        .filter_map(|(j, &u)| (u == 10).then_some(start + j as i32 + 1))
        .collect();
    paragraphs.splice(
        p..p,
        breaks.iter().map(|&end| Span {
            end,
            attrs: paragraph,
        }),
    );
    if breaks.last() != Some(&(start + len)) {
        breaks.push(start + len);
    }
    runs.splice(i..i, breaks.into_iter().map(|end| Span { end, attrs }));
}
pub fn remove<A: Copy>(
    paragraphs: &mut Vec<Span<A>>,
    runs: &mut Vec<Span<A>>,
    start: i32,
    len: i32,
) {
    if len <= 0 {
        return;
    }
    let end = start + len;
    let i = split(runs, start);
    let j = split(runs, end);
    runs.drain(i..j);
    let p = at(paragraphs, start);
    let q = at(paragraphs, end);
    if p < q {
        let keep = if p == 0 {
            start != 0
        } else {
            paragraphs[p - 1].end != start
        };
        if keep {
            paragraphs[q].attrs = paragraphs[p].attrs;
        }
        paragraphs.drain(p..q);
    }
    for span in paragraphs[p..].iter_mut().chain(&mut runs[i..]) {
        span.end -= len;
    }
}
pub fn join<A: Copy, E>(
    paragraphs: &[Span<A>],
    runs: &mut Vec<Span<A>>,
    start: i32,
    len: i32,
    mut equal: impl FnMut(A, A) -> Result<bool, E>,
) -> Result<(), E> {
    let first = at(paragraphs, start);
    let last = at(paragraphs, start + len);
    let mut p = first;
    let mut i = if first == 0 {
        1
    } else {
        at(runs, paragraphs[first - 1].end) + 1
    };
    while i < runs.len() && runs[i - 1].end < paragraphs[last].end {
        if runs[i - 1].end == paragraphs[p].end {
            p += 1;
            i += 1;
        } else if equal(runs[i - 1].attrs, runs[i].attrs)? {
            runs[i - 1].end = runs.remove(i).end;
        } else {
            i += 1;
        }
    }
    Ok(())
}
#[test]
fn edit_across_lines_retains_sentinel_and_local_styles() {
    let mut p = vec![Span { end: 1, attrs: 1 }];
    let mut r = vec![Span { end: 1, attrs: 0 }];
    insert(&mut p, &mut r, 0, &[65, 10, 66, 67], 0);
    join(&p, &mut r, 0, 4, |a, b| Ok::<_, ()>(a == b)).unwrap();
    assert_eq!(p.iter().map(|v| v.end).collect::<Vec<_>>(), [2, 5]);
    assert_eq!(r.len(), 2);
    apply(&mut r, 1, 2, false, |_| Ok::<_, ()>(7)).unwrap();
    assert_eq!(r.iter().map(|v| v.end).collect::<Vec<_>>(), [1, 2, 3, 5]);
    remove(&mut p, &mut r, 1, 2);
    join(&p, &mut r, 1, 0, |a, b| Ok::<_, ()>(a == b)).unwrap();
    assert_eq!(p, [Span { end: 3, attrs: 1 }]);
    assert_eq!(r, [Span { end: 3, attrs: 0 }]);
}
