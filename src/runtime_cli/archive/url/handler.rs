//! Parsing used by Java-defined URLStreamHandler subclasses.

use crate::runtime_cli::archive::object::RootedGcExt as _;
use wasmtime::{Caller, Rooted, StructRef, Val};

use super::{
    GuestArray, Import, Linker, MODULE, Result, char_array, parse_authority, valid_scheme,
};
use crate::runtime_cli::archive::{http::units, object::Payload};

type JavaText = Vec<u16>;

const HOST: u32 = 0;
const AUTHORITY: u32 = 1;
const PATH: u32 = 2;
const QUERY: u32 = 4;
const PORT: u32 = 6;
const USER_INFO: u32 = 7;

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::UrlHandlerStart.name(),
        |mut caller: Caller<T>,
         spec: Option<GuestArray>,
         context_protocol: Option<GuestArray>,
         context_path: Option<GuestArray>,
         template: GuestArray,
         release: i32| {
            let Some(spec) = spec else {
                let label = match release {
                    17 => Some("<parameter2>"),
                    21.. => Some("spec"),
                    _ => None,
                };
                let message = label
                    .map(|name| {
                        format!("Cannot invoke \"String.length()\" because \"{name}\" is null")
                    })
                    .map(|message| char_array(&mut caller, &template, message.encode_utf16()))
                    .transpose()?;
                return Ok((2, 0, 0, 0, message, None));
            };
            let spec = units(&mut caller, &spec)?;
            let context_protocol = context_protocol
                .map(|protocol| super::string(&mut caller, &protocol))
                .transpose()?;
            let context_path = context_path
                .map(|path| units(&mut caller, &path))
                .transpose()?;
            let Some(start) =
                Spec::read(&spec, context_protocol.as_deref(), context_path.as_deref())
            else {
                let message = "no protocol: ".encode_utf16().chain(spec.iter().copied());
                let message = char_array(&mut caller, &template, message)?;
                return Ok((1, 0, 0, 0, Some(message), None));
            };
            let protocol = char_array(&mut caller, &template, start.protocol.encode_utf16())?;
            let reference = start
                .reference
                .map(|reference| char_array(&mut caller, &template, reference.iter().copied()))
                .transpose()?;
            let context = if start.inherit {
                2
            } else {
                i32::from(start.related)
            };
            Ok((
                0,
                start.first as i32,
                start.limit as i32,
                context,
                Some(protocol),
                reference,
            ))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::UrlHandlerParse.name(),
        |mut caller: Caller<T>,
         parts: GuestArray,
         spec: GuestArray,
         start: i32,
         limit: i32,
         release: i32| {
            let spec_units = units(&mut caller, &spec)?;
            let file = if start >= limit {
                &[]
            } else if let Some(file) = spec_units.get(start as usize..limit as usize) {
                file
            } else {
                let detail = format!("begin {start}, end {limit}, length {}", spec_units.len());
                let detail = char_array(&mut caller, &spec, detail.encode_utf16())?;
                return Ok((2, Some(detail), None, None, None, None, -1));
            };
            let mut context = Parts::read(&mut caller, &parts)?;
            if let Err(message) = context.parse(file, release) {
                let detail = char_array(&mut caller, &spec, message.encode_utf16())?;
                return Ok((1, Some(detail), None, None, None, None, -1));
            }
            let mut text = |value: Option<JavaText>| {
                value
                    .map(|value| char_array(&mut caller, &spec, value))
                    .transpose()
            };
            Ok((
                0,
                text(context.host)?,
                text(context.authority)?,
                text(context.path)?,
                text(context.query)?,
                text(context.user_info)?,
                context.port,
            ))
        },
    )?;
    Ok(())
}

struct Spec<'a> {
    protocol: String,
    first: usize,
    limit: usize,
    related: bool,
    inherit: bool,
    reference: Option<&'a [u16]>,
}

impl<'a> Spec<'a> {
    fn read(spec: &'a [u16], protocol: Option<&str>, path: Option<&[u16]>) -> Option<Self> {
        let limit = spec
            .iter()
            .rposition(|&unit| unit > 32)
            .map_or(0, |last| last + 1);
        let mut first = spec.iter().position(|&unit| unit > 32).unwrap_or(0);
        if spec
            .get(first..first + 4)
            .is_some_and(|prefix| ascii_eq(prefix, b"url:"))
        {
            first += 4;
        }
        let tail = &spec[first..limit];
        let mut explicit = None;
        if let Some(index) = tail.iter().position(|&unit| matches!(unit, 47 | 58))
            && tail[index] == u16::from(b':')
            && tail.first() != Some(&u16::from(b'#'))
        {
            let name = String::from_utf16_lossy(&tail[..index]);
            if valid_scheme(&name) {
                explicit = Some(name.to_ascii_lowercase());
                first += index + 1;
            }
        }
        let related = protocol.is_some_and(|base| {
            explicit
                .as_ref()
                .is_none_or(|scheme| scheme.eq_ignore_ascii_case(base))
        });
        let inherit =
            related && (explicit.is_none() || path.is_some_and(|path| path.starts_with(&[47])));
        let protocol = explicit.or_else(|| protocol.map(str::to_owned))?;
        let reference = spec[first..limit]
            .iter()
            .position(|&unit| unit == u16::from(b'#'))
            .map(|index| first + index);
        Some(Self {
            protocol,
            first,
            limit: reference.unwrap_or(limit),
            related,
            inherit,
            reference: reference.map(|index| &spec[index + 1..limit]),
        })
    }
}

fn ascii_eq(text: &[u16], expected: &[u8]) -> bool {
    text.iter().zip(expected).all(|(&unit, expected)| {
        u8::try_from(unit).is_ok_and(|byte| byte.eq_ignore_ascii_case(expected))
    })
}

struct Parts {
    host: Option<JavaText>,
    authority: Option<JavaText>,
    path: Option<JavaText>,
    query: Option<JavaText>,
    user_info: Option<JavaText>,
    port: i32,
}

impl Parts {
    fn read<T>(caller: &mut Caller<T>, parts: &GuestArray) -> Result<Self> {
        let port = parts.get(&mut *caller, PORT)?;
        let port = object(caller, port)?;
        Ok(Self {
            host: string_field(caller, parts, HOST)?,
            authority: string_field(caller, parts, AUTHORITY)?,
            path: string_field(caller, parts, PATH)?,
            query: string_field(caller, parts, QUERY)?,
            user_info: string_field(caller, parts, USER_INFO)?,
            port: if let Some(port) = port {
                port.payload_field(caller, 0)?.unwrap_i32()
            } else {
                -1
            },
        })
    }

    fn parse(&mut self, spec: &[u16], release: i32) -> std::result::Result<(), String> {
        let mut path = spec;
        let query = find(path, b'?');
        if let Some(index) = query {
            self.query = Some(path[index + 1..].to_vec());
            path = &path[..index];
        }
        if path.starts_with(&[47, 47]) && !path.starts_with(&[47, 47, 47, 47]) {
            let endpoint = &path[2..];
            let end = find(endpoint, b'/').unwrap_or(endpoint.len());
            let authority = &endpoint[..end];
            let decoded = String::from_utf16_lossy(authority);
            let (user_info, host, port) = parse_authority(&decoded, release)?;
            self.authority = Some(authority.to_vec());
            self.user_info = user_info.map(|user| user.encode_utf16().collect());
            self.host = Some(host.encode_utf16().collect());
            self.port = port;
            path = &endpoint[end..];
            if !authority.is_empty() {
                self.path = None;
            }
        }
        self.host.get_or_insert_with(Vec::new);
        if path.starts_with(&[47]) {
            self.path = Some(path.to_vec());
        } else if !path.is_empty() {
            let mut base = self.path.take().unwrap_or_default();
            let relative = !base.is_empty();
            base.truncate(
                base.iter()
                    .rposition(|&unit| unit == 47)
                    .map_or(0, |i| i + 1),
            );
            if base.is_empty() && self.authority.is_some() {
                base.push(47);
            }
            base.extend_from_slice(path);
            self.path = Some(if relative {
                normalize_relative(base)
            } else {
                base
            });
        }
        self.path.get_or_insert_with(Vec::new);
        Ok(())
    }
}

pub(super) fn normalize_relative(mut path: JavaText) -> JavaText {
    while let Some(index) = path.windows(3).position(|part| part == [47, 46, 47]) {
        path.drain(index..index + 2);
    }
    let mut previous = 0;
    while let Some(offset) = path[previous..]
        .windows(4)
        .position(|part| part == [47, 46, 46, 47])
    {
        let index = previous + offset;
        if let Some(parent) = path[..index].iter().rposition(|&unit| unit == 47)
            && &path[parent + 1..index] != [46, 46]
        {
            path.drain(parent..index + 3);
            previous = 0;
        } else {
            previous = index + 3;
        }
    }
    if path.ends_with(&[47, 46, 46]) {
        let end = path.len() - 3;
        if let Some(parent) = path[..end].iter().rposition(|&unit| unit == 47) {
            path.truncate(parent + 1);
        }
    }
    if path.starts_with(&[46, 47]) && path.len() > 2 {
        path.drain(..2);
    }
    if path.ends_with(&[47, 46]) {
        path.pop();
    }
    path
}

fn find(text: &[u16], unit: u8) -> Option<usize> {
    text.iter()
        .position(|&candidate| candidate == u16::from(unit))
}

fn object<T>(caller: &mut Caller<T>, val: Val) -> Result<Option<Rooted<StructRef>>> {
    val.anyref()
        .flatten()
        .map(|object| object.rooted_struct(&mut *caller))
        .transpose()
        .map(Option::flatten)
}

fn string_field<T>(
    caller: &mut Caller<T>,
    parts: &GuestArray,
    index: u32,
) -> Result<Option<JavaText>> {
    let value = parts.get(&mut *caller, index)?;
    let Some(text) = object(caller, value)? else {
        return Ok(None);
    };
    let value = text.payload_field(&mut *caller, 0)?;
    let Some(chars) = value.anyref().flatten() else {
        return Ok(None);
    };
    chars
        .rooted_array(&mut *caller)?
        .map(|chars| units(caller, &chars))
        .transpose()
}
