//! Compile numeric EL terms with per-operation promotion. For example,
//! (long + long) / 2 must wrap the sum before converting it to double.
use super::*;
mod numeric;
use crate::java::classfile::AnnotationValue as A;
use crate::wasm::bytecode::Value;
use crate::wasm::bytecode::servlet::{Class::ElEval, arithmetic_opcode};
use crate::wasm::bytecode::{bean_validation::index::TEMP, exceptions};
pub(super) use numeric::Kind;

const EVAL: Builtin = Builtin::Servlet(ElEval);

#[derive(PartialEq)]
pub(super) struct Expression {
    original: String,
    value: NumberExpr,
}

#[derive(PartialEq)]
pub(in crate::wasm::bytecode::bean_validation::messages) enum NumberExpr {
    Constant(i64),
    StringLiteral(String),
    Null,
    Bound(Bound),
    Double(u64),
    Negate(Box<NumberExpr>),
    Current(String),
    Saved(u32, String),
    Property(property::Property),
    Binary(char, Box<NumberExpr>, Box<NumberExpr>),
}

pub(super) fn parse(
    expr: &str,
    attrs: &[(&str, String)],
    annotation: &TemplateAnnotation<'_>,
    ty: &str,
    depth: u8,
) -> Option<Term> {
    let value = number(expr, attrs, annotation, ty, depth)?;
    match value {
        NumberExpr::Constant(n) => Some(Term::Literal(n.to_string())),
        NumberExpr::Binary(..) | NumberExpr::Double(_) | NumberExpr::Negate(_) => {
            Some(Term::Arithmetic(Box::new(Expression {
                original: format!("${{{expr}}}"),
                value,
            })))
        }
        _ => None,
    }
}

pub(in crate::wasm::bytecode::bean_validation::messages) fn number(
    text: &str,
    attrs: &[(&str, String)],
    annotation: &TemplateAnnotation<'_>,
    ty: &str,
    depth: u8,
) -> Option<NumberExpr> {
    if depth >= 32 {
        return None;
    }
    let text = text.trim();
    if let Ok(n) = text.parse() {
        return Some(NumberExpr::Constant(n));
    }
    if text.contains(['.', 'e', 'E'])
        && text.starts_with(|c: char| c.is_ascii_digit() || c == '.' || c == '-')
        && let Ok(n) = text.parse::<f64>()
    {
        return Some(NumberExpr::Double(n.to_bits()));
    }
    if text == "validatedValue" {
        return Some(NumberExpr::Current(ty.into()));
    }
    if let Some((_, value)) = attrs.iter().find(|(name, _)| *name == text) {
        if let Some(bound) = annotation.bound(text, value) {
            return Some(NumberExpr::Bound(bound));
        }
        return match annotation.elements.get(text) {
            Some(A::Long(n)) => Some(NumberExpr::Constant(*n)),
            Some(A::Float(bits)) => Some(NumberExpr::Double(
                f64::from(f32::from_bits(*bits)).to_bits(),
            )),
            Some(A::Double(bits)) => Some(NumberExpr::Double(*bits)),
            Some(A::Integer(n) | A::Narrow(b'B' | b'S', n)) => {
                Some(NumberExpr::Constant((*n).into()))
            }
            None if matches!(text, "min" | "max" | "integer" | "fraction") => {
                Some(NumberExpr::Constant(value.parse().ok()?))
            }
            _ => None,
        };
    }
    // Only arithmetic operands use EL numeric coercion. Keep bare quoted
    // strings and null on the normal string and comparison paths.
    let descend = |part: &str| {
        let part = part.trim();
        if part == "null" {
            return Some(NumberExpr::Null);
        }
        if let Some(text) = super::super::quoted::whole(part) {
            return Some(NumberExpr::StringLiteral(text.into_owned()));
        }
        number(part, attrs, annotation, ty, depth + 1)
    };
    // Split on the last operator of lowest precedence. Do not split on
    // unary signs, exponents or the names of bean properties.
    let mut sum = None;
    let mut product = None;
    let mut operand_start = 0;
    for (i, op) in condition::top(text) {
        if i < operand_start {
            continue;
        }
        let left = text[operand_start..i].trim();
        let (op, size) = match op {
            '?' | ':' => return None,
            '+' | '-'
                if left.is_empty()
                    || (left.ends_with(['e', 'E'])
                        && left[..left.len() - 1].parse::<f64>().is_ok()) =>
            {
                continue;
            }
            '+' | '-' | '*' | '/' | '%' => (op, 1),
            'd' | 'm' => {
                let tail = &text[i..];
                let op = if tail.starts_with("div") {
                    '/'
                } else if tail.starts_with("mod") {
                    '%'
                } else {
                    continue;
                };
                // A quote, closing delimiter or number can end a token
                // without whitespace. A getter name ending in a digit
                // still belongs to the identifier.
                if !text[..i].ends_with(char::is_whitespace)
                    && !left.ends_with([')', ']', '\'', '"'])
                    && !(left.ends_with(|ch: char| ch.is_ascii_digit())
                        && left.parse::<f64>().is_ok())
                {
                    continue;
                }
                if !tail[3..].starts_with(|ch: char| {
                    ch.is_whitespace() || matches!(ch, '(' | '-' | '\'' | '"')
                }) {
                    continue;
                }
                (op, 3)
            }
            _ => continue,
        };
        operand_start = i + size;
        let part = Some((i, op, operand_start));
        if matches!(op, '+' | '-') {
            sum = part;
        } else {
            product = part;
        }
    }
    let (a, op, b) = if let Some((i, op, end)) = sum.or(product) {
        (descend(&text[..i])?, op, descend(&text[end..])?)
    } else if let Some(path) = property::Property::parse_at(text, ty, attrs, annotation, depth) {
        // Split outer arithmetic before descending into a subscript. Otherwise
        // nested expressions such as a[b[c + 1] + 1] reparse each prefix.
        return Some(NumberExpr::Property(path));
    } else if let Some(s) = text.strip_prefix('-') {
        return Some(NumberExpr::Negate(Box::new(descend(s)?)));
    } else {
        return descend(text.strip_prefix('(')?.strip_suffix(')')?);
    };
    if let (NumberExpr::Constant(a), NumberExpr::Constant(b)) = (&a, &b) {
        match op {
            '+' => return Some(NumberExpr::Constant(a.wrapping_add(*b))),
            '-' => return Some(NumberExpr::Constant(a.wrapping_sub(*b))),
            '*' => return Some(NumberExpr::Constant(a.wrapping_mul(*b))),
            '%' if *b != 0 => return Some(NumberExpr::Constant(a.wrapping_rem(*b))),
            _ => {}
        }
    }
    Some(NumberExpr::Binary(op, Box::new(a), Box::new(b)))
}

impl NumberExpr {
    // A bare reference still needs EL's null comparison rules.
    pub(super) fn computed(&self) -> bool {
        !matches!(self, Self::Current(_) | Self::Property(_))
    }

    pub(super) fn save_operand<R: Read + Seek>(
        &self,
        slot: u32,
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<Option<Self>> {
        let ty = match self {
            Self::Current(ty) => {
                c.push(W::LocalGet(CURRENT));
                ty.clone()
            }
            Self::Property(p) => {
                let Some(path) = p.resolve(l) else {
                    return Ok(None);
                };
                let ty = path.result.clone();
                property::read(path, l, c)?;
                ty
            }
            Self::Binary(..) | Self::Negate(_) => {
                let Some(kind) = self.emit(l, c)? else {
                    return Ok(None);
                };
                Self::box_result(kind, l, c)?;
                match kind {
                    Kind::Dynamic => "Ljava/lang/Number;",
                    Kind::Double => "D",
                    Kind::Long => "J",
                    Kind::Integer => "Ljava/math/BigInteger;",
                    Kind::Decimal => "Ljava/math/BigDecimal;",
                }
                .to_owned()
            }
            _ => return Ok(None),
        };
        c.push(W::LocalSet(slot));
        Ok(Some(Self::Saved(slot, ty)))
    }

    fn nullable(&self) -> bool {
        match self {
            Self::Null | Self::Property(_) => true,
            Self::Current(ty) => ty.starts_with(['L', '[']),
            _ => false,
        }
    }

    pub(super) fn pair<R: Read + Seek>(
        &self,
        b: &Self,
        op: char,
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<Option<Kind>> {
        // EL returns Long(0) for two null operands, even for division
        // and remainder. Keep both boxed until this check in evalArith.
        let preserve = op != '=' && self.nullable() && b.nullable();
        let mut lhs = Code::new();
        let Some(left) = self.emit_operand(l, &mut lhs, preserve)? else {
            return Ok(None);
        };
        let mut rhs = Code::new();
        // For a known integral operand, a signed decimal literal can be
        // converted once without boxing or linking the general EL comparator.
        // Leave other inputs to Java coercion, including conversion failures.
        if op == '='
            && left == Kind::Long
            && let Self::StringLiteral(text) = b
            && let Ok(integer) = text.parse::<i64>()
        {
            c.append(&mut lhs);
            c.push(W::I64Const(integer));
            return Ok(Some(Kind::Long));
        }
        let Some(right) = b.emit_operand(l, &mut rhs, preserve)? else {
            return Ok(None);
        };
        let result = left.promote(right, op);
        if result == Kind::Dynamic {
            // Keep the left operand on the Wasm stack while a getter or a
            // nested expression evaluates the right operand using TEMP.
            if op != '=' {
                c.push(W::I32Const(arithmetic_opcode(op)));
            }
            c.append(&mut lhs);
            Self::box_result(left, l, c)?;
            c.append(&mut rhs);
            Self::box_result(right, l, c)?;
            return Ok(Some(result));
        }
        result.append(left, lhs, l, c)?;
        result.append(right, rhs, l, c)?;
        Ok(Some(result))
    }

    pub(in crate::wasm::bytecode::bean_validation::messages) fn boxed<R: Read + Seek>(
        &self,
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<bool> {
        if let Self::Bound(bound) = self {
            bound.boxed(l, c)?;
            return Ok(true);
        }
        let Some(kind) = self.emit(l, c)? else {
            return Ok(false);
        };
        Self::box_result(kind, l, c)?;
        Ok(true)
    }

    fn box_result<R: Read + Seek>(kind: Kind, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
        if matches!(kind, Kind::Integer | Kind::Decimal | Kind::Dynamic) {
            return Ok(());
        }
        let primitive = if kind == Kind::Double {
            Primitive::Double
        } else {
            Primitive::Long
        };
        let engine = l.builtin_instance(B(Engine));
        c.push(W::Call(static_call(
            engine,
            Builtin::Wrapper(primitive),
            "valueOf",
            &primitive.factory_descriptor(),
            l,
        )?));
        Ok(())
    }

    fn emit<R: Read + Seek>(&self, l: &mut Linker<R>, c: &mut Code) -> Result<Option<Kind>> {
        self.emit_operand(l, c, false)
    }

    fn emit_operand<R: Read + Seek>(
        &self,
        l: &mut Linker<R>,
        c: &mut Code,
        preserve: bool,
    ) -> Result<Option<Kind>> {
        let ty = match self {
            Self::Bound(bound) => {
                let Some(ty) = bound.emit(l, c)? else {
                    return Ok(Some(Kind::Dynamic));
                };
                if matches!(ty, Primitive::Int | Primitive::Boolean) {
                    c.push(W::I64ExtendI32S);
                }
                return Ok(Some(Kind::Long));
            }
            Self::StringLiteral(text) => {
                c.push(W::Call(concat::word(text, l)));
                return Ok(Some(Kind::Dynamic));
            }
            Self::Null => {
                c.push(W::RefNull(NULL_REF));
                return Ok(Some(Kind::Dynamic));
            }
            Self::Constant(n) => {
                c.push(W::I64Const(*n));
                return Ok(Some(Kind::Long));
            }
            Self::Double(bits) => {
                c.push(W::F64Const(f64::from_bits(*bits).into()));
                return Ok(Some(Kind::Double));
            }
            Self::Saved(slot, ty) => {
                c.push(W::LocalGet(*slot));
                ty.clone()
            }
            Self::Negate(expr) => {
                let kind = expr.emit(l, c)?;
                match kind {
                    Some(big @ (Kind::Integer | Kind::Decimal)) => big.negate(l, c)?,
                    Some(Kind::Dynamic) => {
                        let engine = l.builtin_instance(B(Engine));
                        c.push(W::Call(static_call(
                            engine,
                            EVAL,
                            "evalNeg",
                            "(Ljava/lang/Object;)Ljava/lang/Object;",
                            l,
                        )?));
                    }
                    Some(Kind::Double) => c.push(W::F64Neg),
                    Some(Kind::Long) => c.extend([W::I64Const(-1), W::I64Mul]),
                    _ => {}
                }
                return Ok(kind);
            }
            Self::Binary(op, a, b) => {
                let Some(kind) = a.pair(b, *op, l, c)? else {
                    return Ok(None);
                };
                if matches!(kind, Kind::Integer | Kind::Decimal) {
                    kind.binary(*op, l, c)?;
                    return Ok(Some(kind));
                }
                if kind == Kind::Dynamic {
                    let engine = l.builtin_instance(B(Engine));
                    c.push(W::Call(static_call(
                        engine,
                        EVAL,
                        "evalArith",
                        "(ILjava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                        l,
                    )?));
                    return Ok(Some(kind));
                }
                if kind == Kind::Double {
                    c.push(match op {
                        '+' => W::F64Add,
                        '-' => W::F64Sub,
                        '*' => W::F64Mul,
                        '/' => W::F64Div,
                        '%' => W::Call(l.floating_remainder(Value::Double)),
                        _ => unreachable!(),
                    });
                    return Ok(Some(Kind::Double));
                }
                c.push(match op {
                    '+' => W::I64Add,
                    '-' => W::I64Sub,
                    '*' => W::I64Mul,
                    '%' if matches!(**b,Self::Constant(n) if n!=0) => W::I64RemS,
                    '%' => W::Call(l.checked_long_remainder()),
                    _ => unreachable!(),
                });
                return Ok(Some(Kind::Long));
            }
            Self::Current(ty) => {
                c.push(W::LocalGet(CURRENT));
                ty.clone()
            }
            Self::Property(p) => {
                let Some(steps) = p.resolve(l) else {
                    return Ok(None);
                };
                let ty = steps.result.clone();
                property::read(steps, l, c)?;
                ty
            }
        };
        if preserve {
            return Ok(Some(Kind::Dynamic));
        }
        // A saved comparison operand has already passed the joint null test.
        let checked = matches!(self, Self::Saved(..));
        if let Some(kind) = Kind::big(&ty) {
            if checked {
                return Ok(Some(kind));
            }
            c.extend([
                W::LocalTee(TEMP),
                W::RefIsNull,
                W::If(BlockType::Result(PAYLOAD)),
                W::I64Const(0),
            ]);
            kind.from_long(l, c)?;
            c.extend([W::Else, W::LocalGet(TEMP), W::End]);
            return Ok(Some(kind));
        }
        let (kind, wasm, zero, name, descriptor) = match ty.as_str() {
            "Ljava/lang/Number;" | "Ljava/lang/Object;" | "Ljava/lang/String;" => {
                return Ok(Some(Kind::Dynamic));
            }
            "B"
            | "S"
            | "I"
            | "J"
            | "Ljava/lang/Byte;"
            | "Ljava/lang/Short;"
            | "Ljava/lang/Integer;"
            | "Ljava/lang/Long;" => (Kind::Long, ValType::I64, W::I64Const(0), "longValue", "()J"),
            "F" | "D" | "Ljava/lang/Float;" | "Ljava/lang/Double;" => (
                Kind::Double,
                ValType::F64,
                W::F64Const(0.0.into()),
                "doubleValue",
                "()D",
            ),
            _ => return Ok(None),
        };
        if checked {
            c.push(W::Call(virtual_call(Builtin::Number, name, descriptor, l)?));
            return Ok(Some(kind));
        }
        c.extend([
            W::LocalTee(TEMP),
            W::RefIsNull,
            W::If(BlockType::Result(wasm)),
            zero,
            W::Else,
            W::LocalGet(TEMP),
            W::Call(virtual_call(Builtin::Number, name, descriptor, l)?),
            W::End,
        ]);
        Ok(Some(kind))
    }
}

impl Expression {
    pub(super) fn emit<R: Read + Seek>(&self, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
        let mut body = Code::new();
        let Some(kind) = self.value.emit(l, &mut body)? else {
            c.push(W::Call(concat::word(&self.original, l)));
            return Ok(());
        };
        c.push(W::Block(BlockType::Result(PAYLOAD)));
        exceptions::open_catch(c);
        c.append(&mut body);
        let engine = l.builtin_instance(B(Engine));
        c.extend([
            W::Call(static_call(
                engine,
                Builtin::String,
                "valueOf",
                match kind {
                    Kind::Double => "(D)Ljava/lang/String;",
                    Kind::Long => "(J)Ljava/lang/String;",
                    _ => "(Ljava/lang/Object;)Ljava/lang/String;",
                },
                l,
            )?),
            W::Br(2),
        ]);
        fallback(&self.original, l, c);
        Ok(())
    }
}
