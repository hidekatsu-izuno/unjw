//! InputStreamReader dispatch, including calls to guest InputStream implementations.

mod guest;
use super::*;
use crate::java::classfile::MethodRef;
use crate::wasm::{
    archive_runtime::input_stream_reader as abi,
    bytecode::{arrays::ARRAY_HEAP, link::NULL_REF, monitor, nio::charset_decoder},
};

const IN: u32 = READER_FIELDS;
const STATE: u32 = IN + 1;
const BUFFER: u32 = IN + 2;
const DECODER: u32 = IN + 3;
const NAME: u32 = IN + 4;
const CLOSED: u32 = IN + 5;
const LEFTOVER: u32 = IN + 6;
const DECODER_PHASE: u32 = IN + 7;
const CHAR_RANGE: &str = "([CII)I";
const ARRAY: ValType = ValType::Ref(RefType {
    nullable: true,
    heap_type: ARRAY_HEAP,
});

pub(super) const FIELDS: &[ValType] = &[
    PAYLOAD,
    EXTERN,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    ValType::I32,
    ValType::I32,
];

#[derive(Clone, Copy)]
pub(super) enum Source {
    Default,
    Name,
    Charset,
    Decoder,
}

#[derive(Clone, Copy)]
pub(super) enum Method {
    Init(Source),
    Encoding,
    Read,
    ReadOne,
    ReadBuffer,
    Ready,
    Close,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, desc => Self;
        (InputStreamReader, "<init>", "(Ljava/io/InputStream;)V") => Self::Init(Source::Default),
        (InputStreamReader, "<init>", "(Ljava/io/InputStream;Ljava/lang/String;)V") => Self::Init(Source::Name),
        (InputStreamReader, "<init>", "(Ljava/io/InputStream;Ljava/nio/charset/Charset;)V") => Self::Init(Source::Charset),
        (InputStreamReader, "<init>", "(Ljava/io/InputStream;Ljava/nio/charset/CharsetDecoder;)V") => Self::Init(Source::Decoder),
        (InputStreamReader, "getEncoding", "()Ljava/lang/String;") => Self::Encoding,
        (InputStreamReader, "read", CHAR_RANGE) => Self::Read,
        (InputStreamReader, "read", "()I") => Self::ReadOne,
        (InputStreamReader, "read", "(Ljava/nio/CharBuffer;)I") => Self::ReadBuffer,
        (InputStreamReader, "ready", "()Z") => Self::Ready,
        (InputStreamReader, "close", "()V") => Self::Close,
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let body = code.len();
        let (locals, synchronized) = match self {
            Self::Init(source) => (initialize(class, source, linker, code)?, None),
            Self::Encoding => {
                field(class, CLOSED, 0, code);
                code.extend([
                    W::If(BlockType::Result(PAYLOAD)),
                    W::RefNull(NULL_REF),
                    W::Else,
                ]);
                field(class, NAME, 0, code);
                code.push(W::End);
                (Vec::new(), None)
            }
            Self::Read => (
                read_range(class, linker, code)?,
                Some((4, Some(ValType::I32))),
            ),
            Self::ReadOne => (read_one(class, linker, code)?, None),
            Self::ReadBuffer => {
                let read = decoder_read(class, linker)?;
                (reader_defaults::read_buffer(read, linker, code)?, None)
            }
            Self::Ready => {
                open(class, linker, code);
                field(class, LEFTOVER, 0, code);
                code.extend([
                    W::I32Const(0),
                    W::I32GeS,
                    W::If(BlockType::Result(ValType::I32)),
                    W::I32Const(1),
                    W::Else,
                ]);
                ready(class, 1, linker, code)?;
                code.push(W::End);
                (vec![PAYLOAD], Some((1, Some(ValType::I32))))
            }
            Self::Close => {
                close(class, linker, code)?;
                (vec![PAYLOAD], Some((1, None)))
            }
        };
        Ok(if let Some((params, result)) = synchronized {
            synchronize(body, params, result, locals, [W::LocalGet(0)], linker, code)
        } else {
            locals
        })
    }
}

fn initialize<R: Read + Seek>(
    class: u32,
    source: Source,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let default = matches!(source, Source::Default);
    let state = if default { 2 } else { 3 };
    let name = state + 1;
    let string = linker.runtime_string();
    let charset = linker.classes.load_builtin(Builtin::Document(Charset));
    nonnull(1, linker, code);
    set_reader_lock(class, 1, code);
    if default {
        code.push(W::RefNull(ARRAY_HEAP));
    } else {
        let error = match source {
            Source::Name => "charsetName",
            Source::Charset => "charset",
            Source::Decoder => "charset decoder",
            Source::Default => unreachable!(),
        };
        code.extend([W::LocalGet(2), W::RefIsNull, W::If(BlockType::Empty)]);
        throw_message(Builtin::NullPointerException, error, linker, code);
        code.push(W::End);
        match source {
            Source::Name | Source::Charset => {
                let arg = if matches!(source, Source::Name) {
                    streams::CharsetArg::Name
                } else {
                    streams::CharsetArg::Object
                };
                if let Some(cs) = streams::custom_charset(arg, 2, 5, linker, code)? {
                    guest::factory(class, cs, linker, code)?;
                }
                streams::codec_label(arg, 2, 5, linker, code)?;
            }
            Source::Decoder => {
                guest::initialize(class, linker, code)?;
                charset_decoder::reader_charset(2, linker, code);
                code.extend([
                    cast(charset),
                    W::StructGet {
                        struct_type_index: charset,
                        field_index: 0,
                    },
                    cast(string),
                    W::StructGet {
                        struct_type_index: string,
                        field_index: 0,
                    },
                    W::RefCastNonNull(ARRAY_HEAP),
                ]);
            }
            Source::Default => unreachable!(),
        }
    }
    streams::template("[C", linker, code)?;
    code.extend([
        W::Call(linker.import(Import::InputReaderOpen)),
        W::LocalSet(name),
        W::LocalTee(state),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    if matches!(source, Source::Name) {
        exceptions::throw_new_with_message(
            linker.exception(Builtin::Document(UnsupportedEncoding)),
            W::LocalGet(2),
            code,
        );
    } else {
        throw(Builtin::UnsupportedOperationException, linker, code);
    }
    code.push(W::End);
    store(class, IN, [W::LocalGet(1)], code);
    store(class, STATE, [W::LocalGet(state)], code);
    store(class, NAME, [W::LocalGet(name), W::StructNew(string)], code);
    if matches!(source, Source::Decoder) {
        store(class, DECODER, [W::LocalGet(2)], code);
    }
    let bytes = linker.classes.load("[B")?;
    store(
        class,
        BUFFER,
        [W::I32Const(abi::BUFFER_SIZE), W::ArrayNewDefault(bytes)],
        code,
    );
    store(class, LEFTOVER, [W::I32Const(-1)], code);
    Ok(vec![EXTERN, ARRAY, PAYLOAD])
}

// InputStreamReader delegates single-unit and CharBuffer reads directly
// to its decoder. Neither should invoke a subclass's read(char[], int, int).
fn decoder_read<R: Read + Seek>(class: u32, linker: &mut Linker<R>) -> Result<u32> {
    let (read, _) = linker.special_call(
        class,
        &MethodRef {
            class: InputStreamReader.name().into(),
            name: "read".into(),
            descriptor: CHAR_RANGE.into(),
        },
        false,
    )?;
    Ok(read)
}

fn read_one<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let chars = linker.classes.load("[C")?;
    let read = decoder_read(class, linker)?;
    code.extend([
        W::LocalGet(0),
        W::I32Const(1),
        W::ArrayNewDefault(chars),
        W::LocalTee(1),
        W::I32Const(0),
        W::I32Const(1),
        W::Call(read),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(-1),
        W::Else,
        W::LocalGet(1),
        cast(chars),
        W::I32Const(0),
        W::ArrayGetU(chars),
        W::End,
    ]);
    Ok(vec![PAYLOAD])
}

const DEST: u32 = 4;
const START: u32 = 5;
const WANTED: u32 = 6;
const LEFT: u32 = 7;
const WRITTEN: u32 = 8;
const COPIED: u32 = 9;
const STATUS: u32 = 10;
const PENDING: u32 = 11;
const BYTES: u32 = 12;
const CONFIG: u32 = 13;
const SINGLE: u32 = 14;
const ERROR: u32 = 15;
const UNIT: u32 = 16;
const INPUT: u32 = 17;
const OUTPUT: u32 = 18;
const OUTCOME: u32 = 19;
const PHASE: u32 = STATUS;
fn read_range<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let chars = linker.classes.load("[C")?;
    let read_bytes = virtual_call(Builtin::InputStream, "read", "([BII)I", linker)?;
    open(class, linker, code);
    code.extend([W::LocalGet(2), W::I32Const(0), W::I32LtS]);
    streams::reject(Builtin::IndexOutOfBoundsException, linker, code);
    code.extend([W::LocalGet(1), W::RefIsNull, W::If(BlockType::Empty)]);
    let release = linker.classes.target_release();
    if release >= 17 {
        let name = if release < 21 { "<parameter1>" } else { "cbuf" };
        throw_message(
            Builtin::NullPointerException,
            &format!("Cannot read the array length because \"{name}\" is null"),
            linker,
            code,
        );
    } else {
        throw(Builtin::NullPointerException, linker, code);
    }
    code.push(W::End);
    code.extend([
        W::LocalGet(2),
        W::LocalGet(1),
        cast(chars),
        W::ArrayLen,
        W::LocalTee(WANTED),
        W::I32GtU,
    ]);
    streams::reject(Builtin::IndexOutOfBoundsException, linker, code);
    code.extend([
        W::LocalGet(3),
        W::LocalGet(WANTED),
        W::LocalGet(2),
        W::I32Sub,
        W::I32GtU,
    ]);
    streams::reject(Builtin::IndexOutOfBoundsException, linker, code);
    code.extend([
        W::LocalGet(3),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
    field(class, LEFTOVER, 0, code);
    code.extend([
        W::LocalTee(UNIT),
        W::I32Const(0),
        W::I32GeS,
        W::If(BlockType::Empty),
    ]);
    code.extend([
        W::LocalGet(1),
        cast(chars),
        W::LocalGet(2),
        W::LocalGet(UNIT),
        W::ArraySet(chars),
    ]);
    store(class, LEFTOVER, [W::I32Const(-1)], code);
    code.extend([
        W::LocalGet(2),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(2),
        W::I32Const(1),
        W::LocalSet(LEFT),
    ]);
    code.extend([
        W::LocalGet(3),
        W::I32Const(1),
        W::I32Sub,
        W::LocalTee(3),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(1),
        W::Return,
        W::End,
    ]);
    ready(class, ERROR, linker, code)?;
    code.extend([
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(1),
        W::Return,
        W::End,
        W::End,
    ]);
    code.extend([
        W::LocalGet(3),
        W::I32Const(1),
        W::I32Eq,
        W::LocalTee(SINGLE),
        W::If(BlockType::Empty),
        W::I32Const(2),
        W::ArrayNewDefault(chars),
        W::LocalSet(DEST),
        W::I32Const(2),
        W::LocalSet(WANTED),
        W::Else,
        W::LocalGet(1),
        W::LocalSet(DEST),
        W::LocalGet(2),
        W::LocalSet(START),
        W::LocalGet(3),
        W::LocalSet(WANTED),
        W::End,
    ]);
    field(class, DECODER, 0, code);
    code.push(W::LocalSet(CONFIG));
    field(class, STATE, 0, code);
    code.extend([W::RefIsNull, W::If(BlockType::Empty)]);
    guest::read(class, read_bytes, linker, code)?;
    code.push(W::Else);
    code.extend([W::Block(BlockType::Empty), W::Loop(BlockType::Empty)]);
    handle(class, code);
    code.extend([
        W::LocalGet(DEST),
        W::RefCastNonNull(ARRAY_HEAP),
        W::LocalGet(START),
        W::LocalGet(WRITTEN),
        W::I32Add,
        W::LocalGet(WANTED),
        W::LocalGet(WRITTEN),
        W::I32Sub,
    ]);
    charset_decoder::reader_settings(CONFIG, linker, code)?;
    code.extend([
        W::Call(linker.import(Import::InputReaderRead)),
        W::LocalSet(STATUS),
        W::LocalSet(COPIED),
        W::LocalGet(WRITTEN),
        W::LocalGet(COPIED),
        W::I32Add,
        W::LocalSet(WRITTEN),
        W::LocalGet(STATUS),
        W::I32Const(abi::NEED_INPUT),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::LocalGet(WRITTEN),
        W::If(BlockType::Empty),
    ]);
    available(class, ERROR, linker, code)?;
    code.extend([W::I32Eqz, W::BrIf(3), W::End]);
    handle(class, code);
    bytes(class, code);
    code.extend([
        W::Call(linker.import(Import::InputReaderPrepare)),
        W::LocalSet(PENDING),
    ]);
    field(class, IN, 0, code);
    bytes(class, code);
    code.push(W::LocalGet(PENDING));
    bytes(class, code);
    code.extend([
        W::ArrayLen,
        W::LocalGet(PENDING),
        W::I32Sub,
        W::Call(read_bytes),
        W::LocalTee(BYTES),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    throw_message(
        Builtin::IOException,
        "Underlying input stream returned zero bytes",
        linker,
        code,
    );
    code.push(W::End);
    handle(class, code);
    bytes(class, code);
    code.extend([
        W::LocalGet(BYTES),
        W::Call(linker.import(Import::InputReaderFeed)),
        W::Br(1),
        W::End,
    ]);
    code.extend([
        W::LocalGet(STATUS),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(STATUS),
        W::I32Const(abi::END),
        W::I32Eq,
        W::BrIf(1),
    ]);
    code.extend([
        W::LocalGet(STATUS),
        W::I32Const(abi::DECODER_ENDED),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    throw_message(
        Builtin::IllegalStateException,
        "Current state = CODING_END, new state = CODING",
        linker,
        code,
    );
    code.push(W::End);
    exceptions::io::coding_error(class, STATUS, ERROR, linker, code)?;
    code.extend([W::End, W::End, W::End]);
    code.extend([
        W::LocalGet(SINGLE),
        W::LocalGet(WRITTEN),
        W::I32Eqz,
        W::I32Eqz,
        W::I32And,
        W::If(BlockType::Empty),
    ]);
    code.extend([
        W::LocalGet(1),
        cast(chars),
        W::LocalGet(2),
        W::LocalGet(DEST),
        cast(chars),
        W::I32Const(0),
        W::ArrayGetU(chars),
        W::ArraySet(chars),
    ]);
    code.extend([
        W::LocalGet(WRITTEN),
        W::I32Const(2),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    store(
        class,
        LEFTOVER,
        [
            W::LocalGet(DEST),
            cast(chars),
            W::I32Const(1),
            W::ArrayGetU(chars),
        ],
        code,
    );
    code.extend([W::End, W::I32Const(1), W::LocalSet(WRITTEN), W::End]);
    code.extend([
        W::LocalGet(WRITTEN),
        W::LocalGet(LEFT),
        W::I32Add,
        W::LocalTee(WRITTEN),
        W::I32Eqz,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(-1),
        W::Else,
        W::LocalGet(WRITTEN),
        W::End,
    ]);
    Ok(vec![
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        ValType::I32,
        PAYLOAD,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
    ])
}

fn ready<R: Read + Seek>(
    class: u32,
    error: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    guest::buffered(class, linker, code)?;
    code.extend([
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(1),
        W::Else,
    ]);
    available(class, error, linker, code)?;
    code.push(W::End);
    Ok(())
}

fn available<R: Read + Seek>(
    class: u32,
    error: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let call = virtual_call(Builtin::InputStream, "available", "()I", linker)?;
    code.push(W::Block(BlockType::Result(ValType::I32)));
    exceptions::open_catch(code);
    field(class, IN, 0, code);
    code.extend([W::Call(call), W::I32Const(0), W::I32GtS, W::Br(2)]);
    exceptions::close_catch(code);
    code.extend([
        W::LocalTee(error),
        W::RefTestNonNull(HeapType::Concrete(linker.exception(Builtin::IOException))),
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(0),
        W::Else,
        W::LocalGet(error),
        W::Throw(exceptions::TAG),
        W::End,
        W::End,
    ]);
    Ok(())
}

fn close<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    field(class, CLOSED, 0, code);
    code.extend([W::If(BlockType::Empty), W::Return, W::End]);
    let close = virtual_call(Builtin::InputStream, "close", "()V", linker)?;
    if linker.classes.target_release() <= 11 {
        field(class, IN, 0, code);
        code.push(W::Call(close));
        store(class, CLOSED, [W::I32Const(1)], code);
        return Ok(());
    }
    code.push(W::Block(BlockType::Empty));
    exceptions::open_catch(code);
    field(class, IN, 0, code);
    code.extend([W::Call(close), W::Br(2)]);
    exceptions::close_catch(code);
    code.push(W::LocalSet(1));
    store(class, CLOSED, [W::I32Const(1)], code);
    code.extend([W::LocalGet(1), W::Throw(exceptions::TAG), W::End]);
    store(class, CLOSED, [W::I32Const(1)], code);
    Ok(())
}

pub(in crate::wasm::bytecode) fn synchronize<R: Read + Seek>(
    body: usize,
    params: u32,
    ty: Option<ValType>,
    mut locals: Vec<ValType>,
    lock_value: impl IntoIterator<Item = W<'static>>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    let lock = params + locals.len() as u32;
    let error = lock + 1;
    let result = error + 1;
    locals.extend([PAYLOAD, PAYLOAD]);
    locals.extend(ty);
    let inner = code.split_off(body);
    let exit = linker.monitor(monitor::Operation::Exit);
    code.extend(lock_value);
    code.extend([
        W::LocalTee(lock),
        W::Call(linker.monitor(monitor::Operation::Enter)),
        W::Block(BlockType::Empty),
    ]);
    exceptions::open_catch(code);
    code.push(W::Block(ty.map_or(BlockType::Empty, BlockType::Result)));
    let mut depth = 0;
    for instruction in inner {
        match instruction {
            W::Block(_) | W::Loop(_) | W::If(_) | W::TryTable(_, _) => depth += 1,
            W::End => depth -= 1,
            W::Return => {
                code.push(W::Br(depth));
                continue;
            }
            _ => {}
        }
        code.push(instruction);
    }
    debug_assert_eq!(depth, 0);
    code.push(W::End);
    if ty.is_some() {
        code.push(W::LocalSet(result));
    }
    code.push(W::Br(2));
    exceptions::close_catch(code);
    code.extend([
        W::LocalSet(error),
        W::LocalGet(lock),
        W::Call(exit),
        W::LocalGet(error),
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(lock),
        W::Call(exit),
    ]);
    if ty.is_some() {
        code.push(W::LocalGet(result));
    }
    locals
}

fn open<R: Read + Seek>(class: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    field(class, CLOSED, 0, code);
    code.push(W::If(BlockType::Empty));
    throw_message(Builtin::IOException, "Stream closed", linker, code);
    code.push(W::End);
}

fn handle(class: u32, code: &mut Vec<W<'static>>) {
    field(class, STATE, 0, code);
    code.push(W::RefAsNonNull);
}

fn bytes(class: u32, code: &mut Vec<W<'static>>) {
    field(class, BUFFER, 0, code);
    code.push(W::RefCastNonNull(ARRAY_HEAP));
}

fn store<const N: usize>(
    class: u32,
    slot: u32,
    instructions: [W<'static>; N],
    code: &mut Vec<W<'static>>,
) {
    code.extend([W::LocalGet(0), cast(class)]);
    code.extend(instructions);
    code.push(W::StructSet {
        struct_type_index: class,
        field_index: slot,
    });
}

fn throw_message<R: Read + Seek>(
    error: Builtin,
    message: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let message = super::super::concat::word(message, linker);
    exceptions::throw_new_with_message(linker.exception(error), W::Call(message), code);
}

// Channels.newReader sets the byte window for both native and guest decoders.
pub(in crate::wasm::bytecode) fn channel_reader_buffer<R: Read + Seek>(
    class: u32,
    reader: u32,
    capacity: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    use crate::wasm::bytecode::{instant::static_call, nio::Class as Nio};
    code.extend([
        W::LocalGet(capacity),
        W::I32Const(0),
        W::I32GeS,
        W::If(BlockType::Empty),
        W::LocalGet(capacity),
        W::I32Const(32),
        W::LocalGet(capacity),
        W::I32Const(32),
        W::I32GeU,
        W::Select,
        W::LocalSet(capacity),
        W::LocalGet(reader),
        cast(class),
    ]);
    field(class, STATE, reader, code);
    code.extend([
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(capacity),
        W::Call(static_call(
            class,
            Builtin::Nio(Nio::ByteBuffer),
            "allocate",
            "(I)Ljava/nio/ByteBuffer;",
            linker,
        )?),
        W::Call(virtual_call(
            Builtin::Nio(Nio::Buffer),
            "flip",
            "()Ljava/nio/Buffer;",
            linker,
        )?),
        W::Else,
        W::LocalGet(capacity),
        W::ArrayNewDefault(linker.classes.load("[B")?),
        W::End,
        W::StructSet {
            struct_type_index: class,
            field_index: BUFFER,
        },
        W::End,
    ]);
    Ok(())
}
