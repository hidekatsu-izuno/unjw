use super::*;
#[derive(Clone, Copy, PartialEq)]
enum Comparison {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}
use Comparison::*;
const COMPARISONS: &[(&str, Comparison)] = &[
    ("==", Eq),
    ("!=", Ne),
    ("<=", Le),
    (">=", Ge),
    ("<", Lt),
    (">", Gt),
    ("eq", Eq),
    ("ne", Ne),
    ("lt", Lt),
    ("le", Le),
    ("gt", Gt),
    ("ge", Ge),
];
impl Comparison {
    fn constant(self, left: i64, right: i64) -> bool {
        match self {
            Eq => left == right,
            Ne => left != right,
            Lt => left < right,
            Le => left <= right,
            Gt => left > right,
            Ge => left >= right,
        }
    }
    fn integer(self) -> W<'static> {
        match self {
            Eq => W::I64Eq,
            Ne => W::I64Ne,
            Lt => W::I64LtS,
            Le => W::I64LeS,
            Gt => W::I64GtS,
            Ge => W::I64GeS,
        }
    }
}

use super::super::quoted::whole as quoted;

use crate::wasm::bytecode::bean_validation::index::{EL_LEFT, EL_RIGHT, TEMP};

#[derive(PartialEq)]
pub(super) struct Choice {
    test: Test,
    yes: Term,
    no: Term,
}

#[derive(PartialEq)]
enum Test {
    Constant(bool),
    Flag(Bound, bool),
    And(Box<Test>, Box<Test>),
    Or(Box<Test>, Box<Test>),
    Not(Box<Test>),
    Check(Source, Predicate),
    Numeric(
        Comparison,
        Box<(arithmetic::NumberExpr, arithmetic::NumberExpr)>,
    ),
}

#[derive(PartialEq)]
enum Source {
    Current(String),
    Attribute(Bound),
    Path(property::Property),
    Concatenated(Template),
    Formatted(formatter::Format),
}

#[derive(PartialEq)]
enum Predicate {
    Truth,
    Empty,
    Null(bool),
    Text(Comparison, String),
    Boolean(bool, bool),
}

// Ignore operator characters inside literal strings and format calls.
// Each recursive descent consumes a token and shares the nesting limit.
pub(in crate::wasm::bytecode::bean_validation::messages) fn top(
    text: &str,
) -> impl Iterator<Item = (usize, char)> + '_ {
    let mut quote = None;
    let mut escape = false;
    let mut depth = 0usize;
    text.char_indices().filter(move |&(_, ch)| {
        if let Some(q) = quote {
            if escape {
                escape = false;
            } else if ch == '\\' {
                escape = true;
            } else if q == ch {
                quote = None;
            }
            return false;
        }
        match ch {
            '\'' | '"' => quote = Some(ch),
            '(' | '[' => depth += 1,
            ']' if depth == 0 => return true, // end of a subscript operand
            ')' | ']' => depth = depth.saturating_sub(1),
            _ => return depth == 0,
        }
        false
    })
}

pub(in crate::wasm::bytecode::bean_validation::messages) fn conditional(
    text: &str,
) -> Option<(&str, &str, &str)> {
    let mut chars = top(text);
    let (start, _) = chars.find(|(_, c)| *c == '?')?;
    let mut nested = 0;
    for (i, ch) in chars {
        match ch {
            '?' => nested += 1,
            ':' if nested == 0 => {
                return Some((&text[..start], &text[start + 1..i], &text[i + 1..]));
            }
            ':' => nested -= 1,
            _ => {}
        }
    }
    None
}

// Share token boundaries with formatter arguments. Quoted text, nested
// choices and property subscripts may themselves contain +=.
pub(in crate::wasm::bytecode::bean_validation::messages) fn concat_operands(
    text: &str,
) -> Option<Vec<&str>> {
    if !text.contains("+=") {
        return None;
    }
    let mut parts = Vec::new();
    let mut start = 0;
    for (i, ch) in top(text) {
        if ch == '+' && text[i..].starts_with("+=") {
            parts.push(&text[start..i]);
            start = i + 2;
        }
    }
    if start == 0 {
        return None;
    }
    // Relational and logical operators have lower precedence. Leave
    // them to the predicate parser, which can recurse on either side.
    if split(text, COMPARISONS).is_some()
        || split(text, &[("||", ()), ("&&", ()), ("or", ()), ("and", ())]).is_some()
    {
        return None;
    }
    parts.push(&text[start..]);
    Some(parts)
}

fn split<'a, T: Copy>(text: &'a str, ops: &[(&str, T)]) -> Option<(&'a str, T, &'a str)> {
    for (i, _) in top(text) {
        let (left, tail) = text.split_at(i);
        for &(symbol, op) in ops {
            if let Some(right) = tail.strip_prefix(symbol) {
                if symbol.as_bytes()[0].is_ascii_alphabetic()
                    && !(left.ends_with(char::is_whitespace) || left.ends_with(')'))
                {
                    continue;
                }
                if symbol.as_bytes()[0].is_ascii_alphabetic()
                    && !(right.starts_with(char::is_whitespace) || right.starts_with('('))
                {
                    continue;
                }
                return Some((left.trim(), op, right.trim()));
            }
        }
    }
    None
}

fn source(
    key: &str,
    ty: &str,
    attrs: &[(&str, String)],
    annotation: &TemplateAnnotation<'_>,
    depth: u8,
) -> Option<Source> {
    if key == "validatedValue" {
        Some(Source::Current(ty.into()))
    } else if let Some(call) = formatter::Format::parse(key, attrs, annotation, ty, depth + 1) {
        Some(Source::Formatted(call))
    } else if let Some((_, value)) = attrs.iter().find(|(name, _)| *name == key)
        && let Some(bound) = annotation.bound(key, value)
    {
        Some(Source::Attribute(bound))
    } else {
        property::Property::parse_at(key, ty, attrs, annotation, depth).map(Source::Path)
    }
}

fn test(
    text: &str,
    attrs: &[(&str, String)],
    annotation: &TemplateAnnotation<'_>,
    ty: &str,
    depth: u8,
) -> Option<Test> {
    if depth >= 32 {
        return None;
    }
    let text = text.trim();
    let descend = |s: &str| test(s, attrs, annotation, ty, depth + 1).map(Box::new);
    for ops in [
        [("||", false), ("or", false)],
        [("&&", true), ("and", true)],
    ] {
        if let Some((left, and, right)) = split(text, &ops) {
            let a = descend(left)?;
            let b = descend(right)?;
            // Parse both operands, but never link getters that a constant
            // left operand short-circuits. A constant right operand cannot
            // suppress a read on the left.
            if let Test::Constant(value) = *a {
                return Some(if value == and { *b } else { *a });
            }
            return Some(if and { Test::And(a, b) } else { Test::Or(a, b) });
        }
    }
    let lookup = |key: &str| {
        attrs
            .iter()
            .find(|(name, _)| *name == key)
            .map(|(_, s)| s.as_str())
    };
    if let Some((left, op, right)) = split(text, COMPARISONS) {
        let number = |key: &str| arithmetic::number(key, attrs, annotation, ty, depth + 1);
        if let (Some(a), Some(b)) = (number(left), number(right)) {
            if let (arithmetic::NumberExpr::Constant(a), arithmetic::NumberExpr::Constant(b)) =
                (&a, &b)
            {
                return Some(Test::Constant(op.constant(*a, *b)));
            }
            return Some(Test::Numeric(op, Box::new((a, b))));
        }
        // A literal has no side effects. Normalize a literal on the left
        // without ever reversing two getter reads.
        let literal = |s: &str| matches!(s, "true" | "false" | "null") || quoted(s).is_some();
        if literal(left) && literal(right) {
            if left == "null" || right == "null" {
                return Some(Test::Constant(if left == right {
                    matches!(op, Eq | Le | Ge)
                } else {
                    op == Ne
                }));
            }
            if let (Some(a), Some(b)) = (quoted(left), quoted(right)) {
                // Java strings are compared by unsigned UTF-16 code unit.
                let order = a.encode_utf16().cmp(b.encode_utf16());
                return Some(Test::Constant(op.constant(order as i64, 0)));
            }
            if matches!(left, "true" | "false")
                && matches!(right, "true" | "false")
                && matches!(op, Eq | Ne)
            {
                return Some(Test::Constant((left == right) == (op == Eq)));
            }
        }
        let (left, op, right) = if literal(left) {
            let reversed = match op {
                Lt => Gt,
                Le => Ge,
                Gt => Lt,
                Ge => Le,
                Eq | Ne => op,
            };
            (right, reversed, left)
        } else {
            (left, op, right)
        };
        // Quoting one operand does not force lexical comparison. Defer
        // coercion until the other operand's type is known (including
        // getter results). XML bounds must keep their factory-specific value.
        if let Some(text) = quoted(right)
            && let Some(lhs) = number(left)
        {
            use arithmetic::NumberExpr as N;
            let numeric = match &lhs {
                N::Bound(bound) => {
                    matches!(
                        bound.default,
                        DefaultBound::Narrow(b'B' | b'S', _)
                            | DefaultBound::Int(_)
                            | DefaultBound::Float(_)
                            | DefaultBound::Double(_)
                            | DefaultBound::Long(_)
                    )
                }
                N::Current(ty) => !matches!(
                    ty.as_str(),
                    "Ljava/lang/String;" | "Ljava/lang/CharSequence;"
                ),
                _ => true,
            };
            if numeric {
                return Some(Test::Numeric(
                    op,
                    Box::new((lhs, N::StringLiteral(text.into_owned()))),
                ));
            }
        }
        let rhs = lookup(right).unwrap_or(right);
        if let Some(lhs) = lookup(left) {
            // XML string attributes are per factory, even when the
            // candidate used at link time contained a literal default.
            if let Some(bound) = annotation.bound(left, lhs)
                && matches!(bound.default, DefaultBound::Text(_))
                && let Some(text) = quoted(rhs)
            {
                return Some(Test::Check(
                    Source::Attribute(bound),
                    Predicate::Text(op, text.into_owned()),
                ));
            }
            if matches!(op, Eq | Ne)
                && let Some(bound) = annotation.bound(left, lhs)
                && matches!(
                    bound.default,
                    DefaultBound::Boolean(_) | DefaultBound::Inclusive(_)
                )
                && let Ok(expected) = quoted(rhs).as_deref().unwrap_or(rhs).parse::<bool>()
            {
                return Some(Test::Flag(bound, expected == (op == Eq)));
            }
            let result = if matches!(op, Eq | Ne) && matches!(rhs, "true" | "false") {
                (lhs == rhs) == (op == Eq)
            } else if let Some(s) = quoted(rhs).filter(|_| matches!(op, Eq | Ne)) {
                (lhs == s.as_ref()) == (op == Eq)
            } else {
                op.constant(lhs.parse().ok()?, rhs.parse().ok()?)
            };
            return Some(Test::Constant(result));
        }
        let quoted_rhs = quoted(rhs);
        let p = match rhs {
            "null" if matches!(op, Eq | Ne) => Predicate::Null(op == Eq),
            "true" | "false" if matches!(op, Eq | Ne) => {
                Predicate::Boolean(op == Eq, rhs == "true")
            }
            _ if quoted_rhs.is_some() => Predicate::Text(op, quoted_rhs?.into_owned()),
            _ => {
                let pair = (
                    number(left)?,
                    arithmetic::NumberExpr::Constant(rhs.parse().ok()?),
                );
                return Some(Test::Numeric(op, Box::new(pair)));
            }
        };
        let input = if left.contains("+=")
            && let Some(Term::Concat(parts)) = parse(left, attrs, annotation, ty, depth + 1)
        {
            Source::Concatenated(parts)
        } else {
            source(left, ty, attrs, annotation, depth)?
        };
        return Some(Test::Check(input, p));
    }
    if let Some(inner) = text.strip_prefix('(').and_then(|s| s.strip_suffix(')')) {
        return test(inner, attrs, annotation, ty, depth + 1);
    }
    let keyword = |word: &str| {
        text.strip_prefix(word)
            .filter(|s| s.starts_with(char::is_whitespace) || s.starts_with('('))
            .map(str::trim)
    };
    if let Some(s) = text.strip_prefix('!').or_else(|| keyword("not")) {
        let child = descend(s)?;
        return Some(match *child {
            Test::Constant(v) => Test::Constant(!v),
            _ => Test::Not(child),
        });
    }
    if let Some(s) = keyword("empty") {
        let inner = s
            .strip_prefix('(')
            .and_then(|s| s.strip_suffix(')'))
            .unwrap_or(s);
        let inner = inner.trim();
        if let Some(value) = quoted(inner) {
            return Some(Test::Constant(value.is_empty()));
        }
        if inner == "null" {
            return Some(Test::Constant(true));
        }
        if matches!(inner, "true" | "false") || inner.parse::<i64>().is_ok() {
            return Some(Test::Constant(false));
        }
        return Some(Test::Check(
            source(inner, ty, attrs, annotation, depth)?,
            Predicate::Empty,
        ));
    }
    if let Some(value) = lookup(text)
        && let Some(bound) = annotation.bound(text, value)
        && matches!(
            bound.default,
            DefaultBound::Boolean(_) | DefaultBound::Inclusive(_)
        )
    {
        return Some(Test::Flag(bound, true));
    }
    match lookup(text).unwrap_or(text) {
        "true" => Some(Test::Constant(true)),
        "false" | "null" => Some(Test::Constant(false)),
        _ => Some(Test::Check(
            source(text, ty, attrs, annotation, depth)?,
            Predicate::Truth,
        )),
    }
}

pub(super) fn parse(
    expr: &str,
    attrs: &[(&str, String)],
    annotation: &TemplateAnnotation<'_>,
    ty: &str,
    depth: u8,
) -> Option<Term> {
    if depth >= 32 {
        return None;
    }
    let text = expr.trim();
    if text == "validatedValue" {
        return Some(Term::Value);
    }
    if let Some((_, s)) = attrs.iter().find(|(name, _)| *name == text) {
        return Some(
            annotation
                .bound(text, s)
                .map(Term::Bound)
                .unwrap_or_else(|| Term::Literal(s.clone())),
        );
    }
    if let Some(s) = quoted(text) {
        return Some(Term::Literal(s.into()));
    }
    if property::Property::is_path(text) {
        return property::Property::parse_at(text, ty, attrs, annotation, depth)
            .map(Term::Property);
    }
    if let Some(call) = formatter::Format::parse(text, attrs, annotation, ty, depth + 1) {
        return Some(Term::Format(call));
    }
    if let Some(term) = arithmetic::parse(expr, attrs, annotation, ty, depth) {
        return Some(term);
    }
    let branch = |s: &str| parse(s, attrs, annotation, ty, depth + 1);
    let choice = conditional(text);
    if choice.is_none() {
        // EL string concatenation binds less tightly than arithmetic.
        // Parse all operands before emitting code, so an unknown operand
        // leaves the complete expression intact without calling getters.
        if let Some(operands) = concat_operands(text) {
            let mut parts = Template::default();
            for operand in operands {
                parts.push(branch(operand)?);
            }
            return Some(Term::Concat(parts));
        }
        if text == "null" {
            return Some(Term::Literal(String::new()));
        }
        if let Some(inner) = text.strip_prefix('(').and_then(|s| s.strip_suffix(')'))
            && top(text).all(|(_, ch)| ch.is_whitespace())
        {
            return branch(inner);
        }
    }
    let (condition, yes, no) = choice.unwrap_or((text, "'true'", "'false'"));
    let predicate = test(condition, attrs, annotation, ty, depth)?;
    if let Test::Constant(value) = predicate {
        return branch(if value { yes } else { no });
    }
    Some(Term::Choice(Box::new(Choice {
        test: predicate,
        yes: branch(yes)?,
        no: branch(no)?,
    })))
}

// Formatter arguments share the predicate compiler without converting the
// boolean result into the display strings used by a top-level EL term.
#[derive(PartialEq)]
pub(in crate::wasm::bytecode::bean_validation::messages) struct ArgumentTest(Test);

impl ArgumentTest {
    pub(in crate::wasm::bytecode::bean_validation::messages) fn constant(&self) -> Option<bool> {
        match self.0 {
            Test::Constant(value) => Some(value),
            _ => None,
        }
    }

    pub(in crate::wasm::bytecode::bean_validation::messages) fn parse(
        text: &str,
        attrs: &[(&str, String)],
        annotation: &TemplateAnnotation<'_>,
        ty: &str,
        depth: u8,
    ) -> Option<Self> {
        test(text, attrs, annotation, ty, depth).map(Self)
    }

    pub(in crate::wasm::bytecode::bean_validation::messages) fn emit<R: Read + Seek>(
        &self,
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<bool> {
        self.0.emit(l, c)
    }
}

impl Choice {
    pub(super) fn emit<R: Read + Seek>(&self, l: &mut Linker<R>, c: &mut Code) -> Result<bool> {
        if !self.test.emit(l, c)? {
            return Ok(false);
        }
        c.push(W::If(BlockType::Result(PAYLOAD)));
        self.yes.emit(l, c)?;
        c.push(W::Else);
        self.no.emit(l, c)?;
        c.push(W::End);
        Ok(true)
    }
}

impl Test {
    fn emit<R: Read + Seek>(&self, l: &mut Linker<R>, c: &mut Code) -> Result<bool> {
        match self {
            Self::Constant(b) => c.push(W::I32Const(i32::from(*b))),
            Self::Flag(bound, expected) => {
                bound.emit(l, c)?;
                if !expected {
                    c.push(W::I32Eqz);
                }
            }
            Self::Not(inner) => {
                if !inner.emit(l, c)? {
                    return Ok(false);
                }
                c.push(W::I32Eqz);
            }
            Self::And(left, right) | Self::Or(left, right) => {
                if !left.emit(l, c)? {
                    return Ok(false);
                }
                let or = matches!(self, Self::Or(..));
                if or {
                    c.push(W::I32Eqz);
                }
                c.push(W::If(BlockType::Result(ValType::I32)));
                if !right.emit(l, c)? {
                    return Ok(false);
                }
                c.extend([W::Else, W::I32Const(i32::from(or)), W::End]);
            }
            Self::Numeric(op, pair) => {
                let (a, b) = &**pair;
                // Both operands run once, in order, even if the first is null.
                // Keep pure arithmetic comparisons unboxed.
                let (left, right) = if a.computed() && b.computed() {
                    (None, None)
                } else {
                    (
                        a.save_operand(EL_LEFT, l, c)?,
                        b.save_operand(EL_RIGHT, l, c)?,
                    )
                };
                let nullable = left.is_some() || right.is_some();
                if nullable {
                    for (saved, slot) in [(&left, EL_LEFT), (&right, EL_RIGHT)] {
                        if saved.is_some() {
                            c.extend([W::LocalGet(slot), W::RefIsNull]);
                        } else {
                            c.push(W::I32Const(0));
                        }
                    }
                    c.extend([W::I32Or, W::If(BlockType::Result(ValType::I32))]);
                    if left.is_some() && right.is_some() && !matches!(op, Lt | Gt) {
                        c.extend([W::LocalGet(EL_LEFT), W::LocalGet(EL_RIGHT), W::RefEq]);
                        if *op == Ne {
                            c.push(W::I32Eqz);
                        }
                    } else {
                        c.push(W::I32Const(i32::from(*op == Ne)));
                    }
                    c.push(W::Else);
                }
                let a = left.as_ref().unwrap_or(a);
                let b = right.as_ref().unwrap_or(b);
                if let (arithmetic::NumberExpr::Saved(_, x), arithmetic::NumberExpr::Saved(_, y)) =
                    (a, b)
                    && x == "Ljava/lang/String;"
                    && x == y
                {
                    c.extend([
                        W::LocalGet(EL_LEFT),
                        W::LocalGet(EL_RIGHT),
                        W::Call(virtual_call(
                            Builtin::String,
                            "compareTo",
                            "(Ljava/lang/String;)I",
                            l,
                        )?),
                        W::I64ExtendI32S,
                        W::I64Const(0),
                        op.integer(),
                        W::End,
                    ]);
                    return Ok(true);
                }
                if let (
                    arithmetic::NumberExpr::Saved(slot, ty),
                    arithmetic::NumberExpr::StringLiteral(text),
                ) = (a, b)
                    && matches!(
                        ty.as_str(),
                        "Ljava/lang/String;" | "Ljava/lang/CharSequence;"
                    )
                {
                    c.push(W::LocalGet(*slot));
                    if !Predicate::Text(*op, text.clone()).emit(ty, l, c)? {
                        return Ok(false);
                    }
                    c.push(W::End);
                    return Ok(true);
                }
                let Some(kind) = a.pair(b, '=', l, c)? else {
                    return Ok(false);
                };
                if kind == arithmetic::Kind::Dynamic {
                    let engine = l.builtin_instance(B(Engine));
                    c.extend([
                        W::I32Const(i32::from(matches!(op, Eq | Ne))),
                        W::Call(static_call(
                            engine,
                            Builtin::Servlet(crate::wasm::bytecode::servlet::Class::ElEval),
                            "compareNumbers",
                            "(Ljava/lang/Object;Ljava/lang/Object;Z)I",
                            l,
                        )?),
                        W::I64ExtendI32S,
                        W::I64Const(0),
                    ]);
                } else if matches!(kind, arithmetic::Kind::Integer | arithmetic::Kind::Decimal) {
                    kind.compare(matches!(op, Eq | Ne), l, c)?;
                } else if kind == arithmetic::Kind::Double {
                    let engine = l.builtin_instance(B(Engine));
                    c.push(W::Call(static_call(
                        engine,
                        Builtin::Wrapper(Primitive::Double),
                        "compare",
                        "(DD)I",
                        l,
                    )?));
                    c.extend([W::I64ExtendI32S, W::I64Const(0)]);
                }
                c.push(op.integer());
                if nullable {
                    c.push(W::End);
                }
            }
            Self::Check(source, predicate) => {
                let ty = match source {
                    Source::Current(ty) => {
                        c.push(W::LocalGet(CURRENT));
                        ty.clone()
                    }
                    Source::Attribute(bound) => {
                        bound.boxed(l, c)?;
                        match bound.default {
                            DefaultBound::Text(_) => "Ljava/lang/String;",
                            DefaultBound::Inclusive(_) | DefaultBound::Boolean(_) => {
                                "Ljava/lang/Boolean;"
                            }
                            _ => "Ljava/lang/Object;",
                        }
                        .to_owned()
                    }
                    Source::Formatted(call) => {
                        if !call.emit_call(l, c)? {
                            return Ok(false);
                        }
                        "Ljava/lang/String;".to_owned()
                    }
                    Source::Concatenated(parts) => {
                        parts.emit(l, c)?;
                        "Ljava/lang/String;".to_owned()
                    }
                    Source::Path(path) => {
                        let Some(steps) = path.resolve(l) else {
                            return Ok(false);
                        };
                        let ty = steps.result.clone();
                        property::read(steps, l, c)?;
                        ty
                    }
                };
                return predicate.emit(&ty, l, c);
            }
        }
        Ok(true)
    }
}

impl Predicate {
    fn emit<R: Read + Seek>(&self, ty: &str, l: &mut Linker<R>, c: &mut Code) -> Result<bool> {
        if let Self::Null(equal) = self {
            c.push(W::RefIsNull);
            if !equal {
                c.push(W::I32Eqz);
            }
            return Ok(true);
        }
        // The shared EL operator handles null itself. Keep the short
        // String path inline for statically typed operands.
        if matches!(self, Self::Empty) && ty != "Ljava/lang/String;" {
            let engine = l.builtin_instance(B(Engine));
            c.push(W::Call(static_call(
                engine,
                Builtin::Servlet(crate::wasm::bytecode::servlet::Class::ElEval),
                "evalEmpty",
                "(Ljava/lang/Object;)Z",
                l,
            )?));
            return Ok(true);
        }
        let on_null = matches!(
            self,
            Self::Empty | Self::Text(Ne, _) | Self::Boolean(false, _)
        );
        c.extend([
            W::LocalTee(TEMP),
            W::RefIsNull,
            W::If(BlockType::Result(ValType::I32)),
            W::I32Const(i32::from(on_null)),
            W::Else,
            W::LocalGet(TEMP),
        ]);
        match self {
            Self::Truth | Self::Boolean(..) if matches!(ty, "Z" | "Ljava/lang/Boolean;") => {
                c.push(W::Call(virtual_call(
                    Builtin::Wrapper(Primitive::Boolean),
                    "booleanValue",
                    "()Z",
                    l,
                )?));
                if let Self::Boolean(eq, value) = self
                    && eq != value
                {
                    c.push(W::I32Eqz);
                }
            }
            Self::Empty if ty == "Ljava/lang/String;" => {
                c.push(W::Call(virtual_call(Builtin::String, "isEmpty", "()Z", l)?))
            }
            Self::Text(op, value)
                if matches!(
                    ty,
                    "Ljava/lang/String;" | "Ljava/lang/Object;" | "Ljava/lang/CharSequence;"
                ) =>
            {
                // Erased Map/List values can still be strings. A failed
                // type check must go through the term's exception fallback.
                if ty != "Ljava/lang/String;" {
                    let string = l.classes.load_builtin(Builtin::String);
                    l.type_test(string, c);
                    c.extend([W::I32Eqz, W::If(EMPTY)]);
                    throw(Builtin::ClassCastException, l, c);
                    c.extend([W::End, W::LocalGet(TEMP)]);
                }
                c.push(W::Call(concat::word(value, l)));
                if matches!(op, Eq | Ne) {
                    c.push(W::Call(l.string_equals()));
                    if *op == Ne {
                        c.push(W::I32Eqz);
                    }
                } else {
                    c.extend([
                        W::Call(virtual_call(
                            Builtin::String,
                            "compareTo",
                            "(Ljava/lang/String;)I",
                            l,
                        )?),
                        W::I64ExtendI32S,
                        W::I64Const(0),
                        op.integer(),
                    ]);
                }
            }
            _ => return Ok(false),
        }
        c.push(W::End);
        Ok(true)
    }
}

#[test]
fn concat_respects_quotes_groups_and_lower_precedence() {
    assert_eq!(
        concat_operands("'a+=b' += (x == y ? 'a' : 'b')").unwrap(),
        ["'a+=b' ", " (x == y ? 'a' : 'b')"]
    );
    for text in ["a += b eq c", "x != y += z", "a += b && c", "list['+=']"] {
        assert_eq!(concat_operands(text), None);
    }
}
