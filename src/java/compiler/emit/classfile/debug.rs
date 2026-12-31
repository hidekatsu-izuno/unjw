//! Debug attributes use the same bytecode lifetimes as annotated local variables.

use super::{
    AnnotatedLocal, Code, LocalInfo, LocalVariableRange, Pool, Rc, Result, put, put_count,
};

pub(super) struct Variable {
    name: String,
    descriptor: String,
    signature: Option<String>,
}

#[derive(Default)]
pub(super) struct Tables {
    lines: Vec<(usize, u16)>,
    variables: Vec<(LocalVariableRange, Rc<Variable>)>,
}

impl Code {
    pub(in crate::java::compiler::emit) fn mark_line(&mut self, pc: usize, line: u16) {
        self.debug
            .get_or_insert_with(Default::default)
            .lines
            .push((pc, line));
    }

    pub(in crate::java::compiler::emit) fn debug_variable(
        &mut self,
        start: usize,
        slot: u16,
        assigned_on_entry: bool,
        name: String,
        descriptor: String,
        signature: Option<String>,
    ) {
        let end = self.position();
        if start < end {
            let signature = signature.filter(|s| *s != descriptor);
            let variable = Rc::new(Variable {
                name,
                descriptor,
                signature,
            });
            self.annotated_locals.push(AnnotatedLocal {
                start,
                end,
                slot,
                assigned_on_entry,
                declaration: LocalInfo::Variable(variable),
            });
        }
    }
}

impl Tables {
    pub(super) fn append(&mut self, other: Self, base: usize) {
        // Local scopes are still in Code::annotated_locals until Code::body.
        debug_assert!(other.variables.is_empty());
        self.lines
            .extend(other.lines.into_iter().map(|(pc, line)| (base + pc, line)));
    }

    pub(super) fn add_ranges(&mut self, variable: Rc<Variable>, ranges: Vec<LocalVariableRange>) {
        self.variables
            .extend(ranges.into_iter().map(|range| (range, variable.clone())));
    }

    pub(super) fn finish(&mut self, length: usize) {
        // Nested statements complete first. Keep their more specific location
        // when an enclosing statement starts at the same instruction.
        self.lines.retain(|&(pc, _)| pc < length);
        self.lines.sort_by_key(|&(pc, _)| pc);
        self.lines.dedup_by_key(|row| row.0);
        self.lines.dedup_by_key(|row| row.1);
        self.variables
            .sort_by_key(|(range, _)| (range.start, range.slot, range.end));
        self.variables.dedup_by(|(a, x), (b, y)| {
            a.start == b.start && a.end == b.end && a.slot == b.slot && x.name == y.name
        });
    }

    pub(super) fn count(&self) -> u16 {
        u16::from(!self.lines.is_empty())
            + u16::from(!self.variables.is_empty())
            + u16::from(
                self.variables
                    .iter()
                    .any(|(_, var)| var.signature.is_some()),
            )
    }

    pub(super) fn write(&self, out: &mut Vec<u8>, pool: &mut Pool) -> Result<()> {
        if !self.lines.is_empty() {
            put(out, pool.utf8("LineNumberTable")?);
            out.extend(u32::try_from(2 + 4 * self.lines.len())?.to_be_bytes());
            put_count(out, self.lines.len())?;
            for &(pc, line) in &self.lines {
                put_count(out, pc)?;
                put(out, line);
            }
        }
        for (name, generic) in [
            ("LocalVariableTable", false),
            ("LocalVariableTypeTable", true),
        ] {
            let entries = self
                .variables
                .iter()
                .filter(|(_, var)| !generic || var.signature.is_some());
            let count = entries.clone().count();
            if count == 0 {
                continue;
            }
            put(out, pool.utf8(name)?);
            out.extend(u32::try_from(2 + 10 * count)?.to_be_bytes());
            put_count(out, count)?;
            for (range, var) in entries {
                let ty = if generic {
                    var.signature.as_ref().unwrap()
                } else {
                    &var.descriptor
                };
                put_count(out, range.start)?;
                put_count(out, range.end - range.start)?;
                put(out, pool.utf8(&var.name)?);
                put(out, pool.utf8(ty)?);
                put(out, range.slot);
            }
        }
        Ok(())
    }
}
