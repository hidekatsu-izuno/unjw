//! Guest output streams retain their own request buffer handle.

use super::*;
use crate::wasm::{
    archive_runtime::url_output as ops,
    bytecode::resource::{buffer_capacity, check_buffer},
};

const EXTERN: ValType = ValType::Ref(RefType::EXTERNREF);
const OUTPUT: Builtin = Builtin::HttpUrlRequestOutputStream;

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Property(bool),
    Unsupported,
    Open,
    Mode(i32),
    Write(bool),
    Control(i32),
}

impl Method {
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        base: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Property(set) => {
                if set {
                    disconnected(false, linker, code);
                    store(base, DO_OUTPUT, W::LocalGet(1), code);
                    let live = linker.classes.load_builtin(Builtin::LiveHttpUrlConnection);
                    code.extend([
                        W::LocalGet(0),
                        W::RefTestNonNull(HeapType::Concrete(live)),
                        W::LocalGet(0),
                        W::RefTestNonNull(HeapType::Concrete(
                            linker.classes.load_builtin(Builtin::LiveHttpsUrlConnection),
                        )),
                        W::I32Or,
                        W::If(BlockType::Empty),
                    ]);
                    number(op::SET_DO_OUTPUT, W::LocalGet(1), linker, code);
                    code.extend([W::Drop, W::End]);
                } else {
                    field(base, DO_OUTPUT, 0, code);
                }
            }
            Self::Unsupported => {
                let detail = concat::word("protocol doesn't support output", linker);
                exceptions::throw_new_with_message(
                    linker.exception(Builtin::UnknownServiceException),
                    W::Call(detail),
                    code,
                );
            }
            Self::Open => return open(class, linker, code),
            Self::Mode(operation) => configure(operation, linker, code),
            Self::Write(range) => return write(range, class, linker, code),
            Self::Control(operation) => {
                const STATUS: u32 = 1;
                stream(class, code);
                code.extend([
                    W::I32Const(operation),
                    W::Call(linker.import(Import::HttpUrlOutputControl)),
                    W::LocalSet(STATUS),
                ]);
                write_failure(STATUS, linker, code);
                return Ok(vec![ValType::I32]);
            }
        }
        Ok(Vec::new())
    }
}

fn open<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const HANDLE: u32 = 1;
    const STATUS: u32 = 2;
    const STREAM: u32 = 3;
    const FAILURE: u32 = 6;
    let auth = auth::prepare(4, 5, linker, code);
    native(linker, code);
    cookies::callback_inputs(class, false, linker, code)?;
    code.extend([
        W::Call(linker.import(Import::OpenHttpUrlCookieOutput)),
        W::LocalSet(FAILURE),
        W::LocalSet(HANDLE),
        W::LocalGet(FAILURE),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(FAILURE),
        W::Throw(TAG),
        W::End,
        W::LocalTee(STATUS),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    ordinary::transport_error(STATUS, linker, code)?;
    code.push(W::End);
    for (status, message) in [
        (
            ops::DISABLED,
            "cannot write to a URLConnection if doOutput=false - call setDoOutput(true)",
        ),
        (
            ops::INPUT_STARTED,
            "Cannot write output after reading input.",
        ),
        (ops::TRACE, "HTTP method TRACE doesn't support output"),
    ] {
        code.extend([
            W::LocalGet(STATUS),
            W::I32Const(status),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        let detail = concat::word(message, linker);
        exceptions::throw_new_with_message(
            linker.exception(Builtin::ProtocolException),
            W::Call(detail),
            code,
        );
        code.push(W::End);
    }
    field(class, OUTPUT_STREAM, 0, code);
    code.extend([
        W::LocalTee(STREAM),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(HANDLE),
        W::StructNew(linker.builtin_instance(OUTPUT)),
        W::LocalSet(STREAM),
    ]);
    store(class, OUTPUT_STREAM, W::LocalGet(STREAM), code);
    code.extend([W::End, W::LocalGet(STREAM)]);
    let mut locals = vec![EXTERN, ValType::I32, PAYLOAD];
    locals.extend(auth);
    locals.push(PAYLOAD);
    Ok(locals)
}

fn stream(class: u32, code: &mut Vec<W<'static>>) {
    field(class, 0, 0, code);
    code.push(W::RefAsNonNull);
}

fn write<R: Read + Seek>(
    range: bool,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const CAPACITY: u32 = 4;
    let status = if range { 5 } else { 2 };
    stream(class, code);
    code.extend([
        W::I32Const(ops::IGNORE_WRITES),
        W::Call(linker.import(Import::HttpUrlOutputControl)),
        W::LocalTee(status),
        W::I32Const(1),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::Return,
        W::End,
    ]);
    write_failure(status, linker, code);
    if range {
        buffer_capacity(
            CAPACITY,
            linker.exception(Builtin::NullPointerException),
            code,
        );
        check_buffer(
            2,
            3,
            CAPACITY,
            linker.exception(Builtin::IndexOutOfBoundsException),
            code,
        );
    }
    stream(class, code);
    if range {
        let bytes = linker.classes.load("[B")?;
        code.extend([W::LocalGet(1), cast(bytes), W::LocalGet(2), W::LocalGet(3)]);
    } else {
        code.extend([W::RefNull(ARRAY_HEAP), W::LocalGet(1), W::I32Const(0)]);
    }
    code.extend([
        W::Call(linker.import(Import::WriteHttpUrlOutput)),
        W::LocalSet(status),
    ]);
    write_failure(status, linker, code);
    Ok(if range {
        vec![ValType::I32; 2]
    } else {
        vec![ValType::I32]
    })
}

fn write_failure<R: Read + Seek>(status: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(status),
        W::I32Const(ops::CAPACITY),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    throw(Builtin::OutOfMemoryError, linker, code);
    code.push(W::End);
    for (failure, detail) in [
        (ops::TOO_MANY_BYTES, "too many bytes written"),
        (ops::INSUFFICIENT_BYTES, "insufficient data written"),
        (ops::STREAM_CLOSED, "Stream is closed"),
        (ops::WRITE_FAILED, "Error writing request body to server"),
    ] {
        code.extend([
            W::LocalGet(status),
            W::I32Const(failure),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        throw_message(Builtin::IOException, detail, linker, code);
        code.push(W::End);
    }
}

fn configure<R: Read + Seek>(operation: i32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    let base = linker.classes.load_builtin(Builtin::HttpUrlConnection);
    let live = linker.classes.load_builtin(Builtin::LiveHttpUrlConnection);
    let chunked = operation == ops::CHUNKED;
    code.extend([
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(live)),
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(
            linker.classes.load_builtin(Builtin::LiveHttpsUrlConnection),
        )),
        W::I32Or,
        W::If(BlockType::Empty),
    ]);
    number(op::CONNECTED, W::I32Const(0), linker, code);
    code.extend([W::I64Const(0), W::I64Ne, W::If(BlockType::Empty)]);
    throw_message(
        Builtin::IllegalStateException,
        if chunked {
            "Can't set streaming mode: already connected"
        } else {
            "Already connected"
        },
        linker,
        code,
    );
    code.extend([W::End, W::End]);
    if chunked {
        field(base, FIXED_INT, 0, code);
        code.extend([W::I32Const(-1), W::I32Ne]);
        field(base, FIXED_LONG, 0, code);
        code.extend([W::I64Const(-1), W::I64Ne, W::I32Or, W::If(BlockType::Empty)]);
        throw_message(
            Builtin::IllegalStateException,
            "Fixed length streaming mode set",
            linker,
            code,
        );
        code.extend([
            W::End,
            W::LocalGet(1),
            W::I32Const(4096),
            W::LocalGet(1),
            W::I32Const(0),
            W::I32GtS,
            W::Select,
            W::LocalSet(1),
        ]);
    } else {
        field(base, CHUNK_SIZE, 0, code);
        code.extend([W::I32Const(-1), W::I32Ne, W::If(BlockType::Empty)]);
        throw_message(
            Builtin::IllegalStateException,
            "Chunked encoding streaming mode set",
            linker,
            code,
        );
        code.extend([W::End, W::LocalGet(1)]);
        if operation == ops::FIXED_LONG {
            code.extend([W::I64Const(0), W::I64LtS]);
        } else {
            code.extend([W::I32Const(0), W::I32LtS]);
        }
        code.push(W::If(BlockType::Empty));
        throw_message(
            Builtin::IllegalArgumentException,
            "invalid content length",
            linker,
            code,
        );
        code.push(W::End);
    }
    let index = match operation {
        ops::FIXED_INT => FIXED_INT,
        ops::FIXED_LONG => FIXED_LONG,
        _ => CHUNK_SIZE,
    };
    store(base, index, W::LocalGet(1), code);
    code.extend([
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(live)),
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(
            linker.classes.load_builtin(Builtin::LiveHttpsUrlConnection),
        )),
        W::I32Or,
        W::If(BlockType::Empty),
    ]);
    native(linker, code);
    code.extend([W::I32Const(operation), W::LocalGet(1)]);
    if operation != ops::FIXED_LONG {
        code.push(W::I64ExtendI32S);
    }
    code.extend([
        W::Call(linker.import(Import::ConfigureHttpUrlOutput)),
        W::End,
    ]);
}

fn throw_message<R: Read + Seek>(
    exception: Builtin,
    message: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let detail = concat::word(message, linker);
    exceptions::throw_new_with_message(linker.exception(exception), W::Call(detail), code);
}
