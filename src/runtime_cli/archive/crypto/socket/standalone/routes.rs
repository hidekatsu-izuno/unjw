//! Compile templates and parameter metadata once per live Application.
use super::*;
use crate::runtime_cli::{
    archive::{crypto::strings, regex::CompleteMatch},
    binary_servlet::parameters::decode_query,
    servlet_host::standalone::BoundValue,
    servlet_path::canonical,
};
use std::collections::HashMap;
use unjw::wasm::archive_runtime::rest::{Capture, Pattern, Tail, pattern};

#[derive(Default)]
struct Routes {
    exact: HashMap<String, Vec<Route>>,
    templates: Vec<Route>,
}
struct Route {
    method: String,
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
    Form(String),
    Entity,
    Context,
}

impl Argument {
    fn bind(&self, values: impl IntoIterator<Item = String>) -> (i32, BoundValue) {
        let mut items = values.into_iter();
        if self.kind < 256 {
            return (
                self.kind,
                BoundValue::Scalar(items.next().or_else(|| self.default.clone())),
            );
        }
        let mut items = items.collect::<Vec<_>>();
        if items.is_empty() {
            items.extend(self.default.clone());
        }
        (self.kind, BoundValue::Multiple(items.into_iter()))
    }
}

impl Routes {
    fn register(&mut self, values: Vec<Option<String>>, release: u16) -> Option<()> {
        let key = values.first()?.as_ref()?.to_owned();
        let (method, path) = key.split_once(' ')?;
        let parsed = pattern([path, "", ""], release).ok()?;
        let mut arguments = Vec::new();
        let mut entity = false;
        let mut form = false;
        // Old modules start immediately with a non-null type name.
        // A null marker selects the extended plan with @FormParam.
        let (records, width) = if matches!(values.get(1), Some(None)) {
            (&values[2..], 6)
        } else {
            (&values[1..], 5)
        };
        if !records.len().is_multiple_of(width) {
            return None;
        }
        for group in records.chunks_exact(width) {
            let ty = group[0].as_deref()?;
            if let Some(context) = ty.strip_prefix("@Context ") {
                if group[1..].iter().any(Option::is_some) {
                    return None;
                }
                let kind = match context {
                    "jakarta.ws.rs.sse.Sse" | "javax.ws.rs.sse.Sse" => 13,
                    "jakarta.ws.rs.sse.SseEventSink" | "javax.ws.rs.sse.SseEventSink"
                        if !arguments.iter().any(|arg: &Argument| arg.kind == 14) =>
                    {
                        14
                    }
                    _ => return None,
                };
                arguments.push(Argument {
                    kind,
                    source: Source::Context,
                    default: None,
                });
                continue;
            }
            if let Some(Some(name)) = group.get(5) {
                if entity || group[1..4].iter().any(Option::is_some) {
                    return None;
                }
                let kind = match ty {
                    "java.lang.String" => 10,
                    "java.io.InputStream" => 11,
                    "jakarta.ws.rs.core.EntityPart" | "javax.ws.rs.core.EntityPart" => 12,
                    _ => return None,
                };
                form = true;
                arguments.push(Argument {
                    kind,
                    source: Source::Form(name.clone()),
                    default: group[4].clone(),
                });
                continue;
            }
            // A multipart List is a single entity, never a repeated
            // query/header parameter. Leave its bytes in the exchange
            // until the guest has validated its media type.
            if matches!(
                ty,
                "java.util.List<jakarta.ws.rs.core.EntityPart>"
                    | "java.util.List<javax.ws.rs.core.EntityPart>"
            ) {
                if entity || form || group[1..].iter().any(Option::is_some) {
                    return None;
                }
                entity = true;
                arguments.push(Argument {
                    kind: 9,
                    source: Source::Entity,
                    default: None,
                });
                continue;
            }
            // The high byte selects the collection. The low byte retains
            // the scalar conversion used for each element.
            let (shape, ty) = match ty.split_once('<') {
                Some((container, argument)) => (
                    match container {
                        "java.util.List" => 1,
                        "java.util.Set" => 2,
                        "java.util.SortedSet" => 3,
                        _ => return None,
                    },
                    argument.strip_suffix('>')?,
                ),
                None => (0, ty),
            };
            let (kind, primitive) = match ty {
                "java.lang.String" => (0, false),
                "[B" | "byte[]" => (1, false),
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
                (None, None, None) if !entity && !form && shape == 0 && kind <= 1 => {
                    entity = true;
                    Source::Entity
                }
                _ => return None,
            };
            if kind == 1 && !matches!(source, Source::Entity) {
                return None;
            }
            arguments.push(Argument {
                kind: (shape << 8) | kind,
                source,
                default: group[4]
                    .clone()
                    .or_else(|| primitive.then(|| "0".to_owned())),
            });
        }
        let prefix = parsed
            .mapping
            .strip_suffix("/*")
            .unwrap_or(&parsed.mapping)
            .to_owned();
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
            method: method.to_owned(),
            key,
            prefix,
            regex,
            pattern: parsed,
            arguments,
        };
        if route.pattern.variables.is_empty() {
            let routes = self.exact.entry(route.prefix.clone()).or_default();
            if routes.iter().any(|r| r.method == route.method) {
                return None;
            }
            routes.push(route);
        } else {
            if self.templates.iter().any(|r| {
                r.method == route.method
                    && r.prefix == route.prefix
                    && r.pattern.tail == route.pattern.tail
            }) {
                return None;
            }
            let score = route.score();
            let index = self.templates.partition_point(|r| r.score() >= score);
            self.templates.insert(index, route);
        }
        Some(())
    }
    fn resolve(&self, exchange: &mut Exchange) -> Option<String> {
        let path = canonical(exchange.uri.path())?;
        let path = path.trim_end_matches('/');
        let exact = self.exact.get(path);
        let candidates = exact.map(Vec::as_slice).unwrap_or(&self.templates);
        let mut allowed = Vec::new();
        let mut head = None;
        for route in candidates {
            let mut units = Vec::new();
            let mut groups = Vec::new();
            let mut segments = Vec::new();
            if exact.is_none() {
                let Some(tail) = path
                    .strip_prefix(&route.prefix)
                    .filter(|s| s.starts_with('/'))
                else {
                    continue;
                };
                if let Some(regex) = &route.regex {
                    units.extend(tail.encode_utf16());
                    let Some(captures) = regex.captures(&units) else {
                        continue;
                    };
                    groups = captures;
                } else if let Tail::Segments(parts) = &route.pattern.tail {
                    segments.extend(tail[1..].split('/'));
                    if parts.len() != segments.len()
                        || parts.iter().zip(&segments).any(|(expected, actual)| {
                            actual.is_empty() || expected.as_deref().is_some_and(|s| s != *actual)
                        })
                    {
                        continue;
                    }
                }
            }
            if route.method == exchange.method.as_str() {
                exchange.arguments = route.bind(exchange, &segments, &units, &groups);
                return Some(route.key.clone());
            }
            if exchange.method == hyper::Method::HEAD && route.method == "GET" && head.is_none() {
                head = Some((route, segments, units, groups));
            }
            allowed.push(route.method.as_str());
        }
        if let Some((route, segments, units, groups)) = head {
            exchange.arguments = route.bind(exchange, &segments, &units, &groups);
            return Some(route.key.clone());
        }
        if allowed.is_empty() {
            return None;
        }
        if allowed.contains(&"GET") {
            allowed.push("HEAD");
        }
        allowed.push("OPTIONS");
        allowed.sort_unstable();
        allowed.dedup();
        if exchange.method == hyper::Method::OPTIONS {
            exchange
                .response_headers
                .insert(hyper::header::ALLOW, allowed.join(", ").parse().ok()?);
            // An empty token requests an automatic OPTIONS response.
            return Some(String::new());
        }
        // Real route keys always include a space. A comma-separated list
        // cannot collide and supplies the NotAllowedException constructor.
        Some(allowed.join(","))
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
    ) -> Vec<(i32, BoundValue)> {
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
                    Source::Query(key) => {
                        return arg.bind(
                            exchange
                                .uri
                                .query()
                                .into_iter()
                                .flat_map(|q| q.split('&'))
                                .filter_map(|pair| {
                                    let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
                                    (decode_query(k).as_ref() == Some(key))
                                        .then(|| decode_query(v))
                                        .flatten()
                                }),
                        );
                    }
                    Source::Header(key) => {
                        return arg.bind(
                            exchange
                                .headers
                                .get_all(key.as_str())
                                .iter()
                                .filter_map(|v| v.to_str().ok())
                                .map(str::to_owned),
                        );
                    }
                    Source::Entity if arg.kind == 9 => Some(
                        exchange
                            .headers
                            .get(hyper::header::CONTENT_TYPE)
                            .and_then(|v| v.to_str().ok())
                            .unwrap_or_default()
                            .to_owned(),
                    ),
                    Source::Form(key) => {
                        let media = exchange
                            .headers
                            .get(hyper::header::CONTENT_TYPE)
                            .and_then(|v| v.to_str().ok())
                            .unwrap_or_default();
                        if arg.kind == 10
                            && media
                                .split(';')
                                .next()
                                .unwrap_or_default()
                                .trim()
                                .eq_ignore_ascii_case("application/x-www-form-urlencoded")
                        {
                            let text = String::from_utf8_lossy(&exchange.body);
                            let value = text.split('&').find_map(|pair| {
                                let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
                                (decode_query(k).as_ref() == Some(key))
                                    .then(|| decode_query(v))
                                    .flatten()
                            });
                            return (0, BoundValue::Scalar(value.or_else(|| arg.default.clone())));
                        }
                        let mut fields = vec![media.to_owned(), key.clone()];
                        fields.extend(arg.default.clone());
                        return (arg.kind, BoundValue::Multiple(fields.into_iter()));
                    }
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
                    Source::Context | Source::Entity => None,
                };
                arg.bind(value)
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
        .resolve(e);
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
                if index == -1 {
                    let body = std::mem::take(&mut e.body);
                    drop(guard);
                    return Ok((1, Some(bytes_array(&mut caller, &bytes, &body)?)));
                }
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
