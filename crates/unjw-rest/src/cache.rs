//! Cache-Control header conversion for Jakarta REST.
use unjw::wasm::archive_runtime::{self as abi, Import};
use unjw_host_wasmtime::object::Payload as _;
use unjw_host_wasmtime::object::RootedGcExt as _;
use unjw_host_wasmtime::{
    GuestArray, Object, array,
    fields::{array_field, new_string, read_string, structure},
    string,
};
use wasmtime::{Caller, Linker, Result, Val, error::Context};

const DIRECTIVES: [&str; 8] = [
    "private",
    "no-cache",
    "no-store",
    "no-transform",
    "must-revalidate",
    "proxy-revalidate",
    "max-age",
    "s-maxage",
];
type Lists = [Vec<String>; 4]; // private and no-cache fields, extension keys and values

fn token(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b))
}
fn unquote(s: &str) -> Option<String> {
    if !s.starts_with('"') {
        return token(s).then(|| s.to_owned());
    }
    let mut chars = s[1..].strip_suffix('"')?.chars();
    let mut out = String::new();
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => out.push(chars.next()?),
            '"' => return None,
            _ => out.push(ch),
        }
    }
    Some(out)
}
fn parse(header: &str) -> Option<([i32; 8], Lists)> {
    if header.contains(['\r', '\n', '\0']) {
        return None;
    }
    let mut values = [0, 0, 0, 0, 0, 0, -1, -1];
    let mut lists: Lists = Default::default();
    let (mut quoted, mut escape) = (false, false);
    for part in header.split(|ch| {
        if escape {
            escape = false;
        } else if quoted && ch == '\\' {
            escape = true;
        } else if ch == '"' {
            quoted = !quoted;
        } else if !quoted && ch == ',' {
            return true;
        }
        false
    }) {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let (key, value) = match part.split_once('=') {
            Some((k, v)) => (k.trim(), Some(unquote(v.trim())?)),
            None => (part, None),
        };
        if !token(key) {
            return None;
        }
        match DIRECTIVES.iter().position(|k| k.eq_ignore_ascii_case(key)) {
            Some(i @ 0..=1) => {
                values[i] = 1;
                if let Some(names) = value {
                    for name in names.split(',').map(str::trim) {
                        if !token(name) {
                            return None;
                        }
                        lists[i].push(name.to_owned());
                    }
                }
            }
            Some(i @ 6..=7) => {
                let n = value?;
                if !n.bytes().all(|b| b.is_ascii_digit()) {
                    return None;
                }
                values[i] = n.parse().ok()?;
            }
            Some(i) => values[i] = 1,
            None => {
                lists[2].push(key.to_owned());
                lists[3].push(value.unwrap_or_default());
            }
        }
    }
    (!quoted).then_some((values, lists))
}
fn render(values: [i32; 8], lists: Lists) -> Option<String> {
    let mut attrs = Vec::new();
    for (i, key) in DIRECTIVES.iter().enumerate() {
        if i >= 6 {
            if values[i] >= 0 {
                attrs.push(format!("{key}={}", values[i]));
            }
        } else if values[i] != 0 {
            if i < 2 && !lists[i].is_empty() {
                if lists[i].iter().any(|v| !token(v)) {
                    return None;
                }
                attrs.push(format!("{key}=\"{}\"", lists[i].join(",")));
            } else {
                attrs.push((*key).to_owned());
            }
        }
    }
    for (key, value) in lists[2].iter().zip(&lists[3]) {
        if !token(key) || value.contains(['\r', '\n', '\0']) {
            return None;
        }
        attrs.push(if value.is_empty() {
            key.clone()
        } else if token(value) {
            format!("{key}={value}")
        } else {
            format!(
                "{key}=\"{}\"",
                value.replace('\\', "\\\\").replace('"', "\\\"")
            )
        });
    }
    Some(attrs.join(", "))
}

fn strings<T>(caller: &mut Caller<'_, T>, array: GuestArray) -> Result<Vec<String>> {
    let entries: Vec<_> = unjw_host_wasmtime::object::rooted_elems(&array, &mut *caller)?;
    entries
        .into_iter()
        .map(|e| {
            let s = e
                .anyref()
                .flatten()
                .map(|r| r.rooted_struct(&mut *caller))
                .transpose()?
                .flatten();
            Ok(read_string(caller, s)?.unwrap_or_default())
        })
        .collect()
}
pub fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::RestCacheParse.name(),
        |mut caller: Caller<'_, T>, source: Object, result: Object, template: GuestArray| {
            let chars = array_field(&mut caller, &source, 0)?;
            let Some((values, lists)) = parse(&string(&mut caller, &chars)?) else {
                return Ok((None, None, None, None));
            };
            for (i, value) in values.into_iter().enumerate() {
                result.set_payload_field(&mut caller, i, Val::I32(value))?;
            }
            let mut make = |list: &[String]| -> Result<Option<GuestArray>> {
                let entries = list
                    .iter()
                    .map(|s| new_string(&mut caller, &source, &chars, s).map(structure))
                    .collect::<Result<Vec<_>>>()?;
                array(&mut caller, &template, &entries).map(Some)
            };
            Ok((
                make(&lists[0])?,
                make(&lists[1])?,
                make(&lists[2])?,
                make(&lists[3])?,
            ))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RestCacheText.name(),
        |mut caller: Caller<'_, T>,
         obj: Object,
         template: Object,
         private: GuestArray,
         no_cache: GuestArray,
         keys: GuestArray,
         vals: GuestArray| {
            let mut values = [0; 8];
            for (i, value) in values.iter_mut().enumerate() {
                *value = obj
                    .payload_field(&mut caller, i)?
                    .i32()
                    .context("invalid CacheControl field")?;
            }
            let lists = [
                strings(&mut caller, private)?,
                strings(&mut caller, no_cache)?,
                strings(&mut caller, keys)?,
                strings(&mut caller, vals)?,
            ];
            let Some(out) = render(values, lists) else {
                return Ok(None);
            };
            let chars = array_field(&mut caller, &template, 0)?;
            new_string(&mut caller, &template, &chars, &out).map(Some)
        },
    )?;
    Ok(())
}
