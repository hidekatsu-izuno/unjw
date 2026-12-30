//! Read a fresh, unaliased StringBuilder/StringBuffer chain backwards.
//! Only the actual runtime document can activate the resulting candidates.
use super::*;
use crate::java::classfile::Number;

pub(super) fn template(locals: &Locals, ops: &[(usize, Op)], end: &MethodRef) -> Option<Template> {
    let (recipe, mut args, _) = chain(ops, end)?;
    if !mapping_literal(&recipe) {
        return None;
    }
    compile(locals, recipe, || args.pop())
}

pub(in super::super) fn resource(ops: &[(usize, Op)], end: &MethodRef) -> Option<(String, usize)> {
    let (recipe, _, consumed) = chain(ops, end)?;
    Some((recipe, consumed))
}

// Count the instructions before toString so that a relative resource
// path can be resolved against the Class receiver below the builder.
fn chain<'a>(
    mut ops: &'a [(usize, Op)],
    end: &MethodRef,
) -> Option<(String, Vec<Operand<'a>>, usize)> {
    let length = ops.len();
    if end.name != "toString" || end.descriptor != "()Ljava/lang/String;" {
        return None;
    }
    let result = match end.class.as_str() {
        "java/lang/StringBuilder" => "Ljava/lang/StringBuilder;",
        "java/lang/StringBuffer" => "Ljava/lang/StringBuffer;",
        _ => return None,
    };
    let mut pieces = Vec::new();
    let mut receiver = None;
    let mut needs_receiver = false;
    loop {
        // javac discards the previous statement's append result and
        // reloads the same receiver for the next statement. Cross only
        // these exact boundaries, never an intervening call or alias.
        if let [rest @ .., (_, Op::Load(_, slot))] = ops {
            if receiver.is_some_and(|previous| previous != *slot) {
                return None;
            }
            receiver = Some(*slot);
            // new ByteArrayInputStream(xml.toString().getBytes(...))
            // pushes the uninitialized stream below the builder receiver.
            // The constructor itself runs after toString.
            let rest = match rest {
                [
                    prefix @ ..,
                    (_, Op::New { name, .. }),
                    (
                        _,
                        Op::Duplicate {
                            width: 1,
                            beneath: 0,
                        },
                    ),
                ] if !needs_receiver && name == "java/io/ByteArrayInputStream" => prefix,
                _ => rest,
            };
            let ((_, boundary), previous) = rest.split_last()?;
            needs_receiver = match boundary {
                Op::Store(_, assigned) if assigned == slot => false,
                Op::Drop(1) => true,
                _ => return None,
            };
            ops = previous;
        }
        let ((_, Op::Call { method, .. }), rest) = ops.split_last()? else {
            return None;
        };
        if method.class != end.class {
            return None;
        }
        ops = rest;
        let (arg, ret) = method.descriptor.strip_prefix('(')?.split_once(')')?;
        match method.name.as_str() {
            "append"
                if ret == result
                    && matches!(
                        arg,
                        "Ljava/lang/String;" | "Ljava/lang/CharSequence;" | "I" | "J" | "Z" | "C"
                    ) =>
            {
                pieces.push((arg, operand(&mut ops)?));
            }
            "<init>" if ret == "V" && !needs_receiver => {
                match arg {
                    "" => {}
                    "I" => {
                        operand(&mut ops)?;
                    }
                    "Ljava/lang/String;" | "Ljava/lang/CharSequence;" => {
                        pieces.push((arg, operand(&mut ops)?))
                    }
                    _ => return None,
                }
                break;
            }
            _ => return None,
        }
    }
    if !matches!(ops, [.., (_, Op::New {name,..}), (_, Op::Duplicate {width: 1, beneath: 0})] if name == &end.class)
    {
        return None;
    }

    let mut recipe = String::new();
    let mut args = Vec::new();
    for (ty, value) in pieces.into_iter().rev() {
        match (ty, value.op) {
            (_, Op::String(units)) => {
                let part = String::from_utf16(units).ok()?;
                if part.contains('\u{1}') {
                    return None;
                }
                recipe.push_str(&part);
            }
            ("C", Op::Constant(Number::Int(n))) => {
                let ch = char::from_u32(u32::from(u16::try_from(*n).ok()?))?;
                if ch == '\u{1}' {
                    return None;
                }
                recipe.push(ch);
            }
            ("I", Op::Constant(Number::Int(n))) => recipe.push_str(&n.to_string()),
            ("J", Op::Constant(Number::Long(n))) => recipe.push_str(&n.to_string()),
            ("Z", Op::Constant(Number::Int(n))) => {
                recipe.push_str(if *n == 0 { "false" } else { "true" })
            }
            _ => {
                recipe.push('\u{1}');
                args.push(value);
            }
        }
    }
    // ops still ends with the new and dup that started this chain.
    Some((recipe, args, length - ops.len() + 2))
}
