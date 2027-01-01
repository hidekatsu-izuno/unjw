use super::*;
use unjw_image_color::icc::{MAX_SIZE, bundled, edit, identify, tag};
pub(super) use unjw_image_color::icc::{Transform, linear_rgb, supports_cmyk};

pub(super) fn link_data<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::ImageIccData.name(),
        |mut caller: Caller<'_, T>,
         id: i32,
         release: i32,
         whole: i32,
         signature: i32,
         template: GuestArray|
         -> Result<Option<GuestArray>> {
            // An empty template requests the bundled resource. Loaded and
            // edited profiles instead supply their private WasmGC byte array.
            let len = template.len(&caller)? as usize;
            if len != 0 {
                if len > MAX_SIZE {
                    return Ok(None);
                }
                let bytes = template.with_i8_range(&mut caller, 0, len, |data| {
                    if whole != 0 {
                        Some(data.to_vec())
                    } else {
                        tag(data, signature).map(<[u8]>::to_vec)
                    }
                })?;
                return bytes
                    .map(|v| bytes_array(&mut caller, &template, &v))
                    .transpose();
            }
            bundled(id, release, (whole == 0).then_some(signature))
                .map(|bytes| bytes_array(&mut caller, &template, &bytes))
                .transpose()
        },
    )?;
    Ok(())
}

pub(super) fn link_identify<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::ImageIccIdentify.name(),
        |mut caller: Caller<'_, T>, input: GuestArray| -> Result<i32> {
            let len = input.len(&caller)? as usize;
            input.with_i8_range(&mut caller, 0, len, |data| identify(data).unwrap_or(0))
        },
    )?;
    Ok(())
}

pub(super) fn link_edit<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::ImageIccEdit.name(),
        |mut caller: Caller<'_, T>,
         input: GuestArray,
         signature: i32,
         value: GuestArray|
         -> Result<Option<GuestArray>> {
            let len = value.len(&caller)? as usize;
            let size = input.len(&caller)? as usize;
            if len > MAX_SIZE || size > MAX_SIZE {
                return Ok(None);
            }
            let replacement = value.with_i8_range(&mut caller, 0, len, <[u8]>::to_vec)?;
            let result = input.with_i8_range(&mut caller, 0, size, |data| {
                edit(data, signature, &replacement)
            })?;
            result
                .map(|v| bytes_array(&mut caller, &input, &v))
                .transpose()
        },
    )?;
    Ok(())
}
