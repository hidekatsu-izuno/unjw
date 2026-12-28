//! FileChannel transfers with real Java callbacks for arbitrary peer channels.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::{
    java::classfile::MethodRef,
    wasm::{
        archive_runtime::{
            Import,
            filesystem::{channel as abi, output as options},
        },
        bytecode::{
            Body,
            documents::{field, nonnull, throw, virtual_call},
            exceptions::{self, Builtin, PAYLOAD, TAG, io},
            link::Linker,
            nio, threads,
        },
    },
};

use super::{
    BYTES, FLAGS, HANDLE, Kind, POSITIONED, builtin, check_mode, check_open, nonnegative, status,
};

pub(super) const TO: &str = "(JJLjava/nio/channels/WritableByteChannel;)J";
pub(super) const FROM: &str = "(Ljava/nio/channels/ReadableByteChannel;JJ)J";
const CHUNK: i32 = 8192;
const NATIVE_PEER: u32 = 4;
const SOURCE_SIZE: u32 = 5;
const REMAINING: u32 = 6;
const TOTAL: u32 = 7;
const BUFFER: u32 = 8;
const READ: u32 = 9;
const WRITTEN: u32 = 10;
const FAILURE: u32 = 11;
const SUPPRESSED: u32 = 12;

#[derive(Clone, Copy)]
struct Transfer {
    from: bool,
    peer: u32,
    position: u32,
    count: u32,
    release: u16,
}

pub(super) fn emit<R: Read + Seek>(
    from: bool,
    linker: &mut Linker<R>,
    mut code: Vec<W<'static>>,
) -> Result<Body> {
    let (peer, position, count) = if from { (1, 2, 3) } else { (3, 1, 2) };
    let transfer = Transfer {
        from,
        peer,
        position,
        count,
        release: linker.classes.target_release(),
    };
    check_open(linker, &mut code);
    nonnull(peer, linker, &mut code);
    let open = virtual_call(builtin(Kind::Channel), "isOpen", "()Z", linker)?;
    code.extend([
        W::LocalGet(peer),
        W::Call(open),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    throw(
        Builtin::IoException(io::Class::ClosedChannel),
        linker,
        &mut code,
    );
    code.push(W::End);
    let file = linker.classes.load_builtin(builtin(Kind::WasiFile));
    code.extend([
        W::LocalGet(peer),
        W::RefTestNonNull(HeapType::Concrete(file)),
        W::LocalSet(NATIVE_PEER),
    ]);
    if from && transfer.release >= 21 {
        transfer.check_peer_mode(file, linker, &mut code);
    }
    check_mode(!from, linker, &mut code);
    if !from {
        transfer.check_peer_mode(file, linker, &mut code);
    }
    nonnegative(position, None, linker, &mut code);
    nonnegative(count, None, linker, &mut code);

    exceptions::open_catch(&mut code);
    transfer.preflight(file, linker, &mut code)?;
    transfer.direct(file, linker, &mut code);
    transfer.buffered(linker, &mut code)?;
    code.extend([W::LocalGet(TOTAL), W::Return]);
    exceptions::close_catch(&mut code);
    code.push(W::LocalSet(FAILURE));
    transfer.caught(linker, &mut code)?;
    code.extend([W::LocalGet(FAILURE), W::Throw(TAG), W::End]);
    Ok(Body::new(
        [
            ValType::I32,
            ValType::I64,
            ValType::I64,
            ValType::I64,
            PAYLOAD,
            ValType::I32,
            ValType::I32,
            PAYLOAD,
            PAYLOAD,
        ],
        code,
    ))
}

impl Transfer {
    fn check_peer_mode<R: Read + Seek>(
        self,
        file: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) {
        code.extend([W::LocalGet(NATIVE_PEER), W::If(BlockType::Empty)]);
        field(file, FLAGS, self.peer, code);
        code.extend([
            W::I32Const(if self.from {
                options::READ
            } else {
                options::WRITE | options::APPEND
            }),
            W::I32And,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        let kind = if self.from {
            io::Class::NonReadableChannel
        } else {
            io::Class::NonWritableChannel
        };
        throw(Builtin::IoException(kind), linker, code);
        code.extend([W::End, W::End]);
    }

    fn preflight<R: Read + Seek>(
        self,
        file: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<()> {
        let size = virtual_call(builtin(Kind::File), "size", "()J", linker)?;
        if !self.from || self.release < 21 {
            code.extend([
                W::LocalGet(0),
                W::Call(size),
                W::LocalTee(SOURCE_SIZE),
                W::LocalGet(self.position),
                W::I64LtS,
                W::If(BlockType::Empty),
                W::I64Const(0),
                W::Return,
                W::End,
            ]);
        }
        if self.from {
            if self.release < 21 {
                self.check_peer_mode(file, linker, code);
            }
            code.extend([
                W::LocalGet(NATIVE_PEER),
                W::If(BlockType::Result(ValType::I64)),
                W::LocalGet(self.peer),
                W::Call(size),
                W::Else,
                W::I64Const(0),
                W::End,
                W::LocalSet(SOURCE_SIZE),
            ]);
        } else {
            code.extend([
                W::LocalGet(SOURCE_SIZE),
                W::LocalGet(self.position),
                W::I64Sub,
                W::LocalTee(REMAINING),
                W::LocalGet(self.count),
                W::I64LtS,
                W::LocalGet(if self.release >= 25 {
                    SOURCE_SIZE
                } else {
                    REMAINING
                }),
                W::I64Const(0),
                W::I64GtS,
                W::I32And,
                W::If(BlockType::Empty),
                W::LocalGet(REMAINING),
                W::LocalSet(self.count),
                W::End,
            ]);
        }
        Ok(())
    }

    fn direct<R: Read + Seek>(self, file: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
        code.extend([
            W::LocalGet(NATIVE_PEER),
            W::LocalGet(SOURCE_SIZE),
            W::I64Const(0),
            W::I64GtS,
            W::I32And,
            W::If(BlockType::Empty),
        ]);
        for receiver in [0, self.peer] {
            field(file, HANDLE, receiver, code);
            code.push(W::RefAsNonNull);
        }
        code.extend([
            W::LocalGet(self.position),
            W::LocalGet(self.count),
            W::I32Const(i32::from(self.from)),
            W::Call(linker.import(Import::NioChannelTransferRange)),
            W::LocalTee(REMAINING),
            W::I64Const(abi::TRANSFER_FALLBACK),
            W::I64Ne,
            W::If(BlockType::Empty),
            W::LocalGet(REMAINING),
            W::I64Const(0),
            W::I64LtS,
            W::If(BlockType::Empty),
            W::LocalGet(REMAINING),
            W::I32WrapI64,
            W::LocalSet(READ),
        ]);
        status(READ, linker, code);
        code.extend([W::End, W::LocalGet(REMAINING), W::Return, W::End, W::End]);
    }

    fn buffered<R: Read + Seek>(
        self,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<()> {
        let allocate = linker.call(
            0,
            &MethodRef {
                class: "java/nio/ByteBuffer".into(),
                name: "allocate".into(),
                descriptor: "(I)Ljava/nio/ByteBuffer;".into(),
            },
            false,
        )?;
        let buffer = Builtin::Nio(nio::Class::Buffer);
        let limit = virtual_call(buffer, "limit", "(I)Ljava/nio/Buffer;", linker)?;
        let flip = virtual_call(buffer, "flip", "()Ljava/nio/Buffer;", linker)?;
        let clear = virtual_call(buffer, "clear", "()Ljava/nio/Buffer;", linker)?;
        let (source, reader, read_type, target, writer, write_type) = if self.from {
            (self.peer, Kind::Readable, BYTES, 0, Kind::File, POSITIONED)
        } else {
            (0, Kind::File, POSITIONED, self.peer, Kind::Writable, BYTES)
        };
        let read = virtual_call(builtin(reader), "read", read_type, linker)?;
        let write = virtual_call(builtin(writer), "write", write_type, linker)?;
        code.push(W::LocalGet(self.count));
        bounded_chunk(code);
        code.extend([
            W::Call(allocate),
            W::LocalSet(BUFFER),
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(TOTAL),
            W::LocalGet(self.count),
            W::I64GeS,
            W::BrIf(1),
            W::LocalGet(BUFFER),
            W::LocalGet(self.count),
            W::LocalGet(TOTAL),
            W::I64Sub,
        ]);
        bounded_chunk(code);
        code.extend([
            W::Call(limit),
            W::Drop,
            W::LocalGet(source),
            W::LocalGet(BUFFER),
        ]);
        if !self.from {
            code.extend([W::LocalGet(self.position), W::LocalGet(TOTAL), W::I64Add]);
        }
        code.extend([
            W::Call(read),
            W::LocalTee(READ),
            W::I32Const(0),
            W::I32LeS,
            W::BrIf(1),
            W::LocalGet(BUFFER),
            W::Call(flip),
            W::Drop,
            W::LocalGet(target),
            W::LocalGet(BUFFER),
        ]);
        if self.from {
            code.extend([W::LocalGet(self.position), W::LocalGet(TOTAL), W::I64Add]);
        }
        code.extend([
            W::Call(write),
            W::LocalTee(WRITTEN),
            W::I64ExtendI32S,
            W::LocalGet(TOTAL),
            W::I64Add,
            W::LocalSet(TOTAL),
            W::LocalGet(WRITTEN),
            W::LocalGet(READ),
            W::I32Ne,
            W::BrIf(1),
            W::LocalGet(BUFFER),
            W::Call(clear),
            W::Drop,
            W::Br(0),
            W::End,
            W::End,
        ]);
        Ok(())
    }

    fn caught<R: Read + Seek>(
        self,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<()> {
        let io = linker.classes.load_builtin(Builtin::IOException);
        // An interrupt closes the channel even if an earlier chunk
        // succeeded. Only ordinary I/O failures allow a partial result.
        let interrupted = linker.exception(builtin(Kind::ClosedByInterrupt));
        type_test(FAILURE, interrupted, code);
        code.push(W::I32Eqz);
        type_test(FAILURE, io, code);
        code.push(W::I32And);
        code.extend([
            W::LocalGet(TOTAL),
            W::I64Const(0),
            W::I64GtS,
            W::I32And,
            W::If(BlockType::Empty),
            W::LocalGet(TOTAL),
            W::Return,
            W::End,
        ]);
        if self.release < 25 {
            return Ok(());
        }
        let closed = linker
            .classes
            .load_builtin(Builtin::IoException(io::Class::ClosedChannel));
        type_test(FAILURE, closed, code);
        code.push(W::If(BlockType::Empty));
        let asynchronous = linker.exception(builtin(Kind::AsyncClose));
        let thread = linker.classes.load_builtin(Builtin::Thread);
        let current = linker.current_thread();
        code.extend([W::Call(current), W::LocalSet(SUPPRESSED)]);
        field(thread, threads::INTERRUPTED, SUPPRESSED, code);
        type_test(FAILURE, interrupted, code);
        code.extend([W::I32Or, W::If(BlockType::Empty)]);
        type_test(FAILURE, interrupted, code);
        code.extend([
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::StructNewDefault(interrupted),
            W::LocalSet(FAILURE),
            W::End,
        ]);
        close_suppressing(0, io, linker, code)?;
        close_suppressing(self.peer, io, linker, code)?;
        code.push(W::Else);
        type_test(FAILURE, asynchronous, code);
        code.extend([
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(FAILURE),
            W::LocalSet(SUPPRESSED),
            W::StructNewDefault(asynchronous),
            W::LocalSet(FAILURE),
        ]);
        suppress(linker, code)?;
        code.extend([W::End, W::End, W::End]);
        Ok(())
    }
}

fn bounded_chunk(code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalTee(REMAINING),
        W::I64Const(i64::from(CHUNK)),
        W::I64GtU,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(CHUNK),
        W::Else,
        W::LocalGet(REMAINING),
        W::I32WrapI64,
        W::End,
    ]);
}

fn type_test(local: u32, target: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(local),
        W::RefTestNonNull(HeapType::Concrete(target)),
    ]);
}

fn suppress<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) -> Result<()> {
    let add = virtual_call(
        Builtin::Throwable,
        "addSuppressed",
        "(Ljava/lang/Throwable;)V",
        linker,
    )?;
    code.extend([W::LocalGet(FAILURE), W::LocalGet(SUPPRESSED), W::Call(add)]);
    Ok(())
}

fn close_suppressing<R: Read + Seek>(
    receiver: u32,
    io: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let close = virtual_call(builtin(Kind::Channel), "close", "()V", linker)?;
    code.push(W::Block(BlockType::Empty));
    exceptions::open_catch(code);
    code.extend([W::LocalGet(receiver), W::Call(close), W::Br(2)]);
    exceptions::close_catch(code);
    code.push(W::LocalSet(SUPPRESSED));
    type_test(SUPPRESSED, io, code);
    code.extend([
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(SUPPRESSED),
        W::Throw(TAG),
        W::End,
    ]);
    suppress(linker, code)?;
    code.push(W::End);
    Ok(())
}
