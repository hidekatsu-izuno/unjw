//! Request-owned multipart parts and their WasmGC handles.

pub(in crate::runtime_cli) mod form;
mod registration;

pub(super) use registration::RegisteredConfig;

use std::io::{self, Read, Seek};

use hyper::header;
use unjw::wasm::archive_runtime::{
    Import, MODULE, MultipartConfig, SERVLET_TEMP_MOUNT, servlet_multipart as abi,
};
use wasmtime::{
    ArrayRef, ArrayRefPre, Caller, EqRef, Linker, OwnedRooted, Result, Rooted, StructRef, Val,
};

use super::parameters::{text_value, text_values};
use super::{Exchange, GuestArray, Host, active, read_chunk, string};
use crate::runtime_cli::{
    archive::{filesystem, object::PayloadAllocator},
    http_io::GuestBytes,
};

const COPY_SIZE: usize = 32 * 1024;
pub(super) const MEDIA_TYPE: &str = "multipart/form-data";

#[derive(Default)]
pub(super) struct Multipart {
    config: Option<MultipartConfig>,
    registered: Option<RegisteredConfig>,
    state: State,
}

#[derive(Default)]
enum State {
    #[default]
    Initial,
    Reading,
    Parsed(std::result::Result<Parts, Failure>),
}

struct Parts {
    parts: Vec<Part>,
    parameters: Vec<(String, String)>,
}

struct Part {
    field: form::Field,
    readers: usize,
    detached: bool,
    size: u64,
    object: Option<OwnedRooted<StructRef>>,
}

impl Part {
    // A successful write moves a disk-backed part out of temporary storage.
    // Existing input streams keep reading the anonymous file until closed.
    // An in-memory part has no temporary file to remove.
    fn detach_file(&mut self) {
        if matches!(self.field.content, form::Content::File(..)) {
            self.detached = true;
            if self.readers == 0 {
                self.field.content = form::Content::Deleted;
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Failure {
    Unconfigured,
    Invalid,
    Limit,
    Io,
    Reentrant,
    ReaderSelected,
}

impl Failure {
    fn status(self) -> i32 {
        match self {
            Self::Unconfigured => abi::UNCONFIGURED,
            Self::Invalid => abi::INVALID,
            Self::Limit => abi::LIMIT,
            Self::Io => abi::IO,
            Self::Reentrant | Self::ReaderSelected => abi::REENTRANT,
        }
    }
}

impl From<io::Error> for Failure {
    fn from(_: io::Error) -> Self {
        Self::Io
    }
}

impl Multipart {
    pub fn new(config: Option<MultipartConfig>, registered: Option<RegisteredConfig>) -> Self {
        Self {
            config,
            registered,
            state: State::Initial,
        }
    }

    pub fn configured(&self) -> bool {
        self.config.is_some() || self.registered.is_some()
    }

    pub fn started(&self) -> bool {
        !matches!(self.state, State::Initial)
    }

    pub fn reading(&self) -> bool {
        matches!(self.state, State::Reading)
    }

    pub fn parsed(&self) -> bool {
        matches!(self.state, State::Parsed(Ok(_)))
    }

    pub fn parameters(&self) -> std::result::Result<&[(String, String)], Failure> {
        self.parts().map(|parts| parts.parameters.as_slice())
    }

    pub fn count(&self) -> usize {
        self.parts().map_or(0, |parts| parts.parts.len())
    }

    fn parts(&self) -> std::result::Result<&Parts, Failure> {
        match &self.state {
            State::Reading => Err(Failure::Reentrant),
            State::Parsed(result) => result.as_ref().map_err(|&error| error),
            State::Initial => Err(Failure::Unconfigured),
        }
    }

    fn part(&mut self, index: i32) -> Option<&mut Part> {
        let State::Parsed(Ok(received)) = &mut self.state else {
            return None;
        };
        received.parts.get_mut(index as usize)
    }
}

pub(super) fn is_multipart(exchange: &Exchange) -> bool {
    exchange
        .request_headers
        .get(header::CONTENT_TYPE)
        .is_some_and(|value| {
            value
                .as_bytes()
                .split(|byte| *byte == b';')
                .next()
                .unwrap_or_default()
                .trim_ascii()
                .eq_ignore_ascii_case(MEDIA_TYPE.as_bytes())
        })
}

pub(super) fn parse(caller: &mut Caller<'_, Host>, token: i64) -> Result<()> {
    let Some(exchange) = active(caller, token) else {
        return Ok(());
    };
    if exchange.multipart.started() || !exchange.multipart.configured() {
        return Ok(());
    }
    let registered = exchange.multipart.registered.take();
    exchange.multipart.state = State::Reading;
    if let Some(registered) = registered {
        let config = registered.resolve(caller);
        let Some(exchange) = active(caller, token) else {
            return Ok(());
        };
        match config {
            Ok(config) => exchange.multipart.config = Some(config),
            Err(error) => {
                exchange.multipart.registered = Some(registered);
                exchange.multipart.state = State::Initial;
                return Err(error);
            }
        }
    }
    let Some(exchange) = active(caller, token) else {
        return Ok(());
    };
    // Resolve once per request, after dynamic registration callbacks. Both
    // threshold spills and Part.write must use this same guest directory.
    let config = exchange.multipart.config.as_mut().unwrap();
    if config.location.is_empty() {
        config.location = SERVLET_TEMP_MOUNT.to_owned();
    } else if !config.location.starts_with('/') {
        config.location = format!("{SERVLET_TEMP_MOUNT}/{}", config.location);
    }
    let config = config.clone();
    let charset = exchange.parameters_state.form_encoding();
    let multipart = is_multipart(exchange);
    let headers = &exchange.request_headers;
    let too_large = config.max_request_size >= 0
        && headers
            .get(header::CONTENT_LENGTH)
            .and_then(|value| value.to_str().ok()?.parse::<u64>().ok())
            .is_some_and(|length| length > config.max_request_size as u64);
    let boundary = (|| {
        let value = headers.get(header::CONTENT_TYPE)?.to_str().ok()?;
        let (_, params) = form::media_parameters(value).ok()?;
        params.into_iter().find_map(|(key, value)| {
            (key.eq_ignore_ascii_case("boundary") && form::valid_boundary(&value)).then_some(value)
        })
    })();
    let directory = filesystem::TemporaryDirectory::open(&caller.data().archive, &config.location);
    let prepared = directory.map_err(Failure::from).and_then(|directory| {
        if !multipart {
            return Err(Failure::Invalid);
        }
        if too_large {
            return Err(Failure::Limit);
        }
        let exchange = active(caller, token).ok_or(Failure::Io)?;
        if !exchange.parameters_state.select_multipart() {
            return Err(Failure::ReaderSelected);
        }
        Ok((directory, boundary.ok_or(Failure::Io)?))
    });
    let result = match prepared {
        Err(error) => Err(error),
        Ok((directory, boundary)) => {
            let mut trap = None;
            let spill = || directory.create_file();
            let data = form::read(boundary.as_bytes(), &config, spill, || {
                match read_chunk(caller, token, COPY_SIZE) {
                    Ok(Ok(chunk)) => Ok(chunk),
                    Ok(Err(_)) => Err(Failure::Io),
                    Err(error) => {
                        trap = Some(error);
                        Err(Failure::Io)
                    }
                }
            });
            if let Some(error) = trap {
                return Err(error);
            }
            data.and_then(|data| {
                let mut parameters = Vec::new();
                let mut parts = Vec::with_capacity(data.len());
                let mut form_size = 0;
                for mut field in data {
                    let size = field.content.len();
                    if field.filename.is_none() {
                        form_size += size + field.name.len() as u64 + 2;
                        if form_size > super::parameters::MAX_POST_BYTES as u64 {
                            return Err(Failure::Limit);
                        }
                        let value = match &mut field.content {
                            form::Content::Memory(bytes) => charset.decode(bytes).into_owned(),
                            form::Content::File(file, _) => {
                                let mut bytes = vec![0; size as usize];
                                file.rewind()?;
                                file.read_exact(&mut bytes)?;
                                charset.decode(&bytes).into_owned()
                            }
                            form::Content::Deleted => unreachable!("new multipart content"),
                        };
                        parameters.push((field.name.clone(), value));
                    }
                    parts.push(Part {
                        field,
                        readers: 0,
                        detached: false,
                        size,
                        object: None,
                    });
                }
                Ok(Parts { parts, parameters })
            })
        }
    };
    if let Some(exchange) = active(caller, token) {
        if result.is_ok() {
            exchange.parameters_state.multipart_completed();
        }
        exchange.multipart.state = State::Parsed(result);
    }
    Ok(())
}

pub(super) fn link(linker: &mut Linker<Host>) -> Result<()> {
    registration::link(linker)?;
    linker.func_wrap(MODULE, Import::ServletGetParts.name(), get_parts)?;
    linker.func_wrap(MODULE, Import::ServletPartText.name(), text)?;
    linker.func_wrap(MODULE, Import::ServletPartAction.name(), action)?;
    linker.func_wrap(MODULE, Import::ServletPartRead.name(), read)?;
    Ok(())
}

fn get_parts(
    mut caller: Caller<'_, Host>,
    token: i64,
    one: i32,
    name: Option<GuestArray>,
    template: Rooted<StructRef>,
    array: GuestArray,
) -> Result<(i32, Option<Rooted<EqRef>>)> {
    parse(&mut caller, token)?;
    let name = name.map(|name| string(&mut caller, &name)).transpose()?;
    let Some(exchange) = active(&mut caller, token) else {
        return Ok((abi::IO, None));
    };
    let parts = match exchange.multipart.parts() {
        Ok(parts) => parts,
        Err(error) => return Ok((error.status(), None)),
    };
    if one != 0 {
        let index =
            name.and_then(|name| parts.parts.iter().position(|part| part.field.name == name));
        return Ok((
            abi::OK,
            index
                .map(|index| part_object(&mut caller, token, index as i32, &template))
                .transpose()?
                .map(|part| part.to_eqref()),
        ));
    }
    let length = parts.parts.len();
    let mut items = Vec::with_capacity(length);
    for index in 0..length {
        let part = part_object(&mut caller, token, index as i32, &template)?;
        items.push(Val::AnyRef(Some(part.into())));
    }
    let ty = array.ty(&caller)?;
    let template = ArrayRefPre::new(&mut caller, ty);
    let result = ArrayRef::new_fixed(&mut caller, &template, &items)?;
    Ok((abi::OK, Some(result.to_eqref())))
}

fn part_object(
    caller: &mut Caller<'_, Host>,
    token: i64,
    index: i32,
    template: &Rooted<StructRef>,
) -> Result<Rooted<StructRef>> {
    let part = active(caller, token)
        .and_then(|exchange| exchange.multipart.part(index))
        .expect("parsed request part");
    if let Some(existing) = part.object.clone() {
        return Ok(existing.to_rooted(caller));
    }
    let ty = template.ty(&*caller)?;
    let allocator = PayloadAllocator::new(&mut *caller, ty);
    let result = PayloadAllocator::allocate(
        &mut *caller,
        &allocator,
        &[Val::I64(token), Val::I32(index)],
    )?;
    let rooted = result.to_owned_rooted(&mut *caller)?;
    active(caller, token)
        .and_then(|exchange| exchange.multipart.part(index))
        .expect("parsed request part")
        .object = Some(rooted);
    Ok(result)
}

fn text(
    mut caller: Caller<'_, Host>,
    token: i64,
    index: i32,
    op: i32,
    name: Option<GuestArray>,
    template: Rooted<StructRef>,
    chars: GuestArray,
    array: GuestArray,
) -> Result<Option<Rooted<EqRef>>> {
    let name = name.map(|name| string(&mut caller, &name)).transpose()?;
    let field = active(&mut caller, token)
        .and_then(|exchange| exchange.multipart.part(index))
        .map(|part| &part.field);
    let list = matches!(op, abi::HEADERS | abi::HEADER_NAMES);
    let values = field.map_or_else(Vec::new, |field| {
        let header = if op == abi::CONTENT_TYPE {
            Some("content-type".to_owned())
        } else {
            name.map(|name| name.to_ascii_lowercase())
        }
        .and_then(|name| field.headers.get(&name));
        match op {
            abi::NAME => vec![field.name.clone()],
            abi::FILENAME => field.filename.iter().cloned().collect(),
            abi::CONTENT_TYPE | abi::HEADER => header
                .and_then(|values| values.first())
                .into_iter()
                .cloned()
                .collect(),
            abi::HEADERS => header.cloned().unwrap_or_default(),
            abi::HEADER_NAMES => field.headers.keys().cloned().collect(),
            _ => Vec::new(),
        }
    });
    let ty = template.ty(&caller)?;
    let strings = PayloadAllocator::new(&mut caller, ty);
    if !list {
        return values
            .first()
            .map(|value| {
                text_value(&mut caller, &strings, &chars, value).map(|text| text.to_eqref())
            })
            .transpose();
    }
    let ty = array.ty(&caller)?;
    let array = ArrayRefPre::new(&mut caller, ty);
    Ok(Some(
        text_values(&mut caller, &strings, &array, &chars, &values)?.to_eqref(),
    ))
}

fn action(
    mut caller: Caller<'_, Host>,
    token: i64,
    index: i32,
    op: i32,
    path: Option<GuestArray>,
) -> Result<i64> {
    let path = path.map(|path| string(&mut caller, &path)).transpose()?;
    let host = caller.data_mut();
    let Some(exchange) = host
        .exchange
        .as_mut()
        .filter(|request| request.token == token)
    else {
        return Ok(-1);
    };
    let path = path.and_then(|path| {
        if path.is_empty() || path.starts_with('/') {
            return Some(path);
        }
        let location = &exchange.multipart.config.as_ref()?.location;
        Some(format!("{}/{path}", location.trim_end_matches('/')))
    });
    let Some(part) = exchange.multipart.part(index) else {
        return Ok(-1);
    };
    let status = match op {
        abi::SIZE => i64::try_from(part.size).unwrap_or(i64::MAX),
        abi::OPEN | abi::WRITE if part.detached => -1,
        abi::OPEN => {
            if matches!(part.field.content, form::Content::File(..)) {
                part.readers += 1;
            }
            0
        }
        abi::CLOSE if matches!(part.field.content, form::Content::Memory(_)) => 1,
        abi::CLOSE => {
            part.readers = part.readers.saturating_sub(1);
            if part.detached {
                part.detach_file();
            }
            0
        }
        abi::DELETE => {
            part.detach_file();
            0
        }
        abi::WRITE => {
            let Some(path) = path.filter(|path| !path.is_empty()) else {
                return Ok(-1);
            };
            let output = match &mut part.field.content {
                form::Content::Memory(bytes) => {
                    filesystem::copy_output(&host.archive, &path, &bytes[..]).is_ok()
                }
                form::Content::File(file, _) => {
                    file.rewind().is_ok()
                        && filesystem::copy_output(&host.archive, &path, file).is_ok()
                }
                form::Content::Deleted => false,
            };
            if output {
                part.detach_file();
                0
            } else {
                -1
            }
        }
        _ => wasmtime::bail!("unknown multipart part operation"),
    };
    Ok(status)
}

fn read(
    mut caller: Caller<'_, Host>,
    token: i64,
    index: i32,
    position: i64,
    array: Option<GuestArray>,
    offset: i32,
    length: i32,
) -> Result<i32> {
    use unjw::wasm::archive_runtime::SERVLET_BODY_ERROR as IO;
    let target = array
        .as_ref()
        .map(|array| GuestBytes::new(&caller, array, offset, length))
        .transpose()?;
    let Some(part) = active(&mut caller, token).and_then(|exchange| exchange.multipart.part(index))
    else {
        return Ok(IO);
    };
    if position < 0 || matches!(part.field.content, form::Content::Deleted) {
        return Ok(IO);
    }
    if length < 0 {
        return Ok(part
            .size
            .saturating_sub(position as u64)
            .min(i32::MAX as u64) as i32);
    }
    let mut data = [0; COPY_SIZE];
    let count = (length as usize).min(data.len());
    let Ok(count) = part
        .field
        .content
        .read_at(position as u64, &mut data[..count])
    else {
        return Ok(IO);
    };
    if count == 0 && length > 0 {
        return Ok(-1);
    }
    if let Some(target) = target {
        target.copy_from(&mut caller, 0, &data[..count])?;
        Ok(count as i32)
    } else {
        Ok(i32::from(data[0]))
    }
}
