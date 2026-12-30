//! Lazy request parameter parsing over the active Servlet body stream.

use crate::runtime_cli::archive::object::RootedGcExt as _;
use std::{
    borrow::Cow,
    sync::{Arc, OnceLock},
};

use hyper::{Method, header};
use indexmap::{IndexMap, IndexSet};
use unjw::wasm::archive_runtime::{Import, MODULE, servlet_parameters as abi};
use wasmtime::{ArrayRef, ArrayRefPre, Caller, EqRef, Linker, Result, Rooted, StructRef, Val};

use super::{Exchange, GuestArray, Host, active, char_array_from_slice, multipart, read_all, string};
use crate::runtime_cli::archive::{
    TextEncoding, http::{charset_parameter, utf16_text}, object::PayloadAllocator,
};

pub(in crate::runtime_cli) const MAX_POST_BYTES: i32 = 2 * 1024 * 1024;
const MAX_PARAMETERS: usize = 1_000;
const FORM: &str = "application/x-www-form-urlencoded";

// A dispatch owns its map and can retain that view across startAsync.
// The host root keeps the WasmGC map alive until the last owner is gone.
#[derive(Default)]
pub(super) struct ParameterView {
    map: OnceLock<wasmtime::OwnedRooted<EqRef>>,
    parent: Option<Arc<Self>>,
    query: Option<String>,
    parsed: OnceLock<std::result::Result<Arc<Parsed>, Failure>>,
    // Only entries added or overridden by this dispatch are retained here.
    pairs: OnceLock<wasmtime::OwnedRooted<ArrayRef>>,
}

impl ParameterView {
    pub(super) fn child(self: &Arc<Self>, query: Option<String>) -> Arc<Self> {
        Arc::new(Self {
            parent: Some(self.clone()),
            query,
            ..Self::default()
        })
    }

    fn ancestors(self: &Arc<Self>) -> impl Iterator<Item = &Arc<Self>> {
        std::iter::successors(Some(self), |view| view.parent.as_ref())
    }

    pub(super) fn queries(self: &Arc<Self>) -> impl Iterator<Item = &str> {
        self.ancestors().filter_map(|view| view.query.as_deref())
    }
}

#[derive(Default)]
pub(super) struct RequestParameters {
    view: OnceLock<Arc<ParameterView>>,
    input: Input,
    header_encoding: Option<String>,
    override_encoding: Option<String>,
    default_encoding: Option<Vec<u16>>,
    state: State,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Input {
    #[default]
    Unselected,
    Stream,
    Reader,
}

#[derive(Default)]
enum State {
    #[default]
    Initial,
    // A scalar lookup validated the original UTF-8 query,
    // but the index is deferred until another parameter operation needs it.
    QueryValidated,
    Reading,
    Complete(std::result::Result<Arc<Parsed>, Failure>),
}

#[derive(Default)]
pub(in crate::runtime_cli) struct Parsed {
    // Only form values whose wire representation differs need an override.
    // Positions include any servlet query prefix for this parameter.
    raw_form: Option<Box<std::collections::HashMap<(usize, usize), String>>>,
    values: IndexMap<String, Vec<String>>,
    count: usize,
    // A servlet filter may have parsed the combined request before REST dispatch.
    // The map only appends entries, so query counts stay aligned by index.
    form_start: Vec<usize>,
}

#[derive(Clone, Copy)]
enum Failure {
    Invalid,
    Limit,
    Io,
    Reentrant,
}

impl Failure {
    fn status(self) -> i32 {
        match self {
            Self::Invalid => abi::INVALID,
            Self::Limit => abi::LIMIT,
            Self::Io => abi::IO,
            Self::Reentrant => abi::REENTRANT,
        }
    }
}

impl RequestParameters {
    pub(super) fn view(&self) -> &Arc<ParameterView> {
        self.view.get_or_init(Arc::default)
    }

    pub(super) fn new(header_encoding: Option<String>, default_encoding: Option<Vec<u16>>) -> Self {
        Self {
            header_encoding,
            default_encoding,
            ..Self::default()
        }
    }

    pub(super) fn encoding_units(&self) -> Option<Vec<u16>> {
        match self.explicit_encoding() {
            Some(label) => Some(label.encode_utf16().collect()),
            None => self.default_encoding.clone(),
        }
    }

    fn explicit_encoding(&self) -> Option<&str> {
        self.override_encoding
            .as_deref()
            .or(self.header_encoding.as_deref())
    }

    pub(super) fn select_input(&mut self, reader: bool) -> i32 {
        if matches!(self.state, State::Reading) {
            return abi::REENTRANT;
        }
        let input = if reader { Input::Reader } else { Input::Stream };
        if self.select(input) {
            abi::OK
        } else {
            abi::BODY_ACCESS_CONFLICT
        }
    }

    pub(super) fn select_multipart(&mut self) -> bool {
        self.select(Input::Stream)
    }

    pub(super) fn has_reader(&self) -> bool {
        self.input == Input::Reader
    }

    fn select(&mut self, input: Input) -> bool {
        if self.input != Input::Unselected && self.input != input {
            return false;
        }
        self.input = input;
        true
    }

    fn set_encoding(&mut self, encoding: Option<String>) -> i32 {
        // Tomcat exposes a later encoding change until getReader(). The
        // cached parameters retain their values, and deferred query parsing
        // always uses UTF-8 independently of the body encoding.
        if self.has_reader() || matches!(self.state, State::Reading) {
            return abi::OK;
        }
        if encoding
            .as_deref()
            .is_some_and(|name| TextEncoding::open(name).is_none())
        {
            return abi::INVALID;
        }
        self.override_encoding = encoding;
        abi::OK
    }

    pub(super) fn form_encoding(&self) -> TextEncoding {
        self.explicit_encoding()
            .and_then(TextEncoding::open)
            .or_else(|| self.default_encoding.as_deref().and_then(TextEncoding::open_utf16))
            .unwrap_or(TextEncoding::Latin1)
    }

    pub(super) fn multipart_completed(&mut self) {
        if matches!(self.state, State::Complete(Ok(_))) {
            self.state = State::Initial;
            self.view.take();
        }
    }
}

impl Parsed {
    fn read(&mut self, bytes: &[u8], charset: TextEncoding) -> std::result::Result<(), Failure> {
        self.read_pairs(bytes, charset, false)
    }

    pub(in crate::runtime_cli) fn form_values<'a>(
        &'a self,
        name: &str,
        encoded: bool,
    ) -> impl Iterator<Item = &'a String> {
        self.values
            .get_full(name)
            .into_iter()
            .flat_map(move |(index, _, values)| {
                let start = self.form_start.get(index).copied().unwrap_or(0);
                values[start..]
                    .iter()
                    .enumerate()
                    .map(move |(offset, value)| {
                        if encoded
                            && let Some(raw) = self
                                .raw_form
                                .as_ref()
                                .and_then(|map| map.get(&(index, start + offset)))
                        {
                            return raw;
                        }
                        value
                    })
            })
    }

    fn read_pairs(
        &mut self,
        bytes: &[u8],
        charset: TextEncoding,
        preserve: bool,
    ) -> std::result::Result<(), Failure> {
        for pair in bytes
            .split(|&byte| byte == b'&')
            .filter(|pair| !pair.is_empty())
        {
            let (name, value) = pair
                .iter()
                .position(|&byte| byte == b'=')
                .map_or((pair, &[][..]), |end| (&pair[..end], &pair[end + 1..]));
            if name.is_empty() {
                return Err(Failure::Invalid);
            }
            self.count += 1;
            if self.count > MAX_PARAMETERS {
                return Err(Failure::Limit);
            }
            let name = decode_component(name, charset).ok_or(Failure::Invalid)?;
            let decoded = decode_component(value, charset).ok_or(Failure::Invalid)?;
            let entry = self.values.entry(name);
            let index = entry.index();
            let values = entry.or_default();
            if preserve && value.iter().any(|b| matches!(b, b'+' | b'%')) {
                // Escapes are ASCII octets even for a non-UTF-8 form.
                let raw = if value.is_ascii() {
                    String::from_utf8_lossy(value).into_owned()
                } else {
                    charset.decode(value).into_owned()
                };
                self.raw_form
                    .get_or_insert_with(Default::default)
                    .insert((index, values.len()), raw);
            }
            values.push(decoded);
        }
        Ok(())
    }
}

// Standalone REST has already bounded the request body. Share the Servlet
// form parser, including its field count, charset and escape checks.
pub(in crate::runtime_cli) fn urlencoded_form(
    bytes: &[u8],
    charset: TextEncoding,
    preserve: bool,
) -> Option<Parsed> {
    let mut parsed = Parsed::default();
    parsed.read_pairs(bytes, charset, preserve).ok()?;
    Some(parsed)
}

fn decode_component(bytes: &[u8], charset: TextEncoding) -> Option<String> {
    decode_escaped(bytes, charset, true)
}

pub(in crate::runtime_cli) fn decode_path_text(input: &str) -> Option<String> {
    decode_escaped(input.as_bytes(), TextEncoding::Utf8, false)
}

fn decode_escaped(bytes: &[u8], charset: TextEncoding, plus_as_space: bool) -> Option<String> {
    if !bytes.iter().any(|&byte| matches!(byte, b'+' | b'%')) {
        return charset.decode_strict(bytes).map(Cow::into_owned);
    }
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut input = bytes.iter().copied();
    while let Some(byte) = input.next() {
        decoded.push(match byte {
            b'+' if plus_as_space => b' ',
            b'%' => {
                ((char::from(input.next()?).to_digit(16)? << 4)
                    | char::from(input.next()?).to_digit(16)?) as u8
            }
            _ => byte,
        });
    }
    charset.decode_strict(&decoded).map(Cow::into_owned)
}

pub(in crate::runtime_cli) fn decode_query(input: &str) -> Option<String> {
    decode_component(input.as_bytes(), TextEncoding::Utf8)
}

// A null name checks the parse result before the generated servlet binds fields.
pub(super) fn rest_form(
    caller: &mut Caller<'_, Host>,
    token: i64,
    name: Option<&str>,
    encoded: bool,
) -> Result<Option<Vec<u16>>> {
    if !active(caller, token).is_some_and(|exchange| is_form(exchange)) {
        return Ok(None);
    }
    parse_request(caller, token, true)?;
    let Some(exchange) = active(caller, token) else {
        return Ok(None);
    };
    let State::Complete(Ok(parsed)) = &exchange.parameters_state.state else {
        return Ok(None);
    };
    let Some(name) = name else {
        return Ok(Some(Vec::new()));
    };
    let value = parsed.form_values(name, encoded).next();
    Ok(value.map(|v| v.encode_utf16().collect()))
}

fn parse(caller: &mut Caller<'_, Host>, token: i64) -> Result<()> {
    parse_request(caller, token, false)
}

fn parse_request(caller: &mut Caller<'_, Host>, token: i64, rest: bool) -> Result<()> {
    let Some(exchange) = active(caller, token) else {
        return Ok(());
    };
    if !matches!(exchange.parameters_state.state, State::Initial | State::QueryValidated)
        || exchange.multipart.reading()
    {
        return Ok(());
    }
    let mut parsed = Parsed::default();
    let query = exchange.original_query().unwrap_or_default();
    if let Err(failure) = parsed.read(query.as_bytes(), TextEncoding::Utf8) {
        exchange.parameters_state.state = State::Complete(Err(failure));
        return Ok(());
    }
    if multipart::is_multipart(exchange)
        && exchange.multipart.configured()
        && (exchange.multipart.parsed() || exchange.parameters_state.input == Input::Unselected)
    {
        exchange.parameters_state.state = State::Reading;
        if let Err(error) = multipart::parse(caller, token) {
            if let Some(exchange) = active(caller, token) {
                exchange.parameters_state.state = State::Initial;
            }
            return Err(error);
        }
        if let Some(exchange) = active(caller, token) {
            let result = exchange
                .multipart
                .parameters()
                .map_err(|error| match error {
                    multipart::Failure::Unconfigured | multipart::Failure::Invalid => {
                        Failure::Invalid
                    }
                    multipart::Failure::Limit => Failure::Limit,
                    multipart::Failure::Io => Failure::Io,
                    multipart::Failure::Reentrant | multipart::Failure::ReaderSelected => {
                        Failure::Reentrant
                    }
                })
                .and_then(|form| {
                    parsed.count += exchange.multipart.count();
                    if parsed.count > MAX_PARAMETERS {
                        return Err(Failure::Limit);
                    }
                    for (name, value) in form {
                        parsed
                            .values
                            .entry(name.clone())
                            .or_default()
                            .push(value.clone());
                    }
                    Ok(parsed)
                });
            exchange.parameters_state.state = State::Complete(result.map(Arc::new));
        }
        return Ok(());
    }
    let form = is_form(exchange);
    if form {
        parsed
            .form_start
            .extend(parsed.values.values().map(Vec::len));
    }
    if exchange.parameters_state.input != Input::Unselected
        || (!rest && exchange.method != Method::POST)
        || !form
    {
        exchange.parameters_state.state = State::Complete(Ok(Arc::new(parsed)));
        return Ok(());
    }

    let charset = if rest {
        exchange
            .parameters_state
            .explicit_encoding()
            .and_then(TextEncoding::open)
            .unwrap_or(TextEncoding::Utf8)
    } else {
        exchange.parameters_state.form_encoding()
    };
    let too_large = exchange
        .request_headers
        .get(header::CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok()?.parse::<u64>().ok())
        .is_some_and(|length| length > MAX_POST_BYTES as u64);
    // Reading the body can run guest completion callbacks. Mark the state
    // before releasing the exchange borrow so a callback cannot parse it again.
    exchange.parameters_state.state = State::Reading;
    let preserve = rest || caller.data().routing.has_rest_resources;
    let result = if too_large {
        Err(Failure::Limit)
    } else {
        match read_all(caller, token, MAX_POST_BYTES + 1)? {
            Some(bytes) if bytes.len() <= MAX_POST_BYTES as usize => {
                parsed.read_pairs(&bytes, charset, preserve).map(|()| parsed)
            }
            Some(_) => Err(Failure::Limit),
            None => Err(Failure::Io),
        }
    };
    if let Some(exchange) = active(caller, token) {
        exchange.parameters_state.state = State::Complete(result.map(Arc::new));
    }
    Ok(())
}

pub(super) fn reader_encoding(exchange: &Exchange) -> Vec<u16> {
    exchange
        .parameters_state
        .encoding_units()
        .unwrap_or_else(|| {
            let default = if is_form(exchange) {
                "US-ASCII"
            } else {
                "ISO-8859-1"
            };
            default.encode_utf16().collect()
        })
}

fn is_form(exchange: &Exchange) -> bool {
    exchange
        .request_headers
        .get(header::CONTENT_TYPE)
        .is_some_and(|value| {
            let media_type = value
                .as_bytes()
                .split(|&byte| byte == b';')
                .next()
                .unwrap_or_default();
            media_type
                .trim_ascii()
                .eq_ignore_ascii_case(FORM.as_bytes())
        })
}

type Layer = (Arc<ParameterView>, Arc<Parsed>);

fn layers(exchange: &Exchange) -> std::result::Result<Vec<Layer>, Failure> {
    let state = &exchange.parameters_state;
    let base = match &state.state {
        State::Initial | State::QueryValidated | State::Reading => return Err(Failure::Reentrant),
        State::Complete(result) => result.as_ref().map_err(|&failure| failure)?,
    };
    let mut count = base.count;
    let mut layers = Vec::new();
    for view in exchange.parameter_view().ancestors() {
        if view.parent.is_none() {
            layers.push((view.clone(), base.clone()));
            break;
        }
        let Some(query) = view.query.as_deref().filter(|s| !s.is_empty()) else {
            continue;
        };
        let parsed = view
            .parsed
            .get_or_init(|| {
                // A dispatcher receives a Java string, unlike the original HTTP
                // query. Tomcat first encodes that string, then decodes form
                // escapes. Without an explicit charset those defaults differ.
                let encoding = state.form_encoding();
                let bytes = encoding.encode_strict(query).ok_or(Failure::Invalid)?;
                let charset =
                    if state.explicit_encoding().is_some() || state.default_encoding.is_some() {
                        encoding
                    } else {
                        TextEncoding::Utf8
                    };
                let mut parsed = Parsed::default();
                parsed.read(&bytes, charset)?;
                Ok(Arc::new(parsed))
            })
            .as_ref()
            .map_err(|&failure| failure)?;
        count += parsed.count;
        if count > MAX_PARAMETERS {
            return Err(Failure::Limit);
        }
        layers.push((view.clone(), parsed.clone()));
    }
    layers.reverse();
    Ok(layers)
}

pub(super) fn link(linker: &mut Linker<Host>) -> Result<()> {
    for (import, response) in [
        (Import::ServletSetContextRequestEncoding, false),
        (Import::ServletSetContextResponseEncoding, true),
    ] {
        linker.func_wrap(
            MODULE,
            import.name(),
            move |mut caller: Caller<'_, Host>, encoding: Option<GuestArray>| -> Result<i32> {
                if !caller.data().starting {
                    return Ok(1);
                }
                let encoding = guest_units(&mut caller, encoding)?;
                let defaults = &mut caller.data_mut().default_encodings;
                if response {
                    defaults.response = encoding;
                } else {
                    defaults.request = encoding;
                }
                Ok(0)
            },
        )?;
    }
    linker.func_wrap(
        MODULE,
        Import::ServletSetRequestEncoding.name(),
        |mut caller: Caller<'_, Host>, token: i64, encoding: Option<GuestArray>| {
            let encoding = encoding
                .map(|chars| string(&mut caller, &chars))
                .transpose()?;
            Ok(active(&mut caller, token).map_or(abi::OK, |exchange| {
                if exchange.multipart.started() {
                    abi::OK
                } else {
                    exchange.parameters_state.set_encoding(encoding)
                }
            }))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ServletParameterMap.name(),
        |mut caller: Caller<'_, Host>,
         token: i64,
         map: Option<Rooted<EqRef>>|
         -> Result<Option<Rooted<EqRef>>> {
            let Some(exchange) = active(&mut caller, token) else {
                return Ok(map);
            };
            let view = exchange.parameter_view().clone();
            if let Some(map) = map {
                let _ = view.map.set(map.to_owned_rooted(&mut caller)?);
            }
            Ok(view.map.get().map(|map| map.to_rooted(&mut caller)))
        },
    )?;
    linker.func_wrap(MODULE, Import::ServletParameterFirst.name(), first)?;
    linker.func_wrap(MODULE, Import::ServletParameters.name(), parameters)?;
    Ok(())
}

pub(super) fn guest_units(
    caller: &mut Caller<'_, Host>,
    array: Option<GuestArray>,
) -> Result<Option<Vec<u16>>> {
    array
        .map(|array| crate::runtime_cli::archive::http::units(caller, &array))
        .transpose()
}

/// CDI and HttpServletRequest must consume the same form data, with identical
/// query precedence and dispatch layering. Do not read the request body twice.
pub(super) fn conversation_id(caller: &mut Caller<'_, Host>, token: i64) -> Result<Option<String>> {
    parse(caller, token)?;
    let Some(exchange) = active(caller, token) else {
        return Ok(None);
    };
    let Ok(layers) = layers(exchange) else {
        // Servlet parameter access still reports the stored parse failure.
        return Ok(None);
    };
    let first = |name: &str| {
        layers
            .iter()
            .rev()
            .find_map(|(_, parsed)| parsed.values.get(name)?.first())
    };
    if first("conversationPropagation").is_some_and(|value| value == "none") {
        return Ok(None);
    }
    Ok(first("cid").cloned())
}

pub(super) fn query_values<'a>(
    exchange: &'a Exchange,
    name: &'a str,
) -> impl Iterator<Item = &'a str> {
    exchange.parameters().flat_map(move |query| query_pairs(query, name))
}

pub(in crate::runtime_cli) fn query_pairs<'a>(query: &'a str, name: &'a str) -> impl Iterator<Item = &'a str> {
    query.split('&')
        .map(|pair| pair.split_once('=').unwrap_or((pair, "")))
        .filter_map(move |(key, value)| {
            (decode_query(key).as_deref() == Some(name)).then_some(value)
        })
}

// Reuse the selected route's captures. Canonicalization has already validated
// the path. Retain the original spelling of escapes, including hex case.
pub(in crate::runtime_cli) fn encoded_tail(path: &str, prefix: &str) -> String {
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

// Percent escapes each represent one byte in the decoded UTF-8 path.
// Never split a multibyte character or normalize the escape spelling.
pub(in crate::runtime_cli) fn encoded_span(raw: &str, before: usize, size: usize) -> Option<&str> {
    let mut offset = 0;
    let mut advance = |count: usize| -> Option<usize> {
        for _ in 0..count {
            offset += if *raw.as_bytes().get(offset)? == b'%' {
                3
            } else {
                1
            };
        }
        Some(offset)
    };
    let from = advance(before)?;
    let to = advance(size)?;
    raw.get(from..to)
}

pub(super) fn encoded_path(exchange: &Exchange, start: i32, end: i32) -> Option<String> {
    let path = exchange.request_path();
    let raw = encoded_tail(path.relative_uri(), &path.servlet_path);
    let start = usize::try_from(start).ok()?;
    if end == -1 {
        return raw.split('/').nth(start).map(str::to_owned);
    }
    let end = usize::try_from(end).ok()?;
    let decoded = path.path_info.as_deref()?;
    encoded_group(&raw, decoded, start, end).map(str::to_owned)
}

fn encoded_group<'a>(raw: &'a str, decoded: &str, start: usize, end: usize) -> Option<&'a str> {
    let mut units = 0;
    let mut from = None;
    // java.util.regex.Matcher supplies UTF-16 indices, including the leading slash.
    for (offset, ch) in decoded
        .char_indices()
        .chain(std::iter::once((decoded.len(), '\0')))
    {
        if units == start {
            from = Some(offset);
        }
        if units == end {
            let from = from?;
            return encoded_span(raw, from, offset - from);
        }
        units += ch.len_utf16();
    }
    None
}

// Split before decoding. Escaped semicolons and equals signs are data,
// and a literal plus in a path segment is not a form-encoded space.
pub(super) fn matrix_values<'a>(
    exchange: &'a Exchange,
    name: &'a str,
    encoded: bool,
) -> impl Iterator<Item = Cow<'a, str>> {
    matrix_pairs(exchange.request_path().relative_uri(), name, encoded)
}

pub(in crate::runtime_cli) fn matrix_pairs<'a>(
    path: &'a str, name: &'a str, encoded: bool,
) -> impl Iterator<Item = Cow<'a, str>> {
    use crate::runtime_cli::servlet_path::decode_segment;
    path.rsplit('/')
        .next()
        .unwrap_or_default()
        .split(';')
        .skip(1)
        .filter_map(move |pair| {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            if decode_segment(key).ok()? != name {
                return None;
            }
            if encoded {
                Some(Cow::Borrowed(value))
            } else {
                decode_segment(value).ok()
            }
        })
}

pub(in crate::runtime_cli) fn header_values<'a>(
    headers: &'a hyper::HeaderMap, name: &'a str,
) -> impl Iterator<Item = String> + 'a {
    headers.get_all(name).into_iter().map(|value| value.as_bytes().iter().copied().map(char::from).collect())
}

pub(in crate::runtime_cli) fn cookie_values<'a>(
    headers: &'a hyper::HeaderMap, name: &'a str,
) -> impl Iterator<Item = String> + 'a {
    super::cookies::request_pairs(headers)
        .filter(move |(key, _)| *key == name)
        .map(|(_, value)| super::cookies::unquote(value).iter().copied().map(char::from).collect())
}

// REST keeps query and entity values separate, even if a servlet
// filter has already populated the combined parameter map.
fn rest_values(exchange: &Exchange, mode: i32, name: &str) -> Vec<String> {
    match mode {
        abi::REST_QUERY_VALUES => query_values(exchange, name)
            .filter_map(decode_query)
            .collect(),
        abi::REST_ENCODED_QUERY_VALUES => query_values(exchange, name).map(str::to_owned).collect(),
        abi::REST_MATRIX_VALUES | abi::REST_ENCODED_MATRIX_VALUES => {
            matrix_values(exchange, name, mode == abi::REST_ENCODED_MATRIX_VALUES)
                .map(Cow::into_owned)
                .collect()
        }
        abi::REST_FORM_VALUES | abi::REST_ENCODED_FORM_VALUES => {
            let State::Complete(Ok(parsed)) = &exchange.parameters_state.state else {
                return vec![];
            };
            parsed
                .form_values(name, mode == abi::REST_ENCODED_FORM_VALUES)
                .cloned()
                .collect()
        }
        abi::REST_HEADER_VALUES => header_values(&exchange.request_headers, name).collect(),
        abi::REST_COOKIE_VALUES => cookie_values(&exchange.request_headers, name).collect(),
        _ => unreachable!(),
    }
}

// A dispatch wrapper can expose a modified parameter map. Only the
// original view can read the parsed values directly.
// Plain queries are already UTF-8. Check the entire input even after a
// match, since a malformed later pair invalidates the whole request. Any
// escaping or invalid syntax delegates to the regular parser with its
// existing error precedence and limits.
fn plain_first<'a>(query: &'a str, name: Option<&str>) -> Option<Option<&'a str>> {
    match memchr::memchr3(b'%', b'+', b'&', query.as_bytes()) {
        None if query.is_empty() => return Some(None),
        None => {
            let (key, value) = query.split_once('=').unwrap_or((query, ""));
            return (!key.is_empty()).then_some((Some(key) == name).then_some(value));
        }
        Some(i) if query.as_bytes()[i] == b'&' => {
            if memchr::memchr2(b'%', b'+', &query.as_bytes()[i + 1..]).is_some() {
                return None;
            }
        }
        Some(_) => return None,
    }
    let mut first = None;
    for (i, pair) in query.split('&').filter(|pair| !pair.is_empty()).enumerate() {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        if key.is_empty() || i >= MAX_PARAMETERS {
            return None;
        }
        if first.is_none() && Some(key) == name {
            first = Some(value);
        }
    }
    Some(first)
}

// Most parameter names are short ASCII strings. Keep them on the stack
// until the lookup completes. Decode other names with the same replacement
// semantics as the general guest string conversion.
fn parameter_name<'a>(
    caller: &mut Caller<'_, Host>,
    name: GuestArray,
    scratch: &'a mut [u8],
) -> Result<Cow<'a, str>> {
    let len = name.len(&*caller)? as usize;
    name.with_i16_range(caller, 0, len, move |units| {
        if len <= scratch.len()
            && encoding_rs::mem::copy_basic_latin_to_ascii(units, scratch) == len
        {
            Cow::Borrowed(std::str::from_utf8(&scratch[..len]).expect("ASCII parameter name"))
        } else {
            Cow::Owned(String::from_utf16_lossy(units))
        }
    })
}

fn first(
    mut caller: Caller<'_, Host>,
    token: i64,
    name: Option<GuestArray>,
    chars: GuestArray,
) -> Result<(i32, Option<GuestArray>)> {
    if let Some(exchange) = active(&mut caller, token)
        && exchange.has_parameter_overlay()
    {
        return Ok((abi::USE_MAP, None));
    }
    let mut scratch = [0; 64];
    let mut key = [0u8; 64];
    let name = name.map(|name| parameter_name(&mut caller, name, &mut key)).transpose()?;
    if let Some(exchange) = active(&mut caller, token)
        && matches!(exchange.parameters_state.state, State::Initial)
        && !exchange.request_headers.contains_key(header::CONTENT_TYPE)
        && !exchange.multipart.reading()
        && let Some(value) = plain_first(exchange.original_query().unwrap_or_default(), name.as_deref())
    {
        let value = value.map(|text| utf16_text(text, &mut scratch));
        exchange.parameters_state.state = State::QueryValidated;
        let result = value
            .map(|units| char_array_from_slice(&mut caller, &chars, &units))
            .transpose()?;
        return Ok((abi::OK, result));
    }
    parse(&mut caller, token)?;
    let Some(exchange) = active(&mut caller, token) else {
        return Ok((abi::OK, None));
    };
    let parsed = match &exchange.parameters_state.state {
        State::Complete(Ok(parsed)) => parsed,
        State::Complete(Err(failure)) => return Ok((failure.status(), None)),
        _ => return Ok((Failure::Reentrant.status(), None)),
    };
    let value = name.as_deref().and_then(|key| parsed.values.get(key))
        .and_then(|values| values.first())
        .map(|text| utf16_text(text, &mut scratch));
    let result = value
        .map(|units| char_array_from_slice(&mut caller, &chars, &units))
        .transpose()?;
    Ok((abi::OK, result))
}

fn parameters(
    mut caller: Caller<'_, Host>,
    token: i64,
    mode: i32,
    name: Option<GuestArray>,
    pairs: GuestArray,
    values: GuestArray,
    text: Rooted<StructRef>,
    chars: GuestArray,
) -> Result<(i32, Option<Rooted<EqRef>>)> {
    if mode & abi::DISPATCH_AWARE != 0
        && let Some(exchange) = active(&mut caller, token)
        && exchange.has_parameter_overlay()
    {
        return Ok((abi::USE_MAP, None));
    }
    let mode = mode & !abi::DISPATCH_AWARE;
    let name = name.map(|chars| string(&mut caller, &chars)).transpose()?;
    let layers;
    let selection = if abi::is_rest_values(mode) {
        // Generated REST servlets check form parsing before binding. Query,
        // header and cookie reads must never consume a pending request body.
        layers = Vec::new();
        let values = active(&mut caller, token)
            .zip(name.as_deref())
            .map(|(exchange, name)| rest_values(exchange, mode, name))
            .unwrap_or_default();
        Selection::List(Some(values))
    } else {
        parse(&mut caller, token)?;
        layers = match active(&mut caller, token)
            .map(|exchange| self::layers(exchange))
            .transpose()
        {
            Ok(Some(layers)) => layers,
            Ok(None) => Vec::new(),
            Err(failure) => return Ok((failure.status(), None)),
        };
        let named = || {
            layers
                .iter()
                .rev()
                .filter_map(|(_, parsed)| parsed.values.get(name.as_ref()?))
        };
        match mode {
            abi::FIRST => Selection::First(named().find_map(|values| values.first()).cloned()),
            abi::VALUES => {
                let values: Vec<_> = named().flatten().cloned().collect();
                Selection::List((!values.is_empty()).then_some(values))
            }
            abi::NAMES => {
                let names: IndexSet<_> = layers
                    .iter()
                    .flat_map(|(_, parsed)| parsed.values.keys())
                    .collect();
                Selection::List(Some(names.into_iter().cloned().collect()))
            }
            abi::MAP => Selection::Map,
            _ => wasmtime::bail!("unknown Servlet parameter operation {mode}"),
        }
    };
    let values_to_return = match selection {
        Selection::First(None) | Selection::List(None) => return Ok((abi::OK, None)),
        Selection::First(Some(value)) => {
            let ty = text.ty(&caller)?;
            let allocator = PayloadAllocator::new(&mut caller, ty);
            let result = text_value(&mut caller, &allocator, &chars, &value)?;
            return Ok((abi::OK, Some(result.to_eqref())));
        }
        Selection::List(values) => values,
        Selection::Map => None,
    };
    let text_type = text.ty(&caller)?;
    let values_type = values.ty(&caller)?;
    let allocator = PayloadAllocator::new(&mut caller, text_type);
    let string_array = ArrayRefPre::new(&mut caller, values_type);
    let result = if let Some(values) = values_to_return {
        text_values(&mut caller, &allocator, &string_array, &chars, &values)?.to_eqref()
    } else {
        map_pairs(
            &mut caller,
            &layers,
            &allocator,
            &string_array,
            &chars,
            &pairs,
        )?
        .to_eqref()
    };
    Ok((abi::OK, Some(result)))
}

enum Selection {
    First(Option<String>),
    List(Option<Vec<String>>),
    Map,
}

// A dispatch shallow-copies its parent's map. For a repeated key, prepend
// the new values to the current Java array, including any application edits.
fn map_pairs(
    caller: &mut Caller<'_, Host>,
    layers: &[Layer],
    allocator: &PayloadAllocator,
    strings: &ArrayRefPre,
    chars: &GuestArray,
    template: &GuestArray,
) -> Result<GuestArray> {
    let ty = template.ty(&*caller)?;
    let pairs = ArrayRefPre::new(&mut *caller, ty);
    let mut entries: Vec<Val> = Vec::new();
    let mut positions: IndexMap<&String, usize> = IndexMap::new();
    for (view, parsed) in layers {
        let array = if let Some(root) = view.pairs.get() {
            root.to_rooted(&mut *caller)
        } else {
            let mut additions = Vec::with_capacity(parsed.values.len() * 2);
            for (name, values) in &parsed.values {
                let (key, array) = if let Some(&pos) = positions.get(name) {
                    let mut data = Vec::with_capacity(values.len());
                    for value in values {
                        data.push(Val::AnyRef(Some(
                            text_value(caller, allocator, chars, value)?.into(),
                        )));
                    }
                    let old: &Val = &entries[pos + 1];
                    let previous = old
                        .unwrap_anyref()
                        .expect("parameter array")
                        .unwrap_rooted_array(&mut *caller)?;
                    data.extend(crate::runtime_cli::archive::object::rooted_elems(
                        &previous,
                        &mut *caller,
                    )?);
                    (
                        entries[pos].clone(),
                        ArrayRef::new_fixed(&mut *caller, strings, &data)?,
                    )
                } else {
                    let key = text_value(caller, allocator, chars, name)?;
                    (
                        Val::AnyRef(Some(key.into())),
                        text_values(caller, allocator, strings, chars, values)?,
                    )
                };
                additions.extend([key, Val::AnyRef(Some(array.into()))]);
            }
            let array = ArrayRef::new_fixed(&mut *caller, &pairs, &additions)?;
            let _ = view.pairs.set(array.to_owned_rooted(&mut *caller)?);
            array
        };
        if layers.len() == 1 {
            return Ok(array);
        }
        let mut fields =
            crate::runtime_cli::archive::object::rooted_elems(&array, &mut *caller)?.into_iter();
        for name in parsed.values.keys() {
            let key = fields.next().expect("cached parameter key");
            let array = fields.next().expect("cached parameter values");
            let position = *positions.entry(name).or_insert(entries.len());
            if position == entries.len() {
                entries.extend([key, array]);
            } else {
                entries[position + 1] = array;
            }
        }
    }
    ArrayRef::new_fixed(caller, &pairs, &entries)
}

pub(super) fn text_value(
    caller: &mut Caller<'_, Host>,
    allocator: &PayloadAllocator,
    chars: &GuestArray,
    text: &str,
) -> Result<Rooted<StructRef>> {
    let mut scratch = [0; 64];
    let chars = char_array_from_slice(caller, chars, &utf16_text(text, &mut scratch))?;
    PayloadAllocator::allocate(caller, allocator, &[Val::AnyRef(Some(chars.into()))])
}

pub(super) fn text_values(
    caller: &mut Caller<'_, Host>,
    allocator: &PayloadAllocator,
    array: &ArrayRefPre,
    chars: &GuestArray,
    values: &[String],
) -> Result<GuestArray> {
    let entries = values
        .iter()
        .map(|value| {
            text_value(caller, allocator, chars, value).map(|text| Val::AnyRef(Some(text.into())))
        })
        .collect::<Result<Vec<_>>>()?;
    ArrayRef::new_fixed(caller, array, &entries)
}

pub(super) fn request_encoding(headers: &hyper::HeaderMap) -> Option<String> {
    let content_type = headers.get(header::CONTENT_TYPE)?;
    let value = content_type
        .to_str()
        .map(Cow::Borrowed)
        .unwrap_or_else(|_| {
            Cow::Owned(
                content_type
                    .as_bytes()
                    .iter()
                    .copied()
                    .map(char::from)
                    .collect(),
            )
        });
    charset_parameter(&value).map(str::to_owned)
}

#[test]
fn plain_lookup_validates_all_fields_before_returning() {
    assert_eq!(plain_first("", Some("")), Some(None));
    assert_eq!(plain_first("=bad", Some("")), None);
    assert_eq!(plain_first("x", Some("x")), Some(Some("")));
    assert_eq!(plain_first("x=a=b", Some("x")), Some(Some("a=b")));
    assert_eq!(plain_first("日本=語", Some("日本")), Some(Some("語")));
    assert_eq!(plain_first("x=a&y=+", Some("x")), None);
    assert_eq!(plain_first("&&x=a=b&x=c", Some("x")), Some(Some("a=b")));
    assert_eq!(plain_first("q&x", Some("x")), Some(Some("")));
    assert_eq!(plain_first("x=y", Some("absent")), Some(None));
    for query in ["x=ok&=bad", "x=ok&y=%", "x=a+b", "x=%20"] {
        assert_eq!(plain_first(query, Some("x")), None);
    }
    let mut query = "x=1&".repeat(MAX_PARAMETERS);
    assert_eq!(plain_first(&query, Some("x")), Some(Some("1")));
    query.push_str("y=2");
    assert_eq!(plain_first(&query, Some("x")), None);
}

#[test]
fn parameter_view_is_lazy_and_replaced_after_multipart() {
    let mut parameters = RequestParameters::new(None, None);
    assert!(parameters.view.get().is_none());
    let retained = parameters.view().clone();
    assert!(Arc::ptr_eq(&retained, parameters.view()));
    parameters.state = State::Complete(Ok(Arc::default()));
    parameters.multipart_completed();
    assert!(parameters.view.get().is_none());
    assert!(!Arc::ptr_eq(&retained, parameters.view()));
}

#[test]
fn rest_form_preserves_only_escaped_body_values() {
    let mut parsed = Parsed::default();
    assert!(
        parsed
            .read(b"s=query+value&x=1", TextEncoding::Utf8)
            .is_ok()
    );
    parsed
        .form_start
        .extend(parsed.values.values().map(Vec::len));
    assert!(
        parsed
            .read_pairs(b"%73=a%2bb+x&s=z&y=3&s=%26%3D", TextEncoding::Utf8, true)
            .is_ok()
    );
    assert_eq!(parsed.raw_form.as_ref().unwrap().len(), 2);
    let strings = |name: &str, encoded| {
        parsed
            .form_values(name, encoded)
            .cloned()
            .collect::<Vec<_>>()
    };
    assert_eq!(strings("s", false), ["a+b x", "z", "&="]);
    assert_eq!(strings("s", true), ["a%2bb+x", "z", "%26%3D"]);
    assert!(strings("x", true).is_empty());
    assert_eq!(strings("y", true), ["3"]);
    assert!(
        urlencoded_form(b"s=a%20b", TextEncoding::Utf8, false)
            .unwrap()
            .raw_form
            .is_none()
    );
    assert!(urlencoded_form(b"s=%XY", TextEncoding::Utf8, true).is_none());
}

#[test]
fn rest_group_uses_utf16_offsets_and_keeps_the_original_escape_case() {
    let raw = encoded_tail("/app;v=1/x/../%F0%9F%98%80-%e7%8c%AB%2B;extra=1", "/app");
    let decoded = "/😀-猫+";
    assert_eq!(encoded_group(&raw, decoded, 4, 6), Some("%e7%8c%AB%2B"));
    assert_eq!(encoded_group(&raw, decoded, 6, 6), Some(""));
    assert_eq!(encoded_group(&raw, decoded, 2, 4), None);
    assert_eq!(encoded_group(&raw, decoded, 4, 7), None);
}
