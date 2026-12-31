//! DecimalFormat uses the same decimal pattern engine as MessageFormat.

use crate::runtime_cli::archive::object::RootedGcExt as _;
use unjw::wasm::archive_runtime::{Import, MODULE};
use wasmtime::{Caller, ExternRef, Linker, Result, error::Context};

use super::{
    GuestArray, Handle, char_array, decimal_symbols,
    number::{Decimal, Number, Parsed, Position},
    units,
};

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::DecimalFormatText.name(),
        |mut caller: Caller<'_, T>,
         reference: Handle,
         symbols: Handle,
         key: i32,
         input: Option<GuestArray>,
         template: GuestArray|
         -> Result<(Handle, GuestArray)> {
            let label = input.map(|v| units(&mut caller, &v)).transpose()?;
            let symbols = decimal_symbols::format_symbols(&caller, &symbols)?;
            let decimal = crate::runtime_cli::archive::host_ref::<Decimal, _>(
                &caller,
                &reference,
                "invalid DecimalFormat handle",
            )?;
            if let Some(label) = label {
                let mut updated = decimal.clone();
                updated.update_affix(key, &String::from_utf16_lossy(&label));
                return Ok((ExternRef::new(&mut caller, updated)?, template));
            }
            let text = match key {
                4 => decimal.localized_pattern(&symbols),
                5 => decimal.description_pattern(),
                _ => {
                    let (before, after) = decimal.affixes(&symbols, key >= 2);
                    if key % 2 == 0 { before } else { after }
                }
            };
            Ok((
                reference,
                char_array(&mut caller, &template, text.encode_utf16())?,
            ))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::DecimalFormatEqual.name(),
        |caller: Caller<'_, T>, left: Option<Handle>, right: Option<Handle>| -> Result<i32> {
            let default = Decimal::compile("#,##0.###").expect("number format defaults");
            let mut default = default;
            default.configure(
                unjw::wasm::archive_runtime::decimal_format::MAX_INTEGER,
                40,
            );
            let resolve = |r| {
                crate::runtime_cli::archive::host_ref::<Decimal, _>(
                    &caller,
                    r,
                    "invalid DecimalFormat handle",
                )
            };
            let left = left.as_ref().map(resolve).transpose()?.unwrap_or(&default);
            let right = right.as_ref().map(resolve).transpose()?.unwrap_or(&default);
            Ok(i32::from(left.equivalent(right)))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::DecimalPattern.name(),
        |mut caller: Caller<'_, T>, reference: Handle, template: GuestArray| {
            let pattern = crate::runtime_cli::archive::host_ref::<Decimal, _>(
                &caller,
                &reference,
                "invalid DecimalFormat handle",
            )?
            .pattern();
            char_array(&mut caller, &template, pattern.encode_utf16())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::CompactFormatCompile.name(),
        |mut caller: Caller<'_, T>,
         base: GuestArray,
         patterns: GuestArray,
         rules: Option<GuestArray>,
         release: i32| {
            use crate::runtime_cli::archive::object::Payload;
            let pattern = String::from_utf16_lossy(&units(&mut caller, &base)?);
            let rules = rules
                .map(|array| units(&mut caller, &array))
                .transpose()?
                .unwrap_or_default();
            let mut inputs = Vec::new();
            for index in 0..patterns.len(&caller)? {
                let entry = patterns.get(&mut caller, index)?;
                let Some(value) = entry.anyref().flatten() else {
                    let message = format!("A null compact pattern encountered at index: {index}");
                    return Ok((
                        None,
                        Some(char_array(&mut caller, &base, message.encode_utf16())?),
                    ));
                };
                let string = value
                    .rooted_struct(&mut caller)?
                    .context("invalid compact pattern")?;
                let field = string.payload_field(&mut caller, 0)?;
                let chars = field
                    .anyref()
                    .flatten()
                    .context("missing compact pattern")?
                    .rooted_array(&mut caller)?
                    .context("invalid pattern text")?;
                inputs.push(String::from_utf16_lossy(&units(&mut caller, &chars)?));
            }
            match Decimal::custom_compact(
                release,
                &pattern,
                &inputs,
                &String::from_utf16_lossy(&rules),
            ) {
                Ok(decimal) => Ok((Some(ExternRef::new(&mut caller, decimal)?), None)),
                Err(error) => Ok((None, Some(char_array(&mut caller, &base, error.message)?))),
            }
        },
    )?;
    // Format.clone() may share the immutable pattern. Copy only on mutation.
    linker.func_wrap(
        MODULE,
        Import::DecimalFormatSetting.name(),
        |mut caller: Caller<'_, T>,
         reference: Option<Handle>,
         key: i32,
         set: i32,
         value: i32|
         -> Result<(Handle, i32)> {
            let reference = if let Some(reference) = reference {
                reference
            } else {
                // User-defined NumberFormat subclasses start with the base defaults.
                let mut base = Decimal::compile("#,##0.###").expect("base number pattern");
                base.configure(
                    unjw::wasm::archive_runtime::decimal_format::MAX_INTEGER,
                    40,
                );
                ExternRef::new(&mut caller, base)?
            };
            let decimal = crate::runtime_cli::archive::host_ref::<Decimal, _>(
                &caller,
                &reference,
                "invalid DecimalFormat handle",
            )?;
            let old = decimal.setting(key).context("invalid decimal setting")?;
            if set == 0 || old == value {
                return Ok((reference, old));
            }
            let mut updated = decimal.clone();
            updated.configure(key, value);
            Ok((ExternRef::new(&mut caller, updated)?, old))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::DecimalFormatCompile.name(),
        |mut caller: Caller<'_, T>, input: GuestArray, symbols: Handle, style: i32| {
            use unjw::wasm::archive_runtime::decimal_format::{
                COMPACT_LONG, COMPACT_SHORT, LOCALIZED_PATTERN,
            };
            if matches!(style, COMPACT_SHORT | COMPACT_LONG) {
                let data = decimal_symbols::format_symbols(&caller, &symbols)?;
                let decimal = Decimal::compact_template(&data, style == COMPACT_LONG)
                    .cloned()
                    .context("no compact number patterns")?;
                return Ok((Some(ExternRef::new(&mut caller, decimal)?), None));
            }
            let compiled = match style {
                LOCALIZED_PATTERN => {
                    let data = decimal_symbols::format_symbols(&caller, &symbols)?;
                    Decimal::compile_localized(
                        &String::from_utf16_lossy(&units(&mut caller, &input)?),
                        &data,
                    )
                }
                0 => Decimal::compile(&String::from_utf16_lossy(&units(&mut caller, &input)?)),
                _ => Decimal::compile(decimal_symbols::number_pattern(&caller, &symbols, style)?),
            };
            match compiled {
                Ok(decimal) => Ok((Some(ExternRef::new(&mut caller, decimal)?), None)),
                Err(error) => Ok((None, Some(char_array(&mut caller, &input, error.message)?))),
            }
        },
    )?;
    linker.func_wrap(MODULE, Import::DecimalFields.name(), render_fields::<T>)?;
    linker.func_wrap(
        MODULE,
        Import::DecimalFormatParse.name(),
        |mut caller: Caller<'_, T>,
         reference: Handle,
         symbols: Handle,
         input: GuestArray,
         start: i32,
         integer: i32,
         exact: i32,
         release: i32|
         -> Result<(i64, i32, i32, Option<Handle>)> {
            let source = units(&mut caller, &input)?;
            let symbols = decimal_symbols::format_symbols(&caller, &symbols)?;
            let decimal = crate::runtime_cli::archive::host_ref::<Decimal, _>(
                &caller,
                &reference,
                "invalid DecimalFormat handle",
            )?;
            let parsed = source
                .get(start as usize..)
                .and_then(|tail| decimal.parse(&symbols, tail, integer != 0, exact != 0));
            // A negative tag leaves the current parse index unchanged.
            Ok(match parsed {
                Some((Parsed::Exact(text, multiplier), consumed)) => {
                    let Some((coefficient, scale)) =
                        super::super::big_decimal::parse_formatted(&text, multiplier, release)
                    else {
                        return Ok((0, -1, start, None));
                    };
                    (
                        i64::from(scale),
                        2,
                        start + consumed as i32,
                        Some(ExternRef::new(&mut caller, coefficient)?),
                    )
                }
                Some((Parsed::Primitive(Number::Int(value)), consumed)) => {
                    (value, 0, start + consumed as i32, None)
                }
                Some((Parsed::Primitive(Number::Float(value)), consumed)) => {
                    (value.to_bits() as i64, 1, start + consumed as i32, None)
                }
                None => (0, -1, start, None),
            })
        },
    )?;
    Ok(())
}

fn render_fields<T>(
    mut caller: Caller<'_, T>,
    reference: Handle,
    symbols: Handle,
    template: GuestArray,
    coefficient: Option<Handle>,
    bits: i64,
    kind: i32,
    selector: i32,
    runs: Option<Handle>,
) -> Result<(Option<GuestArray>, i32, i32)> {
    let symbols = decimal_symbols::format_symbols(&caller, &symbols)?;
    let decimal = crate::runtime_cli::archive::host_ref::<Decimal, _>(
        &caller,
        &reference,
        "invalid DecimalFormat handle",
    )?;
    let mut pos = if runs.is_some() {
        Position::all()
    } else {
        Position::new(selector)
    };
    let text = if let Some(coefficient) = coefficient {
        let value = super::super::big_integer::value(&caller, &coefficient)?;
        let digits = super::super::big_integer::render(value, 10)
            .context("decimal coefficient conversion failed")?;
        decimal.format_coefficient(&symbols, &digits, bits as i32, kind == 2, &mut pos)
    } else {
        let number = if kind == 0 {
            Number::Int(bits)
        } else {
            Number::Float(f64::from_bits(bits as u64))
        };
        decimal.format_positioned(&symbols, number, &mut pos)
    };
    let Some(text) = text else {
        return Ok((None, -1, -1));
    };
    let output = pos.units(&text);
    let (begin, end) = pos.indices(&text);
    if let Some(handle) = runs {
        let mut runs = super::attributes::runs(&caller, &handle)?;
        for (field, start, end) in pos.spans(&text) {
            runs.add(field, start, end, 0);
        }
    }
    Ok((
        Some(super::super::http::char_array_from_slice(
            &mut caller,
            &template,
            &output,
        )?),
        begin,
        end,
    ))
}
