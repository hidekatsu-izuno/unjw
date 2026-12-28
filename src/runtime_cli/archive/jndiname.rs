//! Immutable JNDI component snapshots. Edits return a new snapshot so clone,
//! prefix and suffix views cannot accidentally mutate the original.
use super::http::{GuestArray, char_array, units};
use unjw::wasm::archive_runtime::{Import, MODULE};
use std::sync::Arc;
use wasmtime::{Caller, ExternRef, Linker, Result};
use crate::runtime_cli::archive::Handle;
#[derive(Clone, Default)]
struct Name {
    parts: Arc<Vec<String>>,
    sep: String,
    alt: String,
    escape: String,
    quotes: Vec<(String, String)>,
    rtl: bool,
    fold: bool,
    trim: bool,
}
impl Name {
    fn parse(input: &str, syntax: &str) -> Result<Self, i32> {
        let mut n = Self::default();
        let s: Vec<_> = syntax.split('\0').collect();
        let [
            direction,
            sep,
            alt,
            escape,
            q,
            end,
            q2,
            end2,
            fold,
            trim,
            typeval,
        ] = s.as_slice()
        else {
            return Err(2);
        };
        n.rtl = *direction == "right_to_left";
        if *direction != "flat" {
            if (!n.rtl && *direction != "left_to_right") || sep.is_empty() {
                return Err(2);
            }
            n.sep = sep.to_string();
            n.alt = alt.to_string();
        }
        n.escape = escape.to_string();
        for (a, b) in [(q, end), (q2, end2)] {
            if !a.is_empty() || !b.is_empty() {
                n.quotes.push((
                    if a.is_empty() { b } else { a }.to_string(),
                    if b.is_empty() { a } else { b }.to_string(),
                ));
            }
        }
        n.fold = fold.eq_ignore_ascii_case("true");
        n.trim = trim.eq_ignore_ascii_case("true");
        let mut rem = input;
        while !rem.is_empty() {
            let mut part = String::new();
            let mut quote = None;
            let mut quoted_value = false;
            for (a, b) in &n.quotes {
                if let Some(rest) = rem.strip_prefix(a) {
                    rem = rest;
                    quote = Some(b);
                    break;
                }
            }
            loop {
                if let Some(end) = quote {
                    if let Some(rest) = rem.strip_prefix(end) {
                        if quoted_value {
                            part.push_str(end)
                        }
                        rem = rest;
                        if !rem.is_empty() && n.separator(rem).is_none() {
                            return Err(1);
                        }
                        break;
                    }
                    if rem.is_empty() {
                        return Err(1);
                    }
                } else if rem.is_empty() || n.separator(rem).is_some() {
                    break;
                }
                if quote.is_none()
                    && !typeval.is_empty()
                    && let Some(rest) = rem.strip_prefix(*typeval)
                    && let Some((begin, end)) = n.quotes.iter().find(|(a, _)| rest.starts_with(a))
                {
                    // A quoted attribute value keeps the delimiters in its component.
                    part.push_str(typeval);
                    part.push_str(begin);
                    rem = &rest[begin.len()..];
                    quote = Some(end);
                    quoted_value = true;
                    continue;
                }
                if !n.escape.is_empty()
                    && let Some(rest) = rem.strip_prefix(&n.escape)
                {
                    if let Some(end) = quote {
                        if let Some(after) = rest.strip_prefix(end) {
                            part.push_str(end);
                            rem = after;
                            continue;
                        }
                    } else if rest.is_empty() {
                        return Err(1);
                    } else if n.meta(rest) {
                        rem = rest
                    }
                }
                let ch = rem.chars().next().ok_or(1)?;
                part.push(ch);
                rem = &rem[ch.len_utf8()..];
            }
            Arc::make_mut(&mut n.parts).push(part);
            if let Some(next) = n.separator(rem) {
                rem = next;
                if rem.is_empty() && n.parts.iter().any(|x| !x.is_empty()) {
                    Arc::make_mut(&mut n.parts).push(String::new())
                }
            }
        }
        if n.rtl {
            Arc::make_mut(&mut n.parts).reverse()
        }
        Ok(n)
    }
    fn separator<'a>(&self, text: &'a str) -> Option<&'a str> {
        [&self.sep, &self.alt]
            .into_iter()
            .filter(|x| !x.is_empty())
            .find_map(|s| text.strip_prefix(s))
    }
    fn meta(&self, s: &str) -> bool {
        self.separator(s).is_some()
            || s.starts_with(&self.escape)
            || self.quotes.iter().any(|(a, _)| s.starts_with(a))
    }
    fn render(&self) -> String {
        let mut out = vec![];
        for part in self.parts.iter() {
            let mut text = String::new();
            let quote = self.quotes.first().filter(|_| {
                // A trailing escape would consume the closing quote. Use
                // explicit escapes for separators and the final escape instead.
                if !self.escape.is_empty() && part.ends_with(&self.escape) {
                    return false;
                }
                (!self.sep.is_empty() && part.contains(&self.sep))
                    || (!self.alt.is_empty() && part.contains(&self.alt))
            });
            if let Some((a, b)) = quote {
                text.push_str(a);
                text.push_str(&part.replace(b, &format!("{}{b}", self.escape)));
                text.push_str(b);
            } else {
                for (i, ch) in part.char_indices() {
                    let s = &part[i..];
                    let rest = &s[ch.len_utf8()..];
                    if self.separator(s).is_some()
                        || (i == 0 && self.quotes.iter().any(|(a, _)| s.starts_with(a)))
                        || (!self.escape.is_empty()
                            && s.starts_with(&self.escape)
                            && (rest.is_empty() || self.meta(rest)))
                    {
                        text.push_str(&self.escape)
                    }
                    text.push(ch)
                }
            }
            out.push(text)
        }
        if self.rtl {
            out.reverse()
        }
        if !out.is_empty() && out.iter().all(String::is_empty) {
            out.push(String::new())
        }
        out.join(&self.sep)
    }
    fn normalize(&self, s: &str) -> String {
        let s = if self.trim {
            s.trim_matches(|ch: char| ch <= ' ')
        } else {
            s
        };
        if self.fold {
            s.to_lowercase()
        } else {
            s.into()
        }
    }
    fn query(&self, other: &Self, op: i32) -> i32 {
        let normalize = |v: &Self| {
            v.parts
                .iter()
                .map(|s| self.normalize(s))
                .collect::<Vec<_>>()
        };
        let a = normalize(self);
        let b = normalize(other);
        match op {
            7 => i32::from(a == b),
            8 => i32::from(a.starts_with(&b)),
            9 => i32::from(a.ends_with(&b)),
            _ => {
                for (x, y) in a.iter().zip(&b) {
                    for (c, d) in x.encode_utf16().zip(y.encode_utf16()) {
                        if c != d {
                            return c as i32 - d as i32;
                        }
                    }
                    if x != y {
                        return x.encode_utf16().count() as i32 - y.encode_utf16().count() as i32;
                    }
                }
                a.len() as i32 - b.len() as i32
            }
        }
    }
    fn apply(
        &mut self,
        other: &Self,
        op: i32,
        index: i32,
        value: String,
    ) -> Result<(i32, String), i32> {
        let i = if index == i32::MIN && matches!(op, 11 | 12) {
            self.parts.len()
        } else {
            index as usize
        };
        let mut result = 0;
        let mut text = String::new();
        match op {
            0 => {}
            1 => text = self.render(),
            2 => result = self.parts.len() as i32,
            3 => text = self.parts.get(i).ok_or(3)?.clone(),
            4 | 5 if i > self.parts.len() => return Err(3),
            4 => Arc::make_mut(&mut self.parts).truncate(i),
            5 => self.parts = Arc::new(self.parts[i..].to_vec()),
            6 => {}
            7..=10 => result = self.query(other, op),
            11 | 12 => {
                if i > self.parts.len() {
                    return Err(3);
                }
                let parts = if op == 11 {
                    vec![value]
                } else {
                    other.parts.as_ref().clone()
                };
                if self.sep.is_empty() && self.parts.len() + parts.len() > 1 {
                    return Err(1);
                }
                Arc::make_mut(&mut self.parts).splice(i..i, parts);
            }
            13 => {
                if i >= self.parts.len() {
                    return Err(3);
                }
                text = Arc::make_mut(&mut self.parts).remove(i)
            }
            14 => {
                for p in self.parts.iter() {
                    result = result.wrapping_add(
                        self.normalize(p)
                            .encode_utf16()
                            .fold(0i32, |h, u| h.wrapping_mul(31).wrapping_add(i32::from(u))),
                    )
                }
            }
            _ => return Err(1),
        }
        Ok((result, text))
    }
}
fn object<'a, T>(caller: &'a Caller<'_, T>, handle: &Handle) -> Result<&'a Name> {
    crate::runtime_cli::archive::host_ref(caller, &handle, "invalid JNDI name")
}
pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::JndiName.name(),
        |mut caller: Caller<'_, T>,
         this: Option<Handle>,
         other: Option<Handle>,
         op: i32,
         index: i32,
         data: GuestArray,
         syntax: GuestArray| {
            let value = String::from_utf16_lossy(&units(&mut caller, &data)?);
            let mut n = if let Some(ref h) = this {
                object(&caller, h)?.clone()
            } else {
                let syntax = String::from_utf16_lossy(&units(&mut caller, &syntax)?);
                match Name::parse(&value, &syntax) {
                    Ok(n) => n,
                    Err(code) => return Ok((None, code, data)),
                }
            };
            let empty = Name::default();
            let rhs = if let Some(h) = &other {
                object(&caller, h)?
            } else {
                &empty
            };
            let (result, text) = match n.apply(rhs, op, index, value) {
                Ok(v) => v,
                Err(code) => return Ok((None, code, data)),
            };
            let obj = if matches!(op,0|4..=6|11..=13) {
                Some(ExternRef::new(&mut caller, n)?)
            } else {
                this
            };
            let text = if matches!(op, 1 | 3 | 13) {
                char_array(&mut caller, &data, text.encode_utf16())?
            } else {
                data
            };
            Ok((obj, result, text))
        },
    )?;
    Ok(())
}
