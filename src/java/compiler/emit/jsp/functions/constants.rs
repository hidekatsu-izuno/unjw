//! Fold only pure JSTL operations. Preserve the Integer returned by length
//! and indexOf (an EL integer literal would instead box as Long).
use super::{Function, Value};

pub(super) enum Constant {
    Text(String),
    Int(i32),
    Bool(bool),
}

// Bound expansion before allocating, including modified UTF-8 constants.
const LIMIT: usize = u16::MAX as usize / 2;

fn text(value: &Value) -> Option<&str> {
    match value {
        Value::Literal(s) => Some(s),
        Value::Null => Some(""),
        _ => None,
    }
}

pub(in super::super) fn index(value: &Value) -> Option<i32> {
    match value {
        // Number.intValue truncates longs and saturates floating point
        // values. A string instead has to fit the signed decimal range.
        Value::Integer(n) => Some(*n as i32),
        Value::Double(n) => Some(*n as i32),
        Value::Null => Some(0),
        Value::Literal(s) if s.is_empty() => Some(0),
        Value::Literal(s) => s.parse().ok(),
        _ => None,
    }
}

fn tokens(parts: &[Value], mut visit: impl FnMut(&str) -> Option<()>) -> Option<()> {
    let input = text(&parts[0])?;
    let separators = text(&parts[1])?;
    if input.is_empty() {
        return visit("");
    }
    // StringTokenizer uses code points, including supplementary delimiters.
    let delimiters: std::collections::HashSet<_> = separators.chars().collect();
    for part in input
        .split(|ch| delimiters.contains(&ch))
        .filter(|s| !s.is_empty())
    {
        visit(part)?;
    }
    Some(())
}

pub(super) fn fold(op: Function, args: &[Value], raw: bool) -> Option<Constant> {
    use Constant::*;
    use Function::*;
    if op == Length
        && let Value::Collection(literal) = &args[0]
    {
        return Some(Int(literal.constant_len()?.try_into().ok()?));
    }
    if let Value::Function(Split, parts, _) = &args[0] {
        return match op {
            Length => {
                let mut count = 0i32;
                tokens(parts, |_| {
                    count = count.checked_add(1)?;
                    Some(())
                })?;
                Some(Int(count))
            }
            Join if !raw => {
                let delimiter = text(&args[1])?;
                let mut result = String::new();
                tokens(parts, |part| {
                    let sep = if result.is_empty() { "" } else { delimiter };
                    if result
                        .len()
                        .checked_add(sep.len())?
                        .checked_add(part.len())?
                        > LIMIT
                    {
                        return None;
                    }
                    result.push_str(sep);
                    result.push_str(part);
                    Some(())
                })?;
                Some(Text(result))
            }
            _ => None,
        };
    }
    let input = text(&args[0])?;
    let arg = || text(&args[1]);
    // Leave strings that escape as objects to the regular implementation:
    // replacing them with interned constants can change reference equality.
    let result = match op {
        Length => return Some(Int(input.encode_utf16().count().try_into().ok()?)),
        Index => {
            return Some(Int(match input.find(arg()?) {
                Some(i) => input[..i].encode_utf16().count().try_into().ok()?,
                None => -1,
            }));
        }
        Contains => return Some(Bool(input.contains(arg()?))),
        Starts => return Some(Bool(input.starts_with(arg()?))),
        Ends => return Some(Bool(input.ends_with(arg()?))),
        _ if raw => return None,
        Trim => input.trim_matches(|c| c <= ' ').to_owned(),
        Before => input.split_once(arg()?).map_or("", |(s, _)| s).to_owned(),
        After => input.split_once(arg()?).map_or("", |(_, s)| s).to_owned(),
        Substring => {
            let start = index(&args[1])?.max(0) as usize;
            let end = index(&args[2])?;
            let units: Vec<_> = input.encode_utf16().collect();
            let end = if end < 0 {
                units.len()
            } else {
                (end as usize).min(units.len())
            };
            // Java permits splitting a surrogate pair. Keep that case in Java.
            String::from_utf16(&units[start.min(end)..end]).ok()?
        }
        Replace => {
            let needle = arg()?;
            let replacement = text(&args[2])?;
            if needle.is_empty() {
                input.to_owned()
            } else {
                let growth = replacement.len().saturating_sub(needle.len());
                if growth > 0
                    && input
                        .len()
                        .checked_add(growth.checked_mul(input.matches(needle).count())?)?
                        > LIMIT
                {
                    return None;
                }
                input.replace(needle, replacement)
            }
        }
        _ => return None,
    };
    (result.len() <= LIMIT).then_some(Text(result))
}

#[cfg(test)]
mod tests {
    use super::{Constant::*, Function::*, *};

    fn s(text: &str) -> Value {
        Value::Literal(text.into())
    }

    #[test]
    fn folded_functions_emit_the_same_servlet_as_literal_results() {
        use super::super::super::{PageSettings, Part, servlet};
        let emit = |values: Vec<Value>| {
            let parts: Vec<_> = values.into_iter().map(Part::Expression).collect();
            servlet(
                "example/Page",
                17,
                PageSettings {
                    script_parent: None,
                    content_type: "text/plain",
                    buffer: 8192,
                    auto_flush: true,
                    info: None,
                    error_page: None,
                    is_error_page: false,
                    error_context: false,
                    session: false,
                    strict_el: false,
                    dynamic_page: false,
                    page_map: false,
                    custom_tags: false,
                    resolve_items: false,
                    deferred_names: &Default::default(),
                    classic_tags: &Default::default(),
                    id_consumers: &Default::default(),
                    invocation: false,
                },
                &parts,
                &mut Default::default(),
                &mut None,
                || panic!("constant expression triggered a bean scan"),
            )
            .unwrap()
        };
        let actual = emit(vec![
            Value::function("fn", "indexOf", vec![s("a😀b"), s("b")]).unwrap(),
            Value::function(
                "fn",
                "join",
                vec![
                    Value::function("fn", "split", vec![s("a,b"), s(",")]).unwrap(),
                    s("/"),
                ],
            )
            .unwrap(),
            Value::function("fn", "contains", vec![s("abc"), s("b")]).unwrap(),
            Value::function(
                "fn",
                "substring",
                vec![s("a😀b"), Value::Integer(1), Value::Integer(3)],
            )
            .unwrap(),
        ]);
        let expected = emit(vec![s("3"), s("a/b"), s("true"), s("😀")]);
        assert_eq!(actual, expected);
    }

    #[test]
    fn narrow_numbers_but_parse_strings_as_integers() {
        assert_eq!(index(&Value::Integer(4294967297)), Some(1));
        assert_eq!(index(&Value::Double(-1.9)), Some(-1));
        assert_eq!(index(&Value::Double(f64::INFINITY)), Some(i32::MAX));
        assert_eq!(index(&Value::Double(f64::NAN)), Some(0));
        assert_eq!(index(&s("2147483648")), None);
        assert_eq!(index(&s("1.9")), None);
        assert_eq!(index(&Value::Boolean(true)), None);
        assert_eq!(index(&Value::Null), Some(0));
        assert_eq!(index(&s("")), Some(0));
    }

    #[test]
    fn utf16_offsets_and_java_trim() {
        assert!(matches!(
            fold(Index, &[s("😀abc"), s("b")], true),
            Some(Int(3))
        ));
        assert!(matches!(fold(Length, &[s("😀")], true), Some(Int(2))));
        assert!(fold(Substring, &[s("😀"), s("1"), s("2")], false).is_none());
        assert!(matches!(fold(Trim, &[s("\t x\u{a0} ")],false),Some(Text(v)) if v=="x\u{a0}"));
    }

    #[test]
    fn split_is_folded_only_as_an_intermediate() {
        let parts = |a: &str| Value::Function(Split, vec![s(a), s("😀,")], "fn".into());
        assert!(matches!(fold(Length, &[parts("")], true), Some(Int(1))));
        assert!(matches!(fold(Length, &[parts("😀,,")], true), Some(Int(0))));
        assert!(matches!(fold(Join,&[parts("a😀,b"),s("/")],false),Some(Text(v)) if v=="a/b"));
        assert!(fold(Join, &[parts("a,b"), s("/")], true).is_none());
        assert!(fold(Replace, &[s("aaa"), s("a"), s(&"x".repeat(LIMIT))], false).is_none());
        assert!(fold(Upper, &[s("i")], false).is_none());
    }
}
