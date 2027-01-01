//! Standard MIDI File framing. Cursors are guest offsets into the original
//! byte array. Only the current message is copied into a new Java byte[].
use unjw::wasm::archive_runtime::{Import, MODULE};
use unjw_audio::midi::{Header, header, packet, track};
use unjw_host_wasmtime::{GuestArray, GuestBytes, bytes_array};
use wasmtime::{Caller, Linker, Result};

type Event = (i32, i32, i32, i32, Option<GuestArray>);
pub(super) fn link_header<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::MidiHeader.name(),
        |mut c: Caller<'_, T>, data: GuestArray| -> Result<Header> {
            let bytes = GuestBytes::new(&c, &data, 0, data.len(&c)? as i32)?;
            Ok(bytes
                .with_range(&mut c, 0, bytes.len(), header)?
                .unwrap_or((-1, 0, 0, 0, 0)))
        },
    )?;
    Ok(())
}

pub(super) fn link_track<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::MidiTrack.name(),
        |mut c: Caller<'_, T>, data: GuestArray, start: i32| -> Result<(i32, i32)> {
            let bytes = GuestBytes::new(&c, &data, 0, data.len(&c)? as i32)?;
            Ok(bytes
                .with_range(&mut c, 0, bytes.len(), |d| track(d, start as usize))?
                .unwrap_or((-1, -1)))
        },
    )?;
    Ok(())
}

pub(super) fn link_packet<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::MidiPacket.name(),
        |mut c: Caller<'_, T>,
         data: GuestArray,
         start: i32,
         end: i32,
         status: i32|
         -> Result<Event> {
            let bytes = GuestBytes::new(&c, &data, 0, data.len(&c)? as i32)?;
            let message = bytes.with_range(&mut c, 0, bytes.len(), |d| {
                packet(d.get(start as usize..end as usize)?, status as u8)
            })?;
            let Some((used, tick, status, payload, msg)) = message else {
                return Ok((-1, 0, 0, 0, None));
            };
            Ok((
                start + used,
                tick,
                status,
                payload,
                Some(bytes_array(&mut c, &data, &msg)?),
            ))
        },
    )?;
    Ok(())
}
