//! Represent private decimal values by an unscaled i64 and a compile-time
//! scale. Only numerical observations are allowed. On overflow or a failed
//! exact conversion restart the original arbitrary-precision method.
use super::*;

pub(super) const CLASS: &str = "java/math/BigDecimal";
const MODE: &str = "java/math/RoundingMode";
const BINARY: &str = "(Ljava/math/BigDecimal;)Ljava/math/BigDecimal;";

fn literal(units: &[u16]) -> Option<(i64, u32)> {
    let text = String::from_utf16(units).ok()?;
    let digits = text.strip_prefix(['-', '+']).unwrap_or(&text);
    let (whole, frac) = digits.split_once('.').unwrap_or((digits, ""));
    if !whole
        .bytes()
        .chain(frac.bytes())
        .all(|c| c.is_ascii_digit())
        || frac.len() > 9
    {
        return None;
    }
    let n = format!("{whole}{frac}").parse::<i64>().ok()?;
    Some((
        if text.starts_with('-') { -n } else { n },
        frac.len() as u32,
    ))
}

fn initialize<R: Read + Seek>(s: &mut State, link: &mut Linker<R>, class: &str) -> Option<()> {
    let id = link.classes.load(class).ok()?;
    link.classes.builtin(id)?;
    s.code.push(W::Call(link.initialize(id)));
    Some(())
}

fn scale(s: &mut State) -> Option<u32> {
    let Decimal(n) = s.stack.pop()? else {
        return None;
    };
    Some(n)
}

// Use symmetric bounds before multiplying. Declining an operation whose
// result would fit is safe: it only selects the ordinary implementation.
fn bounded(s: &mut State, limit: i64) {
    let value = wide(s.locals);
    s.code.extend([
        W::LocalTee(value),
        W::I64Const(limit),
        W::I64Add,
        W::I64Const(limit.wrapping_mul(2)),
        W::I64GtU,
        W::BrIf(s.fallback),
        W::LocalGet(value),
    ]);
}

fn expand(s: &mut State, places: u32) -> Option<()> {
    if places > 0 {
        let factor = 10i64.checked_pow(places)?;
        bounded(s, i64::MAX / factor);
        s.code.extend([W::I64Const(factor), W::I64Mul]);
    }
    Some(())
}

fn binary(s: &mut State, name: &str) -> Option<u32> {
    let right = scale(s)?;
    let left = scale(s)?;
    let temp = wide(s.locals);
    if name == "multiply" {
        let places = left + right;
        if places > 18 {
            return None;
        }
        bounded(s, i32::MAX as i64);
        s.code.push(W::LocalSet(temp));
        bounded(s, i32::MAX as i64);
        s.code.extend([W::LocalGet(temp), W::I64Mul]);
        return Some(places);
    }
    let places = left.max(right);
    expand(s, places - right)?;
    bounded(s, i64::MAX / 2);
    s.code.push(W::LocalSet(temp));
    expand(s, places - left)?;
    bounded(s, i64::MAX / 2);
    s.code.extend([
        W::LocalGet(temp),
        if name == "add" { W::I64Add } else { W::I64Sub },
    ]);
    Some(places)
}

fn rescale(s: &mut State, to: u32, mode: &str) -> Option<()> {
    let from = scale(s)?;
    if from <= to {
        return expand(s, to - from);
    }
    let divisor = 10i64.checked_pow(from - to)?;
    let value = wide(s.locals);
    let quotient = wide(s.locals);
    let rem = wide(s.locals);
    // Normalize the remainder to a magnitude. Its absolute value is
    // strictly less than 10^18, even for the minimum signed dividend.
    s.code.extend([
        W::LocalTee(value),
        W::I64Const(divisor),
        W::I64DivS,
        W::LocalSet(quotient),
        W::LocalGet(value),
        W::I64Const(divisor),
        W::I64RemS,
        W::LocalTee(rem),
        W::I64Const(0),
        W::LocalGet(rem),
        W::I64Sub,
        W::LocalGet(value),
        W::I64Const(0),
        W::I64GeS,
        W::Select,
        W::LocalSet(rem),
        W::LocalGet(quotient),
    ]);
    if mode == "UNNECESSARY" {
        s.code
            .extend([W::LocalGet(rem), W::I64Eqz, W::I32Eqz, W::BrIf(s.fallback)]);
        return Some(());
    }
    if mode == "DOWN" {
        return Some(());
    }
    s.code.extend([
        W::I64Const(-1),
        W::I64Const(1),
        W::LocalGet(value),
        W::I64Const(0),
        W::I64LtS,
        W::Select,
        W::I64Const(0),
        W::LocalGet(rem),
    ]);
    match mode {
        "UP" => s.code.extend([W::I64Eqz, W::I32Eqz]),
        "FLOOR" | "CEILING" => s.code.extend([
            W::I64Eqz,
            W::I32Eqz,
            W::LocalGet(value),
            W::I64Const(0),
            if mode == "FLOOR" {
                W::I64LtS
            } else {
                W::I64GtS
            },
            W::I32And,
        ]),
        "HALF_UP" | "HALF_DOWN" => s.code.extend([
            W::I64Const(divisor / 2),
            if mode == "HALF_UP" {
                W::I64GeU
            } else {
                W::I64GtU
            },
        ]),
        "HALF_EVEN" => s.code.extend([
            W::I64Const(divisor / 2),
            W::I64GtU,
            W::LocalGet(rem),
            W::I64Const(divisor / 2),
            W::I64Eq,
            W::LocalGet(quotient),
            W::I32WrapI64,
            W::I32Const(1),
            W::I32And,
            W::I32And,
            W::I32Or,
        ]),
        _ => return None,
    }
    s.code.extend([W::Select, W::I64Add]);
    Some(())
}

pub(super) fn step<R: Read + Seek>(
    s: &mut State,
    ops: &[(usize, Op)],
    zero_scale: u32,
    link: &mut Linker<R>,
) -> Option<usize> {
    use Op::*;
    let mut consumed = 1;
    let places = match ops {
        [
            (_, New { name, .. }),
            (
                _,
                Duplicate {
                    width: 1,
                    beneath: 0,
                },
            ),
            (_, String(text)),
            (
                _,
                Call {
                    kind: CallKind::Special,
                    method,
                    interface: false,
                    ..
                },
            ),
            ..,
        ] if name == CLASS
            && method.class == CLASS
            && method.name == "<init>"
            && method.descriptor == "(Ljava/lang/String;)V" =>
        {
            let (value, n) = literal(text)?;
            initialize(s, link, CLASS)?;
            s.code.push(W::I64Const(value));
            consumed = 4;
            n
        }
        [
            (
                _,
                Field {
                    field,
                    is_static: true,
                    write: false,
                    ..
                },
            ),
            ..,
        ] if field.class == CLASS && field.descriptor == "Ljava/math/BigDecimal;" => {
            let (value, n) = match field.name.as_str() {
                "ZERO" => (0, zero_scale),
                "ONE" => (1, 0),
                "TEN" => (10, 0),
                _ => return None,
            };
            initialize(s, link, CLASS)?;
            s.code.push(W::I64Const(value));
            n
        }
        [
            (_, Constant(Number::Int(n @ 0..=9))),
            (
                _,
                Call {
                    kind: CallKind::Static,
                    method,
                    interface: false,
                    ..
                },
            ),
            ..,
        ] if method.class == CLASS
            && method.name == "valueOf"
            && method.descriptor == "(JI)Ljava/math/BigDecimal;" =>
        {
            s.take(&[Long])?;
            initialize(s, link, CLASS)?;
            consumed = 2;
            *n as u32
        }
        [
            (
                _,
                Call {
                    kind: CallKind::Static,
                    method,
                    interface: false,
                    ..
                },
            ),
            ..,
        ] if method.class == CLASS
            && method.name == "valueOf"
            && method.descriptor == "(J)Ljava/math/BigDecimal;" =>
        {
            s.take(&[Long])?;
            initialize(s, link, CLASS)?;
            0
        }
        [
            (_, Constant(Number::Int(n @ 0..=9))),
            (
                _,
                Field {
                    field,
                    is_static: true,
                    write: false,
                    ..
                },
            ),
            (
                _,
                Call {
                    kind: CallKind::Virtual,
                    method,
                    interface: false,
                    ..
                },
            ),
            ..,
        ] if field.class == MODE
            && field.descriptor == "Ljava/math/RoundingMode;"
            && method.class == CLASS
            && method.name == "setScale"
            && method.descriptor == "(ILjava/math/RoundingMode;)Ljava/math/BigDecimal;" =>
        {
            if !matches!(
                field.name.as_str(),
                "UP" | "DOWN"
                    | "FLOOR"
                    | "CEILING"
                    | "HALF_EVEN"
                    | "HALF_UP"
                    | "HALF_DOWN"
                    | "UNNECESSARY"
            ) {
                return None;
            }
            initialize(s, link, MODE)?;
            rescale(s, *n as u32, &field.name)?;
            consumed = 3;
            *n as u32
        }
        [
            (_, Constant(Number::Int(n @ 0..=9))),
            (
                _,
                Call {
                    kind: CallKind::Virtual,
                    method,
                    interface: false,
                    ..
                },
            ),
            ..,
        ] if method.class == CLASS
            && matches!(method.name.as_str(), "movePointRight" | "scaleByPowerOfTen")
            && method.descriptor == "(I)Ljava/math/BigDecimal;" =>
        {
            let from = scale(s)?;
            expand(s, (*n as u32).saturating_sub(from))?;
            consumed = 2;
            from.saturating_sub(*n as u32)
        }
        [
            (
                _,
                Call {
                    kind: CallKind::Virtual,
                    method,
                    interface: false,
                    ..
                },
            ),
            ..,
        ] if method.class == CLASS => match (method.name.as_str(), method.descriptor.as_str()) {
            (name @ ("add" | "subtract" | "multiply"), BINARY) => binary(s, name)?,
            ("longValueExact", "()J") => {
                rescale(s, 0, "UNNECESSARY")?;
                s.stack.push(Long);
                return Some(1);
            }
            _ => return None,
        },
        _ => return Some(0),
    };
    s.stack.push(Decimal(places));
    Some(consumed)
}
