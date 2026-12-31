//! Application CharacterIterators can change without setText. Request only
//! enough live UTF-16 to resolve one navigation operation. Never accept a
//! partial rule match at a window edge.
use super::*;

type Reply = (i32, i32, i32, i32);

#[allow(clippy::too_many_arguments)]
pub(super) fn navigate<T>(
    mut caller: Caller<'_, T>,
    chars: GuestArray,
    locale: Rooted<StructRef>,
    kind: i32,
    release: i32,
    begin: i32,
    end: i32,
    current: i32,
    op: i32,
    input: i32,
    from: i32,
) -> Result<Reply> {
    ensure!(
        (abi::CHARACTER..=abi::SENTENCE).contains(&kind)
            && !(kind == abi::CHARACTER && release >= 21),
        "invalid live break rules"
    );
    let done = |result, next| Ok((result, next, 0, 0));
    let pivot = match op {
        abi::FIRST => return done(begin, begin),
        abi::LAST => return done(end, end),
        abi::STEP => current,
        _ => input,
    };
    if !(begin..=end).contains(&pivot) || begin < 0 {
        return done(abi::INVALID, current);
    }
    if op == abi::BOUNDARY && input == begin {
        return done(1, current);
    }
    let forward = op == abi::FOLLOWING || op == abi::STEP && input > 0;
    if forward && pivot == end || !forward && pivot == begin {
        return done(abi::DONE, current);
    }
    let thai =
        matches!(kind, abi::WORD | abi::LINE) && locale::language(&mut caller, &locale)? == "th"
            && super::dictionary::available();
    let text = units(&mut caller, &chars)?;
    let width = i32::try_from(text.len())?;
    let grow = || {
        let radius = width.saturating_mul(2).max(16);
        let left = begin.max(pivot.saturating_sub(radius));
        let right = end.min(pivot.saturating_add(radius));
        Ok((0, 0, left, right - left))
    };
    if width == 0 {
        return grow();
    }
    let to = from.checked_add(width).context("invalid window size")?;
    ensure!(
        begin <= from && from <= pivot && pivot <= to && to <= end,
        "invalid break window"
    );
    let rules = Rules::load(release_index(release)?, kind, thai);
    let start = if from == begin {
        0
    } else {
        // Include the boundary immediately before pivot in the result.
        // For surrogate pairs never restart in the middle of the pair.
        let mut cursor = (pivot - from) as usize;
        if cursor > 0 {
            cursor -= super::super::string_case::point_before(&text, cursor).1;
        }
        let Some(index) = rules.restart(&text, cursor, kind == abi::LINE) else {
            return grow();
        };
        index
    };
    let mut limit = text.len();
    if to < end && (0xd800..=0xdbff).contains(&text[limit - 1]) {
        limit -= 1;
    }
    let data = Boundaries::segment(
        &text[start..limit],
        kind,
        release,
        from + start as i32,
        thai,
        to == end,
    )?;
    let last = *data.positions.last().unwrap();
    if last < pivot {
        return grow();
    }
    let (result, next) = data.navigate(op, current, input)?;
    if result == abi::DONE && (forward && to < end || !forward && from > begin) {
        return grow();
    }
    done(result, next)
}
