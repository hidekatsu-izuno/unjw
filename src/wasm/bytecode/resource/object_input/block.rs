//! Serialized block-data framing with single-byte lookahead at object boundaries.

use super::*;

pub(super) const SOURCE: u32 = 0;
const BUFFER: u32 = 1;
const HEADER: u32 = 2;
pub(super) const MODE: u32 = 3;
const POSITION: u32 = 4;
const END: u32 = 5;
const UNREAD: u32 = 6;
const PEEK: u32 = 7;
pub(super) const DEFAULT_DATA_END: u32 = 8;
const CAPACITY: i32 = 1024;
const HEADER_BLOCKED: i32 = -2;

pub(in crate::wasm::bytecode) const FIELDS: &[ValType] = &[
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I64,
];
pub(super) const BYTES: u32 = 9;

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Read,
    Range,
    Skip,
    Available,
    Close,
    PeekRaw,
    RawRange,
    RawFully,
    RawScalar,
    Header,
    Ready,
}

impl Method {
    const METHODS: &[(&str, &str, Self)] = &[
        ("read", SINGLE, Self::Read),
        ("read", RANGE, Self::Range),
        ("skip", "(J)J", Self::Skip),
        ("available", SINGLE, Self::Available),
        ("close", VOID, Self::Close),
        ("peekRaw", SINGLE, Self::PeekRaw),
        ("readRaw", RANGE, Self::RawRange),
        ("readRawFully", FULLY, Self::RawFully),
        ("readRawScalar", "(I)J", Self::RawScalar),
        ("blockHeader", "(Z)I", Self::Header),
        ("ready", "()Z", Self::Ready),
    ];

    pub fn find(name: &str, descriptor: &str) -> Option<Self> {
        Self::METHODS
            .iter()
            .find_map(|&(n, d, method)| ((n, d) == (name, descriptor)).then_some(method))
    }

    pub fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let locals = match self {
            Self::Read => read(class, linker, &mut code)?,
            Self::Range => range(class, linker, &mut code)?,
            Self::Skip => skip(class, linker, &mut code)?,
            Self::Available => available(class, linker, &mut code)?,
            Self::Close => {
                field(class, MODE, 0, &mut code);
                code.push(W::If(BlockType::Empty));
                empty(class, W::I32Const(-1), &mut code);
                code.push(W::End);
                field(class, SOURCE, 0, &mut code);
                code.push(W::Call(virtual_call(INPUT, "close", VOID, linker)?));
                vec![]
            }
            Self::PeekRaw => peek_raw(class, linker, &mut code)?,
            Self::RawRange => raw_range(class, linker, &mut code)?,
            Self::RawFully => raw_fully(class, linker, &mut code)?,
            Self::RawScalar => raw_scalar(class, linker, &mut code)?,
            Self::Header => header(class, linker, &mut code)?,
            Self::Ready => ready(class, linker, &mut code)?,
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

pub(super) fn allocate(block: u32, bytes: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(1),
        W::I32Const(CAPACITY),
        W::ArrayNewDefault(bytes),
        W::I32Const(5),
        W::ArrayNewDefault(bytes),
        W::I32Const(0),
        W::I32Const(0),
        W::I32Const(-1),
        W::I32Const(0),
        W::I32Const(-1),
        W::I32Const(0),
        W::I64Const(0),
        W::StructNew(block),
    ]);
}

// Restore an already counted token for the descriptor reader.
pub(super) fn restore_token(class: u32, receiver: u32, token: u32, code: &mut Vec<W<'static>>) {
    put(class, PEEK, receiver, [W::LocalGet(token)], code);
}

pub(super) fn consume_peek(class: u32, receiver: u32, code: &mut Vec<W<'static>>) {
    put(class, PEEK, receiver, [W::I32Const(-1)], code);
}

pub(super) fn resume(class: u32, receiver: u32, code: &mut Vec<W<'static>>) {
    put(class, MODE, receiver, [W::I32Const(1)], code);
    for member in [POSITION, END, UNREAD] {
        put(class, member, receiver, [W::I32Const(0)], code);
    }
}

pub(super) fn remaining(class: u32, receiver: u32, code: &mut Vec<W<'static>>) {
    field(class, END, receiver, code);
    code.extend([
        W::I32Const(0),
        W::I32GeS,
        W::If(BlockType::Result(ValType::I32)),
    ]);
    buffered(class, receiver, code);
    field(class, UNREAD, receiver, code);
    code.extend([W::I32Add, W::Else, W::I32Const(0), W::End]);
}

fn empty(class: u32, end: W<'static>, code: &mut Vec<W<'static>>) {
    put(class, POSITION, 0, [W::I32Const(0)], code);
    put(class, END, 0, [end], code);
    put(class, UNREAD, 0, [W::I32Const(0)], code);
}

pub(super) fn buffered(class: u32, receiver: u32, code: &mut Vec<W<'static>>) {
    field(class, END, receiver, code);
    field(class, POSITION, receiver, code);
    code.push(W::I32Sub);
}

// Count only reads from the underlying source. A buffered peek is charged once.
fn count(class: u32, result: u32, single: bool, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(result),
        W::I32Const(0),
        if single { W::I32GeS } else { W::I32GtS },
        W::If(BlockType::Empty),
        W::LocalGet(0),
        cast(class),
    ]);
    field(class, BYTES, 0, code);
    if single {
        code.push(W::I64Const(1));
    } else {
        code.extend([W::LocalGet(result), W::I64ExtendI32U]);
    }
    code.extend([
        W::I64Add,
        W::StructSet {
            struct_type_index: class,
            field_index: BYTES,
        },
        W::End,
    ]);
}
fn peek_raw<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    field(class, PEEK, 0, code);
    code.extend([
        W::LocalTee(1),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    let mut requested = Vec::new();
    field(class, SOURCE, 0, &mut requested);
    requested.extend([
        W::Call(virtual_call(INPUT, "read", SINGLE, linker)?),
        W::LocalTee(1),
    ]);
    put(class, PEEK, 0, requested, code);
    count(class, 1, true, code);
    code.extend([W::End, W::LocalGet(1)]);
    Ok(vec![ValType::I32])
}

fn raw_range<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let write = 4;
    let read = virtual_call(INPUT, "read", RANGE, linker)?;
    field(class, PEEK, 0, code);
    code.extend([
        W::LocalTee(write),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    field(class, SOURCE, 0, code);
    code.extend([
        W::LocalGet(1),
        W::LocalGet(2),
        W::LocalGet(3),
        W::Call(read),
        W::LocalTee(write),
    ]);
    count(class, write, false, code);
    code.extend([W::Return, W::End]);
    let bytes = linker.classes.load("[B")?;
    code.extend([
        W::LocalGet(1),
        cast(bytes),
        W::LocalGet(2),
        W::LocalGet(write),
        W::ArraySet(bytes),
    ]);
    consume_peek(class, 0, code);
    field(class, SOURCE, 0, code);
    code.extend([
        W::LocalGet(1),
        W::LocalGet(2),
        W::I32Const(1),
        W::I32Add,
        W::LocalGet(3),
        W::I32Const(1),
        W::I32Sub,
        W::Call(read),
        W::LocalTee(write),
    ]);
    count(class, write, false, code);
    code.extend([
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(1),
        W::Else,
        W::LocalGet(write),
        W::I32Const(1),
        W::I32Add,
        W::End,
    ]);
    Ok(vec![ValType::I32])
}

fn raw_fully<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let count = 4;
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(3),
        W::I32Const(0),
        W::I32LeS,
        W::BrIf(1),
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(2),
        W::LocalGet(3),
        W::Call(block_call(class, "readRaw", RANGE, linker)?),
        W::LocalTee(count),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    raise(Builtin::EOFException, linker, code);
    code.extend([
        W::End,
        W::LocalGet(2),
        W::LocalGet(count),
        W::I32Add,
        W::LocalSet(2),
        W::LocalGet(3),
        W::LocalGet(count),
        W::I32Sub,
        W::LocalSet(3),
        W::Br(0),
        W::End,
        W::End,
    ]);
    Ok(vec![ValType::I32])
}

fn raw_scalar<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let bytes = linker.classes.load("[B")?;
    let (index, value) = (2, 3);
    code.push(W::LocalGet(0));
    field(class, BUFFER, 0, code);
    code.extend([
        W::I32Const(0),
        W::LocalGet(1),
        W::Call(block_call(class, "readRawFully", FULLY, linker)?),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(index),
        W::LocalGet(1),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(value),
        W::I64Const(8),
        W::I64Shl,
    ]);
    field(class, BUFFER, 0, code);
    code.extend([
        cast(bytes),
        W::LocalGet(index),
        W::ArrayGetU(bytes),
        W::I64ExtendI32U,
        W::I64Or,
        W::LocalSet(value),
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(index),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(value),
    ]);
    Ok(vec![ValType::I32, ValType::I64])
}

fn read<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let bytes = linker.classes.load("[B")?;
    field(class, MODE, 0, code);
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    field(class, PEEK, 0, code);
    code.extend([
        W::LocalTee(1),
        W::I32Const(0),
        W::I32GeS,
        W::If(BlockType::Empty),
    ]);
    consume_peek(class, 0, code);
    code.extend([W::LocalGet(1), W::Return, W::End]);
    field(class, SOURCE, 0, code);
    code.extend([
        W::Call(virtual_call(INPUT, "read", SINGLE, linker)?),
        W::LocalTee(1),
    ]);
    count(class, 1, true, code);
    code.extend([W::Return, W::End]);
    ensure_ready(class, linker, code)?;
    field(class, BUFFER, 0, code);
    code.push(cast(bytes));
    field(class, POSITION, 0, code);
    code.extend([W::LocalTee(1), W::ArrayGetU(bytes)]);
    put(
        class,
        POSITION,
        0,
        [W::LocalGet(1), W::I32Const(1), W::I32Add],
        code,
    );
    Ok(vec![ValType::I32])
}

fn range<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (count, available) = (4, 5);
    code.extend([
        W::LocalGet(3),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
    field(class, MODE, 0, code);
    code.extend([
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(2),
        W::LocalGet(3),
        W::Call(block_call(class, "readRaw", RANGE, linker)?),
        W::Return,
        W::End,
    ]);
    ensure_ready(class, linker, code)?;
    buffered(class, 0, code);
    code.extend([
        W::LocalSet(available),
        W::LocalGet(3),
        W::LocalGet(available),
        W::LocalGet(3),
        W::LocalGet(available),
        W::I32LtS,
        W::Select,
        W::LocalSet(count),
    ]);
    field(class, BUFFER, 0, code);
    field(class, POSITION, 0, code);
    let copy = linker.call(
        class,
        &MethodRef {
            class: Builtin::System.name().into(),
            name: "arraycopy".into(),
            descriptor: "(Ljava/lang/Object;ILjava/lang/Object;II)V".into(),
        },
        false,
    )?;
    code.extend([
        W::LocalGet(1),
        W::LocalGet(2),
        W::LocalGet(count),
        W::Call(copy),
    ]);
    advance(class, count, code);
    code.push(W::LocalGet(count));
    Ok(vec![ValType::I32; 2])
}

fn ensure_ready<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::LocalGet(0),
        W::Call(block_call(class, "ready", "()Z", linker)?),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(-1),
        W::Return,
        W::End,
    ]);
    Ok(())
}

fn advance(class: u32, amount: u32, code: &mut Vec<W<'static>>) {
    let mut value = Vec::new();
    field(class, POSITION, 0, &mut value);
    value.extend([W::LocalGet(amount), W::I32Add]);
    put(class, POSITION, 0, value, code);
}

fn skip<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (remaining, capacity, count) = (2, 3, 4);
    code.extend([
        W::LocalGet(1),
        W::LocalSet(remaining),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(remaining),
        W::I64Const(0),
        W::I64LeS,
        W::BrIf(1),
    ]);
    field(class, MODE, 0, code);
    code.push(W::If(BlockType::Empty));
    code.extend([
        W::LocalGet(0),
        W::Call(block_call(class, "ready", "()Z", linker)?),
        W::I32Eqz,
        W::BrIf(2),
    ]);
    buffered(class, 0, code);
    code.extend([
        W::LocalSet(capacity),
        W::Else,
        W::I32Const(CAPACITY),
        W::LocalSet(capacity),
        W::End,
    ]);
    code.extend([
        W::LocalGet(remaining),
        W::I32WrapI64,
        W::LocalGet(capacity),
        W::LocalGet(remaining),
        W::LocalGet(capacity),
        W::I64ExtendI32U,
        W::I64LeU,
        W::Select,
        W::LocalSet(count),
    ]);
    field(class, MODE, 0, code);
    code.push(W::If(BlockType::Empty));
    advance(class, count, code);
    code.extend([W::Else, W::LocalGet(0)]);
    field(class, BUFFER, 0, code);
    code.extend([
        W::I32Const(0),
        W::LocalGet(count),
        W::Call(block_call(class, "readRaw", RANGE, linker)?),
        W::LocalTee(count),
        W::I32Const(0),
        W::I32LtS,
        W::BrIf(2),
        W::End,
        W::LocalGet(remaining),
        W::LocalGet(count),
        W::I64ExtendI32U,
        W::I64Sub,
        W::LocalSet(remaining),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(1),
        W::LocalGet(remaining),
        W::I64Sub,
    ]);
    Ok(vec![ValType::I64, ValType::I32, ValType::I32])
}

fn raw_available<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    field(class, SOURCE, 0, code);
    code.push(W::Call(virtual_call(INPUT, "available", SINGLE, linker)?));
    field(class, PEEK, 0, code);
    code.extend([W::I32Const(0), W::I32GeS, W::I32Add]);
    Ok(())
}

fn available<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (next, avail, unread) = (1, 2, 3);
    field(class, MODE, 0, code);
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    raw_available(class, linker, code)?;
    code.extend([W::Return, W::End]);
    buffered(class, 0, code);
    code.push(W::I32Eqz);
    field(class, UNREAD, 0, code);
    code.extend([
        W::I32Eqz,
        W::I32And,
        W::If(BlockType::Empty),
        W::Loop(BlockType::Empty),
    ]);
    code.extend([
        W::LocalGet(0),
        W::I32Const(0),
        W::Call(block_call(class, "blockHeader", "(Z)I", linker)?),
        W::LocalTee(next),
        W::I32Eqz,
        W::BrIf(0),
        W::End,
        W::LocalGet(next),
        W::I32Const(HEADER_BLOCKED),
        W::I32Ne,
        W::If(BlockType::Empty),
    ]);
    empty(class, W::I32Const(0), code);
    code.extend([
        W::LocalGet(next),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    put(class, END, 0, [W::I32Const(-1)], code);
    code.push(W::Else);
    put(class, UNREAD, 0, [W::LocalGet(next)], code);
    code.extend([W::End, W::End, W::End]);
    field(class, END, 0, code);
    code.extend([
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
    field(class, UNREAD, 0, code);
    code.extend([
        W::LocalTee(unread),
        W::I32Const(0),
        W::I32GtS,
        W::If(BlockType::Empty),
    ]);
    raw_available(class, linker, code)?;
    code.extend([
        W::LocalTee(avail),
        W::LocalGet(unread),
        W::LocalGet(avail),
        W::LocalGet(unread),
        W::I32LtS,
        W::Select,
        W::LocalSet(avail),
        W::End,
    ]);
    buffered(class, 0, code);
    code.extend([W::LocalGet(avail), W::I32Add]);
    Ok(vec![ValType::I32; 3])
}

fn header<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (available, token, width, length, failure, message) = (2, 3, 4, 5, 6, 7);
    let bytes = linker.classes.load("[B")?;
    field(class, DEFAULT_DATA_END, 0, code);
    code.extend([W::If(BlockType::Empty), W::I32Const(-1), W::Return, W::End]);
    exceptions::open_catch(code);
    code.push(W::Loop(BlockType::Empty));
    code.extend([
        W::I32Const(i32::MAX),
        W::LocalSet(available),
        W::LocalGet(1),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    raw_available(class, linker, code)?;
    code.extend([
        W::LocalTee(available),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(HEADER_BLOCKED),
        W::Return,
        W::End,
        W::End,
        W::LocalGet(0),
        W::Call(block_call(class, "peekRaw", SINGLE, linker)?),
        W::LocalTee(token),
        W::I32Const(0x79),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    consume_peek(class, 0, code);
    code.extend([
        W::Br(1),
        W::End,
        W::LocalGet(token),
        W::I32Const(0x77),
        W::I32Eq,
        W::LocalGet(token),
        W::I32Const(0x7a),
        W::I32Eq,
        W::I32Or,
        W::If(BlockType::Empty),
        W::I32Const(2),
        W::I32Const(5),
        W::LocalGet(token),
        W::I32Const(0x77),
        W::I32Eq,
        W::Select,
        W::LocalTee(width),
        W::LocalGet(available),
        W::I32GtS,
        W::If(BlockType::Empty),
        W::I32Const(HEADER_BLOCKED),
        W::Return,
        W::End,
        W::LocalGet(0),
    ]);
    field(class, HEADER, 0, code);
    code.extend([
        W::I32Const(0),
        W::LocalGet(width),
        W::Call(block_call(class, "readRawFully", FULLY, linker)?),
        W::LocalGet(width),
        W::I32Const(2),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    field(class, HEADER, 0, code);
    code.extend([
        cast(bytes),
        W::I32Const(1),
        W::ArrayGetU(bytes),
        W::Return,
        W::End,
    ]);
    for index in 1..=4 {
        field(class, HEADER, 0, code);
        code.extend([
            cast(bytes),
            W::I32Const(index),
            W::ArrayGetU(bytes),
            W::I32Const((4 - index) * 8),
            W::I32Shl,
        ]);
        if index != 1 {
            code.push(W::I32Or);
        }
    }
    code.extend([
        W::LocalTee(length),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    let decimal = linker.call(
        class,
        &MethodRef {
            class: Builtin::String.name().into(),
            name: "valueOf".into(),
            descriptor: "(I)Ljava/lang/String;".into(),
        },
        false,
    )?;
    code.extend([
        W::Call(concat::word("illegal block data header length: ", linker)),
        W::LocalGet(length),
        W::Call(decimal),
        W::Call(linker.concatenate_strings(2)),
        W::LocalSet(message),
    ]);
    exceptions::throw_new_with_message(linker.exception(CORRUPTED), W::LocalGet(message), code);
    code.extend([
        W::End,
        W::LocalGet(length),
        W::Return,
        W::End,
        W::LocalGet(token),
        W::I32Const(0),
        W::I32GeS,
        W::LocalGet(token),
        W::I32Const(0x70),
        W::I32LtU,
        W::LocalGet(token),
        W::I32Const(0x7e),
        W::I32GtU,
        W::I32Or,
        W::I32And,
        W::If(BlockType::Empty),
    ]);
    hex_error("invalid type code: ", &[(token, 2)], message, linker, code)?;
    code.extend([W::End, W::I32Const(-1), W::Return, W::End]);
    exceptions::close_catch(code);
    code.extend([
        W::LocalTee(failure),
        W::RefTestNonNull(HeapType::Concrete(linker.exception(Builtin::EOFException))),
        W::If(BlockType::Empty),
    ]);
    fail(
        CORRUPTED,
        "unexpected EOF while reading block data header",
        linker,
        code,
    );
    code.extend([W::End, W::LocalGet(failure), W::Throw(exceptions::TAG)]);
    Ok(vec![
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
    ])
}

fn ready<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (count, amount, failure) = (1, 2, 3);
    exceptions::open_catch(code);
    code.push(W::Loop(BlockType::Empty));
    buffered(class, 0, code);
    code.extend([W::If(BlockType::Empty)]);
    field(class, END, 0, code);
    code.extend([W::I32Const(0), W::I32GeS, W::Return, W::End]);
    put(class, POSITION, 0, [W::I32Const(0)], code);
    field(class, UNREAD, 0, code);
    code.extend([
        W::LocalTee(amount),
        W::I32Const(0),
        W::I32GtS,
        W::If(BlockType::Empty),
        W::LocalGet(0),
    ]);
    field(class, BUFFER, 0, code);
    code.extend([
        W::I32Const(0),
        W::LocalGet(amount),
        W::I32Const(CAPACITY),
        W::LocalGet(amount),
        W::I32Const(CAPACITY),
        W::I32LtS,
        W::Select,
        W::Call(block_call(class, "readRaw", RANGE, linker)?),
        W::LocalTee(count),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    fail(
        CORRUPTED,
        "unexpected EOF in middle of data block",
        linker,
        code,
    );
    code.push(W::End);
    put(class, END, 0, [W::LocalGet(count)], code);
    put(
        class,
        UNREAD,
        0,
        [W::LocalGet(amount), W::LocalGet(count), W::I32Sub],
        code,
    );
    code.extend([
        W::Else,
        W::LocalGet(0),
        W::I32Const(1),
        W::Call(block_call(class, "blockHeader", "(Z)I", linker)?),
        W::LocalTee(count),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    empty(class, W::I32Const(-1), code);
    code.extend([W::I32Const(0), W::Return, W::End]);
    put(class, END, 0, [W::I32Const(0)], code);
    put(class, UNREAD, 0, [W::LocalGet(count)], code);
    code.extend([W::End, W::Br(0), W::End]);
    exceptions::close_catch(code);
    code.extend([
        W::LocalTee(failure),
        W::RefTestNonNull(HeapType::Concrete(linker.exception(Builtin::IOException))),
        W::If(BlockType::Empty),
    ]);
    empty(class, W::I32Const(-1), code);
    code.extend([W::End, W::LocalGet(failure), W::Throw(exceptions::TAG)]);
    Ok(vec![ValType::I32, ValType::I32, PAYLOAD])
}
