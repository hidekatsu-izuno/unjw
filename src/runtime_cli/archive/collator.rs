/*
 * Copyright (c) 1997, 2025, Oracle and/or its affiliates. All rights reserved.
 * Copyright (c) 1996, 2023, Oracle and/or its affiliates. All rights reserved.
 * SPDX-License-Identifier: GPL-2.0-only WITH Classpath-exception-2.0
 *
 * (C) Copyright Taligent, Inc. 1996, 1997 - All Rights Reserved
 * (C) Copyright IBM Corp. 1996-1998 - All Rights Reserved
 *
 * The original version of this source code and documentation is copyrighted
 * and owned by Taligent, Inc., a wholly-owned subsidiary of IBM. These
 * materials are provided under terms of a License Agreement between Taligent
 * and Sun. This technology is protected by multiple US and International
 * patents. This notice and attribution to Taligent may not be removed.
 * Taligent is a registered trademark of Taligent, Inc.
 */

//! Guest bindings for the shared Java collation implementation.

mod cursor;

use crate::runtime_cli::http_io::{GuestBytes, bytes_array};
use unjw::java::{
    JavaVersion,
    collation::{self, Data, Table, compare, key},
};
use unjw::wasm::archive_runtime::{Import, MODULE};
use wasmtime::{Caller, Linker, Result, Rooted, error::Context};

use super::{
    http::{GuestArray, char_array, char_array_from_slice, units},
    locale,
};

use crate::runtime_cli::archive::{Handle, Object, host_ref};
use std::sync::Arc;
pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    cursor::link(linker)?;
    linker.func_wrap(
        MODULE,
        Import::CollatorCompile.name(),
        |mut caller: Caller<'_, T>, array: GuestArray, release: i32| -> Result<_> {
            let rules = units(&mut caller, &array)?;
            let compiled = match data(release)?.tables.iter().find(|v| v.rules == rules) {
                Some(table) => Arc::clone(table),
                None => match Table::from_rules(rules) {
                    Ok(table) => Arc::new(table),
                    Err((message, offset)) => {
                        return Ok((
                            None,
                            Some(char_array(&mut caller, &array, message.encode_utf16())?),
                            offset,
                        ));
                    }
                },
            };
            Ok((
                Some(wasmtime::ExternRef::new(&mut caller, compiled)?),
                None,
                0,
            ))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::CollatorCompareWithRules.name(),
        |mut caller: Caller<'_, T>,
         left: GuestArray,
         right: GuestArray,
         id: i32,
         strength: i32,
         mode: i32,
         release: i32,
         custom: Option<Handle>| {
            let left = units(&mut caller, &left)?;
            let right = units(&mut caller, &right)?;
            let table = resolve(&caller, id, release, custom)?;
            Ok(compare(&table, &left, &right, strength, mode))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::CollationKeyWithRules.name(),
        |mut caller: Caller<'_, T>,
         source: GuestArray,
         id: i32,
         strength: i32,
         mode: i32,
         release: i32,
         custom: Option<Handle>| {
            let input = units(&mut caller, &source)?;
            let table = resolve(&caller, id, release, custom)?;
            char_array(&mut caller, &source, key(&table, &input, strength, mode))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::DirectoryListing.name(),
        |mut caller: Caller<'_, T>, array: GuestArray, locale: Object, release: i32| {
            // Each open gets a private copy of the embedded directory. Reuse
            // that array since a newline takes the same space as a NUL.
            let bytes = GuestBytes::new(&caller, &array, 0, array.len(&caller)? as i32)?;
            let mut buffer = vec![0; bytes.len()];
            bytes.copy_to(&mut caller, 0, &mut buffer)?;
            let mut names: Vec<_> = std::str::from_utf8(&buffer)?
                .split_terminator('\0')
                .collect();
            if names.len() > 1 {
                let parts = locale::decimal_locale(&mut caller, &locale)?;
                let data = data(release)?;
                let profile = data.profile(&parts);
                let table = &data.tables[profile.table as usize];
                let mut text = Vec::new();
                names.sort_by_cached_key(|name| {
                    text.clear();
                    text.extend(name.encode_utf16());
                    key(table, &text, profile.strength, profile.decomposition)
                });
            }
            let mut output = Vec::with_capacity(buffer.len());
            for name in names {
                output.extend_from_slice(name.as_bytes());
                output.push(b'\n');
            }
            bytes.copy_from(&mut caller, 0, &output)?;
            Ok(array)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::CollatorProfile.name(),
        |mut caller: Caller<'_, T>, locale: Object, release: i32| {
            let parts = locale::decimal_locale(&mut caller, &locale)?;
            let profile = data(release)?.profile(&parts);
            Ok((profile.table, profile.strength, profile.decomposition))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::CollatorRules.name(),
        |mut caller: Caller<'_, T>, template: GuestArray, id: i32, release: i32| {
            char_array_from_slice(&mut caller, &template, &table(id, release)?.rules)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::CollatorHash.name(),
        |id: i32, release: i32| {
            Ok(table(id, release)?.rules.iter().fold(0i32, |hash, &unit| {
                hash.wrapping_mul(31).wrapping_add(i32::from(unit))
            }))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::CollationKey.name(),
        |mut caller: Caller<'_, T>,
         source: GuestArray,
         id: i32,
         strength: i32,
         decomposition: i32,
         release: i32| {
            let text = units(&mut caller, &source)?;
            let key = key(table(id, release)?, &text, strength, decomposition);
            char_array(&mut caller, &source, key)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::CollationKeyBytes.name(),
        |mut caller: Caller<'_, T>, key: GuestArray, template: GuestArray| {
            let units = units(&mut caller, &key)?;
            let mut bytes = Vec::with_capacity(units.len() * 2);
            for unit in units {
                bytes.extend_from_slice(&unit.to_be_bytes());
            }
            bytes_array(&mut caller, &template, &bytes)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::CollatorLocales.name(),
        |caller: Caller<'_, T>,
         locale: Object,
         string: Object,
         chars: GuestArray,
         array: GuestArray,
         release: i32| {
            let data = data(release)?;
            let locales = data
                .profiles
                .iter()
                .filter(|(_, profile)| profile.available)
                .map(|(name, _)| name.splitn(4, '_'));
            locale::locale_array(caller, locale, string, chars, array, locales)
        },
    )?;
    Ok(())
}

fn resolve<T: 'static>(
    caller: &Caller<'_, T>,
    id: i32,
    release: i32,
    custom: Option<Handle>,
) -> Result<Arc<Table>> {
    match custom {
        Some(handle) => {
            host_ref::<Arc<Table>, _>(caller, &handle, "invalid rule-based collation table")
                .cloned()
        }
        None => data(release)?
            .tables
            .get(id as usize)
            .cloned()
            .context("unknown collation table"),
    }
}

fn table(id: i32, release: i32) -> Result<&'static Table> {
    data(release)?
        .tables
        .get(id as usize)
        .map(std::sync::Arc::as_ref)
        .context("unknown collation table")
}

pub(super) fn data(release: i32) -> Result<&'static Data> {
    let version = JavaVersion::from_release_i32(release)
        .ok_or_else(|| wasmtime::format_err!("collation for unsupported Java release {release}"))?;
    let data = collation::for_release(version);
    let Some(set) = crate::runtime_cli::locale_data::selection() else {
        return Ok(data);
    };
    static FILTERED: [std::sync::OnceLock<Data>; 5] = [const { std::sync::OnceLock::new() }; 5];
    Ok(FILTERED[version.index()].get_or_init(|| Data {
        tables: data.tables.clone(),
        profiles: data
            .profiles
            .iter()
            .filter(|(row, _)| crate::runtime_cli::locale_data::matches(row, '_', set))
            .map(|(row, &profile)| (row.clone(), profile))
            .collect(),
    }))
}
