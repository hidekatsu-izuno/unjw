//! BasicOptionPaneUI wraps at ordinary spaces, using Java UTF-16 indices.
//! Newlines are processed separately from the width-based wrapping policy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Line {
    Label,
    Break,
    VerticalBox,
    WrappedLabel,
}
pub fn lines<E>(
    text: &[u16],
    max: i32,
    wrap_only: bool,
    mut emit: impl FnMut(Line, &[u16]) -> Result<(), E>,
) -> Result<(), E> {
    if wrap_only {
        let mut remaining = text;
        while !remaining.is_empty() {
            if remaining.len() as i64 > i64::from(max) {
                let boundary = max.max(0) as usize;
                let split = remaining
                    .get(..=boundary)
                    .and_then(|prefix| prefix.iter().rposition(|&v| v == 32))
                    .filter(|&i| i != 0)
                    .or_else(|| {
                        remaining[boundary..]
                            .iter()
                            .position(|&v| v == 32)
                            .map(|i| i + boundary)
                    });
                if let Some(i) = split.filter(|&i| i > 0) {
                    emit(Line::WrappedLabel, &remaining[..i])?;
                    remaining = &remaining[i + 1..];
                    continue;
                }
            }
            emit(Line::WrappedLabel, remaining)?;
            break;
        }
        return Ok(());
    }
    let mut rest = text;
    let mut count = 0;
    while !rest.is_empty() {
        let n = rest.iter().position(|&v| v == 10).unwrap_or(rest.len());
        let kind = if n == 0 {
            Line::Break
        } else if n as i64 > i64::from(max) {
            Line::VerticalBox
        } else {
            Line::Label
        };
        emit(kind, &rest[..n])?;
        if n == rest.len() {
            break;
        }
        if count > 200 {
            emit(Line::Label, &[46, 46, 46])?;
            break;
        }
        count += 1;
        rest = &rest[n + 1..];
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wraps_words_and_keeps_hard_breaks() {
        let mut out = Vec::new();
        let mut record = |kind, units: &[u16]| {
            out.push((kind, String::from_utf16(units).unwrap()));
            Ok::<_, ()>(())
        };
        lines(
            &"A\n\nlong line".encode_utf16().collect::<Vec<_>>(),
            3,
            false,
            &mut record,
        )
        .unwrap();
        lines(
            &"one two three".encode_utf16().collect::<Vec<_>>(),
            4,
            true,
            &mut record,
        )
        .unwrap();
        assert_eq!(
            out,
            vec![
                (Line::Label, "A".into()),
                (Line::Break, "".into()),
                (Line::VerticalBox, "long line".into()),
                (Line::WrappedLabel, "one".into()),
                (Line::WrappedLabel, "two".into()),
                (Line::WrappedLabel, "three".into())
            ]
        );
    }
}
