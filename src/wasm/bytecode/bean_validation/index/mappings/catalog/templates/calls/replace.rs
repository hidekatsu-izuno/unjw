//! Link a literal XML edit to its receiver. Never apply an edit to every
//! candidate in the archive or execute user substitution code at link time.
use super::*;

#[derive(Default)]
pub(super) struct Edits(Vec<(Option<usize>, Edit)>);

impl Edits {
    pub(super) fn push(&mut self, parent: Option<usize>, edit: Edit) -> usize {
        self.0.push((parent, edit));
        self.0.len() - 1
    }

    pub(super) fn collect(&self, xml: &str, out: &mut BTreeSet<String>) {
        if self.0.is_empty() {
            return;
        }
        // Each result references only its own receiver. A no-op aliases that
        // receiver, while an oversized edit invalidates only its descendants.
        let mut values: Vec<Option<(usize, usize)>> = Vec::new();
        let mut documents = Vec::<String>::new();
        for (parent, edit) in &self.0 {
            let source = match parent {
                Some(i) => values[*i],
                None => Some((0, xml.len().saturating_mul(2))),
            };
            values.push(source.and_then(|(index, budget)| {
                let input = if index == 0 {
                    xml
                } else {
                    &documents[index - 1]
                };
                if edit.from == edit.to || !input.contains(&edit.from) {
                    return Some((index, budget));
                }
                let next = edit.apply(input)?;
                let budget = budget.checked_add(edit.to.len())?;
                if next.len() > budget {
                    return None;
                }
                documents.push(next);
                Some((documents.len(), budget))
            }));
        }
        out.extend(documents);
    }
}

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
            Op::InvokeDynamic(_) => Binding::Result(*pc),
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
    // Consume exactly one complete expression. An unresolved operand must
    // never move the receiver to a different call site.
    let (_, op) = ops.last()?;
    if let Op::Call { method, .. } = op
        && method.class == "java/lang/String"
    {
        let (_, before) = ops.split_last()?;
        let (value, start) = formatted::fragment(locals, before, method)?;
        *ops = &before[..start];
        return Some(value);
    }
    let Op::InvokeDynamic(id) = op else {
        return Some(operand(ops)?.binding(locals)?.text()?.to_owned());
    };
    let recipe = super::super::recipe(file, *id, release)?;
    if recipe.contains('\u{2}') {
        return None;
    }
    *ops = ops.split_last()?.1;
    let mut values = Vec::new();
    for _ in recipe.matches('\u{1}') {
        values.push(operand(ops)?.binding(locals)?);
    }
    let mut pieces = recipe.split('\u{1}');
    let mut text = pieces.next()?.to_owned();
    for (value, suffix) in values.iter().rev().zip(pieces) {
        text.push_str(value.text()?);
        text.push_str(suffix);
    }
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replacements_follow_receivers_including_no_ops() {
        let change = |from: &str, to: &str| Edit {
            from: from.into(),
            to: to.into(),
        };
        let mut edits = Edits::default();
        let first = edits.push(None, change("A", "B"));
        let alias = edits.push(Some(first), change("missing", "X"));
        edits.push(Some(alias), change("B", "C"));
        edits.push(None, change("B", "D"));
        let mut out = BTreeSet::new();
        edits.collect("<constraint-mappings>A", &mut out);
        assert_eq!(
            out,
            BTreeSet::from([
                "<constraint-mappings>B".into(),
                "<constraint-mappings>C".into()
            ])
        );
    }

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
