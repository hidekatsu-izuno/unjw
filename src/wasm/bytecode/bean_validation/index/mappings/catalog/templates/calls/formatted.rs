//! Recognize a literal format string and the fresh Object[] emitted by javac.
//! Do not follow stored arrays, arbitrary conversions, or application calls.
use super::*;
use crate::java::classfile::{MethodRef, Number};
use crate::wasm::bytecode::arrays::Element;

struct Format<'a> {
    literal: String,
    args: Vec<(usize, Operand<'a>)>,
    start: usize,
}

fn parse<'a>(mut ops: &'a [(usize, Op)], target: &MethodRef) -> Option<Format<'a>> {
    if target.class != "java/lang/String" {
        return None;
    }
    match (target.name.as_str(), target.descriptor.as_str()) {
        ("formatted", "([Ljava/lang/Object;)Ljava/lang/String;")
        | ("format", "(Ljava/lang/String;[Ljava/lang/Object;)Ljava/lang/String;")
        | (
            "format",
            "(Ljava/util/Locale;Ljava/lang/String;[Ljava/lang/Object;)Ljava/lang/String;",
        ) => {}
        _ => return None,
    }
    let mut args = Vec::new();
    while let [
        rest @ ..,
        (
            _,
            Op::ArrayAccess {
                element: Element::Reference,
                write: true,
            },
        ),
    ] = ops
    {
        ops = rest;
        if let [rest @ .., (_, Op::Call { method: boxing, .. })] = ops
            && boxing.name == "valueOf"
            && Primitive::by_wrapper(&boxing.class)?.factory_descriptor() == boxing.descriptor
        {
            ops = rest;
        }
        let value = operand(&mut ops)?;
        let [
            rest @ ..,
            (
                _,
                Op::Duplicate {
                    width: 1,
                    beneath: 0,
                },
            ),
            (_, Op::Constant(Number::Int(index))),
        ] = ops
        else {
            return None;
        };
        args.push((usize::try_from(*index).ok()?, value));
        ops = rest;
    }
    let [
        ..,
        (_, Op::String(raw)),
        (_, Op::Constant(Number::Int(count))),
        (_, Op::NewReferenceArray { component, .. }),
    ] = ops
    else {
        return None;
    };
    if component != "java/lang/Object"
        || usize::try_from(*count).ok()? != args.len()
        || !args
            .iter()
            .rev()
            .enumerate()
            .all(|(i, (index, _))| i == *index)
    {
        return None;
    }
    let literal = String::from_utf16(raw).ok()?;
    if literal.contains(['\u{1}', '\u{2}']) {
        return None;
    }
    Some(Format {
        literal,
        args,
        start: ops.len() - 3,
    })
}

// Return the size of the expression as well, so Class.getResource can
// recover the class literal preceding an inline format invocation.
pub(in super::super) fn resource(
    ops: &[(usize, Op)],
    target: &MethodRef,
) -> Option<(String, usize)> {
    let Format {
        literal,
        args,
        start,
    } = parse(ops, target)?;
    if !literal.ends_with(".xml") {
        return None;
    }
    let (recipe, _) = positions(&literal, args.len())?;
    Some((recipe, ops.len() - expression_start(ops, target, start)?))
}

// Consume the optional Locale only when its bytecode footprint is known.
// String substitutions do not require evaluating the Locale.
fn expression_start(ops: &[(usize, Op)], target: &MethodRef, start: usize) -> Option<usize> {
    if !target.descriptor.starts_with("(Ljava/util/Locale;") {
        return Some(start);
    }
    let index = start.checked_sub(1)?;
    match ops.get(index)?.1 {
        Op::Load(..)
        | Op::Null
        | Op::Field {
            is_static: true,
            write: false,
            ..
        } => Some(index),
        _ => None,
    }
}

// For a fragment passed to replace(), only string substitutions are
// lossless. Leave locale-dependent numeric formatting to the application.
pub(super) fn fragment(
    locals: &Locals,
    ops: &[(usize, Op)],
    target: &MethodRef,
) -> Option<(String, usize)> {
    let Format {
        literal,
        mut args,
        start,
    } = parse(ops, target)?;
    let (recipe, slots) = parse_positions(&literal, args.len(), false)?;
    args.reverse();
    let mut pieces = recipe.split('\u{1}');
    let mut text = pieces.next()?.to_owned();
    // Repeated format indices must not amplify a large constant.
    let mut used = vec![false; args.len()];
    for (slot, suffix) in slots.into_iter().zip(pieces) {
        if std::mem::replace(&mut used[slot], true) {
            return None;
        }
        let value = args[slot].1.binding(locals)?;
        text.push_str(value.text()?);
        text.push_str(suffix);
    }
    Some((text, expression_start(ops, target, start)?))
}

pub(super) fn template(
    locals: &Locals,
    ops: &[(usize, Op)],
    target: &MethodRef,
) -> Option<Template> {
    let Format {
        literal, mut args, ..
    } = parse(ops, target)?;
    if !mapping_literal(&literal) {
        return None;
    }
    let (recipe, slots) = positions(&literal, args.len())?;
    // Both the bytecode and compile() are walked backwards. Slot numbers
    // refer to the original argument array in forward order.
    args.reverse();
    let mut slots = slots.into_iter().rev();
    compile(locals, recipe, || Some(args.get(slots.next()?)?.1))
}

// The constant-pool pass has no Object[] yet. It needs only the shape
// of the slots. Actual calls still check the array and each argument index.
pub(in super::super) fn candidate_recipe(literal: &str) -> Option<String> {
    if literal.contains('\u{1}') || !literal.contains('%') {
        return None;
    }
    let (recipe, slots) = positions(literal, usize::MAX)?;
    (!slots.is_empty()).then_some(recipe)
}

fn positions(literal: &str, count: usize) -> Option<(String, Vec<usize>)> {
    parse_positions(literal, count, true)
}

fn parse_positions(literal: &str, count: usize, decimal: bool) -> Option<(String, Vec<usize>)> {
    // XML normalizes CRLF and LF to LF. Keep resource paths and partial
    // replacements literal since they have no such normalization.
    let xml = decimal && mapping_literal(literal);
    let mut recipe = String::with_capacity(literal.len());
    let mut slots = Vec::new();
    let mut ordinary = 0;
    let mut rest = literal;
    while let Some((prefix, suffix)) = rest.split_once('%') {
        recipe.push_str(prefix);
        rest = suffix;
        if let Some(tail) = rest.strip_prefix('%') {
            recipe.push('%');
            rest = tail;
            continue;
        }
        if xml && let Some(tail) = rest.strip_prefix('n') {
            recipe.push('\n');
            rest = tail;
            continue;
        }
        // Explicit and relative indices leave the ordinary cursor alone.
        let index = if let Some(tail) = rest.strip_prefix('<') {
            rest = tail;
            *slots.last()?
        } else if rest.as_bytes().first()?.is_ascii_digit() {
            let (digits, tail) = rest.split_once('$')?;
            rest = tail;
            digits.parse::<usize>().ok()?.checked_sub(1)?
        } else {
            ordinary += 1;
            ordinary - 1
        };
        if index >= count {
            return None;
        }
        rest = match rest.strip_prefix('s') {
            Some(tail) => tail,
            None if xml
                && rest.starts_with('b')
                && (matches!(
                    attribute(&recipe, &rest[1..]),
                    Some(Name::IncludeValidators)
                ) || element_key(&local_tags(&recipe), &local_tags(&rest[1..])).is_some()) =>
            {
                &rest[1..]
            }
            None if decimal => rest.strip_prefix('d')?,
            None => return None,
        };
        recipe.push('\u{1}');
        slots.push(index);
    }
    recipe.push_str(rest);
    Some((recipe, slots))
}

#[cfg(test)]
mod tests {
    use super::positions;

    #[test]
    fn boolean_conversion_only_for_policy_or_element() {
        let prefix = "<constraint-mappings><validated-by include-existing-validators=";
        let xml = format!("{prefix}'%2$b'><value>%1$s</value>");
        assert_eq!(positions(&xml, 2).unwrap().1, [1, 0]);
        assert!(
            positions(
                "<constraint-mappings><element name='required'>%b</element>",
                1
            )
            .is_some()
        );
        assert!(positions("<constraint-mappings><value>%b</value>", 1).is_none());
        assert!(positions("folder/%b.xml", 1).is_none());
    }

    #[test]
    fn xml_newlines_leave_the_last_argument_and_ordinary_cursor_unchanged() {
        let (recipe, slots) = positions("<m:constraint-mappings>%s%n%<s%n%d%%n", 2).unwrap();
        assert_eq!(recipe, "<m:constraint-mappings>\u{1}\n\u{1}\n\u{1}%n");
        assert_eq!(slots, [0, 0, 1]);
        assert!(positions("config%n.xml", 0).is_none());
        assert!(super::parse_positions("<constraint-mappings>%n", 0, false).is_none());
    }

    #[test]
    fn indexed_formats_keep_independent_cursors() {
        assert!(super::parse_positions("%1$d", 1, false).is_none());
        assert!(super::parse_positions("%%d%1$s", 1, false).is_some());
        let (text, slots) = positions("%3$s%%/%s/%<s/%2$d/%d", 3).unwrap();
        assert_eq!(slots, [2, 0, 0, 1, 1]);
        assert_eq!(text, "\u{1}%/\u{1}/\u{1}/\u{1}/\u{1}");
        for invalid in ["%<s", "%0$s", "%4$d", "%2d", "%01d", "%", "%1$f"] {
            assert!(positions(invalid, 3).is_none(), "{invalid}");
        }
    }
}
