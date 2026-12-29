//! Compile templates and parameter metadata once per live Application.
mod request;
mod uri_view;
use super::*;
use crate::runtime_cli::{
    archive::{crypto::strings, regex::CompleteMatch},
    binary_servlet::parameters::{self, decode_query},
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
    prefix: String,
    pattern: Pattern,
    regex: Option<CompleteMatch>,
    variants: Vec<Variant>,
}
struct Variant {
    key: String,
    arguments: Vec<Argument>,
    form: bool,
    template: Option<uri_view::Template>,
    capture_names: Vec<(String, Capture)>,
    raw_path: bool,
    media: Option<Media>,
}
// Encoded once at registration using the same format as WAR resources.
struct Media {
    inputs: Option<String>,
    outputs: Option<String>,
}

impl Variant {
    fn offers(&self) -> (&str, &str) {
        let media = self.media.as_ref();
        (
            media.and_then(|m| m.inputs.as_deref()).unwrap_or("*/*"),
            media
                .and_then(|m| m.outputs.as_deref())
                .unwrap_or("application/octet-stream\n*/*"),
        )
    }
}
struct Argument {
    kind: i32,
    source: Source,
    default: Option<String>,
}
enum Source {
    Path(Capture, bool),
    Query(String, bool),
    Matrix(String, bool),
    Cookie(String),
    Header(String),
    Form(String, Option<i32>),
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
    fn register(
        &mut self,
        values: Vec<Option<String>>,
        release: u16,
        media: Option<Media>,
    ) -> Option<()> {
        // Older modules also use the full verb and path as their map key.
        let descriptor = values.first()?.as_deref()?;
        let (key, route) = descriptor
            .split_once(' ')
            .filter(|(id, _)| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
            .unwrap_or((descriptor, descriptor));
        let (method, path) = route.split_once(' ')?;
        let parsed = pattern([path, "", ""], release).ok()?;
        let mut arguments = Vec::new();
        let mut entity = false;
        let mut form = false;
        // Old modules start immediately with a non-null type name.
        // A null marker selects the extended plan with @FormParam.
        // A second null marker enables request-body providers. Older
        // modules still use the scalar and byte-array paths below.
        let marker = values.get(1).and_then(Option::as_deref);
        let view = marker.is_some_and(|m| m.ends_with("+uri"));
        let marker = marker.map(|m| m.strip_suffix("+uri").unwrap_or(m));
        let readers =
            marker == Some("@parameters+readers") || matches!(values.get(1..3), Some([None, None]));
        let (records, width) = if matches!(marker, Some("@parameters" | "@parameters+readers")) {
            (values.get(if view { 4.. } else { 2.. })?, 9)
        } else if readers {
            (&values[3..], 6)
        } else if matches!(values.get(1), Some(None)) {
            (&values[2..], 6)
        } else {
            (&values[1..], 5)
        };
        if !records.len().is_multiple_of(width) {
            return None;
        }
        for group in records.chunks_exact(width) {
            let ty = group[0].as_deref()?;
            let encoded = group.get(8).is_some_and(Option::is_some);
            let mut sources = [1, 2, 3, 5, 6, 7]
                .into_iter()
                .filter_map(|i| group.get(i)?.as_ref().map(|name| (i, name)));
            let source = match sources.next() {
                Some((1, k)) => Some(Source::Path(*parsed.variables.get(k)?, encoded)),
                Some((2, k)) => Some(Source::Query(k.clone(), encoded)),
                Some((3, k)) => Some(Source::Header(k.clone())),
                Some((5, k)) => Some(Source::Form(
                    k.clone(),
                    match ty.strip_prefix("@Converted ").unwrap_or(ty) {
                        "java.lang.String" => Some(10),
                        "java.io.InputStream" => Some(11),
                        "jakarta.ws.rs.core.EntityPart" | "javax.ws.rs.core.EntityPart" => Some(12),
                        _ => None,
                    },
                )),
                Some((6, k)) => Some(Source::Matrix(k.clone(), encoded)),
                Some((7, k)) => Some(Source::Cookie(k.clone())),
                _ => None,
            };
            if sources.next().is_some() {
                return None;
            }
            if matches!(source, Some(Source::Form(..))) {
                if entity {
                    return None;
                }
                form = true;
            }
            if ty == "@Bean" && source.is_none() {
                arguments.push(Argument {
                    kind: 19,
                    source: Source::Context,
                    default: None,
                });
                continue;
            }
            if let Some(original) = ty.strip_prefix("@Converted ") {
                let shape = match original.split_once('<').map(|(owner, _)| owner) {
                    Some("java.util.List") => 1,
                    Some("java.util.Set") => 2,
                    Some("java.util.SortedSet") => 3,
                    _ => 0,
                };
                let source = source?;
                // Defaults remain with the selected converter in the guest.
                arguments.push(Argument {
                    kind: (shape << 8) | 18,
                    default: matches!(source, Source::Form(_, Some(10)))
                        .then(|| group[4].clone())
                        .flatten(),
                    source,
                });
                continue;
            }
            if let Some(context) = ty.strip_prefix("@Context ") {
                if group[1..width.min(8)].iter().any(Option::is_some) {
                    return None;
                }
                let kind = match context {
                    "jakarta.ws.rs.core.UriInfo" => 20,
                    "jakarta.ws.rs.core.Request" => 21,
                    "jakarta.ws.rs.core.SecurityContext" => 22,
                    "jakarta.ws.rs.core.HttpHeaders" => 23,
                    "jakarta.ws.rs.container.ResourceInfo" => 24,
                    "jakarta.ws.rs.core.Application" => 25,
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
            if let Some(Source::Form(_, Some(kind))) = &source {
                arguments.push(Argument {
                    kind: *kind,
                    source: source?,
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
            if readers && !entity && !form && group[1..].iter().all(Option::is_none) {
                entity = true;
                arguments.push(Argument {
                    kind: match ty {
                        "java.lang.String" => 16,
                        "[B" | "byte[]" => 17,
                        _ => 15,
                    },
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
            let source = match source {
                Some(source) => source,
                None if !entity && !form && shape == 0 && kind <= 1 => {
                    entity = true;
                    Source::Entity
                }
                None => return None,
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
        let variant = Variant {
            key: key.to_owned(),
            template: if view {
                use unjw::wasm::archive_runtime::rest::template_segments;
                let root = template_segments(values.get(2)?.as_deref()?)?.len();
                let class = template_segments(values.get(3)?.as_deref()?)?.len();
                Some((template_segments(path)?.into(), root, class))
            } else {
                None
            },
            capture_names: if view {
                parsed
                    .variables
                    .iter()
                    .map(|(k, v)| (k.clone(), *v))
                    .collect()
            } else {
                vec![]
            },
            raw_path: (view && !parsed.variables.is_empty())
                || arguments
                    .iter()
                    .any(|a| matches!(a.source, Source::Path(_, true))),
            arguments,
            form,
            media,
        };
        let exact = parsed.variables.is_empty();
        let routes = if exact {
            self.exact.entry(prefix.clone()).or_default()
        } else {
            &mut self.templates
        };
        if let Some(route) = routes
            .iter_mut()
            .find(|r| r.method == method && r.prefix == prefix && r.pattern.tail == parsed.tail)
        {
            let (inputs, outputs) = variant.offers();
            if route.variants.iter().any(|v| {
                let (other_inputs, other_outputs) = v.offers();
                v.key == key
                    || (inputs == other_inputs
                        && abi::rest_media::equivalent_offers(outputs, other_outputs))
            }) {
                return None;
            }
            route.variants.push(variant);
            return Some(());
        }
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
            prefix,
            regex,
            pattern: parsed,
            variants: vec![variant],
        };
        if exact {
            routes.push(route);
        } else {
            let score = route.score();
            let index = routes.partition_point(|r| r.score() >= score);
            routes.insert(index, route);
        }
        Some(())
    }
    fn resolve(&self, exchange: &mut Exchange, matched: Option<&str>) -> Option<String> {
        let uri = exchange.uri.clone();
        let path = canonical(uri.path())?;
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
                return Some(route.prepare(exchange, matched, &segments, &units, &groups));
            }
            if exchange.method == hyper::Method::HEAD && route.method == "GET" && head.is_none() {
                head = Some((route, segments, units, groups));
            }
            allowed.push(route.method.as_str());
        }
        if let Some((route, segments, units, groups)) = head {
            return Some(route.prepare(exchange, matched, &segments, &units, &groups));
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
        // Keys are numeric or contain a space. A comma-separated verb list
        // cannot collide and supplies the NotAllowedException constructor.
        Some(allowed.join(","))
    }
}
// Reuse the selected route's captures. Canonicalization has already validated
// the path. Retain the original spelling of escapes, including hex case.
fn encoded_tail(path: &str, prefix: &str) -> String {
    let mut parts = Vec::new();
    for segment in path.split('/') {
        let piece = segment.split(';').next().unwrap_or_default();
        match piece {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            _ => parts.push(piece),
        }
    }
    let skip = prefix.split('/').filter(|part| !part.is_empty()).count();
    let mut tail = String::new();
    for part in parts.into_iter().skip(skip) {
        tail.push('/');
        tail.push_str(part);
    }
    tail
}

struct Captures<'a> {
    segments: &'a [&'a str],
    units: &'a [u16],
    groups: &'a [i32],
    raw: Option<String>,
}
impl Captures<'_> {
    fn value(&self, capture: Capture, encoded: bool) -> Option<String> {
        let raw = self.raw.as_deref().filter(|_| encoded);
        match capture {
            Capture::Segment(i) => {
                let index = (i as usize).checked_sub(1)?;
                if let Some(path) = raw {
                    Some(path.strip_prefix('/')?.split('/').nth(index)?.to_owned())
                } else {
                    self.segments.get(index).map(|v| v.to_string())
                }
            }
            Capture::Group(i) => {
                let pair = self.groups.get(2 * i..2 * i + 2)?;
                let (start, end) = (pair[0] as usize, pair[1] as usize);
                let value = String::from_utf16_lossy(self.units.get(start..end)?);
                let Some(path) = raw else { return Some(value) };
                // Regex bounds count UTF-16 units. Escapes encode UTF-8 bytes.
                let before = String::from_utf16_lossy(self.units.get(..start)?).len();
                let mut offset = 0;
                let mut advance = |count: usize| -> Option<usize> {
                    for _ in 0..count {
                        offset += if *path.as_bytes().get(offset)? == b'%' {
                            3
                        } else {
                            1
                        };
                    }
                    Some(offset)
                };
                let from = advance(before)?;
                let to = advance(value.len())?;
                Some(path.get(from..to)?.to_owned())
            }
        }
    }
}

impl Route {
    fn prepare(
        &self,
        exchange: &mut Exchange,
        matched: Option<&str>,
        segments: &[&str],
        units: &[u16],
        groups: &[i32],
    ) -> String {
        // Post-matching filters can change headers and the entity, but
        // cannot redirect execution by changing Accept or Content-Type.
        let (variant, media) = if let Some(key) = matched {
            let Some(variant) = self.variants.iter().find(|v| v.key == key) else {
                return String::new();
            };
            (variant, None)
        } else {
            match self.select(exchange) {
                Ok(selected) => selected,
                Err(status) => {
                    // The guest reads the status before binding or invoking anything.
                    exchange.selected_media = Err(status);
                    return self.variants[0].key.clone();
                }
            }
        };
        if matched.is_none() {
            exchange.matched_template = variant
                .template
                .as_ref()
                .map(|plan| uri_view::layout(plan, &variant.capture_names, units, groups));
        }
        exchange.selected_media = variant.form_values(exchange).map(|values| {
            let path = exchange.uri.path();
            let raw =
                (variant.raw_path && path.contains('%')).then(|| encoded_tail(path, &self.prefix));
            let captures = Captures {
                segments,
                units,
                groups,
                raw,
            };
            if matched.is_none() && !variant.capture_names.is_empty() {
                exchange.path_variables = variant
                    .capture_names
                    .iter()
                    .filter_map(|(name, kind)| {
                        let decoded = captures.value(*kind, false)?;
                        let raw = if captures.raw.is_some() {
                            captures.value(*kind, true)
                        } else {
                            None
                        };
                        Some((name.clone(), decoded, raw))
                    })
                    .collect();
            }
            exchange.arguments = variant.bind(exchange, &captures, values.as_ref());
            media
        });
        variant.key.clone()
    }

    fn select(&self, exchange: &Exchange) -> std::result::Result<(&Variant, Option<String>), i32> {
        use hyper::header::{ACCEPT, CONTENT_TYPE};
        if let [only] = self.variants.as_slice()
            && only.media.is_none()
        {
            return Ok((only, None));
        }
        let content = exchange
            .headers
            .get(CONTENT_TYPE)
            .map(|value| value.to_str().unwrap_or(""))
            .unwrap_or("application/octet-stream");
        let mut accept = String::new();
        for value in exchange.headers.get_all(ACCEPT) {
            if !accept.is_empty() {
                accept.push(',');
            }
            accept.push_str(value.to_str().map_err(|_| 406)?);
        }
        let (index, selected) = abi::rest_media::select_method(
            content,
            &accept,
            self.variants.iter().map(Variant::offers),
        )
        .map_err(|status| -status)?;
        let variant = &self.variants[index];
        Ok((
            variant,
            variant
                .media
                .as_ref()
                .and_then(|m| m.outputs.as_ref())
                .map(|_| selected),
        ))
    }
    fn score(&self) -> (usize, usize, usize) {
        let (literal, captures, explicit) = self.pattern.tail.specificity();
        (
            literal + self.prefix.encode_utf16().count(),
            captures,
            explicit,
        )
    }
}
type Fields = indexmap::IndexMap<String, Vec<String>>;
impl Variant {
    fn form_values(&self, exchange: &Exchange) -> std::result::Result<Option<Fields>, i32> {
        use crate::runtime_cli::archive::{TextEncoding, http::charset_parameter};
        if !self.form {
            return Ok(None);
        }
        let media = exchange
            .headers
            .get(hyper::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default();
        let ty = media.split(';').next().unwrap_or_default().trim();
        if ty.eq_ignore_ascii_case("application/x-www-form-urlencoded") {
            if self.arguments.iter().any(|arg| matches!(arg.kind, 11 | 12)) {
                return Err(415);
            }
            let charset = charset_parameter(media)
                .and_then(TextEncoding::open)
                .unwrap_or(TextEncoding::Utf8);
            return parameters::urlencoded_form(&exchange.body, charset)
                .map(Some)
                .ok_or(400);
        }
        // Multipart fields use the shared guest part list, including the
        // per-part charset. REST 4.0 specifies String, InputStream or EntityPart.
        if ty.eq_ignore_ascii_case("multipart/form-data")
            && !self
                .arguments
                .iter()
                .any(|arg| matches!(arg.source, Source::Form(_, None)))
        {
            return Ok(None);
        }
        Err(415)
    }
    fn bind(
        &self,
        exchange: &Exchange,
        captures: &Captures<'_>,
        fields: Option<&Fields>,
    ) -> Vec<(i32, BoundValue)> {
        self.arguments
            .iter()
            .map(|arg| {
                let value = match &arg.source {
                    Source::Path(kind, encoded) => captures.value(*kind, *encoded),
                    Source::Query(key, encoded) => {
                        let values =
                            parameters::query_pairs(exchange.uri.query().unwrap_or(""), key);
                        return if *encoded {
                            arg.bind(values.map(str::to_owned))
                        } else {
                            arg.bind(values.filter_map(decode_query))
                        };
                    }
                    Source::Matrix(key, encoded) => {
                        return arg.bind(
                            parameters::matrix_pairs(exchange.uri.path(), key, *encoded)
                                .map(std::borrow::Cow::into_owned),
                        );
                    }
                    Source::Cookie(key) => {
                        return arg.bind(parameters::cookie_values(&exchange.headers, key));
                    }
                    Source::Header(key) => {
                        return arg.bind(parameters::header_values(&exchange.headers, key));
                    }
                    Source::Entity if arg.kind == 9 || arg.kind >= 15 => Some(
                        exchange
                            .headers
                            .get(hyper::header::CONTENT_TYPE)
                            .and_then(|v| v.to_str().ok())
                            .unwrap_or_default()
                            .to_owned(),
                    ),
                    Source::Form(key, multipart_kind) => {
                        if let Some(fields) = fields {
                            let mut values = fields.get(key).into_iter().flatten();
                            // Converted defaults belong to the guest binding plan.
                            if arg.kind == 18 {
                                return (arg.kind, BoundValue::Scalar(values.next().cloned()));
                            }
                            let (_, value) = arg.bind(values.cloned());
                            return (if arg.kind == 10 { 0 } else { arg.kind }, value);
                        }
                        let media = exchange
                            .headers
                            .get(hyper::header::CONTENT_TYPE)
                            .and_then(|v| v.to_str().ok())
                            .unwrap_or_default();
                        let mut fields = vec![media.to_owned(), key.clone()];
                        fields.extend(arg.default.clone());
                        return (
                            multipart_kind.expect("validated multipart argument"),
                            BoundValue::Multiple(fields.into_iter()),
                        );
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
        .resolve(e, None);
    key.map(|key| char_array(caller, template, key.encode_utf16()))
        .transpose()
}
fn register<T>(
    caller: &mut Caller<'_, T>,
    registry: Option<Handle>,
    values: Vec<Option<String>>,
    release: i32,
    media: Option<Media>,
) -> Result<Option<Handle>> {
    let handle = match registry {
        Some(h) => h,
        None => ExternRef::new(&mut *caller, Registry::default())?,
    };
    let success = host_ref::<Registry, _>(caller, &handle, "invalid REST routes")?
        .lock_unpoisoned()
        .register(values, release as u16, media)
        .is_some();
    Ok(success.then_some(handle))
}

// The dispatch table uses the original application root. A filter may
// change its public base URI, but never initiates a second HTTP connection.
fn rewrite_uri(target: &str, base: &str, root: &str) -> Option<hyper::Uri> {
    let request = target.split('#').next()?.parse::<hyper::Uri>().ok()?;
    let base = base.parse::<hyper::Uri>().ok()?;
    let prefix = base.path().trim_end_matches('/');
    let path = request.path();
    let relative = if path == prefix {
        ""
    } else {
        path.strip_prefix(prefix)?.strip_prefix('/')?
    };
    let root = root.trim_matches('/');
    let mut route = if root.is_empty() {
        format!("/{relative}")
    } else {
        format!("/{root}/{relative}")
    };
    if let Some(query) = request.query() {
        route.push('?');
        route.push_str(query);
    }
    hyper::Uri::builder().path_and_query(route).build().ok()
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    request::link(linker)?;
    linker.func_wrap(
        abi::MODULE,
        Import::RestRegister.name(),
        |mut caller: Caller<'_, T>,
         registry: Option<Handle>,
         values: GuestArray,
         release: i32|
         -> Result<Option<Handle>> {
            let values = strings(&mut caller, &values)?;
            register(&mut caller, registry, values, release, None)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RestRegisterMedia.name(),
        |mut caller: Caller<'_, T>,
         registry: Option<Handle>,
         values: GuestArray,
         release: i32,
         consumes: Option<GuestArray>,
         produces: Option<GuestArray>|
         -> Result<Option<Handle>> {
            let values = strings(&mut caller, &values)?;
            let inputs = if let Some(items) = consumes {
                let types: Vec<_> = strings(&mut caller, &items)?
                    .into_iter()
                    .flatten()
                    .collect();
                if abi::rest_media::encode("application/octet-stream", &types).is_none() {
                    return Ok(None);
                }
                let mut inputs: Vec<_> = types
                    .iter()
                    .map(|ty| ty.trim().to_ascii_lowercase())
                    .collect();
                inputs.sort_unstable();
                inputs.dedup();
                (!inputs.is_empty()).then(|| inputs.join(","))
            } else {
                None
            };
            let outputs = if let Some(items) = produces {
                let types: Vec<_> = strings(&mut caller, &items)?
                    .into_iter()
                    .flatten()
                    .collect();
                let Some(encoded) = abi::rest_media::encode("application/octet-stream", &types)
                else {
                    return Ok(None);
                };
                Some(encoded)
            } else {
                None
            };
            let media =
                (inputs.is_some() || outputs.is_some()).then_some(Media { inputs, outputs });
            register(&mut caller, registry, values, release, media)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RestMatch.name(),
        |mut caller: Caller<'_, T>,
         pending: Handle,
         registry: Option<Handle>,
         chars: GuestArray|
         -> Result<Option<GuestArray>> {
            let Some(handle) = registry else {
                return Ok(None);
            };
            let key = {
                let routes = host_ref::<Registry, _>(&caller, &handle, "invalid REST routes")?
                    .lock_unpoisoned();
                let mut guard = host_ref::<Pending, _>(&caller, &pending, "invalid REST exchange")?
                    .lock_unpoisoned();
                routes.resolve(guard.as_mut().context("closed REST exchange")?, None)
            };
            key.map(|value| char_array(&mut caller, &chars, value.encode_utf16()))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RestRebind.name(),
        |mut caller: Caller<'_, T>,
         pending: Handle,
         registry: Option<Handle>,
         key: GuestArray,
         pairs: GuestArray,
         entity: Option<GuestArray>,
         limit: i32|
         -> Result<i32> {
            let key = string(&mut caller, &key)?;
            let values = strings(&mut caller, &pairs)?;
            // Route keys are never empty for a matched endpoint. Only
            // early filters supply the method and optional rewritten URI.
            let (early, values) = if key.is_empty() {
                let [Some(method), target, base, root, rest @ ..] = values.as_slice() else {
                    return Ok(400);
                };
                let Ok(method) = hyper::Method::from_bytes(method.as_bytes()) else {
                    return Ok(400);
                };
                let uri = match (target, base, root) {
                    (None, None, None) => None,
                    (Some(target), Some(base), Some(root)) => {
                        let Some(uri) = rewrite_uri(target, base, root) else {
                            return Ok(400);
                        };
                        Some(uri)
                    }
                    _ => return Ok(400),
                };
                (Some((method, uri)), rest)
            } else {
                (None, values.as_slice())
            };
            let mut headers = hyper::HeaderMap::new();
            if values.len() % 2 != 0 {
                return Ok(400);
            }
            for pair in values.chunks_exact(2) {
                let [Some(name), Some(value)] = pair else {
                    return Ok(400);
                };
                let Ok(name) = hyper::header::HeaderName::from_bytes(name.as_bytes()) else {
                    return Ok(400);
                };
                // RestArgument exposes the original HTTP bytes as Latin-1.
                let Ok(bytes) = value
                    .chars()
                    .map(|ch| u8::try_from(ch as u32))
                    .collect::<std::result::Result<Vec<_>, _>>()
                else {
                    return Ok(400);
                };
                let Ok(value) = hyper::header::HeaderValue::from_bytes(&bytes) else {
                    return Ok(400);
                };
                if headers.try_append(name, value).is_err() {
                    return Ok(400);
                }
            }
            let replacement = if let Some(body) = entity {
                let len = body.len(&caller)?;
                if len > limit.max(0) as u32 {
                    return Ok(413);
                }
                let source = GuestBytes::new(&caller, &body, 0, len as i32)?;
                let mut bytes = vec![0; source.len()];
                source.copy_to(&mut caller, 0, &mut bytes)?;
                Some(bytes)
            } else {
                None
            };
            let routes = registry
                .as_ref()
                .map(|handle| host_ref::<Registry, _>(&caller, handle, "invalid REST routes"))
                .transpose()?;
            let routes = routes.map(|r| r.lock_unpoisoned());
            let mut guard = host_ref::<Pending, _>(&caller, &pending, "invalid REST exchange")?
                .lock_unpoisoned();
            let e = guard.as_mut().context("closed REST exchange")?;
            if let Some((method, uri)) = early {
                e.method = method;
                if let Some(target) = uri {
                    e.uri = target;
                }
                e.headers = headers;
                if let Some(body) = replacement {
                    e.body = body;
                }
                return Ok(0);
            }
            let Some(routes) = routes else { return Ok(400) };
            if replacement.is_none() && headers == e.headers {
                return Ok(0);
            }
            if let Some(bytes) = replacement {
                e.body = bytes;
            }
            e.headers = headers;
            if key.is_empty() || routes.resolve(e, Some(&key)).as_deref() != Some(key.as_str()) {
                return Ok(400);
            }
            Ok(e.selected_media.as_ref().err().copied().unwrap_or(0))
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
            if matches!(index, -11 | -10 | -7 | -6) {
                return uri_view::parameters_view(caller, index, chars, bytes);
            }
            let (kind, value, body) = {
                let mut guard = host_ref::<Pending, _>(&caller, &pending, "invalid REST exchange")?
                    .lock_unpoisoned();
                // An SSE send can hand off the exchange before the resource
                // returns. The guest translates the absent view to a Java error.
                if guard.is_none() && matches!(index, -14..=-12 | -9 | -8 | -5 | -2 | -1) {
                    return Ok((0, None));
                }
                let e = guard.as_mut().context("closed REST exchange")?;
                if matches!(index, -14..=-12) {
                    let metadata = e.matched_template.clone();
                    let uri = e.uri.clone();
                    drop(guard);
                    return uri_view::matched(caller, index, chars, bytes, metadata, uri);
                }
                if matches!(index, -8 | -9) {
                    let entries: Vec<_> = e
                        .path_variables
                        .iter()
                        .map(|(name, decoded, raw)| {
                            let value = if index == -9 {
                                raw.as_ref().unwrap_or(decoded)
                            } else {
                                decoded
                            };
                            (name.clone(), value.clone())
                        })
                        .collect();
                    drop(guard);
                    let mut pairs = Vec::with_capacity(entries.len() * 2);
                    for (name, value) in entries {
                        for token in [name, value] {
                            let item = char_array(&mut caller, &chars, token.encode_utf16())?;
                            pairs.push(wasmtime::Val::AnyRef(Some(item.into())));
                        }
                    }
                    return Ok((
                        0,
                        Some(crate::runtime_cli::archive::http::array(
                            &mut caller,
                            &bytes,
                            &pairs,
                        )?),
                    ));
                }
                if index == -5 {
                    let uri = e.uri.clone();
                    drop(guard);
                    let target = uri.path_and_query().map_or("/", |part| part.as_str());
                    return Ok((
                        0,
                        Some(char_array(&mut caller, &chars, target.encode_utf16())?),
                    ));
                }
                if index == -4 {
                    let method = e.method.clone();
                    let has_entity = i32::from(!e.body.is_empty());
                    drop(guard);
                    return Ok((
                        has_entity,
                        Some(char_array(
                            &mut caller,
                            &chars,
                            method.as_str().encode_utf16(),
                        )?),
                    ));
                }
                if index == -3 {
                    let media = std::mem::replace(&mut e.selected_media, Ok(None));
                    drop(guard);
                    return match media {
                        Err(status) => Ok((status, None)),
                        Ok(value) => Ok((
                            0,
                            value
                                .map(|s| char_array(&mut caller, &chars, s.encode_utf16()))
                                .transpose()?,
                        )),
                    };
                }
                if index == -2 {
                    let headers = e.headers.clone();
                    drop(guard);
                    let mut pairs = Vec::with_capacity(headers.len() * 2);
                    for (name, value) in &headers {
                        let key = char_array(&mut caller, &chars, name.as_str().encode_utf16())?;
                        let val = char_array(
                            &mut caller,
                            &chars,
                            value.as_bytes().iter().copied().map(u16::from),
                        )?;
                        pairs.push(wasmtime::Val::AnyRef(Some(key.into())));
                        pairs.push(wasmtime::Val::AnyRef(Some(val.into())));
                    }
                    return Ok((
                        0,
                        Some(crate::runtime_cli::archive::http::array(
                            &mut caller,
                            &bytes,
                            &pairs,
                        )?),
                    ));
                }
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
