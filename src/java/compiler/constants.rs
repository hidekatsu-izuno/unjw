use crate::java::JavaVersion;
use crate::java::compiler::{
    Keyword, Number, NumberKind, Symbol,
    syntax::{
        Type, TypeKind,
        expression::{ExprId, ExprKind, Expression, Literal},
    },
};

mod floating;

pub(super) use floating::number_literal;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(super) enum Constant {
    Byte(i8),
    Short(i16),
    Int(i32),
    Char(u16),
    Long(i64),
    Float(u32),
    Double(u64),
    Boolean(bool),
    String(Vec<u16>),
}

impl Constant {
    pub(super) fn valid_descriptor(descriptor: &str) -> bool {
        matches!(
            descriptor,
            "Z" | "B" | "S" | "C" | "I" | "J" | "F" | "D" | "Ljava/lang/String;"
        )
    }

    pub(super) fn from_classfile(
        literal: crate::java::classfile::Literal,
        descriptor: &str,
    ) -> Option<Self> {
        use crate::java::classfile::{Literal, Number};
        Some(match (literal, descriptor) {
            (Literal::Number(Number::Int(value)), "Z") => Self::Boolean(value & 1 != 0),
            (Literal::Number(Number::Int(value)), "B") => Self::Byte(value as i8),
            (Literal::Number(Number::Int(value)), "S") => Self::Short(value as i16),
            (Literal::Number(Number::Int(value)), "C") => Self::Char(value as u16),
            (Literal::Number(Number::Int(value)), "I") => Self::Int(value),
            (Literal::Number(Number::Long(value)), "J") => Self::Long(value),
            (Literal::Number(Number::Float(bits)), "F") => Self::Float(bits),
            (Literal::Number(Number::Double(bits)), "D") => Self::Double(bits),
            (Literal::String(value), "Ljava/lang/String;") => Self::String(value),
            _ => return None,
        })
    }

    pub(super) fn int(&self) -> Option<i32> {
        match *self {
            Self::Byte(value) => Some(i32::from(value)),
            Self::Short(value) => Some(i32::from(value)),
            Self::Int(value) => Some(value),
            Self::Char(value) => Some(i32::from(value)),
            _ => None,
        }
    }

    fn integral(&self) -> Option<i64> {
        match *self {
            Self::Long(value) => Some(value),
            _ => self.int().map(i64::from),
        }
    }

    pub(super) fn assigned_to(self, descriptor: &str) -> Option<Self> {
        Some(match descriptor {
            "B" => Self::Byte(i8::try_from(self.int()?).ok()?),
            "C" => Self::Char(u16::try_from(self.int()?).ok()?),
            "S" => Self::Short(i16::try_from(self.int()?).ok()?),
            "I" => Self::Int(self.int()?),
            "J" => Self::Long(self.integral()?),
            "F" if !matches!(self, Self::Double(_)) => Self::Float(self.float()?.to_bits()),
            "D" => Self::Double(self.double()?.to_bits()),
            "Z" if matches!(self, Self::Boolean(_)) => self,
            "Ljava/lang/String;" if matches!(self, Self::String(_)) => self,
            _ => return None,
        })
    }

    fn cast(self, keyword: Keyword) -> Option<Self> {
        let int = || match self {
            Self::Float(bits) => Some(f32::from_bits(bits) as i32),
            Self::Double(bits) => Some(f64::from_bits(bits) as i32),
            _ => Some(self.integral()? as i32),
        };
        Some(match keyword {
            Keyword::Byte => Self::Byte(int()? as i8),
            Keyword::Char => Self::Char(int()? as u16),
            Keyword::Short => Self::Short(int()? as i16),
            Keyword::Int => Self::Int(int()?),
            Keyword::Long => Self::Long(match self {
                Self::Float(bits) => f32::from_bits(bits) as i64,
                Self::Double(bits) => f64::from_bits(bits) as i64,
                _ => self.integral()?,
            }),
            Keyword::Float => Self::Float(self.float()?.to_bits()),
            Keyword::Double => Self::Double(self.double()?.to_bits()),
            _ => return None,
        })
    }

    pub(super) fn text(&self, release: JavaVersion) -> Vec<u16> {
        match self {
            Self::String(value) => value.clone(),
            Self::Char(value) => vec![*value],
            Self::Byte(value) => value.to_string().encode_utf16().collect(),
            Self::Short(value) => value.to_string().encode_utf16().collect(),
            Self::Int(value) => value.to_string().encode_utf16().collect(),
            Self::Long(value) => value.to_string().encode_utf16().collect(),
            Self::Boolean(value) => value.to_string().encode_utf16().collect(),
            Self::Float(bits) => crate::wasm::archive_runtime::floating_text_for_release(
                i64::from(*bits),
                false,
                release.release(),
            )
            .encode_utf16()
            .collect(),
            Self::Double(bits) => crate::wasm::archive_runtime::floating_text_for_release(
                *bits as i64,
                true,
                release.release(),
            )
            .encode_utf16()
            .collect(),
        }
    }

    fn descriptor(&self) -> &'static str {
        match self {
            Self::Byte(_) => "B",
            Self::Short(_) => "S",
            Self::Int(_) => "I",
            Self::Char(_) => "C",
            Self::Long(_) => "J",
            Self::Float(_) => "F",
            Self::Double(_) => "D",
            Self::Boolean(_) => "Z",
            Self::String(_) => "Ljava/lang/String;",
        }
    }
}

pub(super) struct Evaluator<E, C, D> {
    pub expression: E,
    pub reference: C,
    pub descriptor: D,
    pub release: JavaVersion,
}

impl<'a, E, C, D> Evaluator<E, C, D>
where
    E: Fn(ExprId) -> &'a Expression,
    C: Fn(&ExprKind) -> Option<Constant>,
    D: Fn(&Type) -> Option<String>,
{
    pub(super) fn evaluate(&self, id: ExprId) -> Option<Constant> {
        self.evaluate_inner(id, 0, false)
    }

    // An annotation element has no bytecode location for its own casts.
    // The binder validates their type annotations before folding the value.
    pub(super) fn evaluate_annotation_element(&self, id: ExprId) -> Option<Constant> {
        self.evaluate_inner(id, 0, true)
    }

    fn evaluate_inner(&self, id: ExprId, depth: usize, annotation_element: bool) -> Option<Constant> {
        if depth >= 256 {
            return None;
        }
        let evaluate = |id| self.evaluate_inner(id, depth + 1, annotation_element);
        match &(self.expression)(id).kind {
            kind @ (ExprKind::Name(_) | ExprKind::Select { .. }) => (self.reference)(kind),
            ExprKind::Parenthesized(inner) => evaluate(*inner),
            ExprKind::Literal(literal) => Some(match literal {
                Literal::Number(number) => return number_literal(number),
                Literal::Character(value) => Constant::Char(*value),
                Literal::Boolean(value) => Constant::Boolean(*value),
                Literal::String(text) | Literal::TextBlock(text) => Constant::String(text.clone()),
                Literal::Null => return None,
            }),
            ExprKind::Cast {
                ty,
                bounds,
                operand,
            } if bounds.is_empty() && ty.dimensions.is_empty() => {
                let TypeKind::Primitive {
                    keyword,
                    annotations,
                } = &ty.kind
                else {
                    let descriptor = (self.descriptor)(ty)?;
                    if descriptor == "Ljava/lang/String;" {
                        return evaluate(*operand)?.assigned_to(&descriptor);
                    }
                    return None;
                };
                if !annotations.is_empty() && !annotation_element {
                    return None;
                }
                let value = evaluate(*operand)?;
                if *keyword == Keyword::Boolean && matches!(value, Constant::Boolean(_)) {
                    Some(value)
                } else {
                    value.cast(*keyword)
                }
            }
            ExprKind::Prefix { operator, operand } => {
                if *operator == Symbol::Minus
                    && let ExprKind::Literal(Literal::Number(number)) =
                        &(self.expression)(*operand).kind
                    && let Some(value) = integer_literal(number, true)
                {
                    return Some(value);
                }
                let value = evaluate(*operand)?;
                Some(match (operator, &value) {
                    (Symbol::Not, Constant::Boolean(value)) => Constant::Boolean(!value),
                    (
                        Symbol::Plus,
                        Constant::Long(_) | Constant::Float(_) | Constant::Double(_),
                    ) => value,
                    (Symbol::Plus, _) => Constant::Int(value.int()?),
                    (Symbol::Minus, Constant::Long(value)) => Constant::Long(value.wrapping_neg()),
                    (Symbol::Minus, Constant::Float(value)) => Constant::Float(value ^ (1 << 31)),
                    (Symbol::Minus, Constant::Double(value)) => Constant::Double(value ^ (1 << 63)),
                    (Symbol::Minus, _) => Constant::Int(value.int()?.wrapping_neg()),
                    (Symbol::Complement, Constant::Long(value)) => Constant::Long(!value),
                    (Symbol::Complement, _) => Constant::Int(!value.int()?),
                    _ => return None,
                })
            }
            ExprKind::Binary {
                operator,
                left,
                right,
            } => binary_constant(*operator, evaluate(*left)?, evaluate(*right)?, self.release),
            ExprKind::Conditional {
                condition,
                then_value,
                else_value,
            } => conditional_constant(
                evaluate(*condition)?,
                evaluate(*then_value)?,
                evaluate(*else_value)?,
            ),
            _ => None,
        }
    }
}

fn conditional_constant(test: Constant, yes: Constant, no: Constant) -> Option<Constant> {
    let Constant::Boolean(test) = test else {
        return None;
    };
    let left = yes.descriptor();
    let right = no.descriptor();
    let selected = if test { &yes } else { &no };
    if left == right {
        return Some(selected.clone());
    }
    let target = match (left, right) {
        ("B", "S") | ("S", "B") => "S",
        (small @ ("B" | "S" | "C"), "I") if no.clone().assigned_to(small).is_some() => small,
        ("I", small @ ("B" | "S" | "C")) if yes.clone().assigned_to(small).is_some() => small,
        ("D", _) | (_, "D") => "D",
        ("F", _) | (_, "F") => "F",
        ("J", _) | (_, "J") => "J",
        _ => "I",
    };
    yes.clone().assigned_to(target)?;
    no.clone().assigned_to(target)?;
    selected.clone().assigned_to(target)
}

pub(super) fn integer_literal(number: &Number, negated: bool) -> Option<Constant> {
    let spelling = &number.spelling;
    let digits = match number.radix {
        2 | 16 => spelling.get(2..)?,
        _ => spelling.as_str(),
    };
    let radix = u32::from(number.radix);
    match number.kind {
        NumberKind::Int => {
            let bits = u32::from_str_radix(digits, radix).ok()?;
            if radix == 10 && bits > i32::MAX as u32 + u32::from(negated) {
                return None;
            }
            let value = bits as i32;
            Some(Constant::Int(if negated {
                value.wrapping_neg()
            } else {
                value
            }))
        }
        NumberKind::Long => {
            let bits = u64::from_str_radix(digits.strip_suffix(['l', 'L'])?, radix).ok()?;
            if radix == 10 && bits > i64::MAX as u64 + u64::from(negated) {
                return None;
            }
            let value = bits as i64;
            Some(Constant::Long(if negated {
                value.wrapping_neg()
            } else {
                value
            }))
        }
        _ => None,
    }
}

fn binary_constant(
    operator: Symbol,
    left: Constant,
    right: Constant,
    release: JavaVersion,
) -> Option<Constant> {
    use Symbol::*;
    if let (Constant::Boolean(left), Constant::Boolean(right)) = (&left, &right) {
        return Some(Constant::Boolean(match operator {
            Equal => left == right,
            NotEqual => left != right,
            And | AndThen => left & right,
            Or | OrElse => left | right,
            Xor => left ^ right,
            _ => return None,
        }));
    }
    if matches!(left, Constant::String(_)) || matches!(right, Constant::String(_)) {
        return match operator {
            Plus => {
                let mut text = left.text(release);
                text.extend(right.text(release));
                Some(Constant::String(text))
            }
            Equal | NotEqual
                if matches!((&left, &right), (Constant::String(_), Constant::String(_))) =>
            {
                Some(Constant::Boolean((left == right) == (operator == Equal)))
            }
            _ => None,
        };
    }

    if matches!(left, Constant::Double(_)) || matches!(right, Constant::Double(_)) {
        return floating::binary(operator, left.double()?, right.double()?, |value| {
            Constant::Double(value.to_bits())
        });
    }
    if matches!(left, Constant::Float(_)) || matches!(right, Constant::Float(_)) {
        return floating::binary(operator, left.float()?, right.float()?, |value| {
            Constant::Float(value.to_bits())
        });
    }

    let lhs = left.integral()?;
    let rhs = right.integral()?;
    if let Some(comparison) = match operator {
        Equal => Some(lhs == rhs),
        NotEqual => Some(lhs != rhs),
        Less => Some(lhs < rhs),
        LessOrEqual => Some(lhs <= rhs),
        Greater => Some(lhs > rhs),
        GreaterOrEqual => Some(lhs >= rhs),
        _ => None,
    } {
        return Some(Constant::Boolean(comparison));
    }
    let shift = matches!(operator, ShiftLeft | ShiftRight | UnsignedShiftRight);
    let long = matches!(left, Constant::Long(_)) || (!shift && matches!(right, Constant::Long(_)));
    let distance = (rhs as u32) & if long { 63 } else { 31 };
    let result = match operator {
        Plus => lhs.wrapping_add(rhs),
        Minus => lhs.wrapping_sub(rhs),
        Multiply => lhs.wrapping_mul(rhs),
        Divide if rhs != 0 => lhs.wrapping_div(rhs),
        Remainder if rhs != 0 => lhs.wrapping_rem(rhs),
        And => lhs & rhs,
        Or => lhs | rhs,
        Xor => lhs ^ rhs,
        ShiftLeft => lhs.wrapping_shl(distance),
        ShiftRight => lhs >> distance,
        UnsignedShiftRight if long => ((lhs as u64) >> distance) as i64,
        UnsignedShiftRight => i64::from((lhs as u32) >> distance),
        _ => return None,
    };
    Some(if long {
        Constant::Long(result)
    } else {
        Constant::Int(result as i32)
    })
}
