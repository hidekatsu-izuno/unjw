//! Splits a source and assigns each pipeline stage its share of the prefix.

use super::*;
use pipeline::{PARENT, REMAINING, source_with_longs};

pub(in crate::wasm::bytecode::streams) fn split_pipeline<R: Read + Seek>(
    stream: u32,
    linker: &mut Linker<R>,
) -> Result<(Vec<W<'static>>, Vec<ValType>)> {
    const STAGE: u32 = 1;
    const PREFIX: u32 = 2;
    const START: u32 = 3;
    const END: u32 = 4;
    const MIDDLE: u32 = 5;
    const LONG: u32 = 6;
    const HALF: u32 = 7;
    const ADAPTER: u32 = 8;
    let mut code = field(stream, 0, KIND).to_vec();
    code.push(W::LocalSet(STAGE));
    let legacy = linker.classes.target_release() == 8;
    if legacy {
        any_stage(STAGE, pipeline::ARRAY_STAGES, &mut code);
    } else {
        any_stage(
            STAGE,
            &[
                Stage::Array,
                Stage::IntArray,
                Stage::LongArray,
                Stage::DoubleArray,
                Stage::StringChars,
                Stage::StringCodePoints,
            ],
            &mut code,
        );
    }
    code.extend(field(stream, 0, POSITION));
    code.push(W::LocalSet(START));
    code.extend(field(stream, 0, FENCE));
    code.extend([
        W::LocalSet(END),
        W::LocalGet(START),
        W::LocalGet(END),
        W::LocalGet(START),
        W::I32Sub,
        W::I32Const(1),
        W::I32ShrU,
        W::I32Add,
        W::LocalTee(MIDDLE),
        W::LocalGet(START),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
    ]);
    distinct::batch_end(stream, START, END, MIDDLE, LONG, HALF, &mut code);
    code.extend(field(stream, 0, ARGUMENT));
    code.push(W::LocalSet(PREFIX));
    if !legacy {
        any_stage(STAGE, &[Stage::StringCodePoints], &mut code);
        // Both pieces must retain the original String's size characteristics.
        code.extend([
            W::LocalGet(0),
            W::Call(linker.stream_helper(Helper::ExactSize)),
            W::I64Const(0),
            W::I64LtS,
            W::If(BlockType::Empty),
        ]);
        let chars = linker.classes.load("[C")?;
        // The midpoint lies strictly inside the remaining UTF-16 range.
        for (offset, first) in [(0, 0xdc00), (1, 0xd800)] {
            code.extend([W::LocalGet(PREFIX), cast(chars), W::LocalGet(MIDDLE)]);
            if offset != 0 {
                code.extend([W::I32Const(offset), W::I32Sub]);
            }
            code.extend([
                W::ArrayGetU(chars),
                W::I32Const(first),
                W::I32Sub,
                W::I32Const(0x400),
                W::I32LtU,
            ]);
        }
        code.extend([
            W::I32And,
            W::If(BlockType::Empty),
            W::LocalGet(MIDDLE),
            W::I32Const(1),
            W::I32Sub,
            W::LocalTee(MIDDLE),
            W::LocalGet(START),
            W::I32Eq,
            W::If(BlockType::Empty),
            W::RefNull(NULL_REF),
            W::Return,
            W::End,
            W::End,
            W::End,
            W::End,
        ]);
    }
    code.extend(field(stream, 0, LONG_FENCE));
    code.push(W::LocalSet(LONG));
    pipeline::source_with_kind(
        W::LocalGet(STAGE),
        W::LocalGet(PREFIX),
        (W::LocalGet(START), W::LocalGet(MIDDLE)),
        (W::I64Const(0), W::LocalGet(LONG)),
        linker,
        &mut code,
    );
    code.extend(write(stream, 0, POSITION, W::LocalGet(MIDDLE)));
    code.extend([W::Return, W::End]);

    if legacy {
        // Wrapping pipelines split the Java 8 iterator into growing batches.
        any_stage(
            STAGE,
            &[Stage::StringChars, Stage::StringCodePoints],
            &mut code,
        );
        int::string_iterator_split(stream, linker, &mut code);
        let adapter = linker.builtin_instance(Builtin::Collections(
            collections::Class::IntIteratorSpliterator,
        ));
        code.extend([
            W::LocalTee(ADAPTER),
            W::Call(call(SPLITERATOR, "trySplit", SPLIT, linker)?),
            W::LocalTee(PREFIX),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::RefNull(NULL_REF),
            W::Return,
            W::End,
        ]);
        code.extend(field(adapter, ADAPTER, collections::spliterators::BATCH));
        code.extend([W::I64ExtendI32U, W::LocalSet(LONG)]);
        code.extend(write(stream, 0, LONG_FENCE, W::LocalGet(LONG)));
        code.extend([
            W::LocalGet(0),
            W::Call(linker.stream_helper(Helper::LongSplitFlags)),
            W::LocalSet(END),
        ]);
        pipeline::source(
            Stage::IntSpliterator,
            W::LocalGet(PREFIX),
            W::I32Const(0),
            W::LocalGet(END),
            linker,
            &mut code,
        );
        code.extend([W::Return, W::End]);
    }

    // The generic trySplit bridge dispatches to the covariant primitive
    // overload. Only reference sources need a cursor around the new split.
    for (stage, resolve) in std::iter::once((Stage::ReferenceSpliterator, None))
        .chain(long_split::SOURCES.map(|(stage, resolve)| (stage, Some(resolve))))
    {
        // Iterate has no known length. Its cursor shares the original source
        // and FENCE records the previous batch size for the next trySplit.
        use collections::Class as C;
        let (iterate, cursor, adapter) = match stage {
            Stage::ReferenceSpliterator => (Stage::Iterate, Cursor, C::IteratorSpliterator),
            Stage::IntSpliterator => (Stage::IntIterate, IntCursor, C::IntIteratorSpliterator),
            Stage::LongSpliterator => (Stage::LongIterate, LongCursor, C::LongIteratorSpliterator),
            Stage::DoubleSpliterator => (
                Stage::DoubleIterate,
                DoubleCursor,
                C::DoubleIteratorSpliterator,
            ),
            _ => unreachable!(),
        };
        let adapter = linker.builtin_instance(Builtin::Collections(adapter));
        any_stage(STAGE, &[stage, iterate], &mut code);
        any_stage(STAGE, &[iterate], &mut code);
        code.extend([
            W::RefNull(NULL_REF),
            W::LocalGet(0),
            W::StructNew(instance(cursor, linker)),
            W::I64Const(i64::MAX),
            W::LocalGet(0),
            W::Call(linker.stream_helper(Helper::LongSplitFlags)),
        ]);
        code.extend(field(stream, 0, FENCE));
        code.extend([W::StructNew(adapter), W::LocalSet(ADAPTER), W::Else]);
        if let Some(resolve) = resolve {
            code.extend(field(stream, 0, ARGUMENT));
            code.push(W::Call(linker.stream_helper(resolve)));
        } else {
            reference_source(stream, 0, linker, &mut code);
        }
        code.extend([
            W::LocalSet(ADAPTER),
            W::End,
            W::LocalGet(ADAPTER),
            W::Call(call(SPLITERATOR, "trySplit", SPLIT, linker)?),
            W::LocalTee(PREFIX),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::RefNull(NULL_REF),
            W::Return,
            W::End,
            W::LocalGet(PREFIX),
            W::Call(call(SPLITERATOR, "characteristics", "()I", linker)?),
            W::LocalSet(END),
        ]);
        // A sized batch does not make an unsized wrapping pipeline sized.
        // Iterate stores its batch counter in FENCE instead of characteristics.
        any_stage(STAGE, &[stage], &mut code);
        code.extend(field(stream, 0, FENCE));
        code.extend([
            W::I32Const(long_split::SIZED),
            W::I32And,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(END),
            W::I32Const(!long_split::SIZE_FLAGS),
            W::I32And,
            W::LocalSet(END),
            W::End,
            W::End,
        ]);
        any_stage(STAGE, &[iterate], &mut code);
        code.extend(field(adapter, ADAPTER, collections::spliterators::BATCH));
        code.push(W::LocalSet(START));
        code.extend(write(stream, 0, FENCE, W::LocalGet(START)));
        code.push(W::End);
        if stage == Stage::ReferenceSpliterator {
            code.extend([
                W::LocalGet(PREFIX),
                W::RefNull(NULL_REF),
                W::I32Const(0),
                W::StructNew(instance(SpliteratorCursor, linker)),
                W::LocalSet(PREFIX),
            ]);
        }
        pipeline::source(
            stage,
            W::LocalGet(PREFIX),
            W::I32Const(0),
            W::LocalGet(END),
            linker,
            &mut code,
        );
        code.extend([W::Return, W::End]);
    }

    any_stage(STAGE, &[Stage::LongRange, Stage::SizedGenerate], &mut code);
    code.extend([
        W::LocalGet(0),
        W::Call(linker.stream_helper(Helper::ExactSize)),
        W::LocalTee(HALF),
        W::I64Const(1),
        W::I64LeS,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
    ]);
    // Wide ranges hand off an eighth, keeping smaller prefixes shallow.
    code.extend([
        W::LocalGet(HALF),
        W::LocalGet(STAGE),
        W::I32Const(Stage::LongRange as i32),
        W::I32Eq,
        W::LocalGet(HALF),
        W::I64Const(1 << 24),
        W::I64GeS,
        W::I32And,
        W::If(BlockType::Result(ValType::I64)),
        W::I64Const(3),
        W::Else,
        W::I64Const(1),
        W::End,
        W::I64ShrU,
        W::LocalSet(HALF),
    ]);
    // Split the remaining length without drawing any stream elements.
    any_stage(STAGE, &[Stage::SizedGenerate], &mut code);
    code.extend(field(stream, 0, ARGUMENT));
    code.push(W::LocalSet(PREFIX));
    collections::random::stream::split_prefix(PREFIX, linker, &mut code)?;
    code.extend(field(stream, 0, REMAINING));
    code.extend([W::LocalGet(HALF), W::I64Sub, W::LocalSet(LONG)]);
    code.extend(write(stream, 0, REMAINING, W::LocalGet(LONG)));
    source_with_longs(
        Stage::SizedGenerate,
        W::LocalGet(PREFIX),
        (W::I32Const(0), W::I32Const(0)),
        (W::LocalGet(HALF), W::I64Const(0)),
        linker,
        &mut code,
    );
    code.extend([W::Return, W::End]);

    code.extend(field(stream, 0, REMAINING));
    code.extend([
        W::LocalTee(LONG),
        W::LocalGet(HALF),
        W::I64Add,
        W::LocalSet(HALF),
    ]);
    source_with_longs(
        Stage::LongRange,
        W::RefNull(NULL_REF),
        (W::I32Const(0), W::I32Const(0)),
        (W::LocalGet(LONG), W::LocalGet(HALF)),
        linker,
        &mut code,
    );

    code.extend(write(stream, 0, REMAINING, W::LocalGet(HALF)));
    code.extend([W::Return, W::End]);

    // Infinite sources share the supplier. Only the estimate is halved.
    any_stage(STAGE, pipeline::GENERATE_STAGES, &mut code);
    code.extend(field(stream, 0, LONG_FENCE));
    code.extend([
        W::LocalTee(LONG),
        W::I64Eqz,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
        W::LocalGet(LONG),
        W::I64Const(1),
        W::I64ShrU,
        W::LocalSet(LONG),
    ]);
    code.extend(field(stream, 0, ARGUMENT));
    code.push(W::LocalSet(PREFIX));
    collections::random::stream::split_prefix(PREFIX, linker, &mut code)?;
    code.extend(write(stream, 0, LONG_FENCE, W::LocalGet(LONG)));
    pipeline::source_with_kind(
        W::LocalGet(STAGE),
        W::LocalGet(PREFIX),
        (W::I32Const(0), W::I32Const(0)),
        (W::I64Const(0), W::LocalGet(LONG)),
        linker,
        &mut code,
    );
    code.extend([W::Return, W::End]);

    // A slice can partition its quota only when every upstream split has
    // an exact size. Never detach a prefix before checking this property.
    any_stage(STAGE, pipeline::SLICE_STAGES, &mut code);
    code.extend(field(stream, 0, PARENT));
    code.extend([
        W::Call(linker.stream_helper(Helper::LongSplitFlags)),
        W::I32Const(long_split::SIZE_FLAGS),
        W::I32And,
        W::I32Const(long_split::SIZE_FLAGS),
        W::I32Ne,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
        W::LocalGet(0),
        W::Call(linker.stream_helper(Helper::ExactSize)),
        W::I64Const(0),
        W::I64LeS,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
        W::Loop(BlockType::Empty),
    ]);
    code.extend(field(stream, 0, PARENT));
    code.extend([
        W::Call(linker.stream_helper(Helper::SplitPipeline)),
        W::LocalTee(PREFIX),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
        W::LocalGet(PREFIX),
        W::Call(linker.stream_helper(Helper::ExactSize)),
        W::LocalSet(HALF),
    ]);
    code.extend(field(stream, 0, REMAINING));
    code.push(W::LocalSet(LONG));
    any_stage(STAGE, pipeline::SKIP_STAGES, &mut code);
    // A fully skipped prefix requires no callbacks. Otherwise only the
    // prefix has anything left to skip.
    code.extend([
        W::LocalGet(HALF),
        W::LocalGet(LONG),
        W::I64LeS,
        W::If(BlockType::Empty),
        W::LocalGet(LONG),
        W::LocalGet(HALF),
        W::I64Sub,
        W::LocalSet(LONG),
    ]);
    code.extend(write(stream, 0, REMAINING, W::LocalGet(LONG)));
    code.extend([W::Br(2), W::End]);
    code.extend(write(stream, 0, REMAINING, W::I64Const(0)));
    pipeline::fork_stage(
        stream,
        PREFIX,
        STAGE,
        W::LocalGet(LONG),
        W::RefNull(NULL_REF),
        &mut code,
    );
    code.extend([W::Return, W::End]);

    // If the limit falls in the prefix, keep splitting that prefix
    // instead of returning a split with an empty suffix.
    code.extend([
        W::LocalGet(HALF),
        W::LocalGet(LONG),
        W::I64GeS,
        W::If(BlockType::Empty),
    ]);
    code.extend(write(stream, 0, PARENT, W::LocalGet(PREFIX)));
    code.extend([
        W::Br(1),
        W::End,
        W::LocalGet(LONG),
        W::LocalGet(HALF),
        W::I64Sub,
        W::LocalSet(LONG),
    ]);
    code.extend(write(stream, 0, REMAINING, W::LocalGet(LONG)));
    pipeline::fork_stage(
        stream,
        PREFIX,
        STAGE,
        W::LocalGet(HALF),
        W::RefNull(NULL_REF),
        &mut code,
    );
    code.extend([W::Return, W::End, W::End]);

    unordered::check_split(stream, STAGE, linker, &mut code)?;
    if linker.classes.target_release() >= 11 {
        unordered_while::check_split(stream, STAGE, linker, &mut code)?;
    }
    any_stage(
        STAGE,
        &[
            // Unordered operations share the counter or seen set in ARGUMENT.
            Stage::SharedTakeWhile,
            Stage::SharedDropWhile,
            Stage::SharedSkip,
            Stage::SharedLimit,
            Stage::Distinct,
            Stage::IntDistinct,
            Stage::LongDistinct,
            Stage::DoubleDistinct,
            Stage::DistinctPass,
            Stage::PrimitiveDistinctPass,
            // Split the input before invoking any one-to-many mapper.
            Stage::FlatMap,
            Stage::IntFlatMap,
            Stage::LongFlatMap,
            Stage::DoubleFlatMap,
            Stage::FlatMapToInt,
            Stage::FlatMapToLong,
            Stage::FlatMapToDouble,
            Stage::LongMapMulti,
            Stage::Filter,
            Stage::Map,
            Stage::Peek,
            Stage::Unordered,
            Stage::IntFilter,
            Stage::IntMap,
            Stage::IntPeek,
            Stage::LongFilter,
            Stage::LongMap,
            Stage::LongPeek,
            Stage::LongUnordered,
            Stage::DoubleFilter,
            Stage::DoubleMap,
            Stage::DoublePeek,
            Stage::DoubleSortPassthrough,
            Stage::BoxInt,
            Stage::BoxLong,
            Stage::BoxDouble,
            Stage::ObjectToInt,
            Stage::ObjectToLong,
            Stage::ObjectToDouble,
            Stage::IntToObject,
            Stage::LongToObject,
            Stage::DoubleToObject,
            Stage::IntToLong,
            Stage::IntToDouble,
            Stage::LongToInt,
            Stage::LongToDouble,
            Stage::DoubleToInt,
            Stage::DoubleToLong,
            Stage::WidenIntToLong,
            Stage::WidenIntToDouble,
            Stage::WidenLongToDouble,
        ],
        &mut code,
    );
    code.extend(field(stream, 0, PARENT));
    code.extend([
        W::Call(linker.stream_helper(Helper::SplitPipeline)),
        W::LocalTee(PREFIX),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
    ]);
    // A prefix owns its nested iterator and output buffer. Java 8 can
    // split after traversal starts, leaving a partially consumed child
    // on the suffix. Only unordered while stages share cancellation.
    let storage = if linker.classes.target_release() >= 11 {
        code.extend([
            W::LocalGet(STAGE),
            W::I32Const(Stage::SharedTakeWhile as i32),
            W::I32Eq,
            W::LocalGet(STAGE),
            W::I32Const(Stage::SharedDropWhile as i32),
            W::I32Eq,
            W::I32Or,
            W::If(BlockType::Result(PAYLOAD)),
        ]);
        code.extend(field(stream, 0, pipeline::STORAGE));
        code.extend([W::Else, W::RefNull(NULL_REF), W::End, W::LocalSet(ADAPTER)]);
        W::LocalGet(ADAPTER)
    } else {
        W::RefNull(NULL_REF)
    };
    pipeline::fork_stage(stream, PREFIX, STAGE, W::I64Const(0), storage, &mut code);
    code.extend([W::Return, W::End, W::RefNull(NULL_REF)]);
    Ok((
        code,
        vec![
            ValType::I32,
            PAYLOAD,
            ValType::I32,
            ValType::I32,
            ValType::I32,
            ValType::I64,
            ValType::I64,
            PAYLOAD,
        ],
    ))
}

// Bind stateful stages at the first spliterator operation. Prepare upstream
// stages first, so nested sorts execute in pipeline order exactly once.
pub(in crate::wasm::bytecode::streams) fn prepare_split<R: Read + Seek>(
    stream: u32,
    linker: &mut Linker<R>,
) -> Result<Vec<W<'static>>> {
    const STAGE: u32 = 1;
    const ARRAY_KIND: u32 = 2;
    const BUFFER: u32 = 3;
    let mut code = Vec::new();
    code.extend(field(stream, 0, KIND));
    code.push(W::LocalSet(STAGE));
    // A wrapping view binds its supplier on inspection even in sequential
    // mode. Do this here, not when unordered() asks for pipeline flags.
    any_stage(STAGE, &[Stage::ReferenceSpliterator], &mut code);
    reference_source(stream, 0, linker, &mut code);
    code.extend([
        W::Call(linker.stream_helper(Helper::ResolveReferenceSplit)),
        W::Drop,
        W::Return,
        W::End,
    ]);
    for (stage, resolve) in long_split::SOURCES {
        any_stage(STAGE, &[stage], &mut code);
        code.extend(field(stream, 0, ARGUMENT));
        code.extend([
            W::Call(linker.stream_helper(resolve)),
            W::Drop,
            W::Return,
            W::End,
        ]);
    }
    any_stage(STAGE, pipeline::ARRAY_STAGES, &mut code);
    code.extend([W::Return, W::End]);
    code.extend(field(stream, 0, PARENT));
    code.extend([W::RefIsNull, W::If(BlockType::Empty), W::Return, W::End]);
    code.extend(field(stream, 0, PARENT));
    code.push(W::Call(linker.stream_helper(Helper::PrepareSplit)));
    pipeline::is_parallel(linker, &mut code);
    code.extend([W::I32Eqz, W::If(BlockType::Empty), W::Return, W::End]);
    buffered::prepare(stream, STAGE, ARRAY_KIND, BUFFER, linker, &mut code)?;
    any_stage(STAGE, pipeline::SORT_STAGES, &mut code);
    code.extend([
        W::LocalGet(0),
        W::Call(linker.stream_helper(Helper::LongSplitFlags)),
        W::LocalSet(STAGE),
        W::LocalGet(0),
        W::Call(linker.stream_helper(Helper::MaterializeSort)),
        W::LocalSet(ARRAY_KIND),
    ]);
    code.extend(field(stream, 0, pipeline::STORAGE));
    code.push(W::LocalSet(BUFFER));
    code.extend(write(stream, 0, ARGUMENT, W::LocalGet(BUFFER)));
    code.extend(write(stream, 0, pipeline::STORAGE, W::RefNull(NULL_REF)));
    code.extend(write(stream, 0, KIND, W::LocalGet(ARRAY_KIND)));
    code.extend([
        W::LocalGet(0),
        cast(stream),
        W::LocalGet(STAGE),
        W::I32Const(long_split::SIZE_FLAGS),
        W::I32Or,
        W::I64ExtendI32U,
        W::StructSet {
            struct_type_index: stream,
            field_index: LONG_FENCE,
        },
        W::End,
    ]);
    Ok(code)
}
