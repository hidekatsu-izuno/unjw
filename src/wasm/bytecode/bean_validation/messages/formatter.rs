//! Compile formatter arguments and computed subscripts as typed operands. Formatting a stringified
//! number or boolean would change the behavior of %d, %x and %b.
use super::interpolation::{arithmetic, condition};
use super::*;
use crate::wasm::bytecode::bean_validation::index::{CURRENT, EL_LEFT, TEMP};

#[derive(PartialEq)]
pub(super) struct Format {
    // The first operand is the format string. Keeping it with the remaining
    // arguments also preserves left-to-right evaluation for dynamic patterns.
    operands: Vec<Arg>,
}

#[derive(PartialEq)]
pub(super) enum Arg {
    Null,
    Current,
    Number(arithmetic::NumberExpr),
    Property(property::Property),
    Text(String),
    Concat(Vec<Arg>),
    Format(Box<Format>),
    Attribute(Attribute),
    Boolean(Box<condition::ArgumentTest>),
    Choice(Box<(condition::ArgumentTest, Arg, Arg)>),
}

impl Arg {
    pub(super) fn parse(
        key: &str,
        attributes: &[(&str, String)],
        annotation: &TemplateAnnotation<'_>,
        ty: &str,
        pattern: bool,
        depth: u8,
    ) -> Option<Self> {
        if depth >= 32 {
            return None;
        }
        let key = key.trim();
        let branch = |s| Self::parse(s, attributes, annotation, ty, pattern, depth + 1);
        if let Some(text) = quoted::whole(key) {
            return Some(Self::Text(text.into_owned()));
        }
        if let Some((predicate, yes, no)) = condition::conditional(key) {
            let test =
                condition::ArgumentTest::parse(predicate, attributes, annotation, ty, depth + 1)?;
            if let Some(condition) = test.constant() {
                return branch(if condition { yes } else { no });
            }
            return Some(Self::Choice(Box::new((test, branch(yes)?, branch(no)?))));
        }
        if let Some(inner) = key.strip_prefix('(').and_then(|s| s.strip_suffix(')'))
            && condition::top(key).all(|(_, ch)| ch.is_whitespace())
        {
            return branch(inner);
        }
        if let Some(parts) = condition::concat_operands(key) {
            // Only the result must be a string when assembling the pattern.
            let mut operands = Vec::with_capacity(parts.len());
            for part in parts {
                let item = Self::parse(part, attributes, annotation, ty, false, depth + 1)?;
                match (operands.last_mut(), item) {
                    (Some(Self::Text(previous)), Self::Text(next)) => previous.push_str(&next),
                    (_, item) => operands.push(item),
                }
            }
            if operands.len() == 1 {
                return operands.pop();
            }
            return Some(Self::Concat(operands));
        }
        if let Some((_, value)) = attributes.iter().find(|(name, _)| *name == key) {
            if let Some(bound) = annotation.bound(key, value) {
                if pattern && !matches!(bound.default, DefaultBound::Text(_)) {
                    return None;
                }
                return Some(Self::Number(arithmetic::NumberExpr::Bound(bound)));
            }
            if pattern {
                if !matches!(
                    annotation.elements.get(key),
                    Some(crate::java::classfile::AnnotationValue::String(_))
                ) && !(key == "regexp" && !annotation.elements.contains_key(key))
                {
                    return None;
                }
            } else if let Some(attr) = Attribute::read(annotation, key, value) {
                return Some(Self::Attribute(attr));
            }
            return Some(Self::Text(value.clone()));
        }
        match key {
            "null" => return Some(Self::Null),
            "validatedValue" => return Some(Self::Current),
            _ => {}
        }
        if key.starts_with("formatter") {
            return Format::parse(key, attributes, annotation, ty, depth + 1)
                .map(|call| Self::Format(Box::new(call)));
        }
        if property::Property::is_path(key) {
            return property::Property::parse_at(key, ty, attributes, annotation, depth)
                .map(Self::Property);
        }
        if pattern {
            return None;
        }
        if let Some(value) = arithmetic::number(key, attributes, annotation, ty, depth) {
            return Some(Self::Number(value));
        }
        Some(Self::Boolean(Box::new(condition::ArgumentTest::parse(
            key, attributes, annotation, ty, depth,
        )?)))
    }

    fn needs_string_check(&self) -> bool {
        match self {
            Self::Choice(choice) => choice.1.needs_string_check() || choice.2.needs_string_check(),
            Self::Current | Self::Null | Self::Property(_) => true,
            _ => false,
        }
    }

    pub(super) fn emit<R: Read + Seek>(&self, l: &mut Linker<R>, c: &mut Code) -> Result<bool> {
        match self {
            Self::Choice(choice) => {
                let (test, yes, no) = choice.as_ref();
                if !test.emit(l, c)? {
                    return Ok(false);
                }
                c.push(W::If(BlockType::Result(PAYLOAD)));
                if !yes.emit(l, c)? {
                    return Ok(false);
                }
                c.push(W::Else);
                if !no.emit(l, c)? {
                    return Ok(false);
                }
                c.push(W::End);
            }
            Self::Format(call) => return call.emit_call(l, c),
            Self::Concat(parts) => {
                let mut count = 0;
                for part in parts {
                    if !part.emit(l, c)? {
                        return Ok(false);
                    }
                    // Coerce each operand before evaluating the next getter.
                    // EL converts null to the empty string, unlike String.valueOf.
                    if !matches!(part, Self::Text(_) | Self::Concat(_) | Self::Format(_)) {
                        c.push(W::LocalTee(TEMP));
                        interpolation::coerce_text(TEMP, l, c)?;
                    }
                    count += 1;
                    if count == 16 {
                        c.push(W::Call(l.concatenate_strings(count)));
                        count = 1;
                    }
                }
                if count > 1 {
                    c.push(W::Call(l.concatenate_strings(count)));
                }
            }
            Self::Boolean(test) => {
                if !test.emit(l, c)? {
                    return Ok(false);
                }
                c.push(W::Call(l.wrapper_factory(Primitive::Boolean)));
            }
            Self::Number(value) => return value.boxed(l, c),
            Self::Property(path) => {
                let Some(methods) = path.resolve(l) else {
                    return Ok(false);
                };
                property::read(methods, l, c)?;
            }
            Self::Null => c.push(W::RefNull(NULL_REF)),
            Self::Current => c.push(W::LocalGet(CURRENT)),
            Self::Text(text) => c.push(W::Call(concat::word(text, l))),
            Self::Attribute(value) => {
                let (value, ty) = value.constant();
                c.extend([value, W::Call(l.wrapper_factory(ty))]);
            }
        }
        Ok(true)
    }
}

impl Format {
    pub(super) fn parse(
        expr: &str,
        attributes: &[(&str, String)],
        annotation: &TemplateAnnotation<'_>,
        ty: &str,
        depth: u8,
    ) -> Option<Self> {
        // A closing parenthesis may belong to a second top-level call.
        let access = expr.trim().strip_prefix("formatter")?.trim_start();
        let suffix = if let Some(property) = access.strip_prefix('.') {
            property.trim_start().strip_prefix("format")?
        } else {
            // EL method suffixes accept the equivalent quoted subscript.
            // Keep the same literal-only restriction as the runtime evaluator.
            let (method, tail) = quoted::prefix(access.strip_prefix('[')?.trim_start())?;
            if method != "format" {
                return None;
            }
            tail.strip_prefix(']')?
        }
        .trim_start();
        if condition::top(suffix).any(|(_, ch)| !ch.is_whitespace()) {
            return None;
        }
        let call = suffix.strip_prefix('(')?.strip_suffix(')')?;
        let mut operands = Vec::new();
        let mut start = 0;
        for end in condition::top(call)
            .filter_map(|(i, ch)| (ch == ',').then_some(i))
            .chain(std::iter::once(call.len()))
        {
            operands.push(Arg::parse(
                &call[start..end],
                attributes,
                annotation,
                ty,
                start == 0,
                depth,
            )?);
            start = end + 1;
        }
        Some(Self { operands })
    }

    // Each call has its own result, but only the outer expression handles
    // an error. Keep the earlier arguments on the stack across nested calls.
    pub(super) fn emit_call<R: Read + Seek>(
        &self,
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<bool> {
        let engine = l.builtin_instance(B(Engine));
        field(engine, 3, 0, c);
        for arg in &self.operands {
            if !arg.emit(l, c)? {
                return Ok(false);
            }
        }
        c.push(W::ArrayNewFixed {
            array_type_index: l.classes.load("[Ljava/lang/Object;")?,
            array_size: (self.operands.len() - 1) as u32,
        });
        if self.operands[0].needs_string_check() {
            // Hibernate Validator checks the pattern after evaluating all
            // arguments. Null and non-String values leave this term intact.
            c.extend([W::LocalSet(TEMP), W::LocalTee(EL_LEFT)]);
            let string = l.classes.load_builtin(Builtin::String);
            l.type_test(string, c);
            c.extend([W::I32Eqz, W::If(EMPTY)]);
            throw(ILLEGAL, l, c);
            c.extend([W::End, W::LocalGet(EL_LEFT), W::LocalGet(TEMP)]);
        }
        c.push(W::Call(static_call(
            engine,
            Builtin::String,
            "format",
            "(Ljava/util/Locale;Ljava/lang/String;[Ljava/lang/Object;)Ljava/lang/String;",
            l,
        )?));
        Ok(true)
    }
}
