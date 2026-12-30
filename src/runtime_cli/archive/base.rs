//! Common archive imports. Only functions that must be installed together
//! share a registration routine. Runtime state is supplied by the store.
use crate::runtime_cli::archive::object::RootedGcExt as _;
use super::*;
use std::{sync::LazyLock, time::Instant};
use wasmtime::{ArrayRef, Caller, Rooted, StructRef, bail};
use wasmtime_wasi::I32Exit;

pub(super) const fn services<T: 'static>() -> &'static [Service<T>] {
    &[
        #[cfg(feature = "swing")]
        |l, _, _, _| {
            l.func_wrap(abi::MODULE, Import::SwingRange.name(), unjw_swing::update_range)?;
            Ok(())
        },
        |l, r, _, _| display(l, r),
        |l, r, _, _| class_lookup(l, r),
        |l, _, _, _| process_charset(l),
        |l, r, _, _| console(l, r),
        |l, r, _, _| default_charset(l, r),
        |l, _, _, _| fences(l),
        |l, _, _, _| park(l),
        |l, _, _, _| clock(l),
        |l, r, _, _| arguments(l, r),
        |l, r, _, _| output_close(l, r),
        |l, r, _, _| output_bytes(l, r),
        |l, r, _, _| output_error(l, r),
        |l, r, _, _| output_text(l, r),
        |l, r, _, _| output_int(l, r),
        |l, r, _, _| output_long(l, r),
        |l, _, _, _| half(l),
        |l, _, _, _| floating_text(l),
        |l, _, _, _| exit(l),
    ]
}

fn display<T: 'static>(linker: &mut Linker<T>, _runtime: fn(&mut T) -> &mut Runtime) -> Result<()> {
    // Application classes, proxies and other late images use separate
    // linkers. Resolve their display against the same store as the entry.
    #[cfg(feature = "compiler")]
    crate::runtime_cli::browser::Display::link(_runtime, linker)?;
    #[cfg(not(feature = "compiler"))]
    linker.func_wrap(
        abi::MODULE,
        Import::BrowserExchange.name(),
        |_: Option<http::GuestArray>, _: Option<http::GuestArray>, _: Option<http::GuestArray>| {
            -1i32
        },
    )?;
    Ok(())
}

fn class_lookup<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::ResolveArchiveClassName.name(),
        move |mut caller: Caller<'_, T>, name: Rooted<StructRef>, scope: i32| {
            let Some(resolve) = runtime(caller.data_mut()).archive_class_resolver else {
                return Ok(None);
            };
            let mut result = [Val::AnyRef(None)];
            resolve.call(
                &mut caller,
                &[Val::AnyRef(Some(name.to_anyref().into())), Val::I32(scope)],
                &mut result,
            )?;
            result[0]
                .unwrap_anyref()
                .map(|class| class.rooted_struct(&mut caller))
                .transpose()
                .map(Option::flatten)
        },
    )?;
    Ok(())
}

fn process_charset<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::ProcessCharset.name(),
        move |mut caller: Caller<'_, T>, template: Rooted<ArrayRef>| {
            // Process character streams use the guest's native pipe encoding.
            http::char_array(&mut caller, &template, "UTF-8".encode_utf16())
        },
    )?;
    Ok(())
}

fn console<T: 'static>(linker: &mut Linker<T>, runtime: fn(&mut T) -> &mut Runtime) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::ConfigureConsole.name(),
        move |mut caller: Caller<'_, T>, release: i32| {
            runtime(caller.data_mut()).configure_console(release);
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ConsoleCharset.name(),
        move |mut caller: Caller<'_, T>, stream: i32, template: Rooted<ArrayRef>| {
            ensure!(matches!(stream, 1 | 2), "invalid Java standard stream");
            let name = runtime(caller.data_mut())
                .console_encoders
                .as_ref()
                .and_then(|streams| streams[stream as usize - 1].as_ref())
                .map_or("UTF-8", structured::StreamEncoder::console_name);
            http::char_array(&mut caller, &template, name.encode_utf16())
        },
    )?;
    Ok(())
}

fn default_charset<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::TextDefaultCharset.name(),
        move |mut caller: Caller<'_, T>, template: Rooted<ArrayRef>| {
            let encoding = runtime(caller.data_mut()).default_charset();
            http::char_array(&mut caller, &template, encoding.name().encode_utf16())
        },
    )?;
    Ok(())
}

fn fences<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    // Guest threads share a cooperative WasmGC store. Keep host memory
    // ordering explicit without requiring WebAssembly shared linear memory.
    use std::sync::atomic::{Ordering, fence};
    for (operation, order) in [
        (Import::FullFence, Ordering::SeqCst),
        (Import::AcquireFence, Ordering::Acquire),
        (Import::ReleaseFence, Ordering::Release),
    ] {
        linker.func_wrap(abi::MODULE, operation.name(), move || fence(order))?;
    }
    Ok(())
}

fn park<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(abi::MODULE, Import::ThreadPark.name(), |nanos: i64| {
        if nanos > 0 {
            std::thread::sleep(std::time::Duration::from_nanos(nanos as u64));
        }
    })?;
    Ok(())
}

fn clock<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(abi::MODULE, Import::SystemTime.name(), |monotonic: i32| {
        static ORIGIN: LazyLock<Instant> = LazyLock::new(Instant::now);
        if monotonic != 0 {
            ORIGIN.elapsed().as_nanos() as i64
        } else {
            crate::runtime_cli::current_time_millis()
        }
    })?;
    Ok(())
}

fn arguments<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::ArgumentCount.name(),
        move |mut caller: Caller<'_, T>| -> Result<i32> {
            Ok(i32::try_from(runtime(caller.data_mut()).arguments.len())?)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ArgumentLength.name(),
        move |mut caller: Caller<'_, T>, index: i32| -> Result<i32> {
            Ok(i32::try_from(
                runtime(caller.data_mut()).argument(index)?.len(),
            )?)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ReadArgument.name(),
        move |mut caller: Caller<'_, T>, index: i32, array: Rooted<ArrayRef>| -> Result<()> {
            let units = runtime(caller.data_mut()).argument(index)?.to_vec();
            ensure!(
                matches!(array.ty(&caller)?.element_type(), StorageType::I16)
                    && array.len(&caller)? as usize == units.len(),
                "argument destination must be a char array of the requested length"
            );
            array.copy_i16_range_from_slice(&mut caller, 0, &units)
        },
    )?;
    Ok(())
}

fn output_close<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::SystemOutputClose.name(),
        move |mut caller: Caller<'_, T>, stream: i32| -> Result<()> {
            ensure!(matches!(stream, 1 | 2), "invalid Java standard stream");
            runtime(caller.data_mut()).output_closed[stream as usize - 1] = true;
            Ok(())
        },
    )?;
    Ok(())
}

fn output_bytes<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::PrintBytes.name(),
        move |mut caller: Caller<'_, T>,
              stream: i32,
              array: Option<Rooted<ArrayRef>>,
              start: i32,
              len: i32| {
            ensure!(matches!(stream, 1 | 2), "invalid Java standard stream");
            let state = runtime(caller.data_mut());
            if state.output_closed[stream as usize - 1] {
                state.print_error[stream as usize - 1] = true;
                return Ok(());
            }
            if state.command_stream_detached(stream as usize) {
                return Ok(());
            }
            let mut failed = false;
            let mut stdout;
            let mut stderr;
            let output: &mut dyn Write = if stream == 1 {
                stdout = io::stdout().lock();
                &mut stdout
            } else {
                stderr = io::stderr().lock();
                &mut stderr
            };
            if let Some(array) = array {
                let input =
                    crate::runtime_cli::http_io::GuestBytes::new(&caller, &array, start, len)?;
                let mut buffer = [0; 16384];
                let mut copied = 0;
                while copied < input.len() {
                    let size = (input.len() - copied).min(buffer.len());
                    input.copy_to(&mut caller, copied, &mut buffer[..size])?;
                    if output.write_all(&buffer[..size]).is_err() {
                        failed = true;
                        break;
                    }
                    copied += size;
                }
            } else {
                failed = output.write_all(&[start as u8]).is_err();
            }
            failed |= output.flush().is_err();
            runtime(caller.data_mut()).print_error[stream as usize - 1] |= failed;
            Ok(())
        },
    )?;
    Ok(())
}

fn output_error<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::PrintError.name(),
        move |mut caller: Caller<'_, T>, stream: i32| {
            ensure!(matches!(stream, 1 | 2), "invalid Java standard stream");
            Ok(i32::from(
                runtime(caller.data_mut()).print_error[stream as usize - 1],
            ))
        },
    )?;
    Ok(())
}

fn output_text<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::PrintText.name(),
        move |mut caller: Caller<'_, T>,
              stream: i32,
              array: Option<Rooted<ArrayRef>>,
              mode: i32|
              -> Result<()> {
            let units = if let Some(array) = array {
                http::units(&mut caller, &array)?
            } else if mode == abi::LINE {
                Vec::new()
            } else {
                "null".encode_utf16().collect()
            };
            runtime(caller.data_mut()).print(stream, units, mode != abi::TEXT)
        },
    )?;
    Ok(())
}

fn output_int<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::PrintInt.name(),
        move |mut caller: Caller<'_, T>,
              stream: i32,
              value: i32,
              kind: i32,
              line: i32|
              -> Result<()> {
            let runtime = runtime(caller.data_mut());
            match kind {
                abi::CHARACTER => runtime.print(stream, [value as u16], line != 0),
                abi::BOOLEAN => runtime.print(
                    stream,
                    if value == 0 { "false" } else { "true" }.encode_utf16(),
                    line != 0,
                ),
                abi::INTEGER => runtime.print(stream, value.to_string().encode_utf16(), line != 0),
                _ => bail!("invalid Java print value type"),
            }
        },
    )?;
    Ok(())
}

fn output_long<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::PrintLong.name(),
        move |mut caller: Caller<'_, T>, stream: i32, value: i64, line: i32| -> Result<()> {
            runtime(caller.data_mut()).print(stream, value.to_string().encode_utf16(), line != 0)
        },
    )?;
    Ok(())
}

fn half<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::ConvertHalf.name(),
        |bits: i32, operation: i32| {
            use abi::half::*;
            match operation {
                TO_FLOAT => floating::from_half(bits as u16) as i32,
                NEXT_UP | NEXT_DOWN => i32::from(floating::adjacent_half(bits as u16, operation == NEXT_UP)),
                ULP => i32::from(floating::half_ulp(bits as u16)),
                _ => floating::to_half(bits as u32) as i16 as i32,
            }
        },
    )?;
    Ok(())
}

fn floating_text<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    for (import, convert) in [
        (
            Import::FormatFloating,
            abi::floating_text as fn(i64, bool) -> String,
        ),
        (Import::FormatLegacyFloating, abi::legacy_floating_text),
        (Import::FormatHexFloating, floating::hex),
    ] {
        linker.func_wrap(
            abi::MODULE,
            import.name(),
            move |mut caller: Caller<'_, T>, template: Rooted<ArrayRef>, bits: i64, double: i32| {
                let text = if import == Import::FormatHexFloating && double == 2 {
                    floating::half_hex(bits as u16)
                } else {
                    convert(bits, double != 0)
                };
                let bytes = text.as_bytes();
                let mut stack = [0u16; 32];
                if bytes.len() <= stack.len() && bytes.is_ascii() {
                    for (dst, &byte) in stack.iter_mut().zip(bytes) {
                        *dst = u16::from(byte);
                    }
                    http::char_array_from_slice(&mut caller, &template, &stack[..bytes.len()])
                } else {
                    http::char_array(&mut caller, &template, text.encode_utf16())
                }
            },
        )?;
    }
    linker.func_wrap(
        abi::MODULE,
        Import::WriteFloatingToChars.name(),
        move |mut caller: Caller<'_, T>,
              buffer: Rooted<ArrayRef>,
              offset: i32,
              bits: i64,
              double: i32,
              legacy: i32|
              -> Result<i32> {
            let text = if legacy != 0 {
                abi::legacy_floating_text(bits, double != 0)
            } else {
                abi::floating_text(bits, double != 0)
            };
            let bytes = text.as_bytes();
            let len = bytes.len();
            let start = usize::try_from(offset)?;
            let cap = buffer.len(&caller)? as usize;
            if start.saturating_add(len) > cap {
                return Ok(-(len as i32));
            }
            let mut stack = [0u16; 32];
            if len <= stack.len() && bytes.is_ascii() {
                for (dst, &byte) in stack.iter_mut().zip(bytes) {
                    *dst = u16::from(byte);
                }
                buffer.copy_i16_range_from_slice(&mut caller, offset as u32, &stack[..len])?;
            } else {
                let units: Vec<u16> = text.encode_utf16().collect();
                if start.saturating_add(units.len()) > cap {
                    return Ok(-(units.len() as i32));
                }
                buffer.copy_i16_range_from_slice(&mut caller, offset as u32, &units)?;
                return Ok(units.len() as i32);
            }
            Ok(len as i32)
        },
    )?;
    Ok(())
}

fn exit<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::Exit.name(),
        |status: i32| -> Result<()> { Err(I32Exit(status & 255).into()) },
    )?;
    Ok(())
}
