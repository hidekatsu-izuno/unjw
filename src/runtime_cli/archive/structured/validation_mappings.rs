//! Compare parsed declarations, allowing documents to be split or combined.
use super::*;
use unjw_host_wasmtime::units;
use unjw_host_wasmtime::object::RootedGcExt as _;
use unjw_host_wasmtime::GuestBytes;
use wasmtime::{ArrayRef, ArrayRefPre, Val};

fn parse_set<T>(
    caller: &mut Caller<'_, T>,
    array: &GuestArray,
    candidates: bool,
    schema: bool,
    release: u16,
) -> Result<Option<abi::ValidationMappingSet>> {
    let mut set = abi::ValidationMappingSet::default();
    // The parser owns the decoded declarations. Reuse the transfer buffer
    // across documents without exposing the tail of a longer previous XML.
    let mut data = Vec::new();
    let len = array.len(&*caller)?;
    if schema && len == 0 {
        return Ok(None);
    }
    for i in 0..len {
        let value = array.get(&mut *caller, i)?;
        let Some(reference) = value.anyref().flatten() else {
            return Ok(None);
        };
        let Some(bytes) = reference.rooted_array(&mut *caller)? else {
            return Ok(None);
        };
        let view = GuestBytes::new(&*caller, &bytes, 0, bytes.len(&*caller)? as i32)?;
        if data.len() < view.len() {
            data.resize(view.len(), 0);
        }
        let data = &mut data[..view.len()];
        view.copy_to(&mut *caller, 0, data)?;
        if schema && i + 1 == len {
            if !set.set_scalar_schema(data) {
                return Ok(None);
            }
        } else if !set.append_for_release(data, release, candidates) {
            return Ok(None);
        }
    }
    Ok(Some(set))
}

pub fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::ValidationLiteral.name(),
        |mut caller: Caller<'_, T>,
         array: GuestArray,
         bits: i64,
         kind: i32,
         release: i32|
         -> Result<GuestArray> {
            let mut output = Vec::new();
            abi::append_annotation_primitive(&mut output, bits, kind as u8, release as u16);
            char_array(&mut caller, &array, output)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ValidationQuote.name(),
        |mut caller: Caller<'_, T>, value: GuestArray, release: i32| -> Result<GuestArray> {
            let input = units(&mut caller, &value)?;
            let mut output = Vec::with_capacity(input.len() + 2);
            abi::append_annotation_literal(&mut output, &input, b'"', release as u16);
            char_array(&mut caller, &value, output)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ValidationMappings.name(),
        |mut caller: Caller<'_, T>,
         supplied: GuestArray,
         linked: Option<GuestArray>,
         mask: Option<GuestArray>,
         active: i32|
         -> Result<i32> {
            let release = match (active >> 16) as u16 {
                0 => 25, // Modules generated before the release was included.
                version => version,
            };
            let active = active & 0xffff;
            let Some(mut input) = parse_set(&mut caller, &supplied, false, false, release)? else {
                return Ok(-1);
            };
            if input.is_empty() {
                return Ok(0);
            }
            if let (Some(linked), Some(mask)) = (linked, mask)
                && let Some(mut catalog) = parse_set(
                    &mut caller,
                    &linked,
                    true,
                    active & abi::VALIDATION_CUSTOM_SCALARS != 0,
                    release,
                )?
            {
                input.normalize_extended_sites(active);
                let view = GuestBytes::new(&caller, &mask, 0, mask.len(&caller)? as i32)?;
                let mut flags = vec![0; view.len()];
                view.copy_to(&mut caller, 0, &mut flags)?;
                let mut text = Vec::new();
                if catalog.select_factory(&input, &mut flags, active, &mut text) {
                    if text.is_empty() {
                        view.copy_from(&mut caller, 0, &flags)?;
                    } else {
                        // The input array is private scratch space allocated by
                        // the guest. Only replace a slot after all streams parse.
                        flags.extend_from_slice(&text);
                        let ty = mask.ty(&caller)?;
                        let pre = ArrayRefPre::new(&mut caller, ty);
                        let result = ArrayRef::new_from_i8_slice(&mut caller, &pre, &flags)?;
                        supplied.set(&mut caller, 0, Val::AnyRef(Some(result.into())))?;
                        return Ok(2);
                    }
                    return Ok(1);
                }
                return Ok(catalog.selection_failure(&input, active));
            }
            Ok(abi::ValidationMappingSet::default().selection_failure(&input, active))
        },
    )?;
    Ok(())
}
