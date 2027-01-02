//! DocFlavor MIME parsing. Normalize type and parameter names, sort parameters
//! and retain case in values except for a text media type's charset.
use unjw_host_wasmtime::{GuestArray, char_array, units};
use unjw::wasm::archive_runtime::{Import, MODULE};
use wasmtime::{Caller, Linker, Result};
fn skip(mut s: &str) -> Option<&str> {
    loop {
        s = s.trim_start();
        if !s.starts_with('(') {
            return Some(s);
        }
        let mut depth = 0;
        let mut escaped = false;
        let mut tail = None;
        for (i, ch) in s.char_indices() {
            if escaped {
                escaped = false;
                continue;
            }
            match ch {
                '\\' => escaped = true,
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        tail = Some(&s[i + 1..]);
                        break;
                    }
                }
                _ => {}
            }
        }
        s = tail?
    }
}
fn token(s: &str) -> Option<(&str, &str)> {
    let s = skip(s)?;
    let i = s
        .find(|c: char| c.is_whitespace() || "()<>@,;:\\\"/[]?=".contains(c))
        .unwrap_or(s.len());
    (i > 0).then(|| s.split_at(i))
}
fn value(s: &str) -> Option<(String, &str)> {
    let s = skip(s)?;
    if let Some(s) = s.strip_prefix('"') {
        let mut text = String::new();
        let mut escaped = false;
        for (i, c) in s.char_indices() {
            if escaped {
                escaped = false;
                text.push(c);
                continue;
            }
            match c {
                '\\' => escaped = true,
                '"' => return Some((text, &s[i + 1..])),
                _ => text.push(c),
            }
        }
        None
    } else {
        token(s).map(|(v, r)| (v.into(), r))
    }
}
fn convert(s: &str, param: &str, op: i32) -> Option<String> {
    let (ty, rest) = token(s)?;
    let (sub, mut rest) = token(skip(rest)?.strip_prefix('/')?)?;
    let ty = ty.to_ascii_lowercase();
    let sub = sub.to_ascii_lowercase();
    let mut params = Vec::new();
    while !skip(rest)?.is_empty() {
        let (name, r) = token(skip(rest)?.strip_prefix(';')?)?;
        let (mut v, r) = value(skip(r)?.strip_prefix('=')?)?;
        let name = name.to_ascii_lowercase();
        if ty == "text" && name == "charset" {
            v.make_ascii_lowercase()
        }
        params.push((name, v));
        rest = r
    }
    match op {
        1 => Some(ty),
        2 => Some(sub),
        3 => params
            .into_iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(param))
            .map(|(_, v)| v),
        _ => {
            let mut out = format!("{ty}/{sub}");
            params.sort_by(|a, b| a.0.cmp(&b.0));
            for (k, v) in params {
                out.push_str(&format!("; {k}=\"{}\"", v.replace('"', "\\\"")))
            }
            Some(out)
        }
    }
}
pub fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::DocFlavorText.name(),
        |mut caller: Caller<'_, T>, s: GuestArray, p: GuestArray, op: i32| {
            let raw = String::from_utf16_lossy(&units(&mut caller, &s)?);
            let key = String::from_utf16_lossy(&units(&mut caller, &p)?);
            convert(&raw, &key, op)
                .map(|v| char_array(&mut caller, &s, v.encode_utf16()))
                .transpose()
        },
    )?;
    Ok(())
}
