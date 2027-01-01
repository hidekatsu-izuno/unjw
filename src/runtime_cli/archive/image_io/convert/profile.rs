use super::*;
use unjw_image_color::BmpProfile;

pub(in crate::runtime_cli::archive::image_io) fn bmp_profile<T: 'static>(
    mut c: Caller<'_, T>,
    packed: GuestArray,
    template: GuestArray,
) -> Result<(GuestArray, Rooted<ExternRef>)> {
    let len = packed.len(&mut c)? as usize;
    wasmtime::ensure!(
        len <= unjw_image_color::icc::MAX_SIZE / 4,
        "oversized BMP profile"
    );
    let mut data = Vec::with_capacity(len * 4);
    let mut words = [0; 1024];
    for start in (0..len).step_by(1024) {
        let chunk = &mut words[..(len - start).min(1024)];
        packed.copy_i32_range_to_slice(&mut c, start as u32, chunk)?;
        data.extend(chunk.iter().flat_map(|word| word.to_be_bytes()));
    }

    let profile =
        BmpProfile::parse(&mut data).ok_or_else(|| wasmtime::format_err!("invalid BMP profile"))?;
    Ok((
        bytes_array(&mut c, &template, &data)?,
        ExternRef::new(&mut c, profile)?,
    ))
}

pub(in crate::runtime_cli::archive::image_io) fn bmp_pixel<T>(
    c: Caller<'_, T>,
    value: i32,
    kind: i32,
    store: i32,
    handle: Option<Rooted<ExternRef>>,
) -> Result<i32> {
    let Some(handle) = handle else {
        return Ok(unjw_image_color::linear_bmp(value, kind, store != 0));
    };

    let profile = handle
        .data(&c)?
        .and_then(|d| d.downcast_ref::<BmpProfile>());
    if kind == CMYK8 {
        profile
            .and_then(|p| p.cmyk_pixel(value, store != 0))
            .ok_or_else(|| wasmtime::format_err!("invalid CMYK transform"))
    } else {
        profile
            .and_then(|p| p.rgb_pixel(value, kind, store != 0))
            .ok_or_else(|| wasmtime::format_err!("invalid BMP transform"))
    }
}

#[allow(clippy::too_many_arguments)]
pub(in crate::runtime_cli::archive::image_io) fn color<T>(
    mut caller: Caller<'_, T>,
    profile: Option<GuestArray>,
    src: i32,
    dst: i32,
    reverse: i32,
    a: f32,
    b: f32,
    c: f32,
) -> Result<(f32, f32, f32, i32)> {
    let Some(profile) = profile else {
        let (x, y, z) = unjw_image_color::color(src, dst, a, b, c);
        return Ok((x, y, z, 1));
    };
    let len = profile.len(&caller)? as usize;

    let result = profile.with_i8_range(&mut caller, 0, len, |bytes| {
        unjw_image_color::profile_color(bytes, src, dst, reverse != 0, [a, b, c])
    })?;
    let Some([x, y, z]) = result else {
        return Ok((0., 0., 0., 0));
    };
    Ok((x, y, z, 1))
}

pub(in crate::runtime_cli::archive::image_io) fn cmyk_color<T>(
    mut caller: Caller<'_, T>,
    profile: GuestArray,
    endpoint: i32,
    reverse: i32,
    input: GuestArray,
) -> Result<Option<GuestArray>> {
    let mut values = [0f32; 4];
    let count = if reverse != 0 { 3 } else { 4 };
    input.copy_f32_range_to_slice(&mut caller, 0, &mut values[..count])?;
    let size = profile.len(&caller)? as usize;
    let Some(result) = profile.with_i8_range(&mut caller, 0, size, |data| {
        unjw_image_color::cmyk_color(data, endpoint, reverse != 0, values)
    })?
    else {
        return Ok(None);
    };
    let (result, n) = result;
    let ty = input.ty(&caller)?;
    let pre = ArrayRefPre::new(&mut caller, ty);
    let out = ArrayRef::new(&mut caller, &pre, &Val::F32(0), n as u32)?;
    out.copy_f32_range_from_slice(&mut caller, 0, &result[..n])?;
    Ok(Some(out))
}

#[cfg(test)]
mod tests {
    use super::*;
    use wasmtime::{
        ArrayType, Config, Engine, FieldType, Func, Mutability, StorageType, Store, ValType,
    };

    #[test]
    fn cmyk_guest_results_and_short_input() -> Result<()> {
        let engine = Engine::new(Config::new().wasm_gc(true))?;
        let mut store = Store::new(&engine, ());
        let array = |ty| ArrayType::new(&engine, FieldType::new(Mutability::Var, ty));
        let bytes = ArrayRefPre::new(&mut store, array(StorageType::I8));
        let floats = ArrayRefPre::new(&mut store, array(ValType::F32.into()));
        let call = Func::wrap(&mut store, cmyk_color::<()>)
            .typed::<(GuestArray, i32, i32, GuestArray), Option<GuestArray>>(&store)?;
        let mut header = [0; 132];
        header[3] = 132;
        header[16..24].copy_from_slice(b"CMYKXYZ ");
        header[36..40].copy_from_slice(b"acsp");
        let missing = ArrayRef::new_from_i8_slice(&mut store, &bytes, &header)?;
        let invalid = ArrayRef::new_from_i8_slice(&mut store, &bytes, &[])?;
        let input = ArrayRef::new(&mut store, &floats, &Val::F32(0), 3)?;
        let empty = call.call(&mut store, (missing, SRGB, 1, input))?.unwrap();
        assert_eq!(empty.len(&store)?, 0);
        assert!(floats.matches_array(&store, &empty)?);
        assert!(call.call(&mut store, (invalid, SRGB, 1, input))?.is_none());
        // The forward call reads four samples before looking at the profile.
        assert!(call.call(&mut store, (invalid, SRGB, 0, input)).is_err());
        Ok(())
    }
}
