//! Java access to a TCP channel explicitly inherited at command launch.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::wasm::{archive_runtime::nio_socket, bytecode::Value};

use super::{
    Builtin, CONNECTED, Import, Linker, NULL_REF, Native, NativeServer, PAYLOAD, builtin,
    endpoint_from_host, fail_if, make_socket, server,
};

pub(in crate::wasm::bytecode) fn emit<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    super::provider::selector_provider(linker, code)?;
    code.push(W::Call(super::virtual_call(
        builtin(super::Kind::SelectorProvider),
        "inheritedChannel",
        "()Ljava/nio/channels/Channel;",
        linker,
    )?));
    Ok(vec![])
}

pub(super) fn native<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const FD: u32 = 1;
    const KIND: u32 = 2;
    const PORT: u32 = 3;
    const BYTES: u32 = 4;
    const OBJECT: u32 = 5;
    // The descriptor belongs to the guest. A second image must observe the
    // same channel even after close, and must not probe stdin again on a miss.
    let attempted = linker.builtin_global(
        "java/nio/channels/spi/SelectorProvider/inheritedAttempted",
        Value::Int,
    );
    let object = linker.classes.load_builtin(Builtin::Object);
    let channel = linker.builtin_global(
        "java/nio/channels/spi/SelectorProvider/inheritedChannel",
        Value::Ref(object),
    );
    let server_class = linker.classes.load_builtin(builtin(NativeServer));
    let socket_class = linker.classes.load_builtin(builtin(Native));
    linker.reflect_allocate(server_class)?;
    linker.reflect_allocate(socket_class)?;

    code.extend([
        W::GlobalGet(attempted),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::Call(linker.import(Import::NioSocketInherited)),
        W::LocalSet(KIND),
        W::LocalSet(FD),
        W::LocalGet(KIND),
        W::I32Const(0),
        W::I32LtS,
    ]);
    fail_if(Builtin::IOException, linker, code);
    code.extend([
        W::LocalGet(KIND),
        W::I32Const(nio_socket::INHERITED_LISTENER),
        W::I32Eq,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    server::make_server_bound(server_class, FD, true, code);
    code.extend([
        W::Else,
        W::LocalGet(KIND),
        W::I32Const(nio_socket::INHERITED_CONNECTED),
        W::I32Eq,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    endpoint_from_host(
        socket_class,
        W::LocalGet(FD),
        Import::NioSocketPeer,
        [PORT, BYTES, OBJECT],
        linker,
        code,
    )?;
    make_socket(socket_class, FD, CONNECTED, W::LocalGet(OBJECT), code);
    code.extend([
        W::Else,
        W::RefNull(NULL_REF),
        W::End,
        W::End,
        W::GlobalSet(channel),
        W::I32Const(1),
        W::GlobalSet(attempted),
        W::End,
        W::GlobalGet(channel),
    ]);
    Ok(vec![
        ValType::I32,
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
    ])
}
