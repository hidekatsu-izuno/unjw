//! LDAP names are local values. Their RDNs are held root-first, while text is
//! displayed leaf-first and the original spelling survives until mutation.
mod controls;
use unjw::wasm::archive_runtime::ldap_control;
use super::http::{GuestArray, char_array, units};
use unjw::wasm::archive_runtime::{Import, MODULE};
use wasmtime::{
    ArrayRef, ArrayRefPre, Caller, ExternRef, Linker, Result, StorageType,
};
use crate::runtime_cli::archive::Handle;
#[derive(Clone, Default)]
struct Dn {
    original: Option<String>,
    parts: Vec<Rdn>,
}
type Rdn = Vec<(String, Value)>;
#[derive(Clone)]
enum Value {
    Text(String),
    Binary(Vec<u8>),
}
fn split<'a>(s: &'a str, seps: &str) -> Result<Vec<&'a str>, i32> {
    enum State {
        Type,
        BeforeValue,
        Quoted,
        AfterQuote,
        Plain,
    }
    use State::*;
    let mut state = Type;
    let mut start = 0;
    let mut v = vec![];
    let mut chars = s.char_indices();
    while let Some((i, ch)) = chars.next() {
        state = match (state, ch) {
            (Quoted, '"') => AfterQuote,
            (Quoted, '\\') => {
                chars.next().ok_or(1)?;
                Quoted
            }
            (Quoted, _) => Quoted,
            (_, ',' | ';' | '+') => {
                if seps.contains(ch) {
                    v.push(&s[start..i]);
                    start = i + 1;
                }
                Type
            }
            (current, ' ' | '\r') => current,
            (AfterQuote, _) => return Err(1),
            (Type, '=') => BeforeValue,
            (Type, _) => Type,
            (BeforeValue, '"') => Quoted,
            (_, '\\') => {
                chars.next().ok_or(1)?;
                Plain
            }
            // Quotes embedded in an unquoted value are ordinary data.
            _ => Plain,
        };
    }
    if matches!(state, Quoted) {
        return Err(1);
    }
    v.push(&s[start..]);
    Ok(v)
}
fn trim(mut s: &str) -> &str {
    s = s.trim_start_matches([' ', '\r']);
    while s.ends_with([' ', '\r']) && !s[..s.len() - 1].ends_with('\\') {
        s = &s[..s.len() - 1]
    }
    s
}
// Rdn uses Character.digit(char, 16) on two UTF-16 units. A sign is
// never a digit, and supplementary characters cannot form a nibble.
fn nibble(ch: char) -> Option<u8> {
    let unit = u16::try_from(u32::from(ch)).ok()?;
    super::big_integer::digit(unit, 16).map(|value| value as u8)
}

fn hex_byte(high: u8, chars: &mut std::str::Chars<'_>) -> Result<u8, i32> {
    Ok((high << 4) | chars.next().and_then(nibble).ok_or(2)?)
}

fn decode(s: &str) -> Result<Value, i32> {
    let s = trim(s);
    if let Some(hex) = s.strip_prefix('#') {
        let mut chars = hex.chars();
        let mut binary = Vec::with_capacity(hex.len() / 2);
        while let Some(ch) = chars.next() {
            binary.push(hex_byte(nibble(ch).ok_or(2)?, &mut chars)?);
        }
        return Ok(Value::Binary(binary));
    }
    let s = s
        .strip_prefix('"')
        .and_then(|t| t.strip_suffix('"'))
        .unwrap_or(s);
    if !s.contains('\\') {
        return Ok(Value::Text(
            s.strip_suffix([' ', '\r']).unwrap_or(s).to_owned(),
        ));
    }
    let mut out = Vec::with_capacity(s.len());
    let mut chars = s.chars();
    let mut escaped_space = false;
    while let Some(mut ch) = chars.next() {
        escaped_space = false;
        if ch == '\\' {
            let Some(escaped) = chars.next() else {
                out.push(b'\\');
                break;
            };
            if let Some(high) = nibble(escaped) {
                out.push(hex_byte(high, &mut chars)?);
                continue;
            }
            // OpenJDK tests the next char, not a supplementary code point.
            use unicode_general_category::GeneralCategory::*;
            if escaped.len_utf16() == 1
                && matches!(
                    unicode_general_category::get_general_category(escaped),
                    UppercaseLetter | LowercaseLetter | TitlecaseLetter | ModifierLetter
                        | OtherLetter | DecimalNumber
                )
            {
                return Err(2);
            }
            escaped_space = matches!(escaped, ' ' | '\r');
            ch = escaped;
        }
        out.extend_from_slice(ch.encode_utf8(&mut [0; 4]).as_bytes());
    }
    if !escaped_space && (out.ends_with(b" ") || out.ends_with(b"\r")) {
        out.pop();
    }
    Ok(Value::Text(String::from_utf8_lossy(&out).into_owned()))
}
fn escape(v: &Value) -> String {
    match v {
        Value::Binary(bytes) => {
            let mut s = String::from("#");
            for b in bytes {
                use std::fmt::Write;
                write!(s, "{b:02x}").unwrap()
            }
            s
        }
        Value::Text(s) => {
            let mut out = String::new();
            let start = s.len() - s.trim_start_matches([' ', '\r']).len();
            let end = s.trim_end_matches([' ', '\r']).len();
            for (i, ch) in s.char_indices() {
                if i < start || i >= end || ",=+<>#;\\\"".contains(ch) {
                    out.push('\\')
                }
                out.push(ch)
            }
            out
        }
    }
}
fn key((ty, v): &(String, Value)) -> (String, String) {
    (
        ty.to_uppercase(),
        match v {
            Value::Text(s) => s.to_uppercase(),
            Value::Binary(_) => escape(v),
        },
    )
}
fn parse(s: &str) -> Result<Rdn, i32> {
    // Rdn("") is also the initial value used by Rdn(Attributes).
    if s.is_empty() {
        return Ok(Vec::new());
    }
    if split(s, ",;")?.len() != 1 {
        return Err(1);
    }
    let mut vals = vec![];
    let mut entries = split(s, "+")?;
    if entries.last() == Some(&"") {
        entries.pop();
    }
    for part in entries {
        let (ty, value) = part.split_once('=').ok_or(1)?;
        let ty = ty.trim_matches([' ', '\r']);
        if ty.is_empty() || !ty.chars().all(|c| c.is_alphanumeric() || "-. ".contains(c)) {
            return Err(1);
        }
        vals.push((ty.to_string(), decode(value)?));
    }
    vals.sort_by_key(key);
    Ok(vals)
}
fn format_rdn(r: &Rdn) -> String {
    r.iter()
        .map(|(k, v)| format!("{k}={}", escape(v)))
        .collect::<Vec<_>>()
        .join("+")
}
fn compare(a: &[Vec<(String, String)>], b: &[Vec<(String, String)>]) -> i32 {
    // Comparable returns the actual first Java UTF-16 unit or length
    // difference, which can have a magnitude greater than one.
    for (x, y) in a.iter().zip(b) {
        for ((k1, v1), (k2, v2)) in x.iter().zip(y) {
            for (left, right) in [(k1, k2), (v1, v2)] {
                for (c, d) in left.encode_utf16().zip(right.encode_utf16()) {
                    if c != d {
                        return i32::from(c) - i32::from(d);
                    }
                }
                if left != right {
                    return left.encode_utf16().count() as i32 - right.encode_utf16().count() as i32;
                }
            }
        }
        if x.len() != y.len() {
            return x.len() as i32 - y.len() as i32;
        }
    }
    a.len() as i32 - b.len() as i32
}
fn hash(s: &str) -> i32 {
    s.encode_utf16()
        .fold(0i32, |v, c| v.wrapping_mul(31).wrapping_add(i32::from(c)))
}
impl Dn {
    fn apply(
        &mut self,
        rhs: &Self,
        op: i32,
        index: i32,
        s: String,
        input: Value,
    ) -> Result<(i32, Value), i32> {
        let rdn = op >= 100;
        let op = op % 100;
        let i = if index == i32::MIN && matches!(op, 11 | 12) {
            self.parts.len()
        } else {
            index as usize
        };
        let mut n = 0i32;
        let mut out = String::new();
        let normalized = |dn: &Self| {
            dn.parts
                .iter()
                .map(|p| p.iter().map(key).collect::<Vec<_>>())
                .collect::<Vec<_>>()
        };
        match op {
            0 if rdn => self.parts.push(parse(&s)?),
            0 => {
                if !s.is_empty() {
                    for (position, part) in split(&s, ",;")?.into_iter().rev().enumerate() {
                        // Only the trailing component may be an empty RDN.
                        if part.is_empty() && position != 0 {
                            return Err(1);
                        }
                        self.parts.push(parse(part)?);
                    }
                }
                self.original = Some(s)
            }
            1 => {
                out = self.original.clone().unwrap_or_else(|| {
                    self.parts
                        .iter()
                        .rev()
                        .map(format_rdn)
                        .collect::<Vec<_>>()
                        .join(",")
                })
            }
            2 => {
                n = if rdn {
                    self.parts.first().ok_or(3)?.len()
                } else {
                    self.parts.len()
                } as i32
            }
            3 => out = format_rdn(self.parts.get(i).ok_or(3)?),
            4 | 5 if i > self.parts.len() => return Err(3),
            4 => {
                self.parts.truncate(i);
                self.original = None
            }
            5 => {
                self.parts = self.parts.split_off(i);
                self.original = None
            }
            6 => {}
            7..=10 => {
                let a = normalized(self);
                let b = normalized(rhs);
                n = match op {
                    7 => i32::from(a == b),
                    8 => i32::from(a.starts_with(&b)),
                    9 => i32::from(a.ends_with(&b)),
                    _ => compare(&a, &b),
                };
            }
            11 | 12 => {
                if i > self.parts.len() {
                    return Err(3);
                }
                let values = if op == 11 {
                    vec![parse(&s)?]
                } else {
                    rhs.parts.clone()
                };
                self.parts.splice(i..i, values);
                self.original = None
            }
            13 => {
                if i >= self.parts.len() {
                    return Err(3);
                }
                out = format_rdn(&self.parts.remove(i));
                self.original = None
            }
            14 => {
                for (k, v) in normalized(self).into_iter().flatten() {
                    n = n.wrapping_add(hash(&k)).wrapping_add(hash(&v))
                }
            }
            15 => {
                self.parts = vec![self.parts.get(i).ok_or(3)?.clone()];
                self.original = None
            }
            16 | 17 => {
                let (kind, value) = self.parts.first().and_then(|part| part.get(i)).ok_or(3)?;
                if op == 17 {
                    return Ok((0, value.clone()));
                }
                out = kind.clone();
            }
            18 => out = escape(&input),
            19 => return Ok((0, decode(&s)?)),
            20 => {
                if s.is_empty()
                    || matches!(&input,Value::Text(t)if t.is_empty())
                    || matches!(&input,Value::Binary(t)if t.is_empty())
                {
                    return Err(1);
                }
                self.parts.push(vec![(s, input)])
            }
            21 => {
                let part = self.parts.first_mut().ok_or(1)?;
                part.push((s, input));
                part.sort_by_key(key)
            }
            _ => return Err(1),
        }
        Ok((n, Value::Text(out)))
    }
}
fn dn<'a, T>(caller: &'a Caller<'_, T>, h: &Handle) -> Result<&'a Dn> {
    crate::runtime_cli::archive::host_ref(caller, &h, "invalid LDAP name")
}
pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::JndiLdap.name(),
        |mut caller: Caller<'_, T>,
         this: Option<Handle>,
         other: Option<Handle>,
         op: i32,
         index: i32,
         data: GuestArray,
         value: GuestArray,
         template: GuestArray| {
            let mut obj = if let Some(h) = this {
                dn(&caller, &h)?.clone()
            } else {
                Dn::default()
            };
            let text = String::from_utf16_lossy(&units(&mut caller, &data)?);
            let input = if matches!(value.ty(&caller)?.element_type(), StorageType::I8) {
                let mut vec = vec![0; value.len(&caller)? as usize];
                value.copy_i8_range_to_slice(&mut caller, 0, &mut vec)?;
                Value::Binary(vec)
            } else {
                Value::Text(String::from_utf16_lossy(&units(&mut caller, &value)?))
            };
            let empty = Dn::default();
            let rhs = if let Some(h) = other {
                dn(&caller, &h)?
            } else {
                &empty
            };
            let control = (ldap_control::PAGE..=ldap_control::SORT_RESPONSE).contains(&op);
            let result = if control {
                controls::apply(op, index, &text, input)
            } else {
                obj.apply(rhs, op, index, text, input)
            };
            let (mut n, output) = match result {
                Ok(x) => x,
                Err(e) => return Ok((None, e, data)),
            };
            let output = match output {
                Value::Text(s) => char_array(&mut caller, &data, s.encode_utf16())?,
                Value::Binary(bytes) => {
                    if !control { n = 1; }
                    let ty = template.ty(&caller)?;
                    let pre = ArrayRefPre::new(&mut caller, ty);
                    ArrayRef::new_from_i8_slice(&mut caller, &pre, &bytes)?
                }
            };
            Ok((Some(ExternRef::new(&mut caller, obj)?), n, output))
        },
    )?;
    Ok(())
}
