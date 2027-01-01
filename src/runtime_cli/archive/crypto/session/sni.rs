//! Java representations of the SNI extension captured by OpenSSL.

use crate::runtime_cli::archive::object::RootedGcExt as _;
use crate::runtime_cli::archive::object::{Payload as _, PayloadAllocator};

use std::fmt::Write;

use crate::runtime_cli::archive::regex::CompleteMatch;
use unjw::wasm::archive_runtime::{self as abi, Import, crypto as jca};
use wasmtime::{
    ArrayRef, ArrayRefPre, Caller, ExternRef, Linker, Result, Rooted, StructRef, Val,
    error::Context,
};

use super::{GuestArray, Handle, session_ref};
use crate::runtime_cli::{
    archive::http::{char_array, string, string_storage, units},
    http_io::{GuestBytes, bytes_array},
    tls::{
        ServerName, Session, ascii_host,
        matcher::{Outcome, SniTask},
    },
};

const ENCODED: usize = 1;
const ASCII: usize = 2;

pub(in crate::runtime_cli::archive::crypto) fn guest_task<T>(
    caller: &mut Caller<'_, T>,
    task: Option<(SniTask, Vec<ServerName>)>,
    array: GuestArray,
    raw: Rooted<StructRef>,
    host: Rooted<StructRef>,
) -> Result<(Option<Handle>, Option<GuestArray>)> {
    let Some((task, names)) = task else {
        return Ok((None, None));
    };
    let names = project_names(caller, &names, &array, &raw, &host)
        .inspect_err(|_| task.complete(Outcome::Failed))?;
    Ok((Some(ExternRef::new(caller, task)?), Some(names)))
}

pub(in crate::runtime_cli::archive::crypto) fn default_name<T>(
    caller: &mut Caller<'_, T>,
    peer: Option<&str>,
    host: &Rooted<StructRef>,
) -> Result<Option<Rooted<StructRef>>> {
    let Some(ascii) = peer.and_then(crate::runtime_cli::tls::default_server_name) else {
        return Ok(None);
    };
    let bytes = array_field(caller, host, ENCODED)?;
    let encoded = bytes_array(&mut *caller, &bytes, ascii.as_bytes())?;
    let text = struct_field(caller, host, ASCII)?;
    let text = StringWitness::read(caller, &text)?.value(caller, &ascii)?;
    let ty = host.ty(&*caller)?;
    let pre = PayloadAllocator::new(&mut *caller, ty);
    PayloadAllocator::allocate(
        caller,
        &pre,
        &[
            Val::I32(0),
            Val::AnyRef(Some(encoded.to_anyref().into())),
            Val::AnyRef(Some(text.to_anyref().into())),
        ],
    )
    .map(Some)
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::SniDecision.name(),
        |caller: Caller<'_, T>, handle: Handle, decision: i32| {
            let outcome = match decision {
                jca::SNI_ACCEPT => Outcome::Accept,
                jca::SNI_REJECT => Outcome::Reject,
                _ => Outcome::Failed,
            };
            super::data::<SniTask, _>(&caller, &handle)?.complete(outcome);
            Ok(())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SniRegexCompileVersioned.name(),
        |mut caller: Caller<'_, T>, expression: GuestArray, release: i32| {
            let source = units(&mut caller, &expression)?;
            match CompleteMatch::new(&source, abi::regex::CASE_INSENSITIVE, release) {
                Ok(regex) => Ok((Some(ExternRef::new(&mut caller, regex)?), None, -1)),
                Err((reason, index)) => {
                    let reason = char_array(&mut caller, &expression, reason.encode_utf16())?;
                    Ok((None, Some(reason), index))
                }
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SniRegexMatches.name(),
        |mut caller: Caller<'_, T>, handle: Handle, bytes: GuestArray| {
            let value = byte_values(&mut caller, &bytes)?;
            let Some(name) = std::str::from_utf8(&value).ok().and_then(ascii_host) else {
                return Ok(0);
            };
            let regex = super::data::<CompleteMatch, _>(&caller, &handle)?;
            let matches = |text: &str| regex.matches(&text.encode_utf16().collect::<Vec<_>>());
            let unicode = || {
                let (decoded, status) = idna::domain_to_unicode(&name);
                status.is_ok() && decoded != name && matches(&decoded)
            };
            Ok(i32::from(matches(&name) || unicode()))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TlsSessionServerNames.name(),
        |mut caller: Caller<'_, T>,
         handle: Option<Handle>,
         objects: GuestArray,
         raw: Rooted<StructRef>,
         host: Rooted<StructRef>| {
            let session = session_ref(&caller, handle.as_ref())?.cloned();
            let names = session.as_deref().map_or(&[][..], Session::requested_names);
            project_names(&mut caller, names, &objects, &raw, &host)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SniHostName.name(),
        |mut caller: Caller<'_, T>,
         encoded: i32,
         input: GuestArray,
         bytes: GuestArray,
         text: Rooted<StructRef>| {
            let (host, wire) = if encoded != 0 {
                let wire = byte_values(&mut caller, &input)?;
                let host = std::str::from_utf8(&wire).ok().and_then(ascii_host);
                (host, Some(wire))
            } else {
                let input = units(&mut caller, &input)?;
                let host = String::from_utf16(&input)
                    .ok()
                    .as_deref()
                    .and_then(ascii_host);
                (host, None)
            };
            let Some(host) = host else {
                return Ok((None, None));
            };
            let wire = wire.as_deref().unwrap_or_else(|| host.as_bytes());
            let encoded = bytes_array(&mut caller, &bytes, wire)?;
            let witness = StringWitness::read(&mut caller, &text)?;
            let host = witness.value(&mut caller, &host)?;
            Ok((Some(encoded), Some(host)))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SniNameValue.name(),
        |mut caller: Caller<'_, T>,
         operation: i32,
         kind: i32,
         value: GuestArray,
         other: Option<GuestArray>,
         chars: Option<GuestArray>| {
            let host = kind == jca::SNI_HOST;
            let value = values(&mut caller, &value, host)?;
            Ok(match operation {
                jca::SNI_EQUALS => {
                    let other = other.context("SNI name comparison requires a peer")?;
                    let other = values(&mut caller, &other, host)?;
                    let equal = if host {
                        value.eq_ignore_ascii_case(&other)
                    } else {
                        value == other
                    };
                    (i32::from(equal), None)
                }
                jca::SNI_HASH => {
                    let hash = if host {
                        value
                            .iter()
                            .fold(0i32, |hash, byte| {
                                hash.wrapping_mul(31)
                                    .wrapping_add(i32::from(byte.to_ascii_uppercase()))
                            })
                            .wrapping_add(17 * 31)
                    } else {
                        value
                            .iter()
                            .fold(1i32, |hash, byte| {
                                hash.wrapping_mul(31).wrapping_add(i32::from(*byte as i8))
                            })
                            .wrapping_add((17 * 31 + kind).wrapping_mul(31))
                    };
                    (hash, None)
                }
                jca::SNI_TEXT => {
                    let chars = chars.context("missing SNI name text template")?;
                    let text = if host {
                        format!(
                            "type=host_name (0), value={}",
                            String::from_utf8_lossy(&value)
                        )
                    } else {
                        let mut text = if kind == 0 {
                            "type=host_name (0), value=".to_owned()
                        } else {
                            format!("type=({kind}), value=")
                        };
                        if value.is_empty() {
                            text.push_str("(empty)");
                        }
                        for (i, byte) in value.into_iter().enumerate() {
                            if i != 0 {
                                text.push(':');
                            }
                            let _ = write!(text, "{byte:02X}");
                        }
                        text
                    };
                    (
                        0,
                        Some(char_array(&mut caller, &chars, text.encode_utf16())?),
                    )
                }
                _ => (0, None),
            })
        },
    )?;
    Ok(())
}

fn project_names<T>(
    caller: &mut Caller<'_, T>,
    names: &[ServerName],
    objects: &GuestArray,
    raw: &Rooted<StructRef>,
    host: &Rooted<StructRef>,
) -> Result<GuestArray> {
    let byte_template = array_field(&mut *caller, raw, ENCODED)?;
    let text = struct_field(&mut *caller, host, ASCII)?;
    let string = StringWitness::read(&mut *caller, &text)?;
    let ty = raw.ty(&*caller)?;
    let raw = PayloadAllocator::new(&mut *caller, ty);
    let ty = host.ty(&*caller)?;
    let host = PayloadAllocator::new(&mut *caller, ty);
    let mut entries = Vec::with_capacity(names.len());
    for name in names {
        let encoded = bytes_array(&mut *caller, &byte_template, &name.wire)?;
        let fields = [
            Val::I32(i32::from(name.kind)),
            Val::AnyRef(Some(encoded.to_anyref().into())),
        ];
        let ascii = (name.kind == 0)
            .then(|| std::str::from_utf8(&name.wire).ok().and_then(ascii_host))
            .flatten();
        let entry = if let Some(ascii) = ascii {
            let ascii = string.value(&mut *caller, &ascii)?;
            let [kind, encoded] = fields;
            PayloadAllocator::allocate(
                &mut *caller,
                &host,
                &[kind, encoded, Val::AnyRef(Some(ascii.to_anyref().into()))],
            )?
        } else {
            PayloadAllocator::allocate(&mut *caller, &raw, &fields)?
        };
        entries.push(Val::AnyRef(Some(entry.to_anyref().into())));
    }
    let ty = objects.ty(&*caller)?;
    let pre = ArrayRefPre::new(&mut *caller, ty);
    ArrayRef::new_fixed(&mut *caller, &pre, &entries)
}

fn values<T>(caller: &mut Caller<'_, T>, array: &GuestArray, host: bool) -> Result<Vec<u8>> {
    if host {
        Ok(string(caller, array)?.into_bytes())
    } else {
        byte_values(caller, array)
    }
}

pub(in crate::runtime_cli::archive::crypto) fn byte_values<T>(
    caller: &mut Caller<'_, T>,
    array: &GuestArray,
) -> Result<Vec<u8>> {
    let size = i32::try_from(array.len(&*caller)?)?;
    let bytes = GuestBytes::new(&*caller, array, 0, size)?;
    let mut output = vec![0; bytes.len()];
    bytes.copy_to(caller, 0, &mut output)?;
    Ok(output)
}

fn array_field<T>(
    caller: &mut Caller<'_, T>,
    value: &Rooted<StructRef>,
    at: usize,
) -> Result<GuestArray> {
    value
        .payload_field(&mut *caller, at)?
        .anyref()
        .flatten()
        .context("missing SNI array witness")?
        .rooted_array(&mut *caller)?
        .context("invalid SNI array witness")
}

fn struct_field<T>(
    caller: &mut Caller<'_, T>,
    value: &Rooted<StructRef>,
    at: usize,
) -> Result<Rooted<StructRef>> {
    value
        .payload_field(&mut *caller, at)?
        .anyref()
        .flatten()
        .context("missing SNI struct witness")?
        .rooted_struct(&mut *caller)?
        .context("invalid SNI struct witness")
}

pub(in crate::runtime_cli::archive::crypto) struct StringWitness {
    chars: GuestArray,
    string: PayloadAllocator,
}

impl StringWitness {
    pub(in crate::runtime_cli::archive::crypto) fn read<T>(
        caller: &mut Caller<'_, T>,
        template: &Rooted<StructRef>,
    ) -> Result<Self> {
        let chars = array_field(caller, template, 0)?;
        let ty = template.ty(&*caller)?;
        Ok(Self {
            chars,
            string: PayloadAllocator::new(caller, ty),
        })
    }

    pub(in crate::runtime_cli::archive::crypto) fn value<T>(
        &self,
        caller: &mut Caller<'_, T>,
        value: &str,
    ) -> Result<Rooted<StructRef>> {
        let chars = string_storage(caller, &self.chars, value.encode_utf16())?;
        PayloadAllocator::allocate(
            caller,
            &self.string,
            &[Val::AnyRef(Some(chars.to_anyref().into()))],
        )
    }
}
