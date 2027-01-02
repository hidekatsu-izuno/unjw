//! Immutable Java HTTP header lookups and value semantics.

use crate::runtime_cli::archive::object::RootedGcExt as _;
use crate::runtime_cli::MutexExt;
use std::borrow::Cow;
use std::sync::Mutex;

use unjw::wasm::archive_runtime::{Import, MODULE};
use wasmtime::{
    AsContext, Caller, ExternRef, Linker, Result, Rooted, StructRef, Val, error::Context,
};

use super::{
    GuestArray, array, char_array, entry, pair_arrays, struct_like, structure, units,
};
use crate::runtime_cli::archive::string_case::{CaseData, change, insensitive_order};

pub(in crate::runtime_cli::archive) fn link_values<T: 'static>(
    linker: &mut Linker<T>,
) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::HttpHeadersEqual.name(),
        |mut caller: Caller<'_, T>, left: GuestArray, right: GuestArray, release: i32| {
            let case = CaseData::load(release)?;
            let left = decode(&mut caller, &left, &case, release)?;
            let right = decode(&mut caller, &right, &case, release)?;
            Ok(i32::from(
                left.len() == right.len()
                    && left.iter().zip(right).all(|(a, b)| {
                        insensitive_order(&a.name, &b.name, &case, release).is_eq()
                            && a.values == b.values
                    }),
            ))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::HttpHeadersHash.name(),
        |mut caller: Caller<'_, T>, pairs: GuestArray, release: i32| {
            let case = CaseData::load(release)?;
            Ok(hash(&decode(&mut caller, &pairs, &case, release)?, &case) as i32)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::HttpHeadersText.name(),
        |mut caller: Caller<'_, T>, pairs: GuestArray, template: GuestArray, release: i32| {
            let text = text(&mut caller, &pairs, release)?;
            char_array(&mut caller, &template, text)
        },
    )?;
    Ok(())
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    link_factory(linker)?;
    linker.func_wrap(
        MODULE,
        Import::HttpHeaderFirstValue.name(),
        |mut caller: Caller<'_, T>, pairs: GuestArray, name: GuestArray, release: i32| {
            let wanted = units(&mut caller, &name)?;
            let case = CaseData::load(release)?;
            for (key, value) in pair_arrays(&mut caller, &pairs)? {
                if insensitive_order(&units(&mut caller, &key)?, &wanted, &case, release).is_eq() {
                    return Ok(Some(value));
                }
            }
            Ok(None)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::HttpHeaderEntries.name(),
        |mut caller: Caller<'_, T>,
         pairs: GuestArray,
         chars: GuestArray,
         objects: GuestArray,
         string: Rooted<StructRef>,
         list: Rooted<StructRef>,
         release: i32| {
            let case = CaseData::load(release)?;
            let groups = decode(&mut caller, &pairs, &case, release)?;
            let mut entries = Vec::with_capacity(groups.len() * 2);
            for header in groups {
                let name = char_array(&mut caller, &chars, header.name)?;
                entries.push(structure(struct_like(
                    &mut caller,
                    &string,
                    &[entry(name)],
                )?));
                let values = header
                    .values
                    .into_iter()
                    .map(|value| {
                        let value = char_array(&mut caller, &chars, value)?;
                        Ok(structure(struct_like(
                            &mut caller,
                            &string,
                            &[entry(value)],
                        )?))
                    })
                    .collect::<Result<Vec<_>>>()?;
                let values = array(&mut caller, &objects, &values)?;
                entries.push(structure(struct_like(
                    &mut caller,
                    &list,
                    &[Val::I32(0), entry(values)],
                )?));
            }
            array(&mut caller, &objects, &entries)
        },
    )?;
    Ok(())
}

struct Header {
    name: Vec<u16>,
    values: Vec<Vec<u16>>,
}

struct Builder {
    release: i32,
    case: CaseData,
    accepted: Vec<(usize, Header)>,
    skipped: Vec<Vec<u16>>,
}

impl Builder {
    fn add(&mut self, name: Vec<u16>, values: Vec<Vec<u16>>) -> bool {
        let position = self.accepted.binary_search_by(|(_, entry)| {
            insensitive_order(&entry.name, &name, &self.case, self.release)
        });
        let Err(position) = position else {
            return false;
        };
        if values.is_empty() {
            let lower = change(&name, "", false, &self.case).unwrap_or(name);
            match self
                .skipped
                .binary_search_by(|key| insensitive_order(key, &lower, &self.case, self.release))
            {
                Err(position) => self.skipped.insert(position, lower),
                Ok(_) => return false,
            }
        } else {
            let input = self.accepted.len();
            self.accepted.insert(position, (input, Header { name, values }));
        }
        true
    }
}

fn link_factory<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::NewHttpHeaders.name(),
        |mut caller: Caller<'_, T>, release: i32| {
            ExternRef::new(
                &mut caller,
                Mutex::new(Builder {
                    release,
                    case: CaseData::load(release)?,
                    accepted: Vec::new(),
                    skipped: Vec::new(),
                }),
            )
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::AddHttpHeaderValues.name(),
        |mut caller: Caller<'_, T>,
         state: Rooted<ExternRef>,
         name: GuestArray,
         values: GuestArray| {
            let name = units(&mut caller, &name)?;
            let elements = crate::runtime_cli::archive::object::rooted_elems(&values, &mut caller)?;
            let values = elements
                .into_iter()
                .map(|value| {
                    let value = value
                        .anyref()
                        .flatten()
                        .context("missing header value")?
                        .rooted_array(&mut caller)?
                        .context("expected a header value character array")?;
                    units(&mut caller, &value)
                })
                .collect::<Result<Vec<_>>>()?;
            let valid = state_ref(&caller, &state)?
                .lock_unpoisoned()
                .add(name, values);
            Ok(i32::from(valid))
        },
    )?;
    // Reorder the guest's original String/List references using the same
    // case-insensitive ordering as the transport pairs. The builder holds
    // only integer positions, never guest roots across host calls.
    linker.func_wrap(
        MODULE,
        Import::HttpHeaderSnapshot.name(),
        |mut caller: Caller<'_, T>, state: Rooted<ExternRef>, source: GuestArray| {
            let input = crate::runtime_cli::archive::object::rooted_elems(&source, &mut caller)?;
            let mut sorted = Vec::with_capacity(input.len());
            {
                let builder = state_ref(&caller, &state)?.lock_unpoisoned();
                wasmtime::ensure!(
                    input.len() == builder.accepted.len() * 2,
                    "invalid HTTP header snapshot length"
                );
                for &(index, _) in &builder.accepted {
                    sorted.extend_from_slice(&input[index * 2..index * 2 + 2]);
                }
            }
            array(&mut caller, &source, &sorted)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::FinishHttpHeaders.name(),
        |mut caller: Caller<'_, T>,
         state: Rooted<ExternRef>,
         pairs: GuestArray,
         chars: GuestArray| {
            let headers = std::mem::take(
                &mut state_ref(&caller, &state)?
                    .lock_unpoisoned()
                    .accepted,
            );
            let mut entries = Vec::new();
            for (_, header) in headers {
                let name = char_array(&mut caller, &chars, header.name)?;
                for value in header.values {
                    entries.push(entry(name));
                    entries.push(entry(char_array(&mut caller, &chars, value)?));
                }
            }
            array(&mut caller, &pairs, &entries)
        },
    )?;
    Ok(())
}

fn state_ref<'a>(
    store: &'a impl AsContext,
    state: &Rooted<ExternRef>,
) -> Result<&'a Mutex<Builder>> {
    state
        .data(store)?
        .and_then(|data| data.downcast_ref())
        .context("invalid HTTP headers builder")
}

fn decode<T>(
    caller: &mut Caller<'_, T>,
    pairs: &GuestArray,
    case: &CaseData,
    release: i32,
) -> Result<Vec<Header>> {
    let mut headers = Vec::<Header>::new();
    for (name, value) in pair_arrays(caller, pairs)? {
        let name = units(caller, &name)?;
        let value = units(caller, &value)?;
        match headers
            .binary_search_by(|header| insensitive_order(&header.name, &name, case, release))
        {
            Ok(at) => headers[at].values.push(value),
            Err(at) => headers.insert(
                at,
                Header {
                    name,
                    values: vec![value],
                },
            ),
        }
    }
    Ok(headers)
}

pub(super) fn text<T>(
    caller: &mut Caller<'_, T>,
    pairs: &GuestArray,
    release: i32,
) -> Result<Vec<u16>> {
    let case = CaseData::load(release)?;
    let headers = decode(caller, pairs, &case, release)?;
    let hash = hash(&headers, &case);
    let mut text: Vec<u16> = format!("java.net.http.HttpHeaders@{hash:x} {{ {{")
        .encode_utf16()
        .collect();
    for (index, header) in headers.into_iter().enumerate() {
        if index != 0 {
            text.extend(", ".encode_utf16());
        }
        text.extend(header.name);
        text.extend("=[".encode_utf16());
        for (index, value) in header.values.into_iter().enumerate() {
            if index != 0 {
                text.extend(", ".encode_utf16());
            }
            text.extend(value);
        }
        text.push(u16::from(b']'));
    }
    text.extend("} }".encode_utf16());
    Ok(text)
}

fn hash(headers: &[Header], case: &CaseData) -> u32 {
    headers.iter().fold(0u32, |hash, header| {
        let lower = change(&header.name, "", false, case)
            .map_or(Cow::Borrowed(header.name.as_slice()), Cow::Owned);
        let values = header.values.iter().fold(1u32, |hash, value| {
            hash.wrapping_mul(31).wrapping_add(string_hash(value))
        });
        hash.wrapping_add(string_hash(&lower) ^ values)
    })
}

fn string_hash(text: &[u16]) -> u32 {
    text.iter().fold(0u32, |hash, &unit| {
        hash.wrapping_mul(31).wrapping_add(u32::from(unit))
    })
}
