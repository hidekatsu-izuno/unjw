//! Process-local RMI identities. These value operations open no sockets.
use crate::runtime_cli::MutexExt;
use crate::runtime_cli::archive::http::{GuestArray, char_array, string};
use unjw::wasm::archive_runtime::{Import, MODULE};
use std::{
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};
use wasmtime::{Caller, Linker, Result};

struct Sequence {
    unique: i32,
    address: i64,
    time: i64,
    count: i32,
}

fn random() -> Result<i64> {
    let mut bytes = [0; 8];
    crate::runtime_cli::entropy::rand_bytes(&mut bytes).map_err(|e| wasmtime::format_err!("{e}"))?;
    Ok(i64::from_ne_bytes(bytes))
}

fn next(kind: i32) -> Result<(i32, i64, i32, i64)> {
    static SEQUENCE: Mutex<Option<Sequence>> = Mutex::new(None);
    let mut lock = SEQUENCE.lock_unpoisoned();
    let seq = match lock.as_mut() {
        Some(seq) => seq,
        None => lock.insert(Sequence {
            unique: random()? as i32,
            address: random()?,
            time: 0,
            count: 32767,
        }),
    };
    if seq.count == 32767 {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as i64;
        seq.time = now.max(seq.time + 1);
        seq.count = -32768;
    }
    let extra = match kind {
        1 => random()?,
        2 => seq.address,
        _ => 0,
    };
    let id = (seq.unique, seq.time, seq.count, extra);
    seq.count += 1;
    Ok(id)
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::RmiMethodHash.name(),
        |mut caller: Caller<'_, T>, signature: GuestArray| -> Result<i64> {
            // JRMP hashes the writeUTF record, including its big-endian length.
            let mut bytes = Vec::new();
            unjw::java::append_write_utf(&mut bytes, &string(&mut caller, &signature)?)
                .map_err(|e| wasmtime::format_err!("{e}"))?;
            Ok(i64::from_le_bytes(
                unjw_crypto::sha1(&[&bytes])?[..8].try_into().unwrap(),
            ))
        },
    )?;
    linker.func_wrap(MODULE, Import::RmiIdentity.name(), next)?;
    linker.func_wrap(
        MODULE,
        Import::RmiIdentityText.name(),
        |mut caller: Caller<'_, T>,
         unique: i32,
         time: i64,
         count: i32,
         extra: i64,
         kind: i32,
         template: GuestArray| {
            let hex = |x: i64| {
                if x < 0 {
                    format!("-{:x}", x.unsigned_abs())
                } else {
                    format!("{x:x}")
                }
            };
            let uid = format!("{}:{}:{}", hex(unique as i64), hex(time), hex(count as i64));
            let text = match kind {
                1 => format!("[{uid}, {extra}]"),
                2 => format!("{extra:016x}:{uid}"),
                _ => uid,
            };
            char_array(&mut caller, &template, text.encode_utf16())
        },
    )?;
    Ok(())
}

#[cfg(feature = "remote-rmi")]
pub(super) fn remote<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut super::Runtime,
) -> Result<()> {
    use crate::runtime_cli::http_io::GuestBytes;
    linker.func_wrap(
        MODULE,
        Import::RemoteRmi.name(),
        move |mut caller: Caller<'_, T>,
              handle: i64,
              event: i32,
              input: GuestArray,
              output: GuestArray|
              -> Result<i64> {
            let len = input.len(&caller)?;
            wasmtime::ensure!(len <= 1_048_576, "oversized remote-rmi request");
            let mut data = vec![0; len as usize];
            GuestBytes::new(&caller, &input, 0, len as i32)?.copy_to(&mut caller, 0, &mut data)?;
            let (result, reply) = runtime(caller.data_mut())
                .remote_rmi
                .request(handle, event, &data);
            GuestBytes::new(&caller, &output, 0, reply.len() as i32)?.copy_from(
                &mut caller,
                0,
                &reply,
            )?;
            Ok(result)
        },
    )?;
    Ok(())
}
