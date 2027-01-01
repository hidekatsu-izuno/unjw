//! Resolver callbacks run outside input buffer and DOM locks.
use crate::runtime_cli::archive::object::RootedGcExt as _;
use crate::runtime_cli::MutexExt;
use super::super::super::{Input, InputData, result, string, xml_input};
use super::parameters::{Request, Resource};
use super::*;
use crate::runtime_cli::archive::object::Payload;
use std::io::Read;
use wasmtime::{EqRef, Func, OwnedRooted, RootScope, Rooted, StructRef, TypedFunc, error::Context};

fn decode(input: &InputData, label: Option<&str>) -> Option<(String, Option<String>)> {
    match input {
        InputData::Chars(chars) => Some((String::from_utf16(chars).ok()?, None)),
        InputData::Bytes(bytes) => {
            let mut chunks = bytes.chunks(16384);
            let mut stream = xml_input::Input::new(xml_input::Mode::Sax, false, label, || {
                Ok(chunks.next().unwrap_or_default().to_vec())
            })
            .ok()?;
            let mut text = String::new();
            stream.read_to_string(&mut text).ok()?;
            let initial =
                label.unwrap_or_else(|| xml_input::initial_encoding(bytes, stream.encoding()));
            Some((text, Some(initial.to_owned())))
        }
    }
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(abi::MODULE, Import::XmlParseResolver.name(), parse::<T>)?;
    Ok(())
}

use crate::runtime_cli::archive::GuestRef as Guest;
type Resolve = TypedFunc<(Guest, Guest, Guest, Guest, Guest, Guest, Guest), Guest>;

struct Bridge {
    resolver: Guest,
    context: Rooted<StructRef>,
    resolve: Resolve,
    read: xml_input::ReadGuest,
    bytes: GuestArray,
    chars: GuestArray,
    remaining: usize,
    exception: Option<OwnedRooted<EqRef>>,
}

fn absolute(base: Option<&str>, system: &str) -> String {
    base.and_then(|base| url::Url::parse(base).ok())
        .and_then(|url| url.join(system).ok())
        .map(String::from)
        .unwrap_or_else(|| system.to_owned())
}

impl Bridge {
    fn load<T: 'static>(
        &mut self,
        caller: &mut Caller<'_, T>,
        request: &Request,
    ) -> Result<Option<Resource>> {
        self.request(caller, request, false)
    }

    fn request<T: 'static>(
        &mut self,
        caller: &mut Caller<'_, T>,
        request: &Request,
        external_subset: bool,
    ) -> Result<Option<Resource>> {
        let mut scope = RootScope::new(caller);
        let expanded = absolute(request.base.as_deref(), &request.system);
        let mut arg =
            |s: &str| char_array(&mut scope, &self.chars, s.encode_utf16()).map(|v| v.to_eqref());
        let args = (
            Some(self.context.to_eqref()),
            self.resolver,
            request.public.as_deref().map(&mut arg).transpose()?,
            request.base.as_deref().map(&mut arg).transpose()?,
            if external_subset { None } else { Some(arg(&request.system)?) },
            if external_subset { None } else { Some(arg(&expanded)?) },
            Some(arg(&request.name)?),
        );
        if let Some(error) = self.resolve.call(&mut scope, args)? {
            self.exception = Some(error.to_owned_rooted(&mut scope)?);
            return Ok(None);
        }
        let mode = self
            .context
            .payload_field(&mut scope, abi::sax::READ_COUNT)?
            .unwrap_i32();
        if mode == 0 {
            // A null resolver result does not authorize implicit host I/O.
            return Ok(Some(Resource {
                text: Arc::from(""),
                ids: None,
                start: Default::default(),
                base: None,
            }));
        }
        let mut metadata = |slot| -> Result<Option<String>> {
            let field = self.context.payload_field(&mut scope, slot)?;
            let Some(value) = field.anyref().flatten() else {
                return Ok(None);
            };
            let chars = value.rooted_array(&mut scope)?.context("DTD string")?;
            Ok(Some(string(&mut scope, &chars)?))
        };
        let encoding = metadata(0)?;
        let system = metadata(1)?;
        let public = metadata(4)?;
        let characters = mode == 1;
        let scratch = if characters { self.chars } else { self.bytes };
        let mut raw = Vec::new();
        loop {
            let (error, chunk) =
                xml_input::read_guest(&mut scope, self.context, &self.read, scratch, characters)?;
            if error.is_some() {
                self.exception = error;
                return Ok(None);
            }
            if chunk.is_empty() {
                break;
            }
            if chunk.len() > self.remaining {
                return Ok(None);
            }
            self.remaining -= chunk.len();
            raw.extend(chunk);
        }
        let text = if characters {
            let chars: Vec<_> = raw
                .chunks_exact(2)
                .map(|v| u16::from_le_bytes([v[0], v[1]]))
                .collect();
            let Ok(text) = String::from_utf16(&chars) else {
                return Ok(None);
            };
            text
        } else {
            // An external text declaration may omit the XML version.
            if raw.starts_with(b"<?xml")
                && raw.get(5).is_some_and(u8::is_ascii_whitespace)
                && raw[5..]
                    .iter()
                    .copied()
                    .skip_while(u8::is_ascii_whitespace)
                    .take(8)
                    .eq(b"encoding".iter().copied())
            {
                raw.splice(5..5, b" version='1.0'".iter().copied());
            }
            let Some((text, _)) = decode(&InputData::Bytes(raw), encoding.as_deref()) else {
                return Ok(None);
            };
            text
        };
        let mut text = text.trim_start_matches('\u{feff}');
        let mut start = super::super::super::sax::locations::Cursor::default();
        if let Some(decl) = text.strip_prefix("<?xml")
            && decl.starts_with(char::is_whitespace)
        {
            let Some((_, tail)) = decl.split_once("?>") else {
                return Ok(None);
            };
            start.advance(&text.as_bytes()[..text.len() - tail.len()]);
            text = tail;
        }
        Ok(Some(Resource {
            text: Arc::from(text),
            start,
            ids: Some(Arc::new([
                public,
                system.as_deref().map(|id| {
                    if url::Url::parse(id).is_ok() {
                        id.to_owned()
                    } else {
                        absolute(request.base.as_deref(), id)
                    }
                }),
            ])),
            // Without a replacement system ID, nested declarations
            // inherit the original document's base.
            base: system
                .map(|id| Arc::from(absolute(request.base.as_deref(), &id)))
                .or_else(|| request.base.clone()),
        }))
    }
}

#[allow(clippy::too_many_arguments)]
fn parse<T: 'static>(
    mut caller: Caller<'_, T>,
    input: Handle,
    flags: i32,
    label: Option<GuestArray>,
    uri: Option<GuestArray>,
    resolver: Guest,
    context: Rooted<StructRef>,
    resolve: Option<Func>,
    read: Option<Func>,
    bytes: GuestArray,
    chars: GuestArray,
) -> Result<(i32, Option<Handle>, Guest)> {
    let uri = uri.map(|s| string(&mut caller, &s)).transpose()?;
    let label = label.map(|s| string(&mut caller, &s)).transpose()?;
    let raw = std::mem::replace(
        &mut *data::<Input, _>(&caller, &input)?
            .lock_unpoisoned(),
        InputData::Bytes(Vec::new()),
    );
    let Some((text, encoding)) = decode(&raw, label.as_deref()) else {
        return Ok((0, None, None));
    };
    drop(raw);
    let mut bridge = Bridge {
        resolve: resolve.context("missing DTD resolver")?.typed(&caller)?,
        read: read.context("missing DTD stream reader")?.typed(&caller)?,
        resolver,
        context,
        bytes,
        chars,
        exception: None,
        remaining: 16 * 1024 * 1024,
    };
    let mut failure = None;
    let mut load = |request: &Request| match bridge.load(&mut caller, request) {
        Ok(resource) => resource,
        Err(error) => {
            failure = Some(error);
            None
        }
    };
    let external = External(uri.as_deref().map(Arc::from), &mut load);
    let xml = super::super::parse_text_with_subset(&text, flags, Some(external));
    if let Some(error) = failure {
        return Err(error);
    }
    if let Some(error) = bridge.exception {
        return Ok((0, None, Some(error.to_rooted(&mut caller))));
    }
    let node = xml.map(|xml| {
        xml.set_document_uri(uri);
        if let Some(label) = encoding {
            xml.from_input_encoding(label);
        }
        Node::Xml(xml)
    });
    let (kind, handle) = result(&mut caller, node)?;
    Ok((kind, handle, None))
}

pub(in crate::runtime_cli::archive::structured) struct SaxResolver {
    pub resolver: Guest,
    pub context: Rooted<StructRef>,
    pub resolve: Option<Func>,
    pub bytes: GuestArray,
    pub base: Option<GuestArray>,
}

pub(in crate::runtime_cli::archive::structured) struct Entities {
    bridge: Option<Bridge>,
    table: parameters::Subset<'static>,
    stream: parameters::Stream,
}

pub(in crate::runtime_cli::archive::structured) enum Expansion<T> {
    Value(T),
    Exception(OwnedRooted<EqRef>),
    Invalid,
}

impl Entities {
    pub(in crate::runtime_cli::archive::structured) fn local(
        xml: &mut Vec<u8>,
        defaults: &mut Defaults,
        mut notify: impl FnMut(bool, &str) -> Option<()>,
    ) -> std::io::Result<Self> {
        let invalid = || std::io::Error::new(std::io::ErrorKind::InvalidData, "Invalid SAX DTD");
        let (mut dt, _, offset) = header(xml, false).ok_or_else(invalid)?;
        dt.system = None;
        let end = offset + dt.subset.as_ref().map_or(0, |text| text.len() + 2);
        let (expanded, table) = parameters::load(&dt, None, &mut |_| None, Some(&mut notify), None)
            .ok_or_else(invalid)?
            .detach();
        dt.read_subset(&expanded)?;
        *defaults = Some(dt.attributes);
        xml.splice(
            offset..end,
            std::iter::once(b'[')
                .chain(expanded.bytes())
                .chain(std::iter::once(b']')),
        );
        Ok(Self {
            bridge: None,
            table,
            stream: parameters::Stream::default(),
        })
    }

    pub(in crate::runtime_cli::archive::structured) fn replace<T: 'static>(
        &mut self,
        caller: &mut Caller<'_, T>,
        raw: Option<&str>,
        lexical: Option<bool>,
        skip_external: bool,
        locations: &mut super::super::super::sax::locations::Locations,
    ) -> Result<Expansion<(String, bool)>> {
        let Some(bridge) = &mut self.bridge else {
            return Ok(self
                .stream
                .chunk(&mut self.table, raw, &mut |_| None, lexical, skip_external, locations)
                .map_or(Expansion::Invalid, Expansion::Value));
        };
        let mut failure = None;
        let mut load = |request: &Request| match bridge.load(caller, request) {
            Ok(resource) => resource,
            Err(error) => {
                failure = Some(error);
                None
            }
        };
        let text = self
            .stream
            .chunk(&mut self.table, raw, &mut load, lexical, skip_external, locations);
        if let Some(error) = failure {
            return Err(error);
        }
        if let Some(e) = bridge.exception.take() {
            return Ok(Expansion::Exception(e));
        }
        Ok(text.map_or(Expansion::Invalid, Expansion::Value))
    }
}

impl SaxResolver {
    pub(in crate::runtime_cli::archive::structured) fn open<'a, 'b: 'a, T: 'static>(
        self,
        caller: impl Fn() -> std::cell::RefMut<'a, Caller<'b, T>>,
        read: xml_input::ReadGuest,
        chars: GuestArray,
        xml: &mut Vec<u8>,
        defaults: &mut Defaults,
        root: Option<String>,
        mut notify: Option<impl FnMut(bool, &str) -> Option<()>>,
    ) -> Result<Expansion<Option<Entities>>> {
        use wasmtime::{ArrayRef, ArrayRefPre, Val};
        let mut context = caller();
        let host = &mut *context;
        let base = self.base.map(|v| string(host, &v)).transpose()?;
        let mut scratch = |template: GuestArray| {
            let ty = template.ty(&*host)?;
            let pre = ArrayRefPre::new(&mut *host, ty);
            ArrayRef::new(&mut *host, &pre, &Val::I32(0), 4096)
        };
        let bytes = scratch(self.bytes)?;
        let chars = scratch(chars)?;
        let mut bridge = Bridge {
            resolve: self
                .resolve
                .context("missing SAX resolver")?
                .typed(&*host)?,
            resolver: self.resolver,
            context: self.context,
            bytes,
            chars,
            read,
            exception: None,
            remaining: 16 * 1024 * 1024,
        };
        drop(context);
        let implicit = root.is_some();
        let (mut dt, offset) = if let Some(name) = root {
            (Declaration::new(doc::XML_DOCTYPE, name), 0)
        } else if let Some((dt, _, offset)) = header(xml, false) {
            (dt, offset)
        } else {
            return Ok(Expansion::Invalid);
        };
        let base = base.map(Arc::from);
        let mut supplied = None;
        if dt.system.is_none() {
            let request = Request {
                name: dt.name.clone(),
                system: String::new(),
                base: base.clone(),
                public: None,
            };
            let resource = bridge.request(&mut *caller(), &request, true)?;
            if let Some(e) = bridge.exception.take() {
                return Ok(Expansion::Exception(e));
            }
            let Some(resource) = resource else {
                return Ok(Expansion::Invalid);
            };
            if resource.ids.is_some() {
                supplied = Some(resource);
            } else if implicit {
                return Ok(Expansion::Value(None));
            }
        }
        let mut failure = None;
        let mut load = |request: &Request| match bridge.load(&mut *caller(), request) {
            Ok(resource) => resource,
            Err(error) => {
                failure = Some(error);
                None
            }
        };
        let end = offset + dt.subset.as_ref().map_or(0, |text| text.len() + 2);
        let result = parameters::load(
            &dt,
            base,
            &mut load,
            notify.as_mut().map(|f| f as &mut parameters::Notify<'_>),
            supplied,
        )
        .map(|v| v.detach());
        if let Some(error) = failure {
            return Err(error);
        }
        if let Some(e) = bridge.exception.take() {
            return Ok(Expansion::Exception(e));
        }
        let Some((expanded, table)) = result else {
            return Ok(Expansion::Invalid);
        };
        if dt.read_subset(&expanded).is_err() {
            return Ok(Expansion::Invalid);
        }
        *defaults = Some(dt.attributes);
        if !implicit {
            xml.splice(
                offset..end,
                std::iter::once(b'[')
                    .chain(expanded.bytes())
                    .chain(std::iter::once(b']')),
            );
        }
        Ok(Expansion::Value(Some(Entities {
            bridge: Some(bridge),
            table,
            stream: parameters::Stream::default(),
        })))
    }
}
