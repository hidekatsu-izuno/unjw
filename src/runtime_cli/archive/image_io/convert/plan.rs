//! ColorConvertOp snapshot. Resolve profile identity and parse edited
//! matrix/TRC data once per filter call, outside the scanline loop.
use super::*;
use crate::runtime_cli::archive::object::RootedGcExt as _;
use std::sync::Arc;

pub(in crate::runtime_cli::archive::image_io) fn link<T: 'static>(
    linker: &mut Linker<T>,
) -> Result<()> {
    linker.func_wrap(MODULE, Import::ImageIccPlan.name(), prepare::<T>)?;
    linker.func_wrap(MODULE, Import::ImageIccRow.name(), row::<T>)?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn prepare<T>(
    mut c: Caller<'_, T>,
    src_sizes: GuestArray,
    dst_sizes: GuestArray,
    ids: GuestArray,
    profiles: GuestArray,
    src: i32,
    dst: i32,
    flags: i32,
) -> Result<Option<Rooted<ExternRef>>> {
    let Some(source) = read_layout(&mut c, src_sizes, src, flags)? else {
        return Ok(None);
    };
    let Some(target) = read_layout(&mut c, dst_sizes, dst, flags >> 2)? else {
        return Ok(None);
    };
    let count = ids.len(&c)?;
    if profiles.len(&c)? != count + 2 {
        return Ok(None);
    }
    let mut path = ColorPlan::new(source, target);
    let mut previous: Option<GuestArray> = None;
    for i in 0..count + 2 {
        let id = if i == 0 {
            src
        } else if i == count + 1 {
            dst
        } else {
            let Val::I32(id) = ids.get(&mut c, i - 1)? else {
                return Ok(None);
            };
            id
        };
        if !ColorPlan::accepts(id) {
            return Ok(None);
        }
        let value = profiles.get(&mut c, i)?;
        let Val::AnyRef(reference) = value else {
            return Ok(None);
        };
        let data = match reference {
            Some(r) => Some(r.unwrap_rooted_array(&mut c)?),
            None => None,
        };
        // An auto-created image and the last explicit profile normally
        // reference the same object. Do not run that transform twice.
        if path.last_id() == Some(id)
            && match (&previous, &data) {
                (None, None) => true,
                (Some(a), Some(b)) => Rooted::ref_eq(&c, a, b)?,
                _ => false,
            }
        {
            continue;
        }

        let added = if let Some(bytes) = &data
            && ColorPlan::uses_profile_data(id)
        {
            let len = bytes.len(&c)? as usize;
            bytes.with_i8_range(&mut c, 0, len, |raw| path.push(id, Some(raw)))?
        } else {
            path.push(id, None)
        };
        if added.is_none() {
            return Ok(None);
        }
        previous = data;
    }
    Ok(Some(ExternRef::new(&mut c, Arc::new(path))?))
}

fn row<T>(
    c: Caller<'_, T>,
    input: GuestArray,
    output: GuestArray,
    handle: Rooted<ExternRef>,
) -> Result<i32> {
    let Some(plan) = handle
        .data(&c)?
        .and_then(|d| d.downcast_ref::<Arc<ColorPlan>>())
        .cloned()
    else {
        return Ok(0);
    };
    apply(c, input, output, &plan)
}
