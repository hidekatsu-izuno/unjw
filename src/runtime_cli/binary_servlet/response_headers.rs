//! Header queries and typed writes against the active Servlet response.

use std::ops::Deref;

use hyper::header::{self, HeaderMap, HeaderName, HeaderValue};
use indexmap::IndexSet;
use unjw::wasm::archive_runtime::{Import, MODULE, SERVLET_HEADER_INTEGER};
use wasmtime::{ArrayRefPre, Caller, Linker, Result, Rooted, StructRef};

use crate::runtime_cli::archive::{object::PayloadAllocator, servlet_http_date};

use super::{Exchange, GuestArray, Host, active, parameters::text_values, string};

/// Keep the field spelling and occurrences available to Servlet code alongside the wire fields.
#[derive(Default)]
pub(super) struct Fields {
    wire: HeaderMap,
    entries: Vec<Field>,
}

struct Field {
    name: HeaderName,
    spelling: String,
    text: String,
    wire: Option<HeaderValue>,
    session_cookie: bool,
}

impl Deref for Fields {
    type Target = HeaderMap;

    fn deref(&self) -> &Self::Target {
        &self.wire
    }
}

impl Fields {
    pub(super) fn insert(&mut self, name: HeaderName, value: HeaderValue) {
        self.set(name.clone(), value, conventional_name(&name));
    }

    pub(super) fn set(&mut self, name: HeaderName, value: HeaderValue, spelling: &str) {
        // The Servlet API exposes these fields as singletons with fixed
        // names. Their validated wire value already contains all the data
        // needed by getHeader(s), containsHeader and getHeaderNames.
        if name == header::CONTENT_TYPE || name == header::CONTENT_LENGTH {
            self.wire.insert(name, value);
            return;
        }
        let text = header_text(&value);
        self.store(name, spelling, text, Some(value), false);
    }

    pub(super) fn append(&mut self, name: HeaderName, value: HeaderValue) {
        let text = header_text(&value);
        self.store(
            name.clone(),
            conventional_name(&name),
            text,
            Some(value),
            true,
        );
    }

    pub(super) fn set_text(
        &mut self,
        name: HeaderName,
        spelling: &str,
        text: &str,
        append: bool,
    ) -> bool {
        if text
            .bytes()
            .any(|byte| byte < b' ' && byte != b'\t' || byte == 0x7f)
        {
            return false;
        }
        let bytes = text
            .chars()
            .map(|character| u8::try_from(u32::from(character)))
            .collect::<std::result::Result<Vec<_>, _>>()
            .ok();
        let Ok(wire) = bytes.as_deref().map(HeaderValue::from_bytes).transpose() else {
            return false;
        };
        self.store(name, spelling, text.to_owned(), wire, append)
    }

    fn store(
        &mut self,
        name: HeaderName,
        spelling: &str,
        text: String,
        wire: Option<HeaderValue>,
        append: bool,
    ) -> bool {
        // Commit the Java-visible view only if the corresponding wire edit succeeds.
        if let Some(value) = &wire {
            if crate::runtime_cli::http_fields::store(
                &mut self.wire,
                name.clone(),
                value.clone(),
                append,
            )
            .is_err()
            {
                return false;
            }
        } else if !append {
            self.wire.remove(&name);
        }
        let mut value = Some((text, wire));
        if !append {
            self.entries.retain_mut(|entry| {
                if entry.name != name {
                    return true;
                }
                let Some((text, wire)) = value.take() else {
                    return false;
                };
                entry.text = text;
                entry.wire = wire;
                entry.session_cookie = false;
                true
            });
        }
        if let Some((text, wire)) = value {
            self.entries.push(Field {
                name: name.clone(),
                spelling: spelling.to_owned(),
                text,
                wire,
                session_cookie: false,
            });
        }
        true
    }

    pub(super) fn set_session_cookie(&mut self, value: HeaderValue) {
        let text = header_text(&value);
        let (name, _) = text.split_once('=').expect("generated session cookie");
        let mut replaced = false;
        // Tomcat matches the original field spelling and the case-sensitive cookie name.
        for field in self.entries.iter_mut().filter(|field| {
            field.spelling == "Set-Cookie"
                && field
                    .text
                    .split_once('=')
                    .is_some_and(|(key, _)| key == name)
        }) {
            field.text.clone_from(&text);
            field.wire = Some(value.clone());
            field.session_cookie = true;
            replaced = true;
        }
        if replaced {
            self.rebuild_cookies();
        } else {
            self.wire.append(header::SET_COOKIE, value.clone());
            self.entries.push(Field {
                name: header::SET_COOKIE,
                spelling: "Set-Cookie".to_owned(),
                text,
                wire: Some(value),
                session_cookie: true,
            });
        }
    }

    pub(super) fn discard_session_cookie(&mut self) {
        self.entries.retain(|field| !field.session_cookie);
        self.rebuild_cookies();
    }

    fn rebuild_cookies(&mut self) {
        self.wire.remove(header::SET_COOKIE);
        for value in self
            .entries
            .iter()
            .filter(|field| field.name == header::SET_COOKIE)
            .filter_map(|field| field.wire.as_ref())
        {
            self.wire.append(header::SET_COOKIE, value.clone());
        }
    }

    pub(super) fn copy_session_cookies(&self, target: &mut HeaderMap) {
        for value in self
            .entries
            .iter()
            .filter(|field| field.session_cookie)
            .filter_map(|field| field.wire.as_ref())
        {
            target.append(header::SET_COOKIE, value.clone());
        }
    }

    fn values<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a str> {
        self.entries
            .iter()
            .filter(move |entry| entry.name.as_str().eq_ignore_ascii_case(name))
            .map(|entry| entry.text.as_str())
    }

    pub(super) fn take_wire(&mut self) -> HeaderMap {
        std::mem::take(&mut self.wire)
    }

    pub(super) fn commit(&mut self) {
        // An unrepresentable value is visible to the servlet until serialization.
        self.entries.retain(|entry| entry.wire.is_some());
    }

    pub(super) fn remove(&mut self, name: HeaderName) {
        self.entries.retain(|entry| entry.name != name);
        self.wire.remove(name);
    }

    pub(super) fn clear(&mut self) {
        self.entries.clear();
        self.wire.clear();
    }
}

fn conventional_name(name: &HeaderName) -> &str {
    match name.as_str() {
        "content-type" => "Content-Type",
        "content-length" => "Content-Length",
        "set-cookie" => "Set-Cookie",
        "location" => "Location",
        name => name,
    }
}

impl Exchange {
    pub(super) fn response_header(&self, name: &str) -> Option<String> {
        if name.eq_ignore_ascii_case(header::CONTENT_LENGTH.as_str()) {
            return self.content_length().map(|length| length.to_string());
        }
        if name.eq_ignore_ascii_case(header::CONTENT_TYPE.as_str()) {
            return self.headers.get(header::CONTENT_TYPE).map(header_text);
        }
        self.headers.values(name).next().map(str::to_owned)
    }

    fn response_header_values(&self, name: Option<&str>) -> (bool, Vec<String>) {
        let Some(name) = name.filter(|name| !name.is_empty()) else {
            return (true, Vec::new());
        };
        if name.eq_ignore_ascii_case(header::CONTENT_LENGTH.as_str())
            || name.eq_ignore_ascii_case(header::CONTENT_TYPE.as_str())
        {
            return (true, self.response_header(name).into_iter().collect());
        }
        let values: IndexSet<_> = self.headers.values(name).map(str::to_owned).collect();
        (false, values.into_iter().collect())
    }

    fn response_header_names(&self) -> Vec<String> {
        let mut names = self
            .headers
            .entries
            .iter()
            .filter(|entry| {
                entry.name != header::CONTENT_TYPE && entry.name != header::CONTENT_LENGTH
            })
            .map(|entry| entry.spelling.clone())
            .collect::<Vec<_>>();
        if self.headers.contains_key(header::CONTENT_TYPE) {
            names.push("Content-Type".into());
        }
        if self.content_length().is_some() {
            names.push("Content-Length".into());
        }
        names
    }
}

fn header_text(value: &HeaderValue) -> String {
    String::from_utf8_lossy(value.as_bytes()).into_owned()
}

pub(super) fn link(linker: &mut Linker<Host>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::ServletContainsHeader.name(),
        |mut caller: Caller<'_, Host>, token: i64, name: Option<GuestArray>| {
            let Some(name) = name else { return Ok(0) };
            let name = string(&mut caller, &name)?;
            Ok(i32::from(active(&mut caller, token).is_some_and(
                |exchange| {
                    if name.eq_ignore_ascii_case(header::CONTENT_LENGTH.as_str()) {
                        exchange.content_length().is_some()
                    } else if name.eq_ignore_ascii_case(header::CONTENT_TYPE.as_str()) {
                        exchange.headers.contains_key(header::CONTENT_TYPE)
                    } else {
                        exchange.headers.values(&name).next().is_some()
                    }
                },
            )))
        },
    )?;
    linker.func_wrap(MODULE, Import::ServletResponseHeaders.name(), headers)?;
    linker.func_wrap(
        MODULE,
        Import::ServletDateHeader.name(),
        |mut caller: Caller<'_, Host>,
         token: i64,
         name: Option<GuestArray>,
         value: i64,
         mode: i32| {
            let Some(name) = name else { return Ok(()) };
            let name = string(&mut caller, &name)?;
            if let Some(exchange) = active(&mut caller, token)
                && !name.is_empty()
                && !exchange.is_committed()
                && !exchange.including()
            {
                let value = if mode & SERVLET_HEADER_INTEGER != 0 {
                    value.to_string()
                } else {
                    servlet_http_date(value)
                };
                exchange.header(&name, Some(&value), mode & 1);
            }
            Ok(())
        },
    )?;
    Ok(())
}

fn headers(
    mut caller: Caller<'_, Host>,
    token: i64,
    names: i32,
    name: Option<GuestArray>,
    array: GuestArray,
    text: Rooted<StructRef>,
    chars: GuestArray,
) -> Result<(i32, GuestArray)> {
    let name = name.map(|name| string(&mut caller, &name)).transpose()?;
    let (immutable, headers) = match active(&mut caller, token) {
        Some(exchange) if names != 0 => (false, exchange.response_header_names()),
        Some(exchange) => exchange.response_header_values(name.as_deref()),
        None => (false, Vec::new()),
    };
    let text_type = text.ty(&caller)?;
    let array_type = array.ty(&caller)?;
    let allocator = PayloadAllocator::new(&mut caller, text_type);
    let array = ArrayRefPre::new(&mut caller, array_type);
    Ok((
        i32::from(immutable),
        text_values(&mut caller, &allocator, &array, &chars, &headers)?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capacity_failure_keeps_servlet_and_wire_views_in_sync() {
        let mut fields = Fields::default();
        for i in 0..65536 {
            let spelling = format!("X-Field-{i}");
            let name: HeaderName = spelling.parse().unwrap();
            if !fields.set_text(name.clone(), &spelling, "v", true) {
                assert!(i > 1024);
                assert_eq!(fields.entries.len(), i);
                assert_eq!(fields.wire.len(), i);
                assert_eq!(fields.values(&spelling).next(), None);
                assert!(!fields.contains_key(&name));
                assert!(!fields.set_text(name, &spelling, "other", false));
                let key = HeaderName::from_static("x-field-0");
                assert!(fields.set_text(key.clone(), "X-Field-0", "new", false));
                assert_eq!(fields.get(key).unwrap(), "new");
                assert_eq!(fields.values("X-Field-0").next(), Some("new"));
                fields.set_session_cookie(HeaderValue::from_static("JSESSIONID=test"));
                assert_eq!(fields.get(header::SET_COOKIE).unwrap(), "JSESSIONID=test");
                return;
            }
        }
        panic!("transport capacity not reached");
    }
}
