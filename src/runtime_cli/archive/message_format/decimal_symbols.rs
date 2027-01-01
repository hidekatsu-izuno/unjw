//! Mutable Java decimal symbols initialized from the release-specific locale data.

use crate::runtime_cli::MutexExt;
use std::sync::Mutex;

use unjw::wasm::archive_runtime::{Import, MODULE};
use wasmtime::{Caller, ExternRef, Linker, Result, error::Context};

use super::{GuestArray, Handle, Object, char_array, locale, number, units};

#[derive(Clone)]
struct DecimalSymbols {
    locale: [String; 4],
    release: i32,
    characters: [u16; 10],
    texts: [Option<Vec<u16>>; 5],
    currency: Option<Vec<u16>>,
    defaults: number::Symbols,
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::DecimalSymbolsMeta.name(),
        |mut caller: Caller<'_, T>,
         reference: Handle,
         kind: i32,
         template: GuestArray|
         -> Result<Option<GuestArray>> {
            let text = {
                let s = state(&caller, &reference)?.lock_unpoisoned();
                if kind == 0 {
                    let mut parts = s.locale.clone();
                    if parts[0].is_empty() {
                        parts[0] = "und".into();
                    }
                    let tag = parts
                        .iter()
                        .filter(|p| !p.is_empty())
                        .cloned()
                        .collect::<Vec<_>>()
                        .join("-");
                    Some(tag.encode_utf16().collect())
                } else {
                    s.currency.clone()
                }
            };
            text.map(|t| char_array(&mut caller, &template, t))
                .transpose()
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::DecimalSymbolsCompare.name(),
        |caller: Caller<'_, T>, left: Handle, right: Option<Handle>| -> Result<i32> {
            let left = state(&caller, &left)?.lock_unpoisoned().clone();
            if let Some(right) = right {
                let right = state(&caller, &right)?.lock_unpoisoned();
                return Ok(i32::from(
                    left.characters == right.characters
                        && left.texts == right.texts
                        && left.locale == right.locale
                        && left.currency == right.currency,
                ));
            }
            let combine = |hash: i32, unit| hash.wrapping_mul(31).wrapping_add(unit);
            let mut hash = 1;
            for ch in left.characters {
                hash = combine(hash, i32::from(ch));
            }
            for text in left.texts {
                hash = combine(
                    hash,
                    text.into_iter().flatten().map(i32::from).fold(0, combine),
                );
            }
            Ok(hash)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::DecimalSymbolsNew.name(),
        |mut caller: Caller<'_, T>, locale: Object, release: i32| {
            let (locale, numbering) =
                locale::decimal_symbols_locale(&mut caller, &locale, release)?;
            let data = number::symbols(release, &locale);
            let symbols = DecimalSymbols {
                locale,
                release,
                currency: Some(data.texts()[3].encode_utf16().collect()),
                characters: data.numbering_characters(numbering.as_deref()),
                texts: data.texts().map(|text| Some(text.encode_utf16().collect())),
                defaults: data,
            };
            ExternRef::new(&mut caller, Mutex::new(symbols))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::DecimalSymbolsClone.name(),
        |mut caller: Caller<'_, T>, reference: Handle| {
            let symbols = state(&caller, &reference)?.lock_unpoisoned().clone();
            ExternRef::new(&mut caller, Mutex::new(symbols))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::DecimalSymbolsChar.name(),
        |caller: Caller<'_, T>, reference: Handle, key: i32, value: i32| {
            let mut symbols = state(&caller, &reference)?.lock_unpoisoned();
            let slot = symbols
                .characters
                .get_mut(key as usize)
                .context("invalid decimal symbol character")?;
            if value >= 0 {
                *slot = value as u16;
            }
            Ok(i32::from(*slot))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::DecimalSymbolsText.name(),
        |mut caller: Caller<'_, T>,
         reference: Handle,
         key: i32,
         set: i32,
         value: Option<GuestArray>,
         template: GuestArray| {
            let value = value.map(|value| units(&mut caller, &value)).transpose()?;
            let previous = {
                let mut symbols = state(&caller, &reference)?.lock_unpoisoned();
                if set != 0
                    && key == unjw::wasm::archive_runtime::decimal_format::INTERNATIONAL_CURRENCY
                {
                    let raw = value.as_ref().map(|code| String::from_utf16_lossy(code));
                    if let Some(code) = raw.as_deref()
                        && locale::currency::known(symbols.release, code)?
                    {
                        let symbol = locale::currency::localized_text(
                            symbols.release,
                            code,
                            symbols.locale.each_ref().map(String::as_str),
                            false,
                        )?;
                        symbols.texts[2] = Some(symbol.encode_utf16().collect());
                        symbols.currency = value.clone();
                    } else if symbols.release < 25 {
                        symbols.currency = None;
                    }
                }
                let slot = symbols
                    .texts
                    .get_mut(key as usize)
                    .context("invalid decimal symbol text")?;
                if set != 0 {
                    *slot = value;
                    return Ok(None);
                }
                slot.clone()
            };
            previous
                .map(|text| char_array(&mut caller, &template, text))
                .transpose()
        },
    )?;
    Ok(())
}

pub(super) fn format_symbols<T>(
    caller: &Caller<'_, T>,
    reference: &Handle,
) -> Result<number::Symbols> {
    let symbols = state(caller, reference)?.lock_unpoisoned();
    Ok(symbols
        .defaults
        .with_public(symbols.characters, &symbols.texts))
}

pub(super) fn number_pattern<T>(
    caller: &Caller<'_, T>,
    reference: &Handle,
    style: i32,
) -> Result<&'static str> {
    let symbols = state(caller, reference)?.lock_unpoisoned();
    symbols
        .defaults
        .number_pattern(style)
        .context("invalid decimal format style")
}

fn state<'a, T>(
    caller: &'a Caller<'_, T>,
    reference: &'a Handle,
) -> Result<&'a Mutex<DecimalSymbols>> {
    crate::runtime_cli::archive::host_ref(caller, &reference, "invalid decimal symbols")
}
