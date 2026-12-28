//! Compile templates and parameter metadata once per live Application.
use super::*;
use crate::runtime_cli::{
    archive::{crypto::strings, regex::CompleteMatch},
    binary_servlet::parameters::decode_query,
    servlet_path::canonical,
};
use std::collections::HashMap;
use unjw::wasm::archive_runtime::rest::{Capture, Pattern, Tail, pattern};

#[derive(Default)]
struct Routes {
    exact: HashMap<String, Route>,
    templates: Vec<Route>,
}
struct Route {
    key: String,
    prefix: String,
    pattern: Pattern,
    regex: Option<CompleteMatch>,
    arguments: Vec<Argument>,
}
struct Argument {
    kind: i32,
    source: Source,
    default: Option<String>,
}
enum Source {
    Path(Capture),
    Query(String),
    Header(String),
    Entity,
}

impl Routes {
    fn register(&mut self, values: Vec<Option<String>>, release: u16) -> Option<()> {
        let key = values.first()?.as_ref()?.to_owned();
        let (method, path) = key.split_once(' ')?;
        let parsed = pattern([path, "", ""], release).ok()?;
        let mut arguments = Vec::new();
        let mut entity = false;
        for group in values[1..].chunks_exact(5) {
            let ty = group[0].as_deref()?;
            let (kind, primitive) = match ty {
                "java.lang.String" => (0, false),
                "[B" => (1, false),
                "int" | "java.lang.Integer" => (2, ty == "int"),
                "long" | "java.lang.Long" => (3, ty == "long"),
                "boolean" | "java.lang.Boolean" => (4, ty == "boolean"),
                "short" | "java.lang.Short" => (5, ty == "short"),
                "byte" | "java.lang.Byte" => (6, ty == "byte"),
                "float" | "java.lang.Float" => (7, ty == "float"),
                "double" | "java.lang.Double" => (8, ty == "double"),
                _ => return None,
            };
            let source = match (&group[1], &group[2], &group[3]) {
                (Some(k), None, None) => Source::Path(*parsed.variables.get(k)?),
                (None, Some(k), None) => Source::Query(k.clone()),
                (None, None, Some(k)) => Source::Header(k.clone()),
                (None, None, None) if !entity && kind <= 1 => {
                    entity = true;
                    Source::Entity
                }
                _ => return None,
            };
            if kind == 1 && !matches!(source, Source::Entity) {
                return None;
            }
            arguments.push(Argument {
                kind,
                source,
                default: group[4]
                    .clone()
                    .or_else(|| primitive.then(|| "0".to_owned())),
            });
        }
        let prefix = format!(
            "{method} {}",
            parsed.mapping.strip_suffix("/*").unwrap_or(&parsed.mapping)
        );
        let regex = if let Tail::Regex { expression, .. } = &parsed.tail {
            Some(
                CompleteMatch::new(
                    &expression.encode_utf16().collect::<Vec<_>>(),
                    0,
                    release.into(),
                )
                .ok()?,
            )
        } else {
            None
        };
        let route = Route {
            key,
            prefix,
            regex,
            pattern: parsed,
            arguments,
        };
        if route.pattern.variables.is_empty() {
            if self.exact.insert(route.prefix.clone(), route).is_some() {
                return None;
            }
        } else {
            if self
                .templates
                .iter()
                .any(|r| r.prefix == route.prefix && r.pattern.tail == route.pattern.tail)
            {
                return None;
            }
            let score = route.score();
            let index = self.templates.partition_point(|r| r.score() >= score);
            self.templates.insert(index, route);
        }
        Some(())
    }
    fn resolve<'a>(&'a self, exchange: &mut Exchange) -> Option<&'a str> {
        let path = canonical(exchange.uri.path())?;
        let key = format!("{} {}", exchange.method, path.trim_end_matches('/'));
        if let Some(route) = self.exact.get(&key) {
            exchange.arguments = route.bind(exchange, &[], &[], &[]);
            return Some(&route.key);
        }
        for route in &self.templates {
            let Some(tail) = key
                .strip_prefix(&route.prefix)
                .filter(|s| s.starts_with('/'))
            else {
                continue;
            };
            if let Some(regex) = &route.regex {
                let units: Vec<_> = tail.encode_utf16().collect();
                let Some(groups) = regex.captures(&units) else {
                    continue;
                };
                exchange.arguments = route.bind(exchange, &[], &units, &groups);
            } else if let Tail::Segments(parts) = &route.pattern.tail {
                let segments: Vec<_> = tail[1..].split('/').collect();
                if parts.len() != segments.len()
                    || parts.iter().zip(&segments).any(|(expected, actual)| {
                        actual.is_empty() || expected.as_deref().is_some_and(|s| s != *actual)
                    })
                {
                    continue;
                }
                exchange.arguments = route.bind(exchange, &segments, &[], &[]);
            }
            return Some(&route.key);
        }
        None
    }
}
impl Route {
    fn score(&self) -> (usize, usize, usize) {
        let (literal, captures, explicit) = self.pattern.tail.specificity();
        (
            literal + self.prefix.encode_utf16().count(),
            captures,
            explicit,
        )
    }
    fn bind(
        &self,
        exchange: &Exchange,
        segments: &[&str],
        units: &[u16],
        groups: &[i32],
    ) -> Vec<(i32, Option<String>)> {
        self.arguments
            .iter()
            .map(|arg| {
                let value = match &arg.source {
                    Source::Path(Capture::Segment(i)) => {
                        segments.get(*i as usize - 1).map(|v| v.to_string())
                    }
                    Source::Path(Capture::Group(i)) => groups
                        .get(2 * i..2 * i + 2)
                        .and_then(|g| units.get(g[0] as usize..g[1] as usize))
                        .map(String::from_utf16_lossy),
                    Source::Query(key) => exchange
                        .uri
                        .query()
                        .into_iter()
                        .flat_map(|q| q.split('&'))
                        .filter_map(|pair| {
                            let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
                            (decode_query(k).as_ref() == Some(key)).then_some(v)
                        })
                        .next()
                        .and_then(decode_query),
                    Source::Header(key) => exchange
                        .headers
                        .get(key.as_str())
                        .and_then(|h| h.to_str().ok())
                        .map(str::to_owned),
                    Source::Entity if arg.kind == 0 => {
                        use crate::runtime_cli::archive::{TextEncoding, http::charset_parameter};
                        let encoding = exchange
                            .headers
                            .get(hyper::header::CONTENT_TYPE)
                            .and_then(|v| v.to_str().ok())
                            .and_then(charset_parameter)
                            .and_then(TextEncoding::open)
                            .unwrap_or(TextEncoding::Utf8);
                        Some(encoding.decode(&exchange.body).into_owned())
                    }
                    Source::Entity => None,
                };
                (arg.kind, value.or_else(|| arg.default.clone()))
            })
            .collect()
    }
}

type Registry = SyncMutex<Routes>;
pub(super) fn resolve<T>(
    caller: &mut Caller<'_, T>,
    handle: Option<Handle>,
    e: &mut Exchange,
    template: &GuestArray,
) -> Result<Option<GuestArray>> {
    let Some(handle) = handle else {
        return Ok(None);
    };
    let key = host_ref::<Registry, _>(caller, &handle, "invalid REST routes")?
        .lock_unpoisoned()
        .resolve(e)
        .map(str::to_owned);
    key.map(|key| char_array(caller, template, key.encode_utf16()))
        .transpose()
}
pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::RestRegister.name(),
        |mut caller: Caller<'_, T>,
         registry: Option<Handle>,
         values: GuestArray,
         release: i32|
         -> Result<Option<Handle>> {
            let values = strings(&mut caller, &values)?;
            let handle = match registry {
                Some(h) => h,
                None => ExternRef::new(&mut caller, Registry::default())?,
            };
            let success = host_ref::<Registry, _>(&caller, &handle, "invalid REST routes")?
                .lock_unpoisoned()
                .register(values, release as u16)
                .is_some();
            Ok(success.then_some(handle))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RestArgument.name(),
        |mut caller: Caller<'_, T>,
         pending: Handle,
         index: i32,
         chars: GuestArray,
         bytes: GuestArray|
         -> Result<_> {
            let (kind, value, body) = {
                let mut guard = host_ref::<Pending, _>(&caller, &pending, "invalid REST exchange")?
                    .lock_unpoisoned();
                let e = guard.as_mut().context("closed REST exchange")?;
                let (kind, value) = e
                    .arguments
                    .get_mut(index as usize)
                    .context("invalid REST argument")?;
                (
                    *kind,
                    value.take(),
                    if *kind == 1 {
                        Some(std::mem::take(&mut e.body))
                    } else {
                        None
                    },
                )
            };
            let array = if let Some(body) = body {
                Some(bytes_array(&mut caller, &bytes, &body)?)
            } else {
                value
                    .map(|s| char_array(&mut caller, &chars, s.encode_utf16()))
                    .transpose()?
            };
            Ok((kind, array))
        },
    )?;
    Ok(())
}
