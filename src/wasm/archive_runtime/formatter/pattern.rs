use std::collections::VecDeque;

use super::Error as Kind;
use bitflags::bitflags;

bitflags! {
    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Flags: u8 {
        const LEFT = 1;
        const ALTERNATE = 2;
        const PLUS = 4;
        const SPACE = 8;
        const ZERO = 16;
        const GROUP = 32;
        const PARENTHESES = 64;
        const PREVIOUS = 128;
    }
}

impl Flags {
    fn entries() -> impl Iterator<Item = (u16, Self)> {
        "-#+ 0,(<".encode_utf16().zip(Self::all().iter())
    }

    pub fn text(self) -> String {
        Flags::entries()
            .filter_map(|(unit, flag)| self.contains(flag).then_some(unit as u8 as char))
            .collect()
    }
}

pub struct Failure {
    pub code: i32,
    pub number: i32,
    pub detail: String,
}

impl Failure {
    pub fn text(kind: Kind, detail: impl Into<String>) -> Self {
        Self {
            code: kind as i32,
            number: 0,
            detail: detail.into(),
        }
    }

    pub fn number(kind: Kind, number: i32) -> Self {
        Self {
            code: kind as i32,
            number,
            detail: String::new(),
        }
    }

    pub fn status(code: i32) -> Self {
        Self {
            code,
            number: 0,
            detail: String::new(),
        }
    }

    pub fn mismatch(flags: Flags, conversion: u8) -> Self {
        Self {
            code: Kind::FlagMismatch as i32,
            number: i32::from(conversion),
            detail: flags.text(),
        }
    }

    pub fn message(&self) -> Option<String> {
        let detail = &self.detail;
        let number = self.number;
        let conversion = char::from(number as u8);
        use Kind::*;
        Some(
            match Kind::ALL
                .into_iter()
                .find(|kind| *kind as i32 == self.code)?
            {
                UnknownConversion => format!("Conversion = '{detail}'"),
                UnknownFlags => format!("Flags = {detail}"),
                DuplicateFlags | IllegalFlags => format!("Flags = '{detail}'"),
                MissingWidth => detail.clone(),
                IllegalWidth | IllegalPrecision => number.to_string(),
                MissingArgument => format!("Format specifier '{detail}'"),
                IllegalConversion => format!("{conversion} != "),
                IllegalCodePoint => format!("Code point = 0x{:x}", number as u32),
                FlagMismatch => format!("Conversion = {conversion}, Flags = {detail}"),
                ArgumentIndex if number == i32::MIN => {
                    "Format argument index: (not representable as int)".into()
                }
                ArgumentIndex => format!("Illegal format argument index = {number}"),
                Format => return None,
            },
        )
    }
}

pub enum Part {
    Literal(Vec<u16>),
    Conversion(Spec),
}

pub struct Spec {
    pub index: Option<i32>,
    pub flags: Flags,
    pub width: Option<usize>,
    pub precision: Option<usize>,
    pub conversion: u8,
    pub date_time: bool,
    pub upper: bool,
}

impl Spec {
    pub fn name(&self) -> String {
        let mut text = String::from("%");
        text.push_str(&self.flags.text());
        if let Some(index) = self.index {
            text.push_str(&index.to_string());
            text.push('$');
        }
        if let Some(width) = self.width {
            text.push_str(&width.to_string());
        }
        if let Some(precision) = self.precision {
            text.push('.');
            text.push_str(&precision.to_string());
        }
        if self.date_time {
            text.push(if self.upper { 'T' } else { 't' });
        }
        let conversion = char::from(self.conversion);
        text.push(if self.upper {
            conversion.to_ascii_uppercase()
        } else {
            conversion
        });
        text
    }

    fn check(&self) -> Result<(), Failure> {
        use Flags as F;
        let sign = F::PLUS | F::SPACE | F::PARENTHESES;
        let numeric = sign | F::GROUP | F::ZERO;
        let mismatch = |bad| {
            let flags = self.flags & bad;
            if flags.is_empty() {
                Ok(())
            } else {
                Err(Failure::mismatch(flags, self.conversion))
            }
        };
        let need_width = |flags| {
            if self.width.is_none() && self.flags.intersects(flags) {
                Err(Failure::text(Kind::MissingWidth, self.name()))
            } else {
                Ok(())
            }
        };
        let no_precision = || {
            self.precision.map_or(Ok(()), |p| {
                Err(Failure::number(Kind::IllegalPrecision, p as i32))
            })
        };
        if self.date_time {
            no_precision()?;
            if !b"HIklMSLNpzZsQBbhAaCYyjmdeRTrDFc".contains(&self.conversion) {
                return Err(Failure::text(
                    Kind::UnknownConversion,
                    format!("t{}", char::from(self.conversion)),
                ));
            }
            mismatch(numeric | F::ALTERNATE)?;
            return need_width(F::LEFT);
        }
        match self.conversion {
            b'b' | b'h' | b's' => {
                if self.conversion != b's' {
                    mismatch(F::ALTERNATE)?;
                }
                need_width(F::LEFT)?;
                mismatch(numeric)
            }
            b'c' => {
                no_precision()?;
                mismatch(numeric | F::ALTERNATE)?;
                need_width(F::LEFT)
            }
            b'd' | b'o' | b'x' | b'e' | b'f' | b'g' | b'a' => {
                need_width(F::LEFT | F::ZERO)?;
                if self.flags.contains(F::PLUS | F::SPACE) || self.flags.contains(F::LEFT | F::ZERO)
                {
                    return Err(Failure::text(Kind::IllegalFlags, self.flags.text()));
                }
                if matches!(self.conversion, b'd' | b'o' | b'x') {
                    no_precision()?;
                }
                mismatch(match self.conversion {
                    b'd' | b'g' => F::ALTERNATE,
                    b'o' | b'x' | b'e' => F::GROUP,
                    b'a' => F::GROUP | F::PARENTHESES,
                    _ => F::empty(),
                })
            }
            b'%' | b'n' => {
                no_precision()?;
                if self.conversion == b'n'
                    && let Some(width) = self.width
                {
                    return Err(Failure::number(Kind::IllegalWidth, width as i32));
                }
                let allowed = if self.conversion == b'%' {
                    F::LEFT
                } else {
                    F::empty()
                };
                if !(self.flags - allowed).is_empty() {
                    return Err(Failure::text(Kind::IllegalFlags, self.flags.text()));
                }
                need_width(F::LEFT)
            }
            _ => unreachable!("checked conversion"),
        }
    }
}

pub fn parse(format: &[u16], release: i32) -> Result<VecDeque<Part>, Failure> {
    let mut parts = VecDeque::new();
    let mut input = format;
    while !input.is_empty() {
        let Some(percent) = input.iter().position(|&unit| unit == u16::from(b'%')) else {
            parts.push_back(Part::Literal(input.to_vec()));
            break;
        };
        if percent != 0 {
            parts.push_back(Part::Literal(input[..percent].to_vec()));
        }
        input = &input[percent + 1..];
        let (spec, remaining) = specifier(input, release)?;
        parts.push_back(Part::Conversion(spec));
        input = remaining;
    }
    Ok(parts)
}

fn digits(input: &[u16]) -> usize {
    input
        .iter()
        .take_while(|&&unit| (u16::from(b'0')..=u16::from(b'9')).contains(&unit))
        .count()
}

fn number(input: &[u16], kind: Kind) -> Result<i32, Failure> {
    input
        .iter()
        .try_fold(0_i32, |number, &unit| {
            number
                .checked_mul(10)?
                .checked_add(i32::from(unit - u16::from(b'0')))
        })
        .ok_or_else(|| Failure::number(kind, i32::MIN))
}

fn specifier(mut input: &[u16], release: i32) -> Result<(Spec, &[u16]), Failure> {
    let first = input.first().copied().unwrap_or(u16::from(b'%'));
    let unknown = |unit| Failure::text(Kind::UnknownConversion, String::from_utf16_lossy(&[unit]));
    let arg_end = digits(input);
    let index_units = if arg_end > 0 && input.get(arg_end) == Some(&u16::from(b'$')) {
        let prefix = &input[..arg_end];
        input = &input[arg_end + 1..];
        Some(prefix)
    } else {
        None
    };
    let flag_end = input
        .iter()
        .take_while(|&&unit| Flags::entries().any(|(symbol, _)| symbol == unit))
        .count();
    let flag_units = &input[..flag_end];
    input = &input[flag_end..];
    let width_end = digits(input);
    let width_units = &input[..width_end];
    input = &input[width_end..];
    let mut precision_units = &[][..];
    let mut negative_precision = false;
    if let Some((&0x2e, rest)) = input.split_first() {
        // Keep the sign for diagnostics instead of reporting the first
        // width or index digit as an unknown conversion (JDK-5052416).
        let rest = if let Some(rest) = rest.strip_prefix(&[u16::from(b'-')]) {
            negative_precision = true;
            rest
        } else {
            rest
        };
        let length = digits(rest);
        if length == 0 {
            return Err(unknown(first));
        }
        precision_units = &rest[..length];
        input = &rest[length..];
    }
    let mut date_time = None;
    if let Some((&unit @ (0x74 | 0x54), rest)) = input.split_first() {
        date_time = Some(unit == u16::from(b'T'));
        input = rest;
    }
    let Some((&symbol, remaining)) = input.split_first() else {
        return Err(unknown(first));
    };
    let Ok(symbol) = u8::try_from(symbol) else {
        return Err(unknown(first));
    };
    if !(symbol.is_ascii_alphabetic() || symbol == b'%') {
        return Err(unknown(first));
    }
    let mut index = index_units
        .map(|units| number(units, Kind::ArgumentIndex))
        .transpose()?;
    if index == Some(0) {
        if release <= 11 {
            index = None;
        } else {
            return Err(Failure::number(Kind::ArgumentIndex, 0));
        }
    }
    let mut flags = Flags::empty();
    for &unit in flag_units {
        let flag = Flags::entries()
            .find_map(|(symbol, flag)| (symbol == unit).then_some(flag))
            .unwrap();
        if flags.contains(flag) {
            return Err(Failure::text(Kind::DuplicateFlags, flag.text()));
        }
        flags.insert(flag);
    }
    if flags.contains(Flags::PREVIOUS) {
        index = None;
    }
    let parse_size = |units: &[u16], kind| {
        (!units.is_empty())
            .then(|| number(units, kind).map(|number| number as usize))
            .transpose()
    };
    let width = parse_size(width_units, Kind::IllegalWidth)?;
    if negative_precision {
        let value = number(precision_units, Kind::IllegalPrecision)?;
        // -1 denotes unspecified precision and -0 is not negative.
        // Neither is valid signed syntax in a format string.
        if value <= 1 {
            return Err(unknown(first));
        }
        return Err(Failure::number(Kind::IllegalPrecision, -value));
    }
    let precision = parse_size(precision_units, Kind::IllegalPrecision)?;
    let conversion = if date_time.is_some() {
        symbol
    } else {
        if !b"bBhHsScCdoxXeEfgGaA%n".contains(&symbol) {
            return Err(unknown(u16::from(symbol)));
        }
        symbol.to_ascii_lowercase()
    };
    let spec = Spec {
        index,
        flags,
        width,
        precision,
        conversion,
        date_time: date_time.is_some(),
        upper: date_time.unwrap_or(symbol.is_ascii_uppercase()),
    };
    spec.check()?;
    Ok((spec, remaining))
}

/// Java 21 FormatProcessor links arguments in expression order.
pub fn validate_template(format: &[u16], mut available: usize) -> Result<usize, Failure> {
    for part in parse(format, 21)? {
        let Part::Conversion(spec) = part else {
            continue;
        };
        if matches!(spec.conversion, b'%' | b'n') {
            continue;
        }
        if spec.index.is_some() || spec.flags.contains(Flags::PREVIOUS) {
            return Err(Failure::text(
                Kind::IllegalFlags,
                format!("Indexing not allowed: {}", spec.name()),
            ));
        }
        if available == 0 {
            return Err(Failure::text(Kind::MissingArgument, spec.name()));
        }
        available -= 1;
    }
    Ok(available)
}
