use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::wasm::bytecode::{
    exceptions::{self, Builtin, PAYLOAD},
    language::character::surrogate,
    link::Linker,
};

use super::{
    VALUE,
    string_ranges::{throw_index_message, throw_indices},
};

const SOURCE: u32 = 1;
const OFFSET: u32 = 2;
const COUNT: u32 = 3;
const END: u32 = 4;
const INDEX: u32 = 5;
const POINT: u32 = 6;
const UNITS: u32 = 7;
const OUTPUT: u32 = 8;
const WRITTEN: u32 = 9;

pub(super) fn at<R: Read + Seek>(
    string: u32,
    chars: u32,
    bytes: u32,
    points: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    let (index, array, length, cursor) = (1, 2, 3, 4);
    let release = linker.classes.target_release();
    let compact_check = !points && matches!(release, 11 | 17);
    let mut locals = vec![PAYLOAD, ValType::I32];
    if compact_check || points {
        locals.push(ValType::I32);
    }
    code.extend(super::string_storage(0, string));
    code.extend([
        W::LocalSet(array),
        W::LocalGet(index),
        W::LocalGet(array),
        W::RefCastNonNull(super::arrays::ARRAY_HEAP),
        W::ArrayLen,
        W::LocalTee(length),
        W::I32GeU,
        W::If(BlockType::Empty),
    ]);
    let layout = [string, chars];
    let legacy = [("String index out of range: ", index)];
    // Only failed charAt calls on 11 and 17 distinguish compact Latin-1
    // strings from UTF-16. Wide arrays can still contain Latin-1 only.
    if compact_check {
        code.extend([
            W::LocalGet(array),
            W::RefTestNonNull(HeapType::Concrete(bytes)),
            W::If(BlockType::Empty),
        ]);
        throw_indices(layout, &legacy, linker, code);
        code.push(W::End);
        code.extend([
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(cursor),
            W::LocalGet(length),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        throw_indices(layout, &legacy, linker, code);
        code.push(W::End);
        code.extend(super::unit(array, cursor, chars));
        code.extend([
            W::I32Const(255),
            W::I32GtU,
            W::BrIf(1),
            W::LocalGet(cursor),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(cursor),
            W::Br(0),
            W::End,
            W::End,
        ]);
    }
    let parts: &[_] = match release {
        8 => &legacy,
        11 => &[("index ", index), (",length ", length)],
        17 => &[("index ", index), (", length ", length)],
        _ => &[("Index ", index), (" out of bounds for length ", length)],
    };
    throw_indices(layout, parts, linker, code);
    code.push(W::End);
    code.extend([
        W::LocalGet(array),
        W::RefTestNonNull(HeapType::Concrete(bytes)),
        W::If(BlockType::Empty),
    ]);
    code.extend(super::unit(array, index, bytes));
    code.extend([W::Return, W::End]);
    code.extend(super::unit(array, index, chars));
    if points {
        // The bounds check's length and cursor slots are free on success.
        code_point_at(chars, [index,array,length,cursor],code);
    }
    locals
}

pub(in crate::wasm::bytecode) fn code_point_at(
    chars: u32, [index, array, high, low]: [u32; 4], code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::LocalTee(high),
        W::I32Const(0xd800),
        W::I32Sub,
        W::I32Const(0x400),
        W::I32LtU,
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::LocalGet(array),
        W::RefCastNonNull(HeapType::Concrete(chars)),
        W::ArrayLen,
        W::I32LtU,
        W::I32And,
        W::If(BlockType::Empty),
        W::LocalGet(array),
        W::RefCastNonNull(HeapType::Concrete(chars)),
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::ArrayGetU(chars),
        W::LocalTee(low),
        W::I32Const(0xdc00),
        W::I32Sub,
        W::I32Const(0x400),
        W::I32LtU,
        W::If(BlockType::Empty),
        W::LocalGet(high),
        W::I32Const(0xd800),
        W::I32Sub,
        W::I32Const(10),
        W::I32Shl,
        W::LocalGet(low),
        W::I32Const(0xdc00),
        W::I32Sub,
        W::I32Add,
        W::I32Const(0x10000),
        W::I32Add,
        W::LocalSet(high),
        W::End,
        W::End,
        W::LocalGet(high),
    ]);
}

pub(super) fn before<R: Read + Seek>(
    string: u32,
    chars: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> [ValType; 5] {
    let (array, length, position, low, high) = (2, 3, 4, 5, 6);
    code.extend(super::text(0, string, chars));
    code.extend([
        W::LocalTee(array),
        W::RefCastNonNull(HeapType::Concrete(chars)),
        W::ArrayLen,
        W::LocalSet(length),
        W::LocalGet(1),
        W::I32Const(1),
        W::I32Sub,
        W::LocalTee(position),
        W::LocalGet(length),
        W::I32GeU,
        W::If(BlockType::Empty),
    ]);
    let legacy = [("String index out of range: ", 1)];
    let modern = [("Index ", position), (" out of bounds for length ", length)];
    let parts: &[_] = if linker.classes.target_release() >= 21 {
        &modern
    } else {
        &legacy
    };
    throw_indices([string, chars], parts, linker, code);
    code.push(W::End);
    code.extend(super::unit(array, position, chars));
    code.extend([
        W::LocalTee(low),
        W::I32Const(0xdc00),
        W::I32Sub,
        W::I32Const(0x400),
        W::I32LtU,
        W::LocalGet(position),
        W::I32Eqz,
        W::I32Eqz,
        W::I32And,
        W::If(BlockType::Empty),
        W::LocalGet(position),
        W::I32Const(1),
        W::I32Sub,
        W::LocalSet(position),
    ]);
    code.extend(super::unit(array, position, chars));
    code.extend([
        W::LocalTee(high),
        W::I32Const(0xd800),
        W::I32Sub,
        W::I32Const(0x400),
        W::I32LtU,
        W::If(BlockType::Empty),
    ]);
    super::super::language::character::combine_surrogates(high, low, code);
    code.extend([W::Return, W::End, W::End, W::LocalGet(low)]);
    [
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
    ]
}

pub(super) fn count<R: Read + Seek>(
    string: u32,
    chars: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> [ValType; 3] {
    let [begin, limit, array, end, unit] = [1, 2, 3, 4, 5];
    code.extend(super::text(0, string, chars));
    code.extend([
        W::LocalTee(array),
        W::RefCastNonNull(HeapType::Concrete(chars)),
        W::ArrayLen,
        W::LocalTee(end),
        W::LocalGet(limit),
        W::I32LtU,
        W::LocalGet(begin),
        W::LocalGet(limit),
        W::I32GtU,
        W::I32Or,
        W::If(BlockType::Empty),
    ]);
    if linker.classes.target_release() >= 21 {
        throw_index_message(
            Builtin::IndexOutOfBoundsException,
            [string, chars],
            &[
                ("Range [", begin),
                (", ", limit),
                (") out of bounds for length ", end),
            ],
            linker,
            code,
        );
    } else {
        code.extend(exceptions::throw_new(
            linker.exception(Builtin::IndexOutOfBoundsException),
        ));
    }
    code.extend([
        W::End,
        W::LocalGet(limit),
        W::LocalTee(end),
        W::LocalGet(begin),
        W::I32Sub,
        W::LocalSet(limit),
    ]);
    super::super::language::character::array::count_range(
        chars,
        [array, begin, limit, end, unit],
        code,
    );
    [PAYLOAD, ValType::I32, ValType::I32]
}

pub(super) fn construct<R: Read + Seek>(
    string: u32,
    chars: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<[ValType; 6]> {
    let ints = linker.classes.load("[I")?;
    super::string_ranges::validate_constructor_range(
        [string, chars, ints],
        super::string_ranges::Input::CodePoints,
        linker,
        code,
    );

    code.extend([
        W::LocalGet(COUNT),
        W::LocalSet(UNITS),
        W::LocalGet(OFFSET),
        W::LocalGet(COUNT),
        W::I32Add,
        W::LocalSet(END),
    ]);
    read_next_point(ints, code);
    code.extend([
        W::LocalGet(POINT),
        W::I32Const(0xffff),
        W::I32GtU,
        W::If(BlockType::Empty),
        W::LocalGet(POINT),
        W::I32Const(0x10ffff),
        W::I32GtU,
        W::If(BlockType::Empty),
    ]);
    throw_index_message(
        Builtin::IllegalArgumentException,
        [string, chars],
        &[("", POINT)],
        linker,
        code,
    );
    code.extend([
        W::End,
        W::LocalGet(UNITS),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(UNITS),
        W::End,
    ]);
    advance_index(INDEX, code);
    code.extend([
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(UNITS),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::OutOfMemoryError),
    ));
    code.extend([
        W::End,
        W::LocalGet(UNITS),
        W::ArrayNewDefault(chars),
        W::LocalSet(OUTPUT),
    ]);

    read_next_point(ints, code);
    output_slot(chars, code);
    code.extend([
        W::LocalGet(POINT),
        W::I32Const(0xffff),
        W::I32GtU,
        W::If(BlockType::Result(ValType::I32)),
    ]);
    surrogate(POINT, true, code);
    code.extend([W::Else, W::LocalGet(POINT), W::End, W::ArraySet(chars)]);
    advance_index(WRITTEN, code);
    code.extend([
        W::LocalGet(POINT),
        W::I32Const(0xffff),
        W::I32GtU,
        W::If(BlockType::Empty),
    ]);
    output_slot(chars, code);
    surrogate(POINT, false, code);
    code.push(W::ArraySet(chars));
    advance_index(WRITTEN, code);
    code.push(W::End);
    advance_index(INDEX, code);
    code.extend([
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(0),
        W::RefCastNonNull(HeapType::Concrete(string)),
        W::LocalGet(OUTPUT),
        W::StructSet {
            struct_type_index: string,
            field_index: VALUE,
        },
    ]);
    Ok([
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        ValType::I32,
    ])
}

fn read_next_point(ints: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(OFFSET),
        W::LocalSet(INDEX),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(END),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(SOURCE),
        W::RefCastNonNull(HeapType::Concrete(ints)),
        W::LocalGet(INDEX),
        W::ArrayGet(ints),
        W::LocalSet(POINT),
    ]);
}

fn output_slot(chars: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(OUTPUT),
        W::RefCastNonNull(HeapType::Concrete(chars)),
        W::LocalGet(WRITTEN),
    ]);
}

fn advance_index(index: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(index),
    ]);
}
