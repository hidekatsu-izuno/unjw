//! In-memory audio containers. No device, native audio library or mixer is opened.
use unjw::wasm::archive_runtime::{Import, MODULE};
use unjw_audio::{
    pcm,
    sampled::{Info, encode, inspect},
};
use unjw_host_wasmtime::{GuestArray, GuestBytes, bytes_array};
use wasmtime::{Caller, Linker, Result};

pub(super) fn link_inspect<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::SampledInspect.name(),
        |mut caller: Caller<'_, T>, data: GuestArray| -> Result<Info> {
            let bytes = GuestBytes::new(&caller, &data, 0, data.len(&caller)? as i32)?;
            Ok(bytes
                .with_range(&mut caller, 0, bytes.len(), inspect)?
                .unwrap_or_default())
        },
    )?;
    Ok(())
}

pub(super) fn link_encode<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::SampledEncode.name(),
        |mut caller: Caller<'_, T>,
         data: GuestArray,
         kind: i32,
         encoding: i32,
         rate: i32,
         bits: i32,
         channels: i32,
         big: i32|
         -> Result<Option<GuestArray>> {
            let bytes = GuestBytes::new(&caller, &data, 0, data.len(&caller)? as i32)?;
            let packed = bytes.with_range(&mut caller, 0, bytes.len(), |s| {
                encode(s, kind, encoding, rate, bits, channels, big != 0)
            })?;
            packed
                .map(|s| bytes_array(&mut caller, &data, &s))
                .transpose()
        },
    )?;
    Ok(())
}

pub(super) fn link_convert<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::SampledConvert.name(),
        |mut caller: Caller<'_, T>,
         data: GuestArray,
         count: i32,
         source: i32,
         target: i32,
         from: i32,
         to: i32,
         output: GuestArray,
         offset: i32,
         capacity: i32|
         -> Result<i32> {
            let bytes = GuestBytes::new(&caller, &data, 0, count)?;
            let destination = GuestBytes::new(&caller, &output, offset, capacity)?;
            let src_size = i64::from((source & 255) / 8) * i64::from(from);
            let dst_size = i64::from((target & 255) / 8) * i64::from(to);
            if src_size <= 0
                || dst_size <= 0
                || i64::from(count) % src_size != 0
                || i64::from(count) / src_size > i64::from(capacity) / dst_size
            {
                return Ok(-1);
            }
            let converted = bytes.with_range(&mut caller, 0, bytes.len(), |input| {
                pcm::convert(input, source, target, from, to)
            })?;
            let Some(buffer) = converted else {
                return Ok(-1);
            };
            destination.copy_from(&mut caller, 0, &buffer)?;
            Ok(buffer.len() as i32)
        },
    )?;
    Ok(())
}

pub(super) fn link_resample<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::SampledResample.name(),
        |mut caller: Caller<'_, T>,
         data: GuestArray,
         source: i32,
         target: i32,
         from: i32,
         to: i32,
         pitch: f32,
         index: f32,
         end: i32,
         output: GuestArray,
         offset: i32,
         capacity: i32|
         -> Result<(i32, f32)> {
            let bytes = GuestBytes::new(&caller, &data, 0, data.len(&caller)? as i32)?;
            let destination = GuestBytes::new(&caller, &output, offset, capacity)?;
            let Some(frame) = ((target & 255) / 8).checked_mul(to).filter(|f| *f > 0) else {
                return Ok((-1, index));
            };
            let converted = bytes.with_range(&mut caller, 0, bytes.len(), |input| {
                pcm::resample(
                    input,
                    source,
                    target,
                    from,
                    to,
                    pitch,
                    index,
                    end,
                    capacity / frame,
                )
            })?;
            let Some((buffer, next)) = converted else {
                return Ok((-1, index));
            };
            destination.copy_from(&mut caller, 0, &buffer)?;
            Ok((buffer.len() as i32, next))
        },
    )?;
    Ok(())
}
