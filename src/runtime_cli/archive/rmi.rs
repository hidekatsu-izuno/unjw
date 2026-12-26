//! Single-operation JRMP calls to registries and application services.
//! The host decodes registry references and transport headers. Guest Java
//! object streams handle application arguments, results and exceptions.
mod dgc;
mod server;
pub(super) use dgc::Leases;
pub(super) use server::Registries;

use super::{
    command_line::strings,
    crypto::socket::{Socket, connected},
    http::{GuestArray, char_array, units},
};
use crate::runtime_cli::http_io::{GuestBytes, bytes_array};
use unjw::wasm::archive_runtime::{self as abi, Import};
use std::time::Duration;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    time::timeout,
};
use wasmtime::{Caller, ExternRef, Linker, Result, Rooted, StructRef};
use wasmtime_wasi::runtime::in_tokio;

const STREAM_HEADER: &[u8] = b"\xac\xed\x00\x05";
const CONNECT: i32 = 1;
const IO: i32 = 2;
const DECODE: i32 = 3;
const MISSING: i32 = 4;
const DUPLICATE: i32 = 5;
const MARSHAL: i32 = 6;
const EXCEPTIONAL: i32 = 7;
const LIMIT: u64 = 16 * 1024 * 1024;

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut super::Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::RmiListenWritable.name(),
        move |mut caller: Caller<'_, T>, port: i32| {
            runtime(caller.data_mut())
                .rmi_registries
                .create(port)
                .unwrap_or(0)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RmiStop.name(),
        move |mut caller: Caller<'_, T>, port: i32| {
            runtime(caller.data_mut()).rmi_registries.stop(port);
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RmiDgcRegister.name(),
        move |mut caller: Caller<'_, T>, token: GuestArray| -> Result<_> {
            let size = token.len(&caller)? as usize;
            let token = GuestBytes::new(&caller, &token, 0, size as i32)?.with_range(
                &mut caller,
                0,
                size,
                <[u8]>::to_vec,
            )?;
            let lease = runtime(caller.data_mut())
                .rmi_leases
                .acquire(token, false, None);
            lease
                .map(|lease| ExternRef::new(&mut caller, lease))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RmiDgcTls.name(),
        move |mut caller: Caller<'_, T>,
              token: GuestArray,
              handle: Option<Rooted<ExternRef>>|
              -> Result<_> {
            let size = token.len(&caller)? as usize;
            let token = GuestBytes::new(&caller, &token, 0, size as i32)?.with_range(
                &mut caller,
                0,
                size,
                <[u8]>::to_vec,
            )?;
            let initial = handle
                .as_ref()
                .map(|h| super::crypto::socket::tls_client(&caller, h))
                .transpose()?;
            let lease = runtime(caller.data_mut())
                .rmi_leases
                .acquire(token, true, initial);
            lease
                .map(|lease| ExternRef::new(&mut caller, lease))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RmiDgcActive.name(),
        |caller: Caller<'_, T>, handle: Option<Rooted<ExternRef>>| -> Result<i32> {
            let Some(handle) = handle else { return Ok(0) };
            let owner =
                crate::runtime_cli::archive::host_ref_opt::<dgc::Owner, _>(&caller, &handle)?;
            Ok(i32::from(owner.is_some_and(|sender| !sender.is_closed())))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RmiDgcStream.name(),
        |mut caller: Caller<'_, T>,
         token: GuestArray,
         handle: Option<Rooted<ExternRef>>|
         -> Result<_> {
            let Some(handle) = handle else {
                return Ok(None);
            };
            let Some(socket) = super::crypto::socket::retain_socket(&caller, &handle)? else {
                return Ok(None);
            };
            let token = copy_bytes(&mut caller, &token)?;
            dgc::acquire_stream(token, socket)
                .map(|lease| ExternRef::new(&mut caller, lease))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RmiRegistryList.name(),
        |mut caller: Caller<'_, T>,
         chars: GuestArray,
         port: i32,
         handle: Option<Rooted<ExternRef>>,
         array: GuestArray,
         string: Rooted<StructRef>|
         -> Result<_> {
            let host = String::from_utf16_lossy(&units(&mut caller, &chars)?);
            let result = in_tokio(call(
                &host,
                port,
                handle.as_ref().map(|h| connected(&caller, h)).transpose()?,
                1,
                &[],
            ))
            .and_then(|bytes| decode(reply(&bytes)?).ok_or(DECODE));
            match result {
                Ok(values) => Ok((0, Some(strings(&mut caller, chars, array, string, values)?))),
                Err(status) => Ok((status, None)),
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RmiRegistryBind.name(),
        |mut caller: Caller<'_, T>,
         chars: GuestArray,
         port: i32,
         handle: Option<Rooted<ExternRef>>,
         op: i32,
         stream: GuestArray|
         -> Result<i32> {
            if !matches!(op, 0 | 3) {
                return Ok(MARSHAL);
            }
            let host = String::from_utf16_lossy(&units(&mut caller, &chars)?);
            let size = stream.len(&caller)? as usize;
            let data = GuestBytes::new(&caller, &stream, 0, size as i32)?.with_range(
                &mut caller,
                0,
                size,
                <[u8]>::to_vec,
            )?;
            let Some(args) = data.strip_prefix(STREAM_HEADER) else {
                return Ok(MARSHAL);
            };
            Ok(
                match in_tokio(call(
                    &host,
                    port,
                    handle.as_ref().map(|h| connected(&caller, h)).transpose()?,
                    op,
                    args,
                ))
                .as_deref()
                .map_err(|e| *e)
                .and_then(reply)
                {
                    Ok([]) => 0,
                    Ok(_) => DECODE,
                    Err(status) => status,
                },
            )
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RmiRegistryCall.name(),
        |mut caller: Caller<'_, T>,
         chars: GuestArray,
         port: i32,
         handle: Option<Rooted<ExternRef>>,
         operation: i32,
         key: GuestArray,
         target: Option<GuestArray>,
         target_port: i32|
         -> Result<_> {
            let host = String::from_utf16_lossy(&units(&mut caller, &chars)?);
            let name = units(&mut caller, &key)?;
            let endpoint = target.as_ref().map(|h| units(&mut caller, h)).transpose()?;
            let result = in_tokio(named_call(
                &host,
                port,
                handle.as_ref().map(|h| connected(&caller, h)).transpose()?,
                operation,
                name,
                endpoint,
                target_port,
            ));
            match result {
                Ok(Some((host, port))) => {
                    Ok((0, Some(char_array(&mut caller, &chars, host)?), port))
                }
                Ok(None) => Ok((0, None, 0)),
                Err(status) => Ok((status, None, 0)),
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RmiLookup.name(),
        |mut caller: Caller<'_, T>,
         chars: GuestArray,
         port: i32,
         handle: Option<Rooted<ExternRef>>,
         key: GuestArray,
         array: GuestArray,
         string: Rooted<StructRef>,
         bytes: GuestArray|
         -> Result<_> {
            let host = String::from_utf16_lossy(&units(&mut caller, &chars)?);
            let name = units(&mut caller, &key)?;
            let args = encode_name(name);
            let result = in_tokio(call(
                &host,
                port,
                handle.as_ref().map(|h| connected(&caller, h)).transpose()?,
                2,
                &args,
            ));
            let raw = match result {
                Ok(raw) => raw,
                Err(status) => return Ok((status, None, 0, None, None, 0)),
            };
            let response = match reply(&raw) {
                Ok(body) => body,
                Err(status) => return Ok((status, None, 0, None, None, 0)),
            };
            // Retain the return UID until lease registration.
            GuestBytes::new(&caller, &bytes, 0, 14)?.copy_from(&mut caller, 0, &raw[8..22])?;
            if let Some((host, port, tls)) = read_stub(response) {
                return Ok((
                    0,
                    Some(char_array(&mut caller, &chars, host)?),
                    port,
                    None,
                    None,
                    i32::from(tls),
                ));
            }
            // Full streams carry the static stub name (empty for a proxy)
            // and an optional factory name. Both are checked by the guest
            // before it reads the original stream with all handles intact.
            let (stub, factory) = if let Some((interfaces, payload)) = proxy_parts(response) {
                if let Some((host, port, id, transport)) = reference(payload) {
                    let Some(token) = ref_token(&host, port, &id) else {
                        return Ok((DECODE, None, 0, None, None, 0));
                    };
                    let names = strings(&mut caller, chars, array, string, interfaces)?;
                    return Ok((
                        0,
                        None,
                        0,
                        Some(names),
                        Some(bytes_array(&mut caller, &bytes, &token)?),
                        transport,
                    ));
                }
                let Some(name) = application_factory(payload) else {
                    return Ok((DECODE, None, 0, None, None, 0));
                };
                (Vec::new(), Some(name))
            } else if let Some(parts) = static_stub(response) {
                parts
            } else {
                return Ok((DECODE, None, 0, None, None, 0));
            };
            let stub = char_array(&mut caller, &chars, stub)?;
            let names = factory
                .map(|name| strings(&mut caller, chars, array, string, vec![name]))
                .transpose()?;
            let stream = [STREAM_HEADER, response].concat();
            Ok((
                0,
                Some(stub),
                0,
                names,
                Some(bytes_array(&mut caller, &bytes, &stream)?),
                0,
            ))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RmiInvokeTracked.name(),
        guest_invoke::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RmiDgcAck.name(),
        |mut caller: Caller<'_, T>,
         token: GuestArray,
         handle: Option<Rooted<ExternRef>>,
         uid: GuestArray|
         -> Result<()> {
            let token = copy_bytes(&mut caller, &token)?;
            let Some((host, port, _)) = token_parts(&token) else {
                return Ok(());
            };
            acknowledge(caller, host, port, handle, uid)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RmiRegistryAck.name(),
        |mut caller: Caller<'_, T>,
         chars: GuestArray,
         port: i32,
         handle: Option<Rooted<ExternRef>>,
         uid: GuestArray| {
            let host = String::from_utf16_lossy(&units(&mut caller, &chars)?);
            acknowledge(caller, &host, port, handle, uid)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RmiRefParts.name(),
        |mut caller: Caller<'_, T>, token: GuestArray, chars: GuestArray| -> Result<_> {
            let size = token.len(&caller)? as usize;
            let (host, port) = GuestBytes::new(&caller, &token, 0, size as i32)?
                .with_range(&mut caller, 0, size, |bytes| {
                    let (host, port, _) = token_parts(bytes)?;
                    Some((host.encode_utf16().collect::<Vec<_>>(), port))
                })?
                .ok_or_else(|| wasmtime::format_err!("invalid RMI reference"))?;
            Ok((char_array(&mut caller, &chars, host)?, port))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RmiRefToken.name(),
        |mut caller: Caller<'_, T>, chars: GuestArray, port: i32, id: GuestArray| -> Result<_> {
            let host = units(&mut caller, &chars)?;
            if id.len(&caller)? != 22
                || !(1..=65535).contains(&port)
                || host.is_empty()
                || host.contains(&0)
            {
                return Ok(None);
            }
            let mut object = [0; 22];
            GuestBytes::new(&caller, &id, 0, 22)?.copy_to(&mut caller, 0, &mut object)?;
            let Some(token) = ref_token(&host, port, &object) else {
                return Ok(None);
            };
            Ok(Some(bytes_array(&mut caller, &id, &token)?))
        },
    )?;
    Ok(())
}

// RegistryImpl_Stub -> RemoteStub -> RemoteObject, with the JDK serial UIDs,
// no serial fields and null codebase annotations. Only RemoteObject has
// custom data. Never resolve or instantiate a class named by the peer.
const REGISTRY_DESC: &[u8] =
    b"\x73\x72\x00\x22sun.rmi.registry.RegistryImpl_Stub\x64\xad\x7b\xdf\x29\x4c\x5a\xba";
const STUB_BASE: &[u8] = b"\x02\x00\x00\x70\x78\
    \x72\x00\x1ajava.rmi.server.RemoteStub\xe9\xfe\xdc\xc9\x8b\xe1\x65\x1a\x02\x00\x00\x70\x78\
    \x72\x00\x1cjava.rmi.server.RemoteObject\xd3\x61\xb4\x91\x0c\x61\x33\x1e\x03\x00\x00\x70\x78\x70";

fn write_stub(
    request: &mut Vec<u8>,
    host: Vec<u16>,
    port: i32,
    tls: bool,
    result: bool,
) -> std::result::Result<(), i32> {
    if !(1..=65535).contains(&port) {
        return Err(MARSHAL);
    }
    let mut data = if tls {
        b"\x00\x0bUnicastRef2\x01".to_vec()
    } else {
        b"\x00\x0aUnicastRef".to_vec()
    };
    let mut encoded = Vec::new();
    unjw::java::append_modified_utf8(&mut encoded, host);
    data.extend(
        u16::try_from(encoded.len())
            .map_err(|_| MARSHAL)?
            .to_be_bytes(),
    );
    data.extend(encoded);
    data.extend(port.to_be_bytes());
    request.extend(REGISTRY_DESC);
    request.extend(STUB_BASE);
    if tls {
        // ObjectOutputStream flushes primitive block data around writeObject.
        write_blocks(request, &data);
        request.extend(TLS_FACTORY);
        data.clear();
    }
    data.extend([0; 22]); // well-known registry ObjID
    data.push(u8::from(result));
    write_blocks(request, &data);
    request.push(0x78);
    Ok(())
}

fn write_blocks(request: &mut Vec<u8>, data: &[u8]) {
    for chunk in data.chunks(1024) {
        if chunk.len() <= 255 {
            request.extend([0x77, chunk.len() as u8]);
        } else {
            request.push(0x7a);
            request.extend((chunk.len() as u32).to_be_bytes());
        }
        request.extend(chunk);
    }
}

fn read_stub(bytes: &[u8]) -> Option<(Vec<u16>, i32, bool)> {
    let (host, port, id, transport) =
        reference(bytes.strip_prefix(REGISTRY_DESC)?.strip_prefix(STUB_BASE)?)?;
    (id == [0; 22]).then_some((host, port, transport == abi::rmi::LOOKUP_TLS))
}

// Generated stubs have no persistent fields and extend RemoteStub
// directly. Validate the entire layout and endpoint before guest decoding.
// The guest checks the archive class and its serialVersionUID.
fn static_stub(bytes: &[u8]) -> Option<(Vec<u16>, Option<Vec<u16>>)> {
    let mut desc = bytes.strip_prefix(b"\x73\x72")?;
    let length = u16::from_be_bytes(desc.split_off(..2)?.try_into().ok()?);
    let name = unjw::java::modified_utf8(desc.split_off(..usize::from(length))?).ok()?;
    if !String::from_utf16(&name).ok()?.ends_with("_Stub") {
        return None;
    }
    desc.split_off(..8)?;
    let payload = desc.strip_prefix(STUB_BASE)?;
    if reference(payload).is_some() {
        // Standard registry references must pass read_stub's ObjID check.
        if bytes.starts_with(REGISTRY_DESC) {
            return None;
        }
        return Some((name, None));
    }
    Some((name, Some(application_factory(payload)?)))
}

// Format 1 splits the endpoint and ObjID around a serialized factory.
// Only accept the fieldless JDK TLS factory with a null codebase.
const TLS_FACTORY: &[u8] = b"\x73\x72\x00\x27javax.rmi.ssl.SslRMIClientSocketFactory\x8c\xaa\xb4\xbb\x81\x85\x25\x0f\x02\x00\x00\x70\x78\x70";

fn reference(mut bytes: &[u8]) -> Option<(Vec<u16>, i32, [u8; 22], i32)> {
    let mut factory_at = None;
    let mut data = Vec::new();
    loop {
        let length = match bytes.split_off_first()? {
            0x77 => usize::from(*bytes.split_off_first()?),
            0x7a => u32::from_be_bytes(bytes.split_off(..4)?.try_into().ok()?) as usize,
            0x73 if factory_at.is_none() => {
                bytes = bytes.strip_prefix(&TLS_FACTORY[1..])?;
                factory_at = Some(data.len());
                continue;
            }
            0x78 => break,
            _ => return None,
        };
        if length == 0 || length + data.len() > 65535 + 64 {
            return None;
        }
        data.extend_from_slice(bytes.split_off(..length)?);
    }
    if !bytes.is_empty() {
        return None;
    }
    let (mut data, transport) = if let Some(offset) = factory_at {
        if data.len() != offset + 23 {
            return None;
        }
        (
            data.strip_prefix(b"\x00\x0bUnicastRef2\x01")?,
            abi::rmi::LOOKUP_TLS,
        )
    } else if let Some(rest) = data.strip_prefix(b"\x00\x0aUnicastRef") {
        (rest, 0)
    } else {
        (
            data.strip_prefix(b"\x00\x0bUnicastRef2\x00")?,
            abi::rmi::LOOKUP_REF2_PLAIN,
        )
    };
    let length = usize::from(u16::from_be_bytes(data.split_off(..2)?.try_into().ok()?));
    let host = unjw::java::modified_utf8(data.split_off(..length)?).ok()?;
    let port = i32::from_be_bytes(data.split_off(..4)?.try_into().ok()?);
    if host.is_empty()
        || host.contains(&0)
        || !(1..=65535).contains(&port)
        || data.len() != 23
        || data[22] != 1
    {
        return None;
    }
    Some((host, port, data[..22].try_into().ok()?, transport))
}

fn encode_name(name: Vec<u16>) -> Vec<u8> {
    let mut args = Vec::new();
    let mut key = Vec::new();
    unjw::java::append_modified_utf8(&mut key, name);
    if let Ok(n) = u16::try_from(key.len()) {
        args.push(0x74);
        args.extend(n.to_be_bytes());
    } else {
        args.push(0x7c);
        args.extend((key.len() as u64).to_be_bytes());
    }
    args.extend(key);
    args
}

async fn named_call(
    host: &str,
    port: i32,
    socket: Option<&Socket>,
    op: i32,
    name: Vec<u16>,
    target: Option<Vec<u16>>,
    target_port: i32,
) -> std::result::Result<Option<(Vec<u16>, i32)>, i32> {
    let tls = op & abi::rmi::TLS_TARGET != 0;
    let op = op & !abi::rmi::TLS_TARGET;
    let mut args = encode_name(name);
    match op {
        0 | 3 => write_stub(
            &mut args,
            target
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| "localhost".encode_utf16().collect()),
            target_port,
            tls,
            false,
        )?,
        2 | 4 if !tls => (),
        _ => return Err(MARSHAL),
    }
    let response = call(host, port, socket, op, &args).await?;
    let body = reply(&response)?;
    match op {
        2 => read_stub(body)
            .and_then(|(host, port, tls)| (!tls).then_some(Some((host, port))))
            .ok_or(DECODE),
        _ if body.is_empty() => Ok(None),
        _ => Err(DECODE),
    }
}

async fn call(
    host: &str,
    port: i32,
    socket: Option<&Socket>,
    operation: i32,
    args: &[u8],
) -> std::result::Result<Vec<u8>, i32> {
    exchange(
        host,
        port,
        socket,
        &[0; 22],
        operation,
        4905912898345647071,
        args,
    )
    .await
}

async fn exchange(
    host: &str,
    port: i32,
    socket: Option<&Socket>,
    id: &[u8; 22],
    operation: i32,
    hash: i64,
    args: &[u8],
) -> std::result::Result<Vec<u8>, i32> {
    // SingleOpProtocol, Call, ObjectOutputStream header, block of 34 bytes:
    // ObjID, operation and interface or method hash.
    let mut request = b"JRMI\x00\x02\x4c\x50\xac\xed\x00\x05\x77\x22".to_vec();
    request.extend(id);
    request.extend(operation.to_be_bytes());
    request.extend(hash.to_be_bytes());
    send(host, port, socket, &request, args).await
}

fn acknowledge<T: 'static>(
    mut caller: Caller<'_, T>,
    host: &str,
    port: i32,
    handle: Option<Rooted<ExternRef>>,
    uid: GuestArray,
) -> Result<()> {
    if uid.len(&caller)? != 14 {
        return Ok(());
    }
    let uid = copy_bytes(&mut caller, &uid)?;
    let socket = handle.as_ref().map(|h| connected(&caller, h)).transpose()?;
    // SingleOpProtocol accepts DGCAck followed directly by UID.write.
    // Failure to acknowledge cannot invalidate a completed call.
    let _ = in_tokio(send(host, port, socket, b"JRMI\x00\x02\x4c\x54", &uid));
    Ok(())
}

async fn send(
    host: &str,
    port: i32,
    socket: Option<&Socket>,
    request: &[u8],
    args: &[u8],
) -> std::result::Result<Vec<u8>, i32> {
    if !crate::runtime_cli::network::allowed() {
        return Err(CONNECT);
    }
    if let Some(socket) = socket {
        let response = timeout(
            Duration::from_secs(10),
            socket.request_response(request, args, LIMIT as usize + 1),
        )
        .await
        .map_err(|_| IO)?
        .map_err(|_| IO)?;
        return if response.len() as u64 > LIMIT {
            Err(DECODE)
        } else {
            Ok(response)
        };
    }
    let host = host
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(host);
    let host = if host.is_empty() { "localhost" } else { host };
    let Ok(port @ 1..) = u16::try_from(port) else {
        return Err(CONNECT);
    };
    let mut socket = timeout(Duration::from_secs(5), async {
        let addresses = crate::runtime_cli::network::endpoints((host, port)).await?;
        TcpStream::connect(addresses.as_slice()).await
    })
    .await
    .map_err(|_| CONNECT)?
    .map_err(|_| CONNECT)?;
    let mut response = Vec::new();
    timeout(Duration::from_secs(10), async {
        socket.write_all(request).await?;
        socket.write_all(args).await?;
        socket.take(LIMIT + 1).read_to_end(&mut response).await
    })
    .await
    .map_err(|_| IO)?
    .map_err(|_| IO)?;
    if response.len() as u64 > LIMIT {
        return Err(DECODE);
    }
    Ok(response)
}

fn reply(bytes: &[u8]) -> std::result::Result<&[u8], i32> {
    let bytes = bytes
        .strip_prefix(b"\x51\xac\xed\x00\x05\x77\x0f")
        .ok_or(DECODE)?;
    let body = bytes.get(15..).ok_or(DECODE)?;
    match bytes[0] {
        1 => Ok(body),
        2 if body.starts_with(b"\x73\x72\x00\x1ajava.rmi.NotBoundException") => Err(MISSING),
        2 if body.starts_with(b"\x73\x72\x00\x1ejava.rmi.AlreadyBoundException") => Err(DUPLICATE),
        _ => Err(DECODE),
    }
}

fn decode(mut bytes: &[u8]) -> Option<Vec<Vec<u16>>> {
    bytes = bytes.strip_prefix(b"\x75\x72\x00\x13[Ljava.lang.String;")?;
    // String[] serialVersionUID, SC_SERIALIZABLE, no fields, null codebase,
    // end of class annotation and null superclass.
    bytes = bytes.strip_prefix(&(-5921575005990323385_i64).to_be_bytes()[..])?;
    bytes = bytes.strip_prefix(b"\x02\x00\x00\x70\x78\x70")?;
    let count = u32::from_be_bytes(bytes.split_off(..4)?.try_into().ok()?) as usize;
    if count > 100_000 || count > bytes.len() / 3 {
        return None;
    }
    let mut values = Vec::with_capacity(count);
    for _ in 0..count {
        let length = match bytes.split_off_first()? {
            0x74 => usize::from(u16::from_be_bytes(bytes.split_off(..2)?.try_into().ok()?)),
            0x7c => {
                usize::try_from(u64::from_be_bytes(bytes.split_off(..8)?.try_into().ok()?)).ok()?
            }
            _ => return None,
        };
        values.push(unjw::java::modified_utf8(bytes.split_off(..length)?).ok()?);
    }
    bytes.is_empty().then_some(values)
}

// TC_PROXYCLASSDESC with the standard Proxy.h field and an RMI handler.
const HANDLER:&[u8]=b"pxr\x00\x17java.lang.reflect.Proxy\xe1\x27\xda\x20\xcc\x10\x43\xcb\x02\x00\x01L\x00\x01ht\x00\x25Ljava/lang/reflect/InvocationHandler;pxp\
    sr\x00\x2djava.rmi.server.RemoteObjectInvocationHandler\x00\x00\x00\x00\x00\x00\x00\x02\x02\x00\x00px\
    r\x00\x1cjava.rmi.server.RemoteObject\xd3\x61\xb4\x91\x0c\x61\x33\x1e\x03\x00\x00pxp";

fn proxy_parts(bytes: &[u8]) -> Option<(Vec<Vec<u16>>, &[u8])> {
    let mut bytes = bytes.strip_prefix(b"\x73\x7d")?;
    let count = u32::from_be_bytes(bytes.split_off(..4)?.try_into().ok()?);
    if !(1..=256).contains(&count) {
        return None;
    }
    let mut names = Vec::new();
    for _ in 0..count {
        let n = u16::from_be_bytes(bytes.split_off(..2)?.try_into().ok()?) as usize;
        let interface = unjw::java::modified_utf8(bytes.split_off(..n)?).ok()?;
        if interface.is_empty() || names.contains(&interface) {
            return None;
        }
        names.push(interface);
    }
    Some((names, bytes.strip_prefix(HANDLER)?))
}

// Read just enough of the endpoint to identify the factory. The guest
// checks the class against the client archive before opening the stream.
fn application_factory(mut bytes: &[u8]) -> Option<Vec<u16>> {
    let mut data = Vec::new();
    while matches!(bytes.first(), Some(0x77 | 0x7a)) {
        let size = if *bytes.split_off_first()? == 0x77 {
            usize::from(*bytes.split_off_first()?)
        } else {
            u32::from_be_bytes(bytes.split_off(..4)?.try_into().ok()?) as usize
        };
        if size == 0 || data.len() + size > 65535 + 20 {
            return None;
        }
        data.extend_from_slice(bytes.split_off(..size)?);
    }
    let mut endpoint = data.strip_prefix(b"\x00\x0bUnicastRef2\x01")?;
    let len = u16::from_be_bytes(endpoint.split_off(..2)?.try_into().ok()?);
    let host = unjw::java::modified_utf8(endpoint.split_off(..usize::from(len))?).ok()?;
    let port = i32::from_be_bytes(endpoint.try_into().ok()?);
    if host.is_empty() || host.contains(&0) || !(1..=65535).contains(&port) {
        return None;
    }
    let mut desc = bytes.strip_prefix(b"\x73\x72")?;
    let length = u16::from_be_bytes(desc.split_off(..2)?.try_into().ok()?);
    unjw::java::modified_utf8(desc.split_off(..usize::from(length))?).ok()
}

fn ref_token(host: &[u16], port: i32, id: &[u8; 22]) -> Option<Vec<u8>> {
    let mut token = id.to_vec();
    token.extend(port.to_be_bytes());
    token.extend(String::from_utf16(host).ok()?.as_bytes());
    Some(token)
}

fn token_parts(token: &[u8]) -> Option<(&str, i32, &[u8; 22])> {
    let (id, rest) = token.split_first_chunk::<22>()?;
    let (port, host) = rest.split_first_chunk::<4>()?;
    Some((
        std::str::from_utf8(host).ok()?,
        i32::from_be_bytes(*port),
        id,
    ))
}

fn copy_bytes<T>(caller: &mut Caller<'_, T>, array: &GuestArray) -> Result<Vec<u8>> {
    let size = array.len(&*caller)? as usize;
    GuestBytes::new(&*caller, array, 0, size as i32)?.with_range(caller, 0, size, <[u8]>::to_vec)
}

fn guest_invoke<T>(
    mut caller: Caller<'_, T>,
    token: GuestArray,
    hash: i64,
    handle: Option<Rooted<ExternRef>>,
    stream: GuestArray,
) -> Result<(i32, Option<GuestArray>, Option<GuestArray>)> {
    let token = copy_bytes(&mut caller, &token)?;
    let stream_bytes = copy_bytes(&mut caller, &stream)?;
    let socket = handle.as_ref().map(|h| connected(&caller, h)).transpose()?;
    match in_tokio(invoke(&token, hash, socket, &stream_bytes)) {
        Ok((status, result, uid)) => Ok((
            status,
            Some(bytes_array(&mut caller, &stream, &result)?),
            Some(bytes_array(&mut caller, &stream, &uid)?),
        )),
        Err(status) => Ok((status, None, None)),
    }
}

async fn invoke(
    token: &[u8],
    hash: i64,
    socket: Option<&Socket>,
    stream: &[u8],
) -> std::result::Result<(i32, Vec<u8>, [u8; 14]), i32> {
    let (host, port, id) = token_parts(token).ok_or(MARSHAL)?;
    let args = stream.strip_prefix(STREAM_HEADER).ok_or(MARSHAL)?;
    let response = exchange(host, port, socket, id, -1, hash, args).await?;
    // The return code and UID occupy the first 15 bytes of block data.
    // Primitive results may share that block. Reframe as a guest stream.
    let data = response
        .strip_prefix(b"\x51\xac\xed\x00\x05\x77")
        .ok_or(DECODE)?;
    let (&length, data) = data.split_first().ok_or(DECODE)?;
    if length < 15 || data.len() < length as usize {
        return Err(DECODE);
    }
    let status = match data[0] {
        1 => 0,
        2 if length == 15 => EXCEPTIONAL,
        _ => return Err(DECODE),
    };
    let mut result = STREAM_HEADER.to_vec();
    if length > 15 {
        result.extend([0x77, length - 15]);
    }
    result.extend(&data[15..]);
    Ok((status, result, data[1..15].try_into().map_err(|_| DECODE)?))
}
