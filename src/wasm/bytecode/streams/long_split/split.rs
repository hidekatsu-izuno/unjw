//! Characteristics and size estimates for reference and primitive pipelines.

use super::*;
use pipeline::{FENCE, LONG_FENCE, PARENT, any_stage};

pub(in crate::wasm::bytecode::streams) fn flags<R: Read + Seek>(
    stream: u32,
    linker: &mut Linker<R>,
) -> Result<Vec<W<'static>>> {
    const STAGE: u32 = 1;
    const FLAGS: u32 = 2;
    let mut code = field(stream, 0, KIND).to_vec();
    code.push(W::LocalSet(STAGE));
    for (stages, flags) in [
        (pipeline::GENERATE_STAGES, IMMUTABLE),
        (&[Stage::Iterate][..], ORDERED | IMMUTABLE),
        (
            &[Stage::SizedGenerate][..],
            IMMUTABLE | NONNULL | SIZE_FLAGS,
        ),
        (
            &[Stage::LongIterate, Stage::IntIterate, Stage::DoubleIterate][..],
            IMMUTABLE | NONNULL | ORDERED,
        ),
    ] {
        any_stage(STAGE, stages, &mut code);
        code.extend([W::I32Const(flags), W::Return, W::End]);
    }
    let legacy = linker.classes.target_release() == 8;
    any_stage(STAGE, &[Stage::StringChars], &mut code);
    code.extend([
        W::I32Const(if legacy { ORDERED_SIZED } else { ARRAY_FLAGS }),
        W::Return,
        W::End,
    ]);
    any_stage(STAGE, &[Stage::StringCodePoints], &mut code);
    if legacy {
        code.push(W::I32Const(ORDERED));
    } else {
        code.extend([
            W::I32Const(ARRAY_FLAGS),
            W::I32Const(ORDERED | IMMUTABLE),
            W::LocalGet(0),
            W::Call(linker.stream_helper(Helper::ExactSize)),
            W::I64Const(0),
            W::I64GeS,
            W::Select,
        ]);
    }
    code.extend([W::Return, W::End]);
    any_stage(STAGE, &[Stage::ReferenceSpliterator], &mut code);
    code.extend(field(stream, 0, FENCE));
    code.extend([W::Return, W::End]);
    any_stage(
        STAGE,
        &[
            Stage::Array,
            Stage::IntArray,
            Stage::LongArray,
            Stage::DoubleArray,
        ],
        &mut code,
    );
    code.extend(field(stream, 0, LONG_FENCE));
    code.extend([W::I32WrapI64, W::Return, W::End]);
    any_stage(STAGE, &[Stage::LongOne], &mut code);
    code.extend(field(stream, 0, FENCE));
    code.extend([
        W::I32Eqz,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(SIZE_FLAGS),
        W::Else,
        W::I32Const(ORDERED | IMMUTABLE | SIZE_FLAGS),
        W::End,
        W::Return,
        W::End,
    ]);
    any_stage(STAGE, &[Stage::LongRange], &mut code);
    code.extend([
        W::LocalGet(0),
        W::Call(linker.stream_helper(Helper::ExactSize)),
        W::I64Const(0),
        W::I64LtS,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(ORDERED | IMMUTABLE | NONNULL),
        W::Else,
        W::I32Const(ORDERED | IMMUTABLE | NONNULL | SIZE_FLAGS | SORTED | DISTINCT),
        W::End,
        W::Return,
        W::End,
    ]);
    for (stage, resolve) in super::SOURCES {
        any_stage(STAGE, &[stage], &mut code);
        code.extend(field(stream, 0, ARGUMENT));
        code.extend([W::Call(linker.stream_helper(resolve)), W::Drop]);
        code.extend(field(stream, 0, FENCE));
        code.extend([W::Return, W::End]);
    }
    code.extend(field(stream, 0, PARENT));
    code.extend([
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
    code.extend(field(stream, 0, PARENT));
    code.extend([
        W::Call(linker.stream_helper(Helper::LongSplitFlags)),
        W::I32Const(DISTINCT | SORTED | ORDERED | SIZE_FLAGS),
        W::I32And,
        W::LocalSet(FLAGS),
    ]);
    // Java 8 treats both boxing and widening as ordinary maps.
    if linker.classes.target_release() == 8 {
        any_stage(
            STAGE,
            &[
                Stage::BoxInt,
                Stage::BoxLong,
                Stage::BoxDouble,
                Stage::WidenIntToLong,
                Stage::WidenIntToDouble,
                Stage::WidenLongToDouble,
            ],
            &mut code,
        );
        code.extend([
            W::LocalGet(FLAGS),
            W::I32Const(!(SORTED | DISTINCT)),
            W::I32And,
            W::Return,
            W::End,
        ]);
    }
    for (stages, mask) in [
        // Two distinct longs may round to the same double.
        (&[Stage::WidenLongToDouble][..], DISTINCT),
        (
            &[
                Stage::PrimitiveDistinctPass,
                Stage::Map,
                Stage::LongMap,
                Stage::IntMap,
                Stage::IntToLong,
                Stage::IntToDouble,
                Stage::LongToInt,
                Stage::LongToDouble,
                Stage::DoubleToInt,
                Stage::DoubleToLong,
                Stage::IntToObject,
                Stage::ObjectToInt,
                Stage::DoubleMap,
                Stage::DoubleToObject,
                Stage::ObjectToDouble,
                Stage::LongToObject,
                Stage::ObjectToLong,
            ][..],
            DISTINCT | SORTED,
        ),
        (pipeline::FLAT_MAP_STAGES, DISTINCT | SORTED | SIZE_FLAGS),
        (&[Stage::LongMapMulti][..], DISTINCT | SORTED | SIZE_FLAGS),
        (
            &[
                Stage::SharedTakeWhile,
                Stage::SharedDropWhile,
                Stage::SharedSkip,
                Stage::SharedLimit,
                Stage::Filter,
                Stage::LongFilter,
                Stage::IntFilter,
                Stage::DoubleFilter,
                Stage::TakeWhile,
                Stage::LongTakeWhile,
                Stage::IntTakeWhile,
                Stage::DoubleTakeWhile,
                Stage::DropWhile,
                Stage::LongDropWhile,
                Stage::IntDropWhile,
                Stage::DoubleDropWhile,
            ][..],
            SIZE_FLAGS,
        ),
        (
            &[
                Stage::IntDistinct,
                Stage::LongDistinct,
                Stage::DoubleDistinct,
            ][..],
            DISTINCT | SORTED | SIZE_FLAGS,
        ),
        (
            &[Stage::Unordered, Stage::LongUnordered][..],
            // Of the supported releases, Java 25 also drops SORTED here.
            if linker.classes.target_release() >= 25 {
                ORDERED | SORTED
            } else {
                ORDERED
            },
        ),
    ] {
        any_stage(STAGE, stages, &mut code);
        code.extend([
            W::LocalGet(FLAGS),
            W::I32Const(!mask),
            W::I32And,
            W::Return,
            W::End,
        ]);
    }
    if linker.classes.target_release() < 17 {
        any_stage(STAGE, pipeline::SLICE_STAGES, &mut code);
        pipeline::is_parallel(linker, &mut code);
        code.extend([
            W::If(BlockType::Empty),
            W::LocalGet(FLAGS),
            W::Return,
            W::End,
        ]);
        code.extend([
            W::LocalGet(FLAGS),
            W::I32Const(!SIZE_FLAGS),
            W::I32And,
            W::Return,
            W::End,
        ]);
    }
    any_stage(
        STAGE,
        &[
            Stage::SortNatural,
            Stage::IntSort,
            Stage::LongSort,
            Stage::DoubleSort,
            Stage::DoubleSortPassthrough,
        ],
        &mut code,
    );
    code.extend([
        W::LocalGet(FLAGS),
        W::I32Const(ORDERED | SORTED),
        W::I32Or,
        W::Return,
        W::End,
    ]);
    any_stage(STAGE, &[Stage::Sort], &mut code);
    code.extend([
        W::LocalGet(FLAGS),
        W::I32Const(!SORTED),
        W::I32And,
        W::I32Const(ORDERED),
        W::I32Or,
        W::Return,
        W::End,
    ]);
    any_stage(STAGE, &[Stage::Distinct], &mut code);
    code.extend([
        W::LocalGet(FLAGS),
        W::I32Const(DISTINCT),
        W::I32Or,
        W::I32Const(!SIZE_FLAGS),
        W::I32And,
        W::Return,
        W::End,
    ]);
    code.push(W::LocalGet(FLAGS));
    Ok(code)
}

pub(in crate::wasm::bytecode::streams) fn estimate<R: Read + Seek>(
    stream: u32,
    linker: &mut Linker<R>,
) -> Result<Vec<W<'static>>> {
    const SIZE: u32 = 1;
    const SOURCE: u32 = 2;
    let exact = linker.stream_helper(Helper::ExactSize);
    let estimate = call(SPLITERATOR, "estimateSize", "()J", linker)?;
    let mut code = vec![
        W::Loop(BlockType::Empty),
        W::LocalGet(0),
        W::Call(exact),
        W::LocalTee(SIZE),
        W::I64Const(0),
        W::I64GeS,
        W::If(BlockType::Empty),
        W::LocalGet(SIZE),
        W::Return,
        W::End,
    ];
    if linker.classes.target_release() >= 11 {
        code.extend(field(stream, 0, KIND));
        code.extend([
            W::I32Const(Stage::StringCodePoints as i32),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        code.extend(field(stream, 0, FENCE));
        code.extend(field(stream, 0, pipeline::POSITION));
        code.extend([W::I32Sub, W::I64ExtendI32U, W::Return, W::End]);
    }
    code.extend(field(stream, 0, KIND));
    code.extend([
        W::I32Const(Stage::ReferenceSpliterator as i32),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    super::super::spliterator::reference_source(stream, 0, linker, &mut code);
    code.extend([W::Call(estimate), W::Return, W::End]);
    for &stage in pipeline::GENERATE_STAGES {
        code.extend(field(stream, 0, KIND));
        code.extend([W::I32Const(stage as i32), W::I32Eq, W::If(BlockType::Empty)]);
        code.extend(field(stream, 0, LONG_FENCE));
        code.extend([W::Return, W::End]);
    }
    for (stage, resolve) in super::SOURCES {
        code.extend(field(stream, 0, KIND));
        code.extend([W::I32Const(stage as i32), W::I32Eq, W::If(BlockType::Empty)]);
        code.extend(field(stream, 0, ARGUMENT));
        code.extend([
            W::LocalTee(SOURCE),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::I64Const(0),
            W::Return,
            W::End,
            W::LocalGet(SOURCE),
            W::Call(linker.stream_helper(resolve)),
            W::Call(estimate),
            W::Return,
            W::End,
        ]);
    }
    code.extend(field(stream, 0, PARENT));
    code.extend([
        W::LocalTee(0),
        W::RefIsNull,
        W::I32Eqz,
        W::BrIf(0),
        W::End,
        W::I64Const(i64::MAX),
    ]);
    Ok(code)
}
