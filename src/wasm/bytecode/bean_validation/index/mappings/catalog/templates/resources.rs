//! Match packaged XML names at direct Class, ClassLoader and Module reads.
//! No host path is opened. The ordinary parser still checks each candidate.
use super::*;
use crate::wasm::bytecode::decode::Op;
use std::collections::BTreeMap;

const SLOT: char = '\u{1}';

fn path(file: &ClassFile, ops: &[(usize, Op)], owner: &str, release: u16) -> Option<String> {
    let ((_, original), before) = ops.split_last()?;
    let ((_, argument), expression) = origin(ops)?.split_last()?;
    let (name, args) = match argument {
        Op::String(units) => (String::from_utf16(units).ok()?, 0),
        Op::Call { method, .. } => calls::formatted::resource(expression, method)
            .or_else(|| calls::builder::resource(expression, method))?,
        Op::InvokeDynamic(id) => {
            let recipe = recipe(file, *id, release)?;
            let count = recipe.matches(SLOT).count();
            if count == 0 || recipe.contains('\u{2}') {
                return None;
            }
            (recipe, count)
        }
        _ => return None,
    };
    if !name.ends_with(".xml") || mapping_literal(&name) {
        return None;
    }
    // Module names are rooted even without a slash. Actual reads still go
    // through Module.getResourceAsStream and its package access checks.
    if owner == "java/lang/Module" {
        return Some(name.strip_prefix('/').unwrap_or(&name).to_owned());
    }
    if owner == "java/lang/ClassLoader" {
        return (!name.starts_with('/')).then_some(name);
    }
    if let Some(absolute) = name.strip_prefix('/') {
        return Some(absolute.to_owned());
    }
    // Only infer package-relative names for a known class literal. A
    // computed operand may consume more than one instruction.
    let args = if matches!(original, Op::Load(..)) {
        0
    } else {
        args
    };
    let receiver = if matches!(argument, Op::InvokeDynamic(_)) {
        calls::before_arguments(before, args)?
    } else {
        before.get(..before.len().checked_sub(args)?)?
    };
    let Op::ClassLiteral { name: class, .. } = &origin(receiver)?.last()?.1 else {
        return None;
    };
    Some(match class.rsplit_once('/') {
        Some((package, _)) => format!("{package}/{name}"),
        None => name,
    })
}

// A stored path and its Class receiver can each have local aliases. Always
// move backwards to the latest write, without crossing a control-flow join.
fn origin(mut ops: &[(usize, Op)]) -> Option<&[(usize, Op)]> {
    while let Some(((_, op), before)) = ops.split_last() {
        let Op::Load(_, slot) = op else {
            return Some(ops);
        };
        let index = before.iter().rposition(
            |(_, op)| matches!(op, Op::Store(_, other) | Op::Increment(other, _) if other == slot),
        )?;
        if !matches!(before[index].1, Op::Store(..)) {
            return None;
        }
        ops = &before[..index];
    }
    None
}

fn resource_owner(op: &Op) -> Option<&str> {
    let Op::Call { method, .. } = op else {
        return None;
    };
    match (
        method.class.as_str(),
        method.name.as_str(),
        method.descriptor.as_str(),
    ) {
        (
            "java/lang/Class" | "java/lang/ClassLoader" | "java/lang/Module",
            "getResourceAsStream",
            "(Ljava/lang/String;)Ljava/io/InputStream;",
        )
        | (
            "java/lang/ClassLoader",
            "getSystemResourceAsStream",
            "(Ljava/lang/String;)Ljava/io/InputStream;",
        )
        | (
            "java/lang/Class" | "java/lang/ClassLoader",
            "getResource",
            "(Ljava/lang/String;)Ljava/net/URL;",
        )
        | ("java/lang/ClassLoader", "getSystemResource", "(Ljava/lang/String;)Ljava/net/URL;") => {
            Some(&method.class)
        }
        _ => None,
    }
}

pub(in crate::wasm::bytecode::bean_validation::index::mappings::catalog) fn collect(
    file: &ClassFile,
    ops: &[(usize, Op)],
    handlers: impl Iterator<Item = usize>,
    release: u16,
    out: &mut BTreeSet<String>,
) {
    if !ops.iter().any(|(_, op)| resource_owner(op).is_some()) {
        return;
    }
    let entries: std::collections::HashSet<_> = ops
        .iter()
        .flat_map(|(_, op)| op.targets())
        .chain(handlers)
        .collect();
    let mut block = 0;
    for (i, (pc, op)) in ops.iter().enumerate() {
        if entries.contains(pc) || (i > 0 && ops[i - 1].1.ends_block()) {
            block = i;
        }
        if let Some(owner) = resource_owner(op)
            && let Some(path) = path(file, &ops[block..i], owner, release)
        {
            out.insert(path);
        }
    }
}

// The caller already restricted the range to the literal prefix. Match
// successive pieces without enumerating combinations of argument values.
fn matches_tail(tail: &str, pattern: &str) -> bool {
    // The first slot and the literal prefix before it were consumed by
    // expand(). Subsequent components must match from their first character.
    // A variable may never absorb a separator, even between two slots.
    let mut parts = tail.split('/');
    for (i, component) in pattern.split('/').enumerate() {
        let Some(part) = parts.next() else {
            return false;
        };
        let (rest, pattern) = if i == 0 {
            (part, component)
        } else if let Some((prefix, suffix)) = component.split_once(SLOT) {
            let Some(rest) = part.strip_prefix(prefix) else {
                return false;
            };
            (rest, suffix)
        } else if part == component {
            continue;
        } else {
            return false;
        };
        if !matches_component(rest, pattern) {
            return false;
        }
    }
    parts.next().is_none()
}

fn matches_component(mut tail: &str, pattern: &str) -> bool {
    let mut pieces = pattern.split(SLOT);
    let Some(end) = pieces.next_back() else {
        return false;
    };
    let Some(body) = tail.strip_suffix(end) else {
        return false;
    };
    tail = body;
    for piece in pieces {
        let Some((_, next)) = tail.split_once(piece) else {
            return false;
        };
        tail = next;
    }
    true
}

pub(in crate::wasm::bytecode::bean_validation::index::mappings::catalog) fn expand<T>(
    references: &mut BTreeSet<String>,
    resources: &BTreeMap<Vec<u16>, T>,
) {
    let mut names = BTreeSet::new();
    references.retain(|name| {
        let Some((prefix, pattern)) = name.split_once(SLOT) else {
            return true;
        };
        if prefix.is_empty() {
            return false;
        }
        let key: Vec<_> = prefix.encode_utf16().collect();
        let suffix: Vec<_> = pattern
            .rsplit(SLOT)
            .next()
            .unwrap()
            .encode_utf16()
            .collect();
        for (units, _) in resources.range(key.clone()..) {
            let Some(tail) = units.strip_prefix(key.as_slice()) else {
                break;
            };
            if tail.ends_with(&suffix)
                && let Ok(tail) = String::from_utf16(tail)
                && matches_tail(&tail, pattern)
            {
                names.insert(format!("{prefix}{tail}"));
            }
        }
        false
    });
    references.extend(names);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aliases_keep_the_value_at_assignment_and_stop_at_block_boundaries() {
        use crate::wasm::bytecode::{Value, classes::OBJECT};

        let reference = Value::Ref(OBJECT);
        let ops = [
            (0, Op::String("first.xml".encode_utf16().collect())),
            (1, Op::Store(reference, 1)),
            (2, Op::Load(reference, 1)),
            (3, Op::Store(reference, 2)),
            (4, Op::String("second.xml".encode_utf16().collect())),
            (5, Op::Store(reference, 1)),
            (6, Op::Load(reference, 1)),
            (7, Op::Load(reference, 2)),
        ];
        let name = |block: &[(usize, Op)]| match &origin(block)?.last()?.1 {
            Op::String(units) => String::from_utf16(units).ok(),
            _ => None,
        };
        assert_eq!(name(&ops).as_deref(), Some("first.xml"));
        assert_eq!(name(&ops[..7]).as_deref(), Some("second.xml"));
        assert_eq!(name(&ops[2..]), None);
    }

    #[test]
    fn dynamic_components_preserve_literal_separators() {
        let mut names = BTreeSet::from([
            "example/rules-\u{1}/\u{1}/entity-\u{1}.xml".to_owned(),
            "\u{1}/all.xml".to_owned(),
        ]);
        let good = "example/rules-日/dev/entity-a.xml";
        let resources = [
            good,
            "example/rules-日/dev/more/entity-a.xml",
            "example/rules-日/entity-a.xml",
            "example/rules-日/dev/other-entity-a.xml",
            "example/rules-日/dev/entity-a.xml.gz",
            "example/all.xml",
        ]
        .into_iter()
        .map(|s| (s.encode_utf16().collect(), ()))
        .collect();
        expand(&mut names, &resources);
        assert_eq!(names, BTreeSet::from([good.to_owned()]));
    }

    #[test]
    fn only_same_directory_and_ordered_suffixes() {
        let mut names = BTreeSet::from([
            "example/rules-\u{1}-v\u{1}.xml".to_owned(),
            "exact.xml".to_owned(),
        ]);
        let resources = [
            "example/rules-日-v3.xml",
            "example/rules-日-v3.xml.old",
            "example/rules-日.xml",
            "example/rules-sub/a-v2.xml",
            "other/rules-a-v2.xml",
        ]
        .into_iter()
        .map(|s| (s.encode_utf16().collect(), ()))
        .collect();
        expand(&mut names, &resources);
        assert_eq!(
            names,
            BTreeSet::from(["example/rules-日-v3.xml".to_owned(), "exact.xml".to_owned()])
        );
    }
}
