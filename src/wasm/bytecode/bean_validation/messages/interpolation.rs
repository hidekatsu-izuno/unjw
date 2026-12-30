//! Compile literal templates after resolving ResourceBundle keys. Keep the
//! substitutions as separate terms so an application's value never becomes
//! part of the expression being evaluated.
use super::*;
use crate::wasm::bytecode::bean_validation::index::CURRENT;

#[derive(Default, PartialEq)]
pub(in crate::wasm::bytecode::bean_validation) struct Template(Vec<Term>);

#[derive(PartialEq)]
enum Term {
    Expression(String, Box<Term>),
    Literal(String),
    Bound(Bound),
    Concat(Template),
    Value,
    Format(formatter::Format),
    Property(property::Property),
    Choice(Box<condition::Choice>),
    Arithmetic(Box<arithmetic::Expression>),
}

pub(super) mod arithmetic;
pub(super) mod condition;

impl Template {
    pub(super) fn literal(text: String) -> Self {
        Self(vec![Term::Literal(text)])
    }
    fn push(&mut self, part: Term) {
        if let Term::Literal(s) = &part
            && let Some(Term::Literal(last)) = self.0.last_mut()
        {
            last.push_str(s);
        } else {
            self.0.push(part);
        }
    }

    pub(in crate::wasm::bytecode::bean_validation) fn compile(
        mut text: &str,
        attributes: &[(&str, String)],
        ty: &str,
        annotation: &crate::java::classfile::RuntimeAnnotation,
        bounds: Option<(i32, bool)>,
    ) -> Self {
        let annotation = &TemplateAnnotation { annotation, bounds };
        let mut out = Self::default();
        let mut literal = String::new();
        while let Some(ch) = text.chars().next() {
            if ch == '\\' {
                text = &text[1..];
                if let Some(escaped @ ('{' | '}' | '$' | '\\')) = text.chars().next() {
                    literal.push(escaped);
                    text = &text[1..];
                } else {
                    literal.push(ch);
                }
                continue;
            }
            let el = text.starts_with("${");
            if (el || ch == '{')
                && let Some(end) = text.find('}')
            {
                let key = &text[if el { 2 } else { 1 }..end];
                // Attribute interpolation precedes EL. Thus ${min} becomes
                // a literal dollar followed by the minimum, unlike ${ min }.
                if let Some((_, s)) = attributes.iter().find(|(name, _)| *name == key) {
                    if el {
                        literal.push('$');
                    }
                    if let Some(bound) = annotation.bound(key, s) {
                        if !literal.is_empty() {
                            out.push(Term::Literal(std::mem::take(&mut literal)));
                        }
                        out.push(Term::Bound(bound));
                    } else {
                        literal.push_str(s);
                    }
                    text = &text[end + 1..];
                    continue;
                }
                if el {
                    if let Some(part) = condition::parse(key, attributes, annotation, ty, 0) {
                        if !literal.is_empty() {
                            out.push(Term::Literal(std::mem::take(&mut literal)));
                        }
                        // Only the whole EL expression owns a recovery boundary.
                        // Preserve its spelling even after folding a constant branch.
                        out.push(match part {
                            Term::Literal(_) | Term::Bound(_) => part,
                            _ => Term::Expression(text[..=end].to_owned(), Box::new(part)),
                        });
                    } else {
                        literal.push_str(&text[..=end]);
                    }
                    text = &text[end + 1..];
                    continue;
                }
            }
            literal.push(ch);
            text = &text[ch.len_utf8()..];
        }
        if !literal.is_empty() || out.0.is_empty() {
            out.push(Term::Literal(literal));
        }
        out
    }

    pub(super) fn emit<R: Read + Seek>(&self, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
        if self.0.is_empty() {
            c.push(W::Call(concat::word("", l)));
        }
        for (number, term) in self.0.iter().enumerate() {
            term.emit(l, c)?;
            if number != 0 {
                c.push(W::Call(virtual_call(
                    Builtin::String,
                    "concat",
                    "(Ljava/lang/String;)Ljava/lang/String;",
                    l,
                )?));
            }
        }
        Ok(())
    }
}

fn fallback<R: Read + Seek>(original: &str, l: &mut Linker<R>, c: &mut Code) {
    use crate::wasm::bytecode::{bean_validation::index::TEMP, exceptions};
    exceptions::close_catch(c);
    // Preserve just this term on an evaluation error. Java Errors propagate.
    c.push(W::LocalTee(TEMP));
    let runtime = l.classes.load_builtin(Builtin::RuntimeException);
    l.type_test(runtime, c);
    c.extend([
        W::I32Eqz,
        W::If(EMPTY),
        W::LocalGet(TEMP),
        W::Throw(exceptions::TAG),
        W::End,
        W::Call(concat::word(original, l)),
        W::End,
    ]);
}

// The value is on the stack and also available in local. Use the
// same EL null conversion for compiled and replacement templates.
pub(super) fn coerce_text<R: Read + Seek>(
    local: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    c.extend([
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::Call(concat::word("", l)),
        W::Else,
        W::LocalGet(local),
        W::Call(virtual_call(Builtin::Object, "toString", STRING, l)?),
        W::End,
    ]);
    Ok(())
}

impl Term {
    fn emit<R: Read + Seek>(&self, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
        let start = c.len();
        if !self.try_emit(l, c)? {
            // An unresolved operand in a branch must fail only if selected.
            c.truncate(start);
            throw(ILLEGAL, l, c);
        }
        Ok(())
    }

    fn try_emit<R: Read + Seek>(&self, l: &mut Linker<R>, c: &mut Code) -> Result<bool> {
        match self {
            Term::Expression(original, body) => {
                let start = c.len();
                c.push(W::Block(BlockType::Result(PAYLOAD)));
                crate::wasm::bytecode::exceptions::open_catch(c);
                if body.try_emit(l, c)? {
                    c.push(W::Br(2));
                    fallback(original, l, c);
                } else {
                    c.truncate(start);
                    c.push(W::Call(concat::word(original, l)));
                }
            }
            Term::Literal(text) => c.push(W::Call(concat::word(text, l))),
            Term::Bound(bound) => bound.text(l, c)?,
            Term::Concat(parts) => parts.emit(l, c)?,
            Term::Property(property) => return property.emit(l, c),
            Term::Format(format) => return format.emit_call(l, c),
            Term::Value => {
                c.push(W::LocalGet(CURRENT));
                coerce_text(CURRENT, l, c)?;
            }
            Term::Choice(choice) => return choice.emit(l, c),
            Term::Arithmetic(expr) => return expr.emit(l, c),
        }
        Ok(true)
    }
}
