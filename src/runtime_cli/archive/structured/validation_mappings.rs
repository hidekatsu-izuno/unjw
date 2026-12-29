//! Compare parsed declarations, allowing documents to be split or combined.
use super::*;
use crate::runtime_cli::archive::object::RootedGcExt as _;
use crate::runtime_cli::http_io::GuestBytes;

fn parse_set<T>(
    caller: &mut Caller<'_, T>,
    array: &GuestArray,
    candidates: bool,
) -> Result<Option<abi::ValidationMappingSet>> {
    let mut set = abi::ValidationMappingSet::default();
    for i in 0..array.len(&*caller)? {
        let value = array.get(&mut *caller, i)?;
        let Some(reference) = value.anyref().flatten() else {
            return Ok(None);
        };
        let Some(bytes) = reference.rooted_array(&mut *caller)? else {
            return Ok(None);
        };
        let view = GuestBytes::new(&*caller, &bytes, 0, bytes.len(&*caller)? as i32)?;
        let mut data = vec![0; view.len()];
        view.copy_to(&mut *caller, 0, &mut data)?;
        let valid = if candidates {
            set.append_candidate(&data)
        } else {
            set.append(&data)
        };
        if !valid {
            return Ok(None);
        }
    }
    Ok(Some(set))
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::ValidationMappings.name(),
        |mut caller: Caller<'_, T>,
         supplied: GuestArray,
         linked: Option<GuestArray>,
         mask: Option<GuestArray>,
         active: i32|
         -> Result<i32> {
            let Some(input) = parse_set(&mut caller, &supplied, false)? else {
                return Ok(-1);
            };
            if input.is_empty() {
                return Ok(0);
            }
            if let (Some(linked), Some(mask)) = (linked, mask)
                && let Some(catalog) = parse_set(&mut caller, &linked, true)?
            {
                let view = GuestBytes::new(&caller, &mask, 0, mask.len(&caller)? as i32)?;
                let mut flags = vec![0; view.len()];
                view.copy_to(&mut caller, 0, &mut flags)?;
                if catalog.select(&input, &mut flags, active & 1 != 0, active & 2 != 0) {
                    view.copy_from(&mut caller, 0, &flags)?;
                    return Ok(1);
                }
            }
            Ok(-2)
        },
    )?;
    Ok(())
}
