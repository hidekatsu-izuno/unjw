//! Embedded classpath data is available without a guest filesystem or a ZIP file.
use super::Runtime;
use unjw::wasm::archive_runtime::{
    Import, MODULE,
    resources::{Destination, Transfer},
};
use unjw_host_wasmtime::{GuestArray, GuestBytes, bytes_array};
use wasmtime::{ArrayRef, ArrayRefPre, Caller, Linker, Result, Val};

fn copy_parts<T>(caller: &mut Caller<'_, T>, dest: &GuestBytes, transfer: Transfer) -> Result<()> {
    let mut offset = 0;
    let mut copy = |part: &[u8]| -> Result<()> {
        dest.copy_from(&mut *caller, offset, part)?;
        offset += part.len();
        Ok(())
    };
    match transfer {
        Transfer::Parts(first, rest) => {
            copy(&first)?;
            for part in rest {
                copy(&part)?;
            }
        }
        Transfer::Blocks(mut blocks) => {
            while let Some(part) = blocks
                .next_chunk()
                .map_err(|e| wasmtime::format_err!("{e:#}"))?
            {
                copy(part)?;
            }
        }
    }
    Ok(())
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::ResourceIndex.name(),
        move |mut caller: Caller<'_, T>,
              offset: i32,
              length: i32,
              key: i64,
              template: GuestArray| {
            let bytes = runtime(caller.data_mut())
                .defined_classes
                .resources()
                .read(key, usize::try_from(offset)?, usize::try_from(length)?)
                .map_err(|e| wasmtime::format_err!("{e:#}"))?;
            let ty = template.ty(&caller)?;
            let allocator = ArrayRefPre::new(&mut caller, ty);
            ArrayRef::new_from_index_le(&mut caller, &allocator, &bytes)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ResourceBytes.name(),
        move |mut caller: Caller<'_, T>,
              offset: i32,
              length: i32,
              key: i64,
              template: GuestArray| {
            let transfer = runtime(caller.data_mut())
                .defined_classes
                .resources()
                .transfer(
                    key,
                    usize::try_from(offset)?,
                    usize::try_from(length)?,
                    Destination::New,
                )
                .map_err(|e| wasmtime::format_err!("{e:#}"))?;
            if let Transfer::Parts(first, rest) = &transfer
                && rest.is_empty()
            {
                return bytes_array(&mut caller, &template, first);
            }
            let ty = template.ty(&caller)?;
            let allocator = ArrayRefPre::new(&mut caller, ty);
            let array = match ArrayRef::new(&mut caller, &allocator, &Val::I32(0), length as u32) {
                Ok(array) => array,
                Err(error) => {
                    // Preserve the original precedence of damaged data over
                    // allocation failure, without preflighting successful reads.
                    if let Transfer::Blocks(mut blocks) = transfer {
                        while blocks
                            .next_chunk()
                            .map_err(|e| wasmtime::format_err!("{e:#}"))?
                            .is_some()
                        {}
                    }
                    return Err(error);
                }
            };
            let dest = GuestBytes::new(&caller, &array, 0, length)?;
            copy_parts(&mut caller, &dest, transfer)?;
            Ok(array)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ResourceWindow.name(),
        move |mut caller: Caller<'_, T>, array: GuestArray, offset: i32, length: i32, key: i64| {
            let dest = GuestBytes::new(&caller, &array, 0, length)?;
            let bytes = runtime(caller.data_mut())
                .defined_classes
                .resources()
                .window(key, usize::try_from(offset)?, dest.len())
                .map_err(|e| wasmtime::format_err!("{e:#}"))?;
            dest.copy_from(&mut caller, 0, &bytes)?;
            Ok(i32::try_from(bytes.len())?)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ResourceCopy.name(),
        move |mut caller: Caller<'_, T>,
              array: GuestArray,
              start: i32,
              offset: i32,
              length: i32,
              key: i64| {
            let dest = GuestBytes::new(&caller, &array, start, length)?;
            let transfer = runtime(caller.data_mut())
                .defined_classes
                .resources()
                .transfer(
                    key,
                    usize::try_from(offset)?,
                    dest.len(),
                    Destination::Existing,
                )
                .map_err(|e| wasmtime::format_err!("{e:#}"))?;
            copy_parts(&mut caller, &dest, transfer)
        },
    )?;
    Ok(())
}
