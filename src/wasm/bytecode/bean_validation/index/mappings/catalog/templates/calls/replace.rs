//! Link a literal XML edit to its receiver. Never apply an edit to every
//! candidate in the archive or execute user substitution code at link time.
use super::*;

pub(super) struct Edit {
    from: String,
    to: String,
}

impl Edit {
    pub(super) fn applies(method: &MethodRef) -> bool {
        method.class == "java/lang/String"
            && method.name == "replace"
            && method.descriptor
                == "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Ljava/lang/String;"
    }

    pub(super) fn apply(&self, xml: &str) -> Option<String> {
        if !xml.contains("<constraint-mappings") || self.from.is_empty() || self.from == self.to {
            return None;
        }
        let (head, tail) = xml.split_once(&self.from)?;
        if !tail.contains(&self.from) {
            return Some([head, &self.to, tail].concat());
        }
        // Count non-overlapping matches before allocating. Do not turn two
        // small class-file constants into a quadratic speculative document.
        let growth = self.to.len().saturating_sub(self.from.len());
        if growth > 0 && tail.matches(&self.from).count().checked_mul(growth)? > xml.len() {
            return None;
        }
        Some(xml.replace(&self.from, &self.to))
    }

    pub(super) fn read(
        file: &ClassFile,
        release: u16,
        locals: &Locals,
        mut ops: &[(usize, Op)],
    ) -> Option<(Binding, Self)> {
        let to = text(file, release, locals, &mut ops)?;
        let from = text(file, release, locals, &mut ops)?;
        let (pc, op) = ops.last()?;
        let receiver = match op {
            Op::Call { method, .. } if method.descriptor.ends_with(")Ljava/lang/String;") => {
                Binding::Result(*pc)
            }
            _ => locals.value(op)?,
        };
        Some((receiver, Self { from, to }))
    }
}

fn text(
    file: &ClassFile,
    release: u16,
    locals: &Locals,
    ops: &mut &[(usize, Op)],
) -> Option<String> {
    let ((_, op), rest) = ops.split_last()?;
    *ops = rest;
    let Op::InvokeDynamic(id) = op else {
        return match locals.value(op)? {
            Binding::Literal(value) => Some(value),
            _ => None,
        };
    };
    // javac emits makeConcatWithConstants for e.g. fragment + "</field>".
    let recipe = super::super::recipe(file, *id, release)?;
    let (head, tail) = recipe.split_once('\u{1}')?;
    if tail.contains('\u{1}') || recipe.contains('\u{2}') {
        return None;
    }
    let binding = operand(ops)?.binding(locals)?;
    Some([head, binding.text()?, tail].concat())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edit_replaces_all_matches_with_bounded_growth() {
        let edit = Edit {
            from: "</field>".into(),
            to: "<constraint/></field>".into(),
        };
        assert_eq!(
            edit.apply("<constraint-mappings><field></field></constraint-mappings>")
                .as_deref(),
            Some("<constraint-mappings><field><constraint/></field></constraint-mappings>")
        );
        assert!(edit.apply("<field></field>").is_none());
        let pair = "<constraint-mappings><field></field><field></field></constraint-mappings>";
        assert_eq!(
            edit.apply(pair).unwrap().matches("<constraint/>").count(),
            2
        );
        let huge = Edit {
            from: "</field>".into(),
            to: "x".repeat(256),
        };
        assert!(huge.apply(pair).is_none());
        let overlap = Edit {
            from: "aa".into(),
            to: "b".into(),
        };
        assert_eq!(
            overlap.apply("<constraint-mappings>aaaaa").unwrap(),
            "<constraint-mappings>bba"
        );
    }
}
