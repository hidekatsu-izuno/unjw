//! JTree searches visible rows cyclically. The UI retains the complete
//! input even while repeated single characters cycle through equal prefixes.
pub fn find<P, E>(
    count: i32,
    start: i32,
    forward: bool,
    mut probe: impl FnMut(i32) -> Result<Option<P>, E>,
) -> Result<Option<P>, E> {
    if start < 0 || start >= count {
        return Ok(None);
    }
    let mut row = start;
    for _ in 0..count {
        if let Some(p) = probe(row)? {
            return Ok(Some(p));
        }
        row = if forward {
            if row + 1 == count { 0 } else { row + 1 }
        } else if row == 0 {
            count - 1
        } else {
            row - 1
        };
    }
    Ok(None)
}
pub struct Search {
    pub typed: Vec<u16>,
    pub prefix: Vec<u16>,
    pub start: i32,
    pub retry: bool,
}
pub fn advance(
    mut typed: Vec<u16>,
    prefix: Vec<u16>,
    ch: u16,
    elapsed: i64,
    threshold: i64,
    lead: i32,
    count: i32,
) -> Search {
    let fresh = elapsed >= threshold;
    if fresh {
        typed.clear();
    }
    typed.push(ch);
    let cycle = !fresh && prefix.as_slice() == [ch];
    let start = lead.wrapping_add(i32::from(fresh || cycle));
    let retry = (0..count).contains(&start);
    let prefix = if cycle { prefix } else { typed.clone() };
    Search {
        typed,
        prefix,
        start: if retry { start } else { 0 },
        retry,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scan_wraps_in_both_directions() {
        for (forward, expected) in [(true, [2, 0, 1]), (false, [2, 1, 0])] {
            let mut log = vec![];
            let found = find(3, 2, forward, |i| {
                log.push(i);
                Ok::<_, ()>(None::<()>)
            });
            assert_eq!(found, Ok(None));
            assert_eq!(log, expected);
        }
    }
    #[test]
    fn cycle_prefix_before_expiry() {
        let s = advance(vec![65], vec![65], 65, 100, 1000, 2, 3);
        assert_eq!(s.start, 0);
        assert!(!s.retry);
        assert_eq!(s.prefix, [65]);
        let s = advance(s.typed, s.prefix, 66, 120, 1000, 1, 3);
        assert_eq!(s.prefix, [65, 65, 66]);
        let s = advance(s.typed, s.prefix, 67, 1000, 1000, 0, 3);
        assert_eq!(s.prefix, [67]);
        assert_eq!(s.start, 1);
    }
}
