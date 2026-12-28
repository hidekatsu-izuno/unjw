use super::{
    BIT_SET, BlockType, Builtin, Helper, Layout, Linker, PAYLOAD, Read, Result, Seek, USED,
    ValType, W, WORDS, cast, check_range, concat, nonnull_argument, step, virtual_call, word_index,
};
use crate::wasm::bytecode::{exceptions, nio};

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Input {
    Longs,
    Bytes,
    Buffer,
    LongBuffer,
}

pub(super) fn clone_set<R: Read + Seek>(
    layout: Layout,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    const CAPACITY: u32 = 1;
    const USED_WORDS: u32 = 2;
    const REPLACEMENT: u32 = 3;
    const COPY: u32 = 4;

    // Cloning a non-sticky BitSet can trim the original's capacity as well.
    layout.trim_capacity(0, CAPACITY, USED_WORDS, REPLACEMENT, code);
    code.extend([
        W::LocalGet(0),
        W::Call(linker.object_clone()),
        W::LocalSet(COPY),
    ]);
    layout.copy_words(0, CAPACITY, USED_WORDS, REPLACEMENT, code);
    layout.set(COPY, WORDS, W::LocalGet(REPLACEMENT), code);
    code.push(W::LocalGet(COPY));
    vec![ValType::I32, ValType::I32, PAYLOAD, PAYLOAD]
}

pub(super) fn slice<R: Read + Seek>(
    layout: Layout,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const FROM: u32 = 1;
    const TO: u32 = 2;
    const DETAIL: u32 = 3;
    const WIDTH: u32 = 4;
    const COUNT: u32 = 5;
    const TARGET: u32 = 6;
    const SOURCE: u32 = 7;
    const SHIFT: u32 = 8;
    const RESULT: u32 = 9;
    const WORD: u32 = 10;
    let class = linker.builtin_instance(BIT_SET);
    let length = virtual_call(BIT_SET, "length", "()I", linker)?;
    check_range(DETAIL, linker, code)?;
    code.extend([
        W::LocalGet(0),
        W::Call(length),
        W::LocalTee(WIDTH),
        // With bit Integer.MAX_VALUE set, length is 2^31 as an unsigned i32.
        W::LocalGet(FROM),
        W::I32LeU,
        W::LocalGet(FROM),
        W::LocalGet(TO),
        W::I32Eq,
        W::I32Or,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::ArrayNewDefault(layout.words),
        W::I32Const(0),
        W::I32Const(1),
        W::StructNew(class),
        W::Return,
        W::End,
    ]);
    super::min(WIDTH, TO, code);
    code.extend([
        W::LocalGet(FROM),
        W::I32Sub,
        W::LocalTee(WIDTH),
        W::I32Const(63),
        W::I32Add,
    ]);
    word_index(code);
    code.extend([
        W::LocalTee(COUNT),
        W::ArrayNewDefault(layout.words),
        W::LocalGet(COUNT),
        W::I32Const(1),
        W::StructNew(class),
        W::LocalSet(RESULT),
        W::LocalGet(FROM),
    ]);
    word_index(code);
    code.extend([
        W::LocalSet(SOURCE),
        W::LocalGet(FROM),
        W::I32Const(63),
        W::I32And,
        W::LocalSet(SHIFT),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(TARGET),
        W::LocalGet(COUNT),
        W::I32GeU,
        W::BrIf(1),
    ]);
    layout.word(0, SOURCE, code);
    code.extend([
        W::LocalGet(SHIFT),
        W::I64ExtendI32U,
        W::I64ShrU,
        W::LocalSet(WORD),
    ]);
    step(SOURCE, 1, code);
    code.push(W::LocalGet(SOURCE));
    layout.get(0, USED, code);
    code.extend([
        W::I32LtU,
        W::LocalGet(SHIFT),
        W::I32Eqz,
        W::I32Eqz,
        W::I32And,
        W::If(BlockType::Empty),
    ]);
    layout.word(0, SOURCE, code);
    code.extend([
        W::I32Const(64),
        W::LocalGet(SHIFT),
        W::I32Sub,
        W::I64ExtendI32U,
        W::I64Shl,
        W::LocalGet(WORD),
        W::I64Or,
        W::LocalSet(WORD),
        W::End,
        W::LocalGet(TARGET),
        W::I32Const(1),
        W::I32Add,
        W::LocalGet(COUNT),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::I64Const(-1),
        W::I32Const(0),
        W::LocalGet(WIDTH),
        W::I32Sub,
        W::I64ExtendI32U,
        W::I64ShrU,
        W::LocalGet(WORD),
        W::I64And,
        W::LocalSet(WORD),
        W::End,
    ]);
    layout.storage(RESULT, code);
    code.extend([
        W::LocalGet(TARGET),
        W::LocalGet(WORD),
        W::ArraySet(layout.words),
    ]);
    step(TARGET, 1, code);
    code.extend([
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(RESULT),
        W::Call(linker.bit_set_helper(Helper::Trim)),
        W::LocalGet(RESULT),
    ]);
    Ok(vec![
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        ValType::I64,
    ])
}

pub(super) fn from<R: Read + Seek>(
    layout: Layout,
    input: Input,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const LENGTH: u32 = 1;
    const COUNT: u32 = 2;
    const STORAGE: u32 = 3;
    const CURSOR: u32 = 4;
    const WORD: u32 = 5;
    let class = linker.builtin_instance(BIT_SET);
    let bytes = linker.classes.load("[B")?;
    let null_message = match input {
        Input::Longs => "Cannot read the array length because \"longs\" is null",
        Input::Bytes => "Cannot read the array length because \"array\" is null",
        Input::LongBuffer => "Cannot invoke \"java.nio.LongBuffer.slice()\" because \"lb\" is null",
        Input::Buffer => "Cannot invoke \"java.nio.ByteBuffer.slice()\" because \"bb\" is null",
    };
    nonnull_argument(0, null_message, linker, code);
    let words = matches!(input, Input::Longs | Input::LongBuffer);
    let get = if matches!(input, Input::Buffer | Input::LongBuffer) {
        let (buffer, descriptor, read) = if words {
            (nio::Class::LongBuffer, "()Ljava/nio/LongBuffer;", "(I)J")
        } else {
            (nio::Class::ByteBuffer, "()Ljava/nio/ByteBuffer;", "(I)B")
        };
        let buffer = Builtin::Nio(buffer);
        let slice = virtual_call(buffer, "slice", descriptor, linker)?;
        let remaining = virtual_call(Builtin::Nio(nio::Class::Buffer), "remaining", "()I", linker)?;
        let get = virtual_call(buffer, "get", read, linker)?;
        code.extend([
            W::LocalGet(0),
            W::Call(slice),
            W::LocalTee(0),
            W::Call(remaining),
        ]);
        Some(get)
    } else {
        code.extend([
            W::LocalGet(0),
            cast(if matches!(input, Input::Longs) {
                layout.words
            } else {
                bytes
            }),
            W::ArrayLen,
        ]);
        None
    };
    let load = |index: &[W<'static>], code: &mut Vec<W<'static>>| {
        code.push(W::LocalGet(0));
        if get.is_none() {
            code.push(cast(if matches!(input, Input::Longs) {
                layout.words
            } else {
                bytes
            }));
        }
        code.extend_from_slice(index);
        code.push(match input {
            Input::Longs => W::ArrayGet(layout.words),
            Input::Bytes => W::ArrayGetU(bytes),
            Input::Buffer | Input::LongBuffer => W::Call(get.expect("buffer getter")),
        });
    };

    code.extend([
        W::LocalSet(LENGTH),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(LENGTH),
        W::I32Eqz,
        W::BrIf(1),
    ]);
    load(&[W::LocalGet(LENGTH), W::I32Const(1), W::I32Sub], code);
    if words {
        code.push(W::I64Eqz);
    } else {
        code.push(W::I32Eqz);
    }
    code.extend([W::I32Eqz, W::BrIf(1)]);
    step(LENGTH, -1, code);
    code.extend([W::Br(0), W::End, W::End, W::LocalGet(LENGTH)]);
    if !words {
        code.extend([W::I32Const(7), W::I32Add, W::I32Const(3), W::I32ShrU]);
    }
    // Trim padding first. Even the last bit of the last nonzero word
    // must be addressable by a nonnegative Java int.
    code.extend([
        W::LocalTee(COUNT),
        W::I32Const(i32::MAX / 64 + 1),
        W::I32GtU,
        W::If(BlockType::Empty),
    ]);
    code.extend(exceptions::throw_new(linker.exception(Builtin::IllegalArgumentException)));
    code.extend([
        W::End,
        W::LocalGet(COUNT),
        W::ArrayNewDefault(layout.words),
        W::LocalSet(STORAGE),
    ]);
    if matches!(input, Input::Longs) {
        code.extend([
            W::LocalGet(STORAGE),
            cast(layout.words),
            W::I32Const(0),
            W::LocalGet(0),
            cast(layout.words),
            W::I32Const(0),
            W::LocalGet(LENGTH),
            layout.array_copy(),
        ]);
    } else if words {
        code.extend([
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(CURSOR),
            W::LocalGet(COUNT),
            W::I32GeU,
            W::BrIf(1),
            W::LocalGet(STORAGE),
            cast(layout.words),
            W::LocalGet(CURSOR),
        ]);
        load(&[W::LocalGet(CURSOR)], code);
        code.push(W::ArraySet(layout.words));
        step(CURSOR, 1, code);
        code.extend([W::Br(0), W::End, W::End]);
    } else {
        code.extend([
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(CURSOR),
            W::LocalGet(LENGTH),
            W::I32GeU,
            W::BrIf(1),
            W::LocalGet(CURSOR),
            W::I32Const(3),
            W::I32ShrU,
            W::LocalSet(WORD),
            W::LocalGet(STORAGE),
            cast(layout.words),
            W::LocalGet(WORD),
            W::LocalGet(STORAGE),
            cast(layout.words),
            W::LocalGet(WORD),
            W::ArrayGet(layout.words),
        ]);
        load(&[W::LocalGet(CURSOR)], code);
        if matches!(input, Input::Buffer) {
            code.extend([W::I32Const(255), W::I32And]);
        }
        code.extend([
            W::I64ExtendI32U,
            W::LocalGet(CURSOR),
            W::I32Const(3),
            W::I32Shl,
            W::I64ExtendI32U,
            W::I64Shl,
            W::I64Or,
            W::ArraySet(layout.words),
        ]);
        step(CURSOR, 1, code);
        code.extend([W::Br(0), W::End, W::End]);
    }
    code.extend([
        W::LocalGet(STORAGE),
        W::LocalGet(COUNT),
        W::I32Const(0),
        W::StructNew(class),
    ]);
    Ok(vec![
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
    ])
}

pub(super) fn to_array<R: Read + Seek>(
    layout: Layout,
    bytes: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const LENGTH: u32 = 1;
    const ARRAY: u32 = 2;
    const CURSOR: u32 = 3;
    if !bytes {
        layout.get(0, USED, code);
        code.push(W::LocalSet(LENGTH));
        layout.copy_words(0, LENGTH, LENGTH, ARRAY, code);
        code.push(W::LocalGet(ARRAY));
        return Ok(vec![ValType::I32, PAYLOAD]);
    }
    let bytes = linker.classes.load("[B")?;
    layout.length(0, code);
    code.extend([
        W::I32Const(7),
        W::I32Add,
        W::I32Const(3),
        W::I32ShrU,
        W::LocalTee(LENGTH),
        W::ArrayNewDefault(bytes),
        W::LocalSet(ARRAY),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(CURSOR),
        W::LocalGet(LENGTH),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(ARRAY),
        cast(bytes),
        W::LocalGet(CURSOR),
    ]);
    layout.storage(0, code);
    code.extend([
        W::LocalGet(CURSOR),
        W::I32Const(3),
        W::I32ShrU,
        W::ArrayGet(layout.words),
        W::LocalGet(CURSOR),
        W::I32Const(3),
        W::I32Shl,
        W::I64ExtendI32U,
        W::I64ShrU,
        W::I32WrapI64,
        W::ArraySet(bytes),
    ]);
    step(CURSOR, 1, code);
    code.extend([W::Br(0), W::End, W::End, W::LocalGet(ARRAY)]);
    Ok(vec![ValType::I32, PAYLOAD, ValType::I32])
}

pub(super) fn to_string<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const BUILDER: u32 = 1;
    const INDEX: u32 = 2;
    const RUN_END: u32 = 3;
    let builder = Builtin::StringBuilder;
    let (class, init) = super::super::constructor(0, builder, "()V", linker)?;
    let append_char = virtual_call(builder, "append", "(C)Ljava/lang/StringBuilder;", linker)?;
    let append_int = virtual_call(builder, "append", "(I)Ljava/lang/StringBuilder;", linker)?;
    let append_string = virtual_call(
        builder,
        "append",
        "(Ljava/lang/String;)Ljava/lang/StringBuilder;",
        linker,
    )?;
    let finish = virtual_call(builder, "toString", "()Ljava/lang/String;", linker)?;
    let next_set = virtual_call(BIT_SET, "nextSetBit", "(I)I", linker)?;
    let next_clear = virtual_call(BIT_SET, "nextClearBit", "(I)I", linker)?;
    let separator = concat::word(", ", linker);
    code.extend([
        W::StructNewDefault(class),
        W::LocalTee(BUILDER),
        W::Call(init),
        W::LocalGet(BUILDER),
        W::I32Const(i32::from(b'{')),
        W::Call(append_char),
        W::Drop,
        W::LocalGet(0),
        W::I32Const(0),
        W::Call(next_set),
        W::LocalTee(INDEX),
        W::I32Const(0),
        W::I32GeS,
        W::If(BlockType::Empty),
        W::LocalGet(BUILDER),
        W::LocalGet(INDEX),
        W::Call(append_int),
        W::Drop,
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
    ]);
    step(INDEX, 1, code);
    code.extend([
        W::LocalGet(INDEX),
        W::I32Const(0),
        W::I32LtS,
        W::BrIf(1),
        W::LocalGet(0),
        W::LocalGet(INDEX),
        W::Call(next_set),
        W::LocalTee(INDEX),
        W::I32Const(0),
        W::I32LtS,
        W::BrIf(1),
        W::LocalGet(0),
        W::LocalGet(INDEX),
        W::Call(next_clear),
        W::LocalSet(RUN_END),
        W::Loop(BlockType::Empty),
        W::LocalGet(BUILDER),
        W::Call(separator),
        W::Call(append_string),
        W::LocalGet(INDEX),
        W::Call(append_int),
        W::Drop,
    ]);
    step(INDEX, 1, code);
    code.extend([
        W::LocalGet(INDEX),
        W::LocalGet(RUN_END),
        W::I32Ne,
        W::BrIf(0),
        W::End,
        W::Br(0),
        W::End,
        W::End,
        W::End,
        W::LocalGet(BUILDER),
        W::I32Const(i32::from(b'}')),
        W::Call(append_char),
        W::Call(finish),
    ]);
    Ok(vec![PAYLOAD, ValType::I32, ValType::I32])
}
