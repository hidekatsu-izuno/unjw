//! Jakarta REST Cookie and NewCookie default header delegates.
use std::time::Duration;
use std::time::UNIX_EPOCH;
use unjw::wasm::archive_runtime::{self as abi, Import};
use unjw_host_wasmtime::object::Payload as _;
use unjw_host_wasmtime::{
    Object,
    fields::{new_string, read_string, string_field},
};
use unjw_host_wasmtime::{
    fields::{array_field, struct_like, structure},
    string,
};
use wasmtime::{Caller, Linker, Result, Val};

#[derive(Default)]
struct Cookie {
    name: String,
    value: Option<String>,
    path: Option<String>,
    domain: Option<String>,
    version: i32,
    comment: Option<String>,
    age: i32,
    expires: Option<i64>,
    secure: bool,
    http_only: bool,
    site: Option<usize>,
}
const SITES: [&str; 3] = ["None", "Lax", "Strict"];

fn unquote(s: &str) -> Option<String> {
    let s = s.trim();
    if let Some(s) = s.strip_prefix('"') {
        let mut chars = s.strip_suffix('"')?.chars();
        let mut value = String::new();
        while let Some(ch) = chars.next() {
            value.push(if ch == '\\' { chars.next()? } else { ch });
        }
        Some(value)
    } else {
        Some(s.to_owned())
    }
}
fn parse(s: &str, extended: bool) -> Option<Cookie> {
    if s.contains(['\r', '\n', '\0']) {
        return None;
    }
    let mut item = Cookie {
        version: 1,
        age: -1,
        ..Cookie::default()
    };
    let (mut quoted, mut escaped) = (false, false);
    let parts = s.split(|ch| {
        if escaped {
            escaped = false;
        } else if quoted && ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            quoted = !quoted;
        } else if ch == ';' && !quoted {
            return true;
        }
        false
    });
    for part in parts {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let (key, val) = part.split_once('=').unwrap_or((part, ""));
        if item.name.is_empty() && (extended || !key.starts_with('$')) {
            if key.trim().is_empty() || !part.contains('=') {
                return None;
            }
            item.name = key.trim().to_owned();
            item.value = Some(unquote(val)?);
            continue;
        }
        let key = key.trim().trim_start_matches('$').to_ascii_lowercase();
        let val = unquote(val)?;
        match key.as_str() {
            "version" => item.version = val.parse().ok()?,
            "domain" => item.domain = Some(val),
            "path" => item.path = Some(val),
            "comment" if extended => item.comment = Some(val),
            "max-age" if extended => item.age = val.parse().ok()?,
            "expires" if extended => {
                item.expires = Some(
                    httpdate::parse_http_date(&val)
                        .ok()?
                        .duration_since(UNIX_EPOCH)
                        .ok()?
                        .as_millis() as i64,
                )
            }
            "secure" if extended => item.secure = true,
            "httponly" if extended => item.http_only = true,
            "samesite" if extended => {
                item.site = Some(
                    SITES
                        .iter()
                        .position(|site| site.eq_ignore_ascii_case(&val))?,
                )
            }
            _ => {}
        }
    }
    (!item.name.is_empty() && !quoted).then_some(item)
}
fn quote(s: &str) -> String {
    if s.bytes()
        .any(|ch| ch <= 32 || b"()<>@,;:\\\"/[]?={}".contains(&ch))
    {
        format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
    } else {
        s.to_owned()
    }
}
fn render(v: &Cookie, extended: bool) -> Option<String> {
    use std::fmt::Write;
    let mut out = String::new();
    if !extended && v.version != 0 {
        write!(out, "$Version={};", v.version).ok()?;
    }
    write!(
        out,
        "{}={}",
        v.name,
        quote(v.value.as_deref().unwrap_or_default())
    )
    .ok()?;
    if extended {
        write!(out, ";Version={}", v.version).ok()?;
    }
    let prefix = if extended { "" } else { "$" };
    for (key, val) in [
        ("Path", &v.path),
        ("Domain", &v.domain),
        ("Comment", &v.comment),
    ] {
        if let Some(s) = val {
            write!(out, ";{prefix}{key}={}", quote(s)).ok()?;
        }
    }
    if v.age != -1 {
        write!(out, ";Max-Age={}", v.age).ok()?;
    }
    if let Some(millis) = v.expires {
        if !(0..253402300800000).contains(&millis) {
            return None;
        }
        let date = httpdate::fmt_http_date(UNIX_EPOCH + Duration::from_millis(millis as u64));
        write!(out, ";Expires={date}").ok()?;
    }
    if v.secure {
        out.push_str(";Secure");
    }
    if v.http_only {
        out.push_str(";HttpOnly");
    }
    if let Some(i) = v.site {
        write!(out, ";SameSite={}", SITES.get(i)?).ok()?;
    }
    (!out.contains(['\r', '\n', '\0'])).then_some(out)
}

// A joined Cookie header may contain multiple fields and multiple cookies
// per field. Keep quoted delimiters and bind attributes to the preceding pair.
fn request_cookies(header: &str) -> Vec<String> {
    let mut result = Vec::new();
    for line in abi::rest_media::parts(header, ',') {
        let mut current = String::new();
        let mut version = "";
        for part in abi::rest_media::parts(line, ';') {
            let Some((name, _)) = part.split_once('=') else {
                continue;
            };
            let name = name.trim();
            if name.eq_ignore_ascii_case("$Version") {
                version = part;
            } else if name.starts_with('$') {
                if !current.is_empty() {
                    current.push(';');
                    current.push_str(part);
                }
            } else if !name.is_empty() {
                if !current.is_empty() {
                    result.push(std::mem::take(&mut current));
                }
                if !version.is_empty() {
                    current.push_str(version);
                    current.push(';');
                }
                current.push_str(part);
            }
        }
        if !current.is_empty() {
            result.push(current);
        }
    }
    result
}

pub fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::RestRequestValues.name(),
        |mut caller: Caller<'_, T>,
         kind: i32,
         source: Object,
         template: unjw_host_wasmtime::GuestArray| {
            let chars = array_field(&mut caller, &source, 0)?;
            let text = string(&mut caller, &chars)?;
            let mut values = Vec::new();
            let mut push = |s: &str| -> Result<()> {
                values.push(structure(new_string(&mut caller, &source, &chars, s)?));
                Ok(())
            };
            if kind == 2 {
                for value in request_cookies(&text) {
                    push(&value)?;
                }
            } else {
                for value in abi::rest_media::preferences(&text, kind == 1) {
                    push(value)?;
                }
            }
            unjw_host_wasmtime::array(&mut caller, &template, &values)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RestCookieParse.name(),
        |mut caller: Caller<'_, T>,
         extended: i32,
         source: Object,
         witness: Object,
         date: Object,
         none: Object,
         lax: Object,
         strict: Object| {
            let chars = array_field(&mut caller, &source, 0)?;
            let Some(v) = parse(&string(&mut caller, &chars)?, extended != 0) else {
                return Ok(None);
            };
            let mut text = |value: Option<&str>| -> Result<Val> {
                Ok(match value {
                    Some(s) => structure(new_string(&mut caller, &source, &chars, s)?),
                    None => Val::AnyRef(None),
                })
            };
            let mut values = vec![
                text(Some(&v.name))?,
                text(v.value.as_deref())?,
                text(v.path.as_deref())?,
                text(v.domain.as_deref())?,
                Val::I32(v.version),
            ];
            if extended != 0 {
                values.push(text(v.comment.as_deref())?);
                values.push(Val::I32(v.age));
                values.push(match v.expires {
                    Some(t) => structure(struct_like(
                        &mut caller,
                        &date,
                        &[Val::I64(t), Val::ExternRef(None)],
                    )?),
                    None => Val::AnyRef(None),
                });
                values.extend([
                    Val::I32(v.secure as i32),
                    Val::I32(v.http_only as i32),
                    match v.site {
                        Some(0) => structure(none),
                        Some(1) => structure(lax),
                        Some(2) => structure(strict),
                        _ => Val::AnyRef(None),
                    },
                ]);
            }
            struct_like(&mut caller, &witness, &values).map(Some)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RestCookieText.name(),
        |mut caller: Caller<'_, T>, extended: i32, obj: Object, template: Object| {
            let mut text = |slot| {
                let value = string_field(&mut caller, &obj, slot)?;
                read_string(&mut caller, value)
            };
            let mut value = Cookie {
                name: text(0)?.unwrap_or_default(),
                value: text(1)?,
                path: text(2)?,
                domain: text(3)?,
                comment: if extended != 0 { text(5)? } else { None },
                age: -1,
                version: obj.payload_field(&mut caller, 4)?.unwrap_i32(),
                ..Cookie::default()
            };
            if extended != 0 {
                value.age = obj.payload_field(&mut caller, 6)?.unwrap_i32();
                if let Some(date) = string_field(&mut caller, &obj, 7)? {
                    value.expires = Some(date.payload_field(&mut caller, 0)?.unwrap_i64());
                }
                value.secure = obj.payload_field(&mut caller, 8)?.unwrap_i32() != 0;
                value.http_only = obj.payload_field(&mut caller, 9)?.unwrap_i32() != 0;
                if let Some(site) = string_field(&mut caller, &obj, 10)? {
                    value.site = Some(site.payload_field(&mut caller, 1)?.unwrap_i32() as usize);
                }
            }
            let Some(out) = render(&value, extended != 0) else {
                return Ok(None);
            };
            let chars = array_field(&mut caller, &template, 0)?;
            new_string(&mut caller, &template, &chars, &out).map(Some)
        },
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cookie_fields_keep_their_attributes() {
        let header = r#"$Version=1; key="hello,world"; $Path="/a"; next=2, id=3"#;
        assert_eq!(
            request_cookies(header),
            [
                r#"$Version=1;key="hello,world";$Path="/a""#,
                "$Version=1;next=2",
                "id=3"
            ]
        );
        assert!(request_cookies("").is_empty());
    }
}
