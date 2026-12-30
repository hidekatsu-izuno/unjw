//! Extract an exact, side-effect-free Application registration. Never scan
//! arbitrary class constants: even a single unselected resource changes which
//! endpoints a deployment exposes.
use super::decode::{self, CallKind, Op};
use crate::java::classfile::{ClassFile, Method, Number, PUBLIC, STATIC};
use anyhow::{Result, ensure};
use std::collections::BTreeSet;

pub(in crate::wasm) fn selection(
    app: &ClassFile,
    release: u16,
) -> Result<(Option<BTreeSet<String>>, bool)> {
    let mut singletons = false;
    let mut classes = Some(BTreeSet::new());
    for method in &app.methods {
        if method.name == "getProperties" && method.descriptor == "()Ljava/util/Map;" {
            anyhow::bail!("custom REST application properties require runtime configuration");
        }
        if method.descriptor != "()Ljava/util/Set;"
            || !matches!(method.name.as_str(), "getClasses" | "getSingletons")
        {
            continue;
        }
        ensure!(
            method.access & (PUBLIC | STATIC) == PUBLIC,
            "invalid REST Application accessor"
        );
        let names = literal_set(app, method, release);
        if method.name == "getClasses" {
            classes = names;
        } else {
            singletons = names.is_none_or(|names| !names.is_empty());
        }
    }
    Ok((if singletons { None } else { classes }, singletons))
}

fn literal_set(app: &ClassFile, method: &Method, release: u16) -> Option<BTreeSet<String>> {
    if method.access & (PUBLIC | STATIC) != PUBLIC {
        return None;
    }
    let body = method.code.as_ref()?;
    if !body.handlers.is_empty() {
        return None;
    }
    let ops = decode::instructions(app, &body.bytes).ok()?;
    let [
        values @ ..,
        (
            _,
            Op::Call {
                kind: CallKind::Static,
                method: factory,
                ..
            },
        ),
        (_, Op::Return(Some(_))),
    ] = ops.as_slice()
    else {
        return None;
    };
    let mut result = BTreeSet::new();
    match (
        factory.class.as_str(),
        factory.name.as_str(),
        factory.descriptor.as_str(),
    ) {
        ("java/util/Collections", "emptySet", "()Ljava/util/Set;") if values.is_empty() => {}
        ("java/util/Collections", "singleton", "(Ljava/lang/Object;)Ljava/util/Set;") => {
            let [(_, Op::ClassLiteral { name, .. })] = values else {
                return None;
            };
            result.insert(name.clone());
        }
        ("java/util/Set", "of", "([Ljava/lang/Object;)Ljava/util/Set;") if release >= 9 => {
            use super::arrays::Element;
            let [
                (_, Op::Constant(Number::Int(n))),
                (_, Op::NewReferenceArray { component, .. }),
                entries @ ..,
            ] = values
            else {
                return None;
            };
            if component != "java/lang/Class" && component != "java/lang/Object" {
                return None;
            }
            if entries.len() != usize::try_from(*n).ok()?.checked_mul(4)? {
                return None;
            }
            for (index, item) in entries.chunks_exact(4).enumerate() {
                let [
                    (
                        _,
                        Op::Duplicate {
                            width: 1,
                            beneath: 0,
                        },
                    ),
                    (_, Op::Constant(Number::Int(slot))),
                    (_, Op::ClassLiteral { name, .. }),
                    (
                        _,
                        Op::ArrayAccess {
                            element: Element::Reference,
                            write: true,
                        },
                    ),
                ] = item
                else {
                    return None;
                };
                if *slot != index as i32 || !result.insert(name.clone()) {
                    return None;
                }
            }
        }
        ("java/util/Set", "of", desc) if release >= 9 && values.len() <= 10 => {
            if desc
                != format!(
                    "({})Ljava/util/Set;",
                    "Ljava/lang/Object;".repeat(values.len())
                )
            {
                return None;
            }
            for (_, op) in values {
                let Op::ClassLiteral { name, .. } = op else {
                    return None;
                };
                if !result.insert(name.clone()) {
                    return None;
                }
            }
        }
        _ => return None,
    }
    Some(result)
}
