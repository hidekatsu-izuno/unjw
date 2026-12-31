//! Pull-based traversal and single-use lifecycle for sequential reference streams.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W, ValType};

use super::*;
use crate::wasm::bytecode::{Signature, Value, exceptions::TAG};

pub(super) const STATE: u32 = 0;
pub(super) const PARENT: u32 = 1;
pub(super) const ARGUMENT: u32 = 2;
pub(super) const STORAGE: u32 = 3;
const CURRENT: u32 = 4;
pub(super) const KIND: u32 = 5;
pub(super) const STATUS: u32 = 6;
const USED: u32 = 7;
pub(super) const POSITION: u32 = 8;
pub(super) const FENCE: u32 = 9;
pub(super) const REMAINING: u32 = 10;
const NESTED: u32 = 11;
pub(super) const LONG_VALUE: u32 = 12;
pub(super) const LONG_FENCE: u32 = 13;
const READY: i32 = 1;
const DONE: i32 = 2;

const HEAD: u32 = 0;
const TAIL: u32 = 1;
const CLOSED: u32 = 2;
const ACTIVE: u32 = 3;
const PARALLEL: u32 = 4;
const ACTION: u32 = 0;
const FOLLOWING: u32 = 1;

pub(super) const FIELDS: &[ValType] = &[
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I64,
    PAYLOAD,
    ValType::I64,
    ValType::I64,
];

#[derive(Clone, Copy, Eq, PartialEq)]
#[repr(i32)]
pub(in crate::wasm::bytecode) enum Stage {
    Array,
    ReferenceSpliterator,
    Iterator,
    Generate,
    Iterate,
    Filter,
    Map,
    Peek,
    Limit,
    Skip,
    Distinct,
    TakeWhile,
    DropWhile,
    FlatMap,
    SortNatural,
    Sort,
    LongArray,
    LongOne,
    LongRange,
    SizedGenerate,
    LongGenerate,
    IntGenerate,
    DoubleGenerate,
    LongIterate,
    IntIterate,
    DoubleIterate,
    LongSpliterator,
    LongFilter,
    LongMap,
    LongPeek,
    IntLimit,
    IntSkip,
    LongLimit,
    LongSkip,
    DoubleLimit,
    DoubleSkip,
    LongTakeWhile,
    IntTakeWhile,
    DoubleTakeWhile,
    LongDropWhile,
    IntDropWhile,
    DoubleDropWhile,
    IntDistinct,
    LongDistinct,
    DistinctPass,
    PrimitiveDistinctPass,
    LongFlatMap,
    IntFlatMap,
    DoubleFlatMap,
    FlatMapToInt,
    FlatMapToLong,
    FlatMapToDouble,
    LongMapMulti,
    IntSort,
    LongSort,
    LongUnordered,
    SharedSkip,
    SharedLimit,
    SharedTakeWhile,
    SharedDropWhile,
    BoxLong,
    LongToObject,
    ObjectToLong,
    Unordered,
    IntArray,
    StringChars,
    StringCodePoints,
    SequenceChars,
    SequenceCodePoints,
    ObjectToInt,
    ObjectToDouble,
    DoubleArray,
    DoubleFilter,
    DoubleMap,
    DoublePeek,
    DoubleDistinct,
    DoubleSort,
    DoubleSortPassthrough,
    BoxDouble,
    DoubleToObject,
    IntFilter,
    IntMap,
    IntPeek,
    BoxInt,
    IntToObject,
    IntToLong,
    IntToDouble,
    LongToInt,
    LongToDouble,
    DoubleToInt,
    DoubleToLong,
    WidenIntToLong,
    WidenIntToDouble,
    WidenLongToDouble,
    IntSpliterator,
    DoubleSpliterator,
    ReferenceBatch,
    IntBatch,
    LongBatch,
    DoubleBatch,
    Gather,
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(in crate::wasm::bytecode) enum Helper {
    GatherSingleton(Class),
    GatherComposition,
    RandomRange(collections::random::stream::Kind),
    CheckOpen,
    Claim,
    HasNext,
    Batch(Class),
    FillBatch,
    Take,
    Advance,
    ExactSize,
    Close,
    ReleaseNested,
    Sort,
    CollectReference,
    CollectInt,
    CollectLong,
    CollectDouble,
    LongSplitFlags,
    LongSplitEstimate,
    SplitPipeline,
    PrepareSplit,
    MaterializeSort,
    ReleasePrimitiveSplit,
    ResolveLongSplit,
    ResolveIntSplit,
    ResolveDoubleSplit,
    ResolveReferenceSplit,
    PrepareEmptyLimit,
    DoubleSorted,
}

impl Helper {
    pub fn emit<R: Read + Seek>(self, linker: &mut Linker<R>) -> Result<(Signature, Body)> {
        if self == Self::Sort {
            return super::sort::emit(linker);
        }
        match self {
            Self::CollectReference => return super::terminals::collect_array(linker),
            Self::CollectInt => return super::long::collect_array(IntStream, linker),
            Self::CollectLong => return super::long::collect_array(LongStream, linker),
            Self::CollectDouble => return super::long::collect_array(DoubleStream, linker),
            _ => {}
        }
        if self == Self::ReleasePrimitiveSplit {
            return super::long_split::release(linker);
        }
        if self == Self::ResolveIntSplit {
            return super::long_split::resolve(DeferredIntSplit, linker);
        }
        if self == Self::ResolveDoubleSplit {
            return super::long_split::resolve(DeferredDoubleSplit, linker);
        }
        if self == Self::ResolveLongSplit {
            return super::long_split::resolve(DeferredLongSplit, linker);
        }
        if self == Self::ResolveReferenceSplit {
            return super::long_split::resolve(DeferredReferenceSplit, linker);
        }
        let stream = instance(Pipeline, linker);
        let (result, mut code, locals) = match self {
            Self::GatherComposition => return gatherer::compose(linker),
            Self::GatherSingleton(kind) => {
                let class = instance(kind, linker);
                let global = linker.builtin_global(kind.name(), Value::Ref(class));
                return Ok((
                    Signature { params: vec![], result: Some(Value::Ref(class)) },
                    super::super::resource::singleton(class, global, []),
                ));
            }
            Self::CheckOpen => (None, check_open(stream, linker), Vec::new()),
            Self::Claim => {
                let mut code = vec![
                    W::LocalGet(0),
                    W::Call(linker.stream_helper(Self::CheckOpen)),
                ];
                code.extend(write(stream, 0, USED, W::I32Const(1)));
                code.extend(field(stream, 0, STATE));
                let state = instance(State, linker);
                code.extend([
                    cast(state),
                    W::LocalGet(0),
                    W::StructSet {
                        struct_type_index: state,
                        field_index: ACTIVE,
                    },
                ]);
                (None, code, Vec::new())
            }
            Self::HasNext => (Some(Value::Int), has_next(stream, linker), Vec::new()),
            Self::Batch(output) => {
                let mut code = Vec::new();
                let locals = long::multi::DirectTerminal::Cursor.emit(output, linker, &mut code)?;
                code.push(W::LocalGet(0));
                (Some(Value::Ref(stream)), code, locals)
            }
            Self::FillBatch => (
                Some(Value::Int),
                long::multi::cursor::fill(stream, linker)?,
                vec![PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32],
            ),
            Self::Take => (Some(Value::Int), take(stream, linker), Vec::new()),
            Self::Advance => (
                Some(Value::Int),
                advance(stream, linker)?,
                vec![
                    ValType::I32,
                    PAYLOAD,
                    PAYLOAD,
                    PAYLOAD,
                    ValType::I64,
                    ValType::I32,
                ],
            ),
            Self::ExactSize => (
                Some(Value::Long),
                exact_size(stream, linker)?,
                vec![ValType::I32, ValType::I64],
            ),
            Self::Close => (None, close(stream, linker)?, vec![PAYLOAD; 4]),
            Self::ReleaseNested => (None, release_nested(stream, linker)?, vec![PAYLOAD; 2]),
            Self::PrepareEmptyLimit => (
                None,
                prepare_empty_limit(stream, linker),
                vec![ValType::I32],
            ),
            Self::DoubleSorted => (Some(Value::Int), double_sorted(stream), vec![ValType::I32]),
            Self::LongSplitFlags => (
                Some(Value::Int),
                super::long_split::flags(stream, linker)?,
                vec![ValType::I32, ValType::I32],
            ),
            Self::LongSplitEstimate => (
                Some(Value::Long),
                super::long_split::estimate(stream, linker)?,
                vec![ValType::I64, PAYLOAD],
            ),
            Self::MaterializeSort => (
                Some(Value::Int),
                materialize_sort(stream, linker)?,
                vec![ValType::I32, PAYLOAD],
            ),
            Self::PrepareSplit => (
                None,
                super::spliterator::prepare_split(stream, linker)?,
                vec![ValType::I32, ValType::I32, PAYLOAD],
            ),
            Self::SplitPipeline => {
                let (code, locals) = super::spliterator::split_pipeline(stream, linker)?;
                (Some(Value::Ref(stream)), code, locals)
            }
            Self::RandomRange(kind) => return kind.range(linker),
            Self::Sort
            | Self::CollectReference
            | Self::CollectInt
            | Self::CollectLong
            | Self::CollectDouble
            | Self::ReleasePrimitiveSplit
            | Self::ResolveIntSplit
            | Self::ResolveDoubleSplit
            | Self::ResolveLongSplit
            | Self::ResolveReferenceSplit => {
                unreachable!("helper with a separate signature")
            }
        };
        code.push(W::End);
        Ok((
            Signature {
                params: if self == Self::ReleaseNested {
                    vec![
                        Value::Ref(stream),
                        Value::Ref(linker.exception(Builtin::Throwable)),
                        Value::Int,
                    ]
                } else {
                    vec![Value::Ref(stream)]
                },
                result,
            },
            Body::new(locals, code),
        ))
    }
}

pub(in crate::wasm::bytecode) fn collection_stream<R: Read + Seek>(
    parallel: bool,
    linker: &mut Linker<R>,
    mut code: Vec<W<'static>>,
) -> Result<Body> {
    let spliterator = call(
        COLLECTION,
        "spliterator",
        "()Ljava/util/Spliterator;",
        linker,
    )?;
    let factory = linker.call(
        0,
        &MethodRef {
            class: StreamSupport.name().into(),
            name: "stream".into(),
            descriptor: "(Ljava/util/Spliterator;Z)Ljava/util/stream/Stream;".into(),
        },
        false,
    )?;
    code.extend([
        W::LocalGet(0),
        W::Call(spliterator),
        W::I32Const(i32::from(parallel)),
        W::Call(factory),
        W::End,
    ]);
    Ok(Body::new([], code))
}

pub(in crate::wasm::bytecode) fn iterator_stream<R: Read + Seek>(
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    source(
        Stage::Iterator,
        W::LocalGet(local),
        W::I32Const(0),
        W::I32Const(0),
        linker,
        code,
    );
}

pub(super) fn set_parallel<R: Read + Seek>(
    stream: u32,
    value: W<'static>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.push(W::LocalGet(stream));
    write_parallel(value, linker, code);
}

fn write_parallel<R: Read + Seek>(
    value: W<'static>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let state = shared_state(linker, code);
    code.extend([
        value,
        W::StructSet {
            struct_type_index: state,
            field_index: PARALLEL,
        },
    ]);
}

pub(super) fn set_wrapper_parallel<R: Read + Seek>(
    parallel: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    write_parallel(W::I32Const(i32::from(parallel)), linker, code);
    code.push(W::LocalGet(0));
}

pub(super) fn is_parallel<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.push(W::LocalGet(0));
    read_parallel(linker, code);
}

// The three primitive wrappers own a reference pipeline. Its parallel
// flag is shared by every stage and remains readable after spliterator().
fn shared_state<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) -> u32 {
    let pipeline = instance(Pipeline, linker);
    let state = instance(State, linker);
    code.extend([
        cast(pipeline),
        W::StructGet {
            struct_type_index: pipeline,
            field_index: STATE,
        },
        cast(state),
    ]);
    state
}

pub(super) fn read_parallel<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    let state = shared_state(linker, code);
    code.push(W::StructGet {
        struct_type_index: state,
        field_index: PARALLEL,
    });
}

// POSITION distinguishes the initial seed from later elements, including null.
pub(super) fn iterate<R: Read + Seek>(
    guarded: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    let operator = if guarded { 2 } else { 1 };
    let local = operator + 1;
    nonnull(operator, linker, code);
    if guarded {
        nonnull(1, linker, code);
    }
    source(
        Stage::Iterate,
        W::LocalGet(operator),
        W::I32Const(0),
        W::I32Const(0),
        linker,
        code,
    );
    code.push(W::LocalSet(local));
    let stream = instance(Pipeline, linker);
    code.extend(write(stream, local, CURRENT, W::LocalGet(0)));
    if guarded {
        code.extend(write(stream, local, STORAGE, W::LocalGet(1)));
    }
    code.push(W::LocalGet(local));
    vec![PAYLOAD]
}

pub(super) fn source<R: Read + Seek>(
    kind: Stage,
    argument: W<'static>,
    first: W<'static>,
    end: W<'static>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let flags = if matches!(kind, Stage::IntArray | Stage::DoubleArray) {
        i64::from(long_split::ARRAY_FLAGS)
    } else {
        0
    };
    source_with_longs(
        kind,
        argument,
        (first, end),
        (W::I64Const(0), W::I64Const(flags)),
        linker,
        code,
    );
}

pub(super) fn source_with_longs<R: Read + Seek>(
    kind: Stage,
    argument: W<'static>,
    (first, end): (W<'static>, W<'static>),
    (long_start, long_end): (W<'static>, W<'static>),
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    source_with_kind(
        W::I32Const(kind as i32),
        argument,
        (first, end),
        (long_start, long_end),
        linker,
        code,
    );
}

pub(super) fn source_with_kind<R: Read + Seek>(
    kind: W<'static>,
    argument: W<'static>,
    (first, end): (W<'static>, W<'static>),
    (long_start, long_end): (W<'static>, W<'static>),
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::StructNewDefault(instance(State, linker)),
        W::RefNull(NULL_REF),
        argument,
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        kind,
        W::I32Const(0),
        W::I32Const(0),
        first,
        end,
        long_start,
        W::RefNull(NULL_REF),
        W::I64Const(0),
        long_end,
        W::StructNew(instance(Pipeline, linker)),
    ]);
}

pub(super) fn long_array<R: Read + Seek>(
    array: W<'static>,
    bounds: (W<'static>, W<'static>),
    flags: W<'static>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    source_with_longs(
        Stage::LongArray,
        array,
        bounds,
        (W::I64Const(0), flags),
        linker,
        code,
    );
}

pub(super) fn array_bounds<R: Read + Seek>(
    array: u32,
    range: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> u32 {
    nonnull(0, linker, code);
    let length = if range { 3 } else { 1 };
    code.extend([
        W::LocalGet(0),
        cast(array),
        W::ArrayLen,
        W::LocalSet(length),
    ]);
    if range {
        code.extend([
            W::LocalGet(1),
            W::LocalGet(2),
            W::I32GtS,
            W::LocalGet(1),
            W::I32Const(0),
            W::I32LtS,
            W::I32Or,
            W::LocalGet(2),
            W::LocalGet(length),
            W::I32GtS,
            W::I32Or,
            W::If(BlockType::Empty),
        ]);
        code.extend(exceptions::throw_new(
            linker.exception(Builtin::ArrayIndexOutOfBoundsException),
        ));
        code.push(W::End);
    }
    length
}

pub(super) fn array_source<R: Read + Seek>(
    range: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let array = references(linker)?;
    let length = array_bounds(array, range, linker, code);
    source_with_longs(
        Stage::Array,
        W::LocalGet(0),
        (
            if range {
                W::LocalGet(1)
            } else {
                W::I32Const(0)
            },
            W::LocalGet(if range { 2 } else { length }),
        ),
        (
            W::I64Const(0),
            W::I64Const(i64::from(long_split::ARRAY_FLAGS)),
        ),
        linker,
        code,
    );
    Ok(vec![ValType::I32])
}

pub(super) fn stream_of<R: Read + Seek>(
    method: Method,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let array = linker.classes.load("[Ljava/lang/Object;")?;
    let empty = |linker: &mut Linker<R>, code: &mut Vec<W<'static>>| {
        source_with_longs(
            Stage::Array,
            W::ArrayNewFixed {
                array_type_index: array,
                array_size: 0,
            },
            (W::I32Const(0), W::I32Const(0)),
            (
                W::I64Const(0),
                W::I64Const(i64::from(long_split::SIZE_FLAGS)),
            ),
            linker,
            code,
        );
    };
    if matches!(method, Method::Empty) {
        empty(linker, code);
    } else {
        if matches!(method, Method::One(true)) {
            code.extend([W::LocalGet(0), W::RefIsNull, W::If(BlockType::Empty)]);
            empty(linker, code);
            code.extend([W::Return, W::End]);
        }
        code.extend([
            W::LocalGet(0),
            W::ArrayNewFixed {
                array_type_index: array,
                array_size: 1,
            },
            W::LocalSet(1),
        ]);
        source_with_longs(
            Stage::Array,
            W::LocalGet(1),
            (W::I32Const(0), W::I32Const(1)),
            (
                W::I64Const(0),
                W::I64Const(i64::from(long_split::ARRAY_FLAGS)),
            ),
            linker,
            code,
        );
        return Ok(vec![PAYLOAD]);
    }
    Ok(Vec::new())
}

pub(super) fn fork_stage(
    stream: u32,
    parent: u32,
    stage: u32,
    remaining: W<'static>,
    storage: W<'static>,
    code: &mut Vec<W<'static>>,
) {
    code.extend(field(stream, 0, STATE));
    code.push(W::LocalGet(parent));
    code.extend(field(stream, 0, ARGUMENT));
    code.extend([
        storage,
        W::RefNull(NULL_REF),
        W::LocalGet(stage),
        W::I32Const(0),
        W::I32Const(0),
        W::I32Const(0),
        W::I32Const(0),
        remaining,
        W::RefNull(NULL_REF),
        W::I64Const(0),
        W::I64Const(0),
        W::StructNew(stream),
    ]);
}
pub(super) fn append<R: Read + Seek>(
    stage: Stage,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    if SLICE_STAGES.contains(&stage) {
        code.extend([
            W::LocalGet(1),
            W::I64Const(0),
            W::I64LtS,
            W::If(BlockType::Empty),
        ]);
        code.extend(exceptions::throw_new(
            linker.exception(Builtin::IllegalArgumentException),
        ));
        code.push(W::End);
        if stage == Stage::Skip {
            code.extend([
                W::LocalGet(1),
                W::I64Eqz,
                W::If(BlockType::Empty),
                W::LocalGet(0),
                W::Return,
                W::End,
            ]);
        }
    }
    let callback = matches!(
        stage,
        Stage::Filter
            | Stage::Map
            | Stage::Gather
            | Stage::Peek
            | Stage::TakeWhile
            | Stage::DropWhile
            | Stage::FlatMap
            | Stage::Sort
            | Stage::LongFilter
            | Stage::LongMap
            | Stage::LongPeek
            | Stage::LongTakeWhile
            | Stage::IntTakeWhile
            | Stage::DoubleTakeWhile
            | Stage::LongDropWhile
            | Stage::IntDropWhile
            | Stage::DoubleDropWhile
            | Stage::LongFlatMap
            | Stage::IntFlatMap
            | Stage::DoubleFlatMap
            | Stage::FlatMapToInt
            | Stage::FlatMapToLong
            | Stage::FlatMapToDouble
            | Stage::LongMapMulti
            | Stage::LongToObject
            | Stage::ObjectToLong
            | Stage::ObjectToInt
            | Stage::ObjectToDouble
            | Stage::DoubleFilter
            | Stage::DoubleMap
            | Stage::DoublePeek
            | Stage::DoubleToObject
            | Stage::IntFilter
            | Stage::IntMap
            | Stage::IntToLong
            | Stage::IntToDouble
            | Stage::LongToInt
            | Stage::LongToDouble
            | Stage::DoubleToInt
            | Stage::DoubleToLong
            | Stage::IntPeek
            | Stage::IntToObject
    );
    if callback {
        nonnull(1, linker, code);
    }
    code.extend([W::LocalGet(0), W::Call(linker.stream_helper(Helper::Claim))]);
    let stream = instance(Pipeline, linker);
    code.extend(field(stream, 0, STATE));
    code.extend([
        W::LocalGet(0),
        if callback {
            W::LocalGet(1)
        } else {
            W::RefNull(NULL_REF)
        },
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
    ]);
    if stage == Stage::DoubleSort {
        code.extend([
            W::I32Const(Stage::DoubleSortPassthrough as i32),
            W::I32Const(Stage::DoubleSort as i32),
            W::LocalGet(0),
            W::Call(linker.stream_helper(Helper::DoubleSorted)),
            W::Select,
        ]);
    } else {
        code.push(W::I32Const(stage as i32));
    }
    code.extend([
        W::I32Const(0),
        W::I32Const(0),
        W::I32Const(0),
        W::I32Const(0),
        match stage {
            stage if SLICE_STAGES.contains(&stage) => W::LocalGet(1),
            Stage::DropWhile
            | Stage::LongDropWhile
            | Stage::IntDropWhile
            | Stage::DoubleDropWhile => W::I64Const(1),
            _ => W::I64Const(0),
        },
        W::RefNull(NULL_REF),
        W::I64Const(0),
        W::I64Const(0),
        W::StructNew(stream),
    ]);
    Vec::new()
}

fn check_open<R: Read + Seek>(stream: u32, linker: &mut Linker<R>) -> Vec<W<'static>> {
    let state = instance(State, linker);
    let mut code = field(stream, 0, USED).to_vec();
    code.extend(field(stream, 0, STATE));
    code.extend([
        cast(state),
        W::StructGet {
            struct_type_index: state,
            field_index: CLOSED,
        },
        W::I32Or,
        W::If(BlockType::Empty),
    ]);
    let illegal = linker.exception(Builtin::IllegalStateException);
    let detail =
        super::super::concat::word("stream has already been operated upon or closed", linker);
    code.extend(exceptions::new_throwable(
        illegal,
        W::RefNull(NULL_REF),
        W::Call(detail),
        false,
    ));
    code.extend([W::Throw(TAG), W::End]);
    code
}

fn has_next<R: Read + Seek>(stream: u32, linker: &mut Linker<R>) -> Vec<W<'static>> {
    let mut code = field(stream, 0, STATUS).to_vec();
    code.extend([
        W::I32Const(READY),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::I32Const(1),
        W::Return,
        W::End,
    ]);
    code.extend(field(stream, 0, STATUS));
    code.extend([
        W::I32Const(DONE),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
        W::LocalGet(0),
        W::Call(linker.stream_helper(Helper::Advance)),
        W::If(BlockType::Empty),
    ]);
    code.extend(write(stream, 0, STATUS, W::I32Const(READY)));
    code.extend([W::I32Const(1), W::Return, W::End]);
    code.extend(write(stream, 0, STATUS, W::I32Const(DONE)));
    code.push(W::I32Const(0));
    code
}

fn take<R: Read + Seek>(stream: u32, linker: &mut Linker<R>) -> Vec<W<'static>> {
    let mut code = vec![
        W::LocalGet(0),
        W::Call(linker.stream_helper(Helper::HasNext)),
        W::If(BlockType::Empty),
    ];
    code.extend(write(stream, 0, STATUS, W::I32Const(0)));
    code.extend([W::I32Const(1), W::Return, W::End, W::I32Const(0)]);
    code
}

pub(super) fn current(stream: u32) -> [W<'static>; 2] {
    [
        cast(stream),
        W::StructGet {
            struct_type_index: stream,
            field_index: CURRENT,
        },
    ]
}

pub(super) fn each(
    local: u32,
    take: u32,
    code: &mut Vec<W<'static>>,
    operation: impl FnOnce(&mut Vec<W<'static>>),
) {
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(local),
        W::Call(take),
        W::I32Eqz,
        W::BrIf(1),
    ]);
    operation(code);
    code.extend([W::Br(0), W::End, W::End]);
}

fn advance<R: Read + Seek>(stream: u32, linker: &mut Linker<R>) -> Result<Vec<W<'static>>> {
    const STAGE: u32 = 1;
    const VALUE: u32 = 2;
    const UPSTREAM: u32 = 3;
    const TEMPORARY: u32 = 4;
    let mut code = field(stream, 0, KIND).to_vec();
    code.push(W::LocalSet(STAGE));
    let case = |stage: Stage| {
        [
            W::LocalGet(STAGE),
            W::I32Const(stage as i32),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]
    };
    if linker.classes.target_release() >= 16 {
        long::multi::cursor::advance(stream, &case, linker, &mut code)?;
    }
    let array = references(linker)?;
    code.extend(case(Stage::Array));
    advance_array(stream, array, ARGUMENT, VALUE, &mut code);
    code.push(W::End);

    any_stage(
        STAGE,
        &[Stage::Iterator, Stage::ReferenceSpliterator],
        &mut code,
    );
    code.extend(field(stream, 0, ARGUMENT));
    code.push(W::LocalSet(TEMPORARY));
    advance_iterator(stream, TEMPORARY, VALUE, linker, &mut code)?;
    code.push(W::End);

    code.extend(case(Stage::Iterate));
    code.extend(field(stream, 0, CURRENT));
    code.push(W::LocalSet(VALUE));
    code.extend(field(stream, 0, POSITION));
    code.push(W::If(BlockType::Empty));
    apply(
        stream,
        VALUE,
        call(
            FUNCTION,
            "apply",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
            linker,
        )?,
        &mut code,
    );
    code.extend([W::LocalSet(VALUE), W::End]);
    if linker.classes.target_release() >= 11 {
        code.extend(field(stream, 0, STORAGE));
        code.extend([
            W::LocalTee(TEMPORARY),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(TEMPORARY),
            W::LocalGet(VALUE),
            W::Call(call(PREDICATE, "test", "(Ljava/lang/Object;)Z", linker)?),
            W::I32Eqz,
        ]);
        return_if_exhausted(&mut code);
        code.push(W::End);
    }
    code.extend(write(stream, 0, POSITION, W::I32Const(1)));
    finish(stream, VALUE, &mut code);
    code.push(W::End);

    code.extend(case(Stage::Generate));
    code.extend(field(stream, 0, ARGUMENT));
    code.extend([
        W::Call(call(SUPPLIER, "get", OBJECT, linker)?),
        W::LocalSet(VALUE),
    ]);
    finish(stream, VALUE, &mut code);
    code.push(W::End);

    code.extend(field(stream, 0, PARENT));
    code.push(W::LocalSet(UPSTREAM));
    let take = linker.stream_helper(Helper::Take);
    if linker.classes.target_release() >= 24 {
        code.extend(case(Stage::Gather));
        gatherer::advance(stream, VALUE, UPSTREAM, TEMPORARY, linker, &mut code)?;
        code.push(W::End);
    }
    super::long::advance_sources(stream, &case, linker, &mut code)?;
    super::int::advance_sources(stream, &case, linker, &mut code)?;
    any_stage(STAGE, FLAT_MAP_STAGES, &mut code);
    flat_map(stream, STAGE, linker, &mut code)?;
    code.push(W::End);
    if linker.classes.target_release() >= 16 {
        code.extend(case(Stage::LongMapMulti));
        super::long::pull_multi(stream, UPSTREAM, TEMPORARY, linker, &mut code)?;
        code.push(W::End);
    }
    code.extend([
        W::LocalGet(STAGE),
        W::I32Const(Stage::Sort as i32),
        W::I32Eq,
        W::LocalGet(STAGE),
        W::I32Const(Stage::SortNatural as i32),
        W::I32Eq,
        W::I32Or,
        W::If(BlockType::Empty),
    ]);
    ensure_sorted(stream, linker, &mut code);
    advance_array(stream, array, STORAGE, VALUE, &mut code);
    code.push(W::End);

    if linker.classes.target_release() >= 11 {
        super::spliterator::unordered_while::advance(
            stream, STAGE, UPSTREAM, VALUE, linker, &mut code,
        )?;
    }
    super::spliterator::unordered::advance(stream, STAGE, UPSTREAM, VALUE, linker, &mut code)?;
    any_stage(STAGE, LIMIT_STAGES, &mut code);
    code.extend(field(stream, 0, REMAINING));
    code.extend([
        W::I64Eqz,
        W::If(BlockType::Empty),
        // Bind a supplied source or let a blocking sort consume its input.
        W::LocalGet(UPSTREAM),
        W::Call(linker.stream_helper(Helper::PrepareEmptyLimit)),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
    decrement(stream, &mut code);
    code.push(W::End);

    any_stage(STAGE, SKIP_STAGES, &mut code);
    // A sized parallel slice that starts beyond its fence is empty.
    // Do not invoke upstream callbacks for elements outside that slice.
    code.extend(field(stream, 0, REMAINING));
    code.extend([W::I64Eqz, W::I32Eqz, W::If(BlockType::Empty)]);
    is_parallel(linker, &mut code);
    code.extend([
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Call(linker.stream_helper(Helper::ExactSize)),
        W::I64Eqz,
    ]);
    return_if_exhausted(&mut code);
    code.extend([W::End, W::End]);
    code.extend([W::Block(BlockType::Empty), W::Loop(BlockType::Empty)]);
    code.extend(field(stream, 0, REMAINING));
    code.extend([
        W::I64Eqz,
        W::BrIf(1),
        W::LocalGet(UPSTREAM),
        W::Call(take),
        W::I32Eqz,
    ]);
    return_if_exhausted(&mut code);
    decrement(stream, &mut code);
    code.extend([W::Br(0), W::End, W::End, W::End]);

    code.push(W::Loop(BlockType::Empty));
    code.extend([W::LocalGet(UPSTREAM), W::Call(take), W::I32Eqz]);
    return_if_exhausted(&mut code);
    super::long::advance_stage(stream, &case, linker, &mut code)?;
    code.push(W::LocalGet(UPSTREAM));
    code.extend(current(stream));
    code.push(W::LocalSet(VALUE));

    let predicate = call(PREDICATE, "test", "(Ljava/lang/Object;)Z", linker)?;
    code.extend(case(Stage::Filter));
    apply(stream, VALUE, predicate, &mut code);
    code.extend([W::I32Eqz, W::BrIf(1), W::End]);
    code.extend(case(Stage::Map));
    apply(
        stream,
        VALUE,
        call(
            FUNCTION,
            "apply",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
            linker,
        )?,
        &mut code,
    );
    code.extend([W::LocalSet(VALUE), W::End]);
    code.extend(case(Stage::Peek));
    apply(
        stream,
        VALUE,
        call(CONSUMER, "accept", "(Ljava/lang/Object;)V", linker)?,
        &mut code,
    );
    code.push(W::End);
    code.extend(case(Stage::TakeWhile));
    apply(stream, VALUE, predicate, &mut code);
    code.push(W::I32Eqz);
    return_if_exhausted(&mut code);
    code.push(W::End);
    code.extend(case(Stage::DropWhile));
    code.extend(field(stream, 0, REMAINING));
    code.extend([W::I64Eqz, W::I32Eqz, W::If(BlockType::Empty)]);
    apply(stream, VALUE, predicate, &mut code);
    code.push(W::BrIf(2));
    code.extend(write(stream, 0, REMAINING, W::I64Const(0)));
    code.extend([W::End, W::End]);
    code.extend(case(Stage::Distinct));
    distinct(stream, 0, VALUE, TEMPORARY, linker, &mut code)?;
    code.extend([W::I32Eqz, W::BrIf(1), W::End]);
    finish(stream, VALUE, &mut code);
    code.extend([W::End, W::Unreachable]);
    Ok(code)
}

// Distinct has no callback. Keep its set in ARGUMENT so STORAGE remains
// available for the forward link during mapMulti traversal.
pub(super) fn distinct<R: Read + Seek>(
    stream: u32,
    stage: u32,
    value: u32,
    temporary: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    ensure_distinct_set(stream, stage, temporary, linker, code)?;
    code.extend([
        W::LocalGet(temporary),
        W::LocalGet(value),
        W::Call(call(
            "java/util/HashSet",
            "add",
            "(Ljava/lang/Object;)Z",
            linker,
        )?),
    ]);
    Ok(())
}

pub(super) fn ensure_distinct_set<R: Read + Seek>(
    stream: u32,
    stage: u32,
    temporary: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend(field(stream, stage, ARGUMENT));
    code.extend([
        W::LocalTee(temporary),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    let (set, init) = construct(collections::Class::HashSet, linker)?;
    code.extend([
        W::StructNewDefault(set),
        W::LocalTee(temporary),
        W::Call(init),
    ]);
    code.extend(write(stream, stage, ARGUMENT, W::LocalGet(temporary)));
    code.push(W::End);
    Ok(())
}

fn advance_iterator<R: Read + Seek>(
    stream: u32,
    iterator: u32,
    value: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::LocalGet(iterator),
        W::Call(call(ITER, "hasNext", "()Z", linker)?),
        W::I32Eqz,
    ]);
    return_if_exhausted(code);
    code.extend([
        W::LocalGet(iterator),
        W::Call(call(ITER, "next", OBJECT, linker)?),
        W::LocalSet(value),
    ]);
    finish(stream, value, code);
    Ok(())
}

fn advance_array(stream: u32, array: u32, source: u32, value: u32, code: &mut Vec<W<'static>>) {
    code.extend(field(stream, 0, POSITION));
    code.extend(field(stream, 0, FENCE));
    code.push(W::I32GeU);
    return_if_exhausted(code);
    code.extend(field(stream, 0, source));
    code.push(cast(array));
    code.extend(field(stream, 0, POSITION));
    code.extend([W::ArrayGet(array), W::LocalSet(value)]);
    code.extend([W::LocalGet(0), cast(stream)]);
    code.extend(field(stream, 0, POSITION));
    code.extend([
        W::I32Const(1),
        W::I32Add,
        W::StructSet {
            struct_type_index: stream,
            field_index: POSITION,
        },
    ]);
    finish(stream, value, code);
}

pub(super) fn return_if_exhausted(code: &mut Vec<W<'static>>) {
    code.extend([W::If(BlockType::Empty), W::I32Const(0), W::Return, W::End]);
}

pub(super) fn finish(stream: u32, value: u32, code: &mut Vec<W<'static>>) {
    code.extend(write(stream, 0, CURRENT, W::LocalGet(value)));
    code.extend([W::I32Const(1), W::Return]);
}

fn apply(stream: u32, value: u32, function: u32, code: &mut Vec<W<'static>>) {
    code.extend(field(stream, 0, ARGUMENT));
    code.extend([W::LocalGet(value), W::Call(function)]);
}

pub(super) fn decrement(stream: u32, code: &mut Vec<W<'static>>) {
    code.extend([W::LocalGet(0), cast(stream)]);
    code.extend(field(stream, 0, REMAINING));
    code.extend([
        W::I64Const(1),
        W::I64Sub,
        W::StructSet {
            struct_type_index: stream,
            field_index: REMAINING,
        },
    ]);
}

fn prepare_empty_limit<R: Read + Seek>(stream: u32, linker: &mut Linker<R>) -> Vec<W<'static>> {
    let mut code = vec![W::Loop(BlockType::Empty)];
    code.extend(field(stream, 0, KIND));
    code.extend([
        W::I32Const(Stage::ReferenceSpliterator as i32),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    super::spliterator::reference_source(stream, 0, linker, &mut code);
    code.extend([
        W::Call(linker.stream_helper(Helper::ResolveReferenceSplit)),
        W::Drop,
        W::Return,
        W::End,
    ]);
    // A blocking sort must drain its input even when no output is requested.
    // An exhausted positive limit can also enter here after the sort ran.
    const KIND_LOCAL: u32 = 1;
    code.extend(field(stream, 0, KIND));
    code.push(W::LocalSet(KIND_LOCAL));
    any_stage(KIND_LOCAL, SORT_STAGES, &mut code);
    code.extend(field(stream, 0, STORAGE));
    code.extend([
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Call(linker.stream_helper(Helper::Take)),
        W::Drop,
        W::End,
        W::Return,
        W::End,
    ]);
    for (stage, resolve) in long_split::SOURCES {
        code.extend(field(stream, 0, KIND));
        code.extend([W::I32Const(stage as i32), W::I32Eq, W::If(BlockType::Empty)]);
        code.extend(field(stream, 0, ARGUMENT));
        code.extend([
            W::Call(linker.stream_helper(resolve)),
            W::Drop,
            W::Return,
            W::End,
        ]);
    }
    code.extend(field(stream, 0, PARENT));
    code.extend([W::LocalTee(0), W::RefIsNull, W::I32Eqz, W::BrIf(0), W::End]);
    code
}

fn double_sorted(stream: u32) -> Vec<W<'static>> {
    const STAGE: u32 = 1;
    let mut code = vec![W::Loop(BlockType::Empty)];
    code.extend(field(stream, 0, KIND));
    code.push(W::LocalSet(STAGE));
    any_stage(
        STAGE,
        &[Stage::DoubleSort, Stage::DoubleSortPassthrough],
        &mut code,
    );
    code.extend([W::I32Const(1), W::Return, W::End]);
    any_stage(
        STAGE,
        &[
            Stage::DoubleFilter,
            Stage::DoublePeek,
            Stage::DoubleLimit,
            Stage::DoubleSkip,
            Stage::LongUnordered,
        ],
        &mut code,
    );
    code.extend(field(stream, 0, PARENT));
    code.extend([W::LocalSet(0), W::Br(1), W::End, W::End, W::I32Const(0)]);
    code
}

fn exact_size<R: Read + Seek>(stream: u32, linker: &mut Linker<R>) -> Result<Vec<W<'static>>> {
    const STAGE: u32 = 1;
    const SIZE: u32 = 2;
    let mut code = field(stream, 0, KIND).to_vec();
    code.push(W::LocalSet(STAGE));
    any_stage(STAGE, ARRAY_STAGES, &mut code);
    // The ordered distinct buffer reports the iterator estimate. Only
    // splitting reduces it. Ordinary arrays track the traversal position.
    code.extend(field(stream, 0, REMAINING));
    code.extend([
        W::LocalTee(SIZE),
        W::I64Eqz,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(SIZE),
        W::I32WrapI64,
        W::I64ExtendI32U,
        W::Return,
        W::End,
        W::End,
    ]);
    if linker.classes.target_release() >= 11 {
        any_stage(STAGE, &[Stage::StringCodePoints], &mut code);
        super::int::code_point_size(stream, STAGE, linker, &mut code)?;
        code.push(W::End);
    }
    any_stage(STAGE, &[Stage::SequenceChars], &mut code);
    super::int::bind_sequence(stream, linker, &mut code)?;
    code.push(W::End);
    any_stage(
        STAGE,
        &[
            Stage::Array,
            Stage::LongArray,
            Stage::LongOne,
            Stage::IntArray,
            Stage::DoubleArray,
            Stage::StringChars,
            Stage::SequenceChars,
        ],
        &mut code,
    );
    code.extend(field(stream, 0, FENCE));
    code.extend(field(stream, 0, POSITION));
    code.extend([W::I32Sub, W::I64ExtendI32U, W::Return, W::End]);
    any_stage(STAGE, &[Stage::ReferenceSpliterator], &mut code);
    super::spliterator::exact_size(stream, linker, &mut code)?;
    code.extend([W::Return, W::End]);
    any_stage(STAGE, &[Stage::SizedGenerate], &mut code);
    code.extend(field(stream, 0, REMAINING));
    code.extend([W::Return, W::End]);
    any_stage(STAGE, &[Stage::LongRange], &mut code);
    code.extend(field(stream, 0, LONG_FENCE));
    code.extend(field(stream, 0, REMAINING));
    code.extend([
        W::I64LtS,
        W::If(BlockType::Empty),
        W::I64Const(0),
        W::Return,
        W::End,
    ]);
    code.extend(field(stream, 0, LONG_FENCE));
    code.extend(field(stream, 0, REMAINING));
    code.extend([
        W::I64Sub,
        W::LocalTee(SIZE),
        W::I64Const(0),
        W::I64LtS,
        W::If(BlockType::Empty),
        W::I64Const(-1),
        W::Return,
        W::End,
        W::LocalGet(SIZE),
    ]);
    code.extend(field(stream, 0, POSITION));
    code.extend([
        W::I64ExtendI32U,
        W::I64Add,
        W::LocalTee(SIZE),
        W::I64Const(0),
        W::I64LtS,
        W::If(BlockType::Empty),
        W::I64Const(-1),
        W::Return,
        W::End,
        W::LocalGet(SIZE),
        W::Return,
        W::End,
    ]);
    for (stage, resolve) in long_split::SOURCES {
        any_stage(STAGE, &[stage], &mut code);
        code.extend(field(stream, 0, FENCE));
        code.extend([
            W::I32Const(long_split::SIZED),
            W::I32And,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::I64Const(-1),
            W::Return,
            W::End,
        ]);
        code.extend(field(stream, 0, ARGUMENT));
        code.extend([
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::I64Const(0),
            W::Return,
            W::End,
        ]);
        code.extend(field(stream, 0, ARGUMENT));
        code.extend([
            W::Call(linker.stream_helper(resolve)),
            W::Call(call(
                "java/util/Spliterator",
                "getExactSizeIfKnown",
                "()J",
                linker,
            )?),
            W::Return,
            W::End,
        ]);
    }
    any_stage(
        STAGE,
        &[
            Stage::Map,
            Stage::Peek,
            Stage::Unordered,
            Stage::DistinctPass,
            Stage::PrimitiveDistinctPass,
            Stage::SortNatural,
            Stage::Sort,
            Stage::LongMap,
            Stage::LongPeek,
            Stage::BoxLong,
            Stage::LongToObject,
            Stage::ObjectToLong,
            Stage::ObjectToInt,
            Stage::ObjectToDouble,
            Stage::DoubleMap,
            Stage::DoublePeek,
            Stage::DoubleSort,
            Stage::DoubleSortPassthrough,
            Stage::BoxDouble,
            Stage::DoubleToObject,
            Stage::IntMap,
            Stage::IntToLong,
            Stage::IntToDouble,
            Stage::LongToInt,
            Stage::LongToDouble,
            Stage::DoubleToInt,
            Stage::DoubleToLong,
            Stage::WidenIntToLong,
            Stage::WidenIntToDouble,
            Stage::WidenLongToDouble,
            Stage::IntPeek,
            Stage::BoxInt,
            Stage::IntToObject,
            Stage::IntSort,
            Stage::LongSort,
            Stage::LongUnordered,
        ],
        &mut code,
    );
    code.extend(field(stream, 0, PARENT));
    code.extend([
        W::Call(linker.stream_helper(Helper::ExactSize)),
        W::Return,
        W::End,
    ]);
    any_stage(STAGE, SLICE_STAGES, &mut code);
    if linker.classes.target_release() < 17 {
        // Before Java 17, only parallel evaluation recovers the slice size.
        is_parallel(linker, &mut code);
        code.extend([
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::I64Const(-1),
            W::Return,
            W::End,
        ]);
    }
    code.extend(field(stream, 0, PARENT));
    code.extend([
        W::Call(linker.stream_helper(Helper::ExactSize)),
        W::LocalTee(SIZE),
        W::I64Const(0),
        W::I64LtS,
        W::If(BlockType::Empty),
        W::I64Const(-1),
        W::Return,
        W::End,
    ]);
    any_stage(STAGE, LIMIT_STAGES, &mut code);
    code.push(W::LocalGet(SIZE));
    code.extend(field(stream, 0, REMAINING));
    code.extend([
        W::I64LtS,
        W::If(BlockType::Empty),
        W::LocalGet(SIZE),
        W::Return,
        W::End,
    ]);
    code.extend(field(stream, 0, REMAINING));
    code.extend([W::Return, W::End, W::LocalGet(SIZE)]);
    code.extend(field(stream, 0, REMAINING));
    code.extend([W::I64GtS, W::If(BlockType::Empty), W::LocalGet(SIZE)]);
    code.extend(field(stream, 0, REMAINING));
    code.extend([
        W::I64Sub,
        W::Return,
        W::End,
        W::I64Const(0),
        W::Return,
        W::End,
    ]);
    code.push(W::I64Const(-1));
    Ok(code)
}

pub(super) const ARRAY_STAGES: &[Stage] = &[
    Stage::Array,
    Stage::IntArray,
    Stage::LongArray,
    Stage::DoubleArray,
];
pub(super) const DISTINCT_STAGES: &[Stage] = &[
    Stage::Distinct,
    Stage::IntDistinct,
    Stage::LongDistinct,
    Stage::DoubleDistinct,
];

pub(super) const LIMIT_STAGES: &[Stage] = &[
    Stage::Limit,
    Stage::IntLimit,
    Stage::LongLimit,
    Stage::DoubleLimit,
];
pub(super) const SKIP_STAGES: &[Stage] = &[
    Stage::Skip,
    Stage::IntSkip,
    Stage::LongSkip,
    Stage::DoubleSkip,
];
pub(super) const SLICE_STAGES: &[Stage] = &[
    Stage::Limit,
    Stage::IntLimit,
    Stage::LongLimit,
    Stage::DoubleLimit,
    Stage::Skip,
    Stage::IntSkip,
    Stage::LongSkip,
    Stage::DoubleSkip,
];

pub(super) fn any_stage(local: u32, stages: &[Stage], code: &mut Vec<W<'static>>) {
    for (index, stage) in stages.iter().enumerate() {
        code.extend([W::LocalGet(local), W::I32Const(*stage as i32), W::I32Eq]);
        if index != 0 {
            code.push(W::I32Or);
        }
    }
    code.push(W::If(BlockType::Empty));
}

pub(super) fn on_close<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    const SHARED: u32 = 2;
    const NODE: u32 = 3;
    const LAST: u32 = 4;
    let stream = instance(Pipeline, linker);
    let state = instance(State, linker);
    let handler = instance(CloseHandler, linker);
    code.extend([
        W::LocalGet(0),
        W::Call(linker.stream_helper(Helper::CheckOpen)),
    ]);
    nonnull(1, linker, code);
    code.extend(field(stream, 0, STATE));
    code.extend([
        W::LocalSet(SHARED),
        W::LocalGet(1),
        W::RefNull(NULL_REF),
        W::StructNew(handler),
        W::LocalSet(NODE),
    ]);
    code.extend(field(state, SHARED, TAIL));
    code.extend([W::LocalTee(LAST), W::RefIsNull, W::If(BlockType::Empty)]);
    code.extend(write(state, SHARED, HEAD, W::LocalGet(NODE)));
    code.push(W::Else);
    code.extend(write(handler, LAST, FOLLOWING, W::LocalGet(NODE)));
    code.push(W::End);
    code.extend(write(state, SHARED, TAIL, W::LocalGet(NODE)));
    code.push(W::LocalGet(0));
    vec![PAYLOAD; 3]
}

fn close<R: Read + Seek>(stream: u32, linker: &mut Linker<R>) -> Result<Vec<W<'static>>> {
    const SHARED: u32 = 1;
    const NEXT: u32 = 2;
    const PRIMARY: u32 = 3;
    const FAILURE: u32 = 4;
    let state = instance(State, linker);
    let handler = instance(CloseHandler, linker);
    let run = call("java/lang/Runnable", "run", "()V", linker)?;
    let suppress = call(
        "java/lang/Throwable",
        "addSuppressed",
        "(Ljava/lang/Throwable;)V",
        linker,
    )?;
    let mut code = field(stream, 0, STATE).to_vec();
    code.push(W::LocalSet(SHARED));
    code.extend(field(state, SHARED, CLOSED));
    code.extend([W::If(BlockType::Empty), W::Return, W::End]);
    code.extend(write(state, SHARED, CLOSED, W::I32Const(1)));
    let mut release = field(state, SHARED, ACTIVE).to_vec();
    release.extend([
        W::RefNull(NULL_REF),
        W::I32Const(0),
        W::Call(linker.stream_helper(Helper::ReleaseNested)),
    ]);
    catch_close(release, PRIMARY, FAILURE, suppress, &mut code);
    code.extend(write(state, SHARED, ACTIVE, W::RefNull(NULL_REF)));
    code.extend(field(state, SHARED, HEAD));
    code.push(W::LocalSet(NEXT));
    code.extend(write(state, SHARED, HEAD, W::RefNull(NULL_REF)));
    code.extend(write(state, SHARED, TAIL, W::RefNull(NULL_REF)));
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(NEXT),
        W::RefIsNull,
        W::BrIf(1),
    ]);
    let mut invoke = field(handler, NEXT, ACTION).to_vec();
    invoke.push(W::Call(run));
    catch_close(invoke, PRIMARY, FAILURE, suppress, &mut code);
    code.extend(field(handler, NEXT, FOLLOWING));
    code.extend([
        W::LocalSet(NEXT),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(PRIMARY),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(PRIMARY),
        W::Throw(TAG),
        W::End,
    ]);
    Ok(code)
}

pub(super) const SORT_STAGES: &[Stage] = &[
    Stage::SortNatural,
    Stage::Sort,
    Stage::IntSort,
    Stage::LongSort,
    Stage::DoubleSort,
];

pub(super) fn ensure_sorted<R: Read + Seek>(
    stream: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend(field(stream, 0, STORAGE));
    code.extend([
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Call(linker.stream_helper(Helper::MaterializeSort)),
        W::Drop,
        W::End,
    ]);
}

// Publish the buffer only after collection and sorting have both succeeded.
// The return value identifies the corresponding array source for splitting.
fn materialize_sort<R: Read + Seek>(
    stream: u32,
    linker: &mut Linker<R>,
) -> Result<Vec<W<'static>>> {
    use crate::wasm::archive_runtime::Import;
    const STAGE: u32 = 1;
    const RESULT: u32 = 2;
    let mut code = field(stream, 0, KIND).to_vec();
    code.push(W::LocalSet(STAGE));
    for (stages, kind, collect, array) in [
        (
            &[Stage::SortNatural, Stage::Sort][..],
            Stage::Array,
            Helper::CollectReference,
            references(linker)?,
        ),
        (
            &[Stage::IntSort][..],
            Stage::IntArray,
            Helper::CollectInt,
            linker.classes.load("[I")?,
        ),
        (
            &[Stage::LongSort][..],
            Stage::LongArray,
            Helper::CollectLong,
            linker.classes.load("[J")?,
        ),
        (
            &[Stage::DoubleSort][..],
            Stage::DoubleArray,
            Helper::CollectDouble,
            linker.classes.load("[D")?,
        ),
    ] {
        any_stage(STAGE, stages, &mut code);
        code.extend(field(stream, 0, PARENT));
        code.extend([
            W::Call(linker.stream_helper(collect)),
            W::LocalTee(RESULT),
            cast(array),
        ]);
        if kind == Stage::LongArray {
            code.push(W::Call(linker.import(Import::SortLongArray)));
        } else {
            code.extend([
                W::I32Const(0),
                W::LocalGet(RESULT),
                cast(array),
                W::ArrayLen,
            ]);
            if kind == Stage::Array {
                code.extend(field(stream, 0, ARGUMENT));
                code.push(W::Call(linker.stream_helper(Helper::Sort)));
            } else {
                code.extend([
                    W::I32Const(i32::from(if kind == Stage::IntArray { b'I' } else { b'D' })),
                    W::Call(linker.import(Import::SortPrimitiveArray)),
                ]);
            }
        }
        code.extend(write(stream, 0, STORAGE, W::LocalGet(RESULT)));
        code.extend([
            W::LocalGet(0),
            cast(stream),
            W::LocalGet(RESULT),
            cast(array),
            W::ArrayLen,
            W::StructSet {
                struct_type_index: stream,
                field_index: FENCE,
            },
            W::I32Const(kind as i32),
            W::Return,
            W::End,
        ]);
    }
    code.push(W::Unreachable);
    Ok(code)
}

pub(super) const GENERATE_STAGES: &[Stage] = &[
    Stage::Generate,
    Stage::IntGenerate,
    Stage::LongGenerate,
    Stage::DoubleGenerate,
];

pub(super) const FLAT_MAP_STAGES: &[Stage] = &[
    Stage::FlatMap,
    Stage::LongFlatMap,
    Stage::IntFlatMap,
    Stage::DoubleFlatMap,
    Stage::FlatMapToInt,
    Stage::FlatMapToLong,
    Stage::FlatMapToDouble,
];

fn flat_map<R: Read + Seek>(
    stream: u32,
    stage: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    const VALUE: u32 = 2;
    const UPSTREAM: u32 = 3;
    const TEMPORARY: u32 = 4;
    let base = Base.name();
    let sequential = call(base, "sequential", BASE, linker)?;
    let iterator = call(base, "iterator", ITERATOR, linker)?;
    let close = call(base, "close", "()V", linker)?;
    const BITS: u32 = 5;
    let outputs: &[(&[Stage], Class)] = &[
        (&[Stage::FlatMap], Stream),
        (&[Stage::IntFlatMap, Stage::FlatMapToInt], IntStream),
        (&[Stage::LongFlatMap, Stage::FlatMapToLong], LongStream),
        (
            &[Stage::DoubleFlatMap, Stage::FlatMapToDouble],
            DoubleStream,
        ),
    ];
    code.push(W::Loop(BlockType::Empty));
    code.extend(field(stream, 0, STORAGE));
    code.extend([
        W::LocalTee(TEMPORARY),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    code.extend([
        W::LocalGet(UPSTREAM),
        W::Call(linker.stream_helper(Helper::Take)),
        W::I32Eqz,
    ]);
    return_if_exhausted(code);
    // Select the mapper by input type. All four Function interfaces
    // return Object, so validate the result before taking ownership of it.
    any_stage(
        stage,
        &[
            Stage::FlatMap,
            Stage::FlatMapToInt,
            Stage::FlatMapToLong,
            Stage::FlatMapToDouble,
        ],
        code,
    );
    code.push(W::LocalGet(UPSTREAM));
    code.extend(current(stream));
    code.push(W::LocalSet(VALUE));
    apply(
        stream,
        VALUE,
        call(
            FUNCTION,
            "apply",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
            linker,
        )?,
        code,
    );
    code.extend([W::LocalSet(TEMPORARY), W::End]);
    for (input, function, descriptor) in [
        (
            Stage::IntFlatMap,
            "java/util/function/IntFunction",
            "(I)Ljava/lang/Object;",
        ),
        (
            Stage::LongFlatMap,
            "java/util/function/LongFunction",
            "(J)Ljava/lang/Object;",
        ),
        (
            Stage::DoubleFlatMap,
            "java/util/function/DoubleFunction",
            "(D)Ljava/lang/Object;",
        ),
    ] {
        any_stage(stage, &[input], code);
        code.extend(field(stream, 0, ARGUMENT));
        code.extend(field(stream, UPSTREAM, LONG_VALUE));
        match input {
            Stage::IntFlatMap => code.push(W::I32WrapI64),
            Stage::DoubleFlatMap => code.push(W::F64ReinterpretI64),
            _ => {}
        }
        code.extend([
            W::Call(call(function, "apply", descriptor, linker)?),
            W::LocalSet(TEMPORARY),
            W::End,
        ]);
    }
    code.extend([W::LocalGet(TEMPORARY), W::RefIsNull, W::BrIf(1)]);
    for &(stages, output) in outputs {
        any_stage(stage, stages, code);
        let mapped = linker.classes.load(output.name())?;
        code.push(W::LocalGet(TEMPORARY));
        linker.checked_cast(mapped, TEMPORARY, code);
        code.extend([W::LocalSet(TEMPORARY), W::End]);
    }
    code.extend(write(stream, 0, NESTED, W::LocalGet(TEMPORARY)));
    code.extend([
        W::LocalGet(TEMPORARY),
        W::Call(sequential),
        W::Call(iterator),
        W::LocalSet(TEMPORARY),
    ]);
    code.extend(write(stream, 0, STORAGE, W::LocalGet(TEMPORARY)));
    code.extend([
        W::End,
        W::LocalGet(TEMPORARY),
        W::Call(call(ITER, "hasNext", "()Z", linker)?),
        W::If(BlockType::Empty),
    ]);
    for &(stages, output) in outputs {
        any_stage(stage, stages, code);
        let (owner, name, descriptor) = match output {
            IntStream => (IntIterator.name(), "nextInt", "()I"),
            LongStream => (LongIterator.name(), "nextLong", "()J"),
            DoubleStream => (DoubleIterator.name(), "nextDouble", "()D"),
            _ => (ITER, "next", OBJECT),
        };
        code.extend([
            W::LocalGet(TEMPORARY),
            W::Call(call(owner, name, descriptor, linker)?),
        ]);
        if output == Stream {
            code.push(W::LocalSet(VALUE));
            finish(stream, VALUE, code);
        } else {
            match output {
                IntStream => code.push(W::I64ExtendI32S),
                DoubleStream => code.push(W::I64ReinterpretF64),
                _ => {}
            }
            code.push(W::LocalSet(BITS));
            super::long::finish(stream, BITS, code);
        }
        code.push(W::End);
    }
    code.push(W::End);
    code.extend(field(stream, 0, NESTED));
    code.extend(write(stream, 0, NESTED, W::RefNull(NULL_REF)));
    code.extend(write(stream, 0, STORAGE, W::RefNull(NULL_REF)));
    code.extend([W::Call(close), W::Br(0), W::End, W::Unreachable]);
    Ok(())
}

fn release_nested<R: Read + Seek>(stream: u32, linker: &mut Linker<R>) -> Result<Vec<W<'static>>> {
    const STAGE: u32 = 0;
    const PRIMARY: u32 = 1;
    const DISCARD: u32 = 2;
    const NEST: u32 = 3;
    const FAILURE: u32 = 4;
    let state = instance(State, linker);
    let close = call(Base.name(), "close", "()V", linker)?;
    let suppress = call(
        "java/lang/Throwable",
        "addSuppressed",
        "(Ljava/lang/Throwable;)V",
        linker,
    )?;
    let mut code = vec![W::LocalGet(DISCARD), W::If(BlockType::Empty)];
    code.extend(field(stream, STAGE, STATE));
    code.extend([
        cast(state),
        W::RefNull(NULL_REF),
        W::StructSet {
            struct_type_index: state,
            field_index: ACTIVE,
        },
        W::End,
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(STAGE),
        W::RefIsNull,
        W::BrIf(1),
    ]);
    if linker.classes.target_release() >= 24 {
        let mut release = Vec::new();
        gatherer::release(stream, STAGE, NEST, PRIMARY, linker, &mut release)?;
        catch_close(release, PRIMARY, FAILURE, suppress, &mut code);
    }
    code.extend(field(stream, STAGE, NESTED));
    code.push(W::LocalSet(NEST));
    for (i, (stage, _)) in long_split::SOURCES.into_iter().enumerate() {
        code.extend(field(stream, STAGE, KIND));
        code.extend([W::I32Const(stage as i32), W::I32Eq]);
        if i != 0 {
            code.push(W::I32Or);
        }
    }
    code.push(W::If(BlockType::Empty));
    let mut release_source = field(stream, STAGE, ARGUMENT).to_vec();
    release_source.push(W::Call(linker.stream_helper(Helper::ReleasePrimitiveSplit)));
    catch_close(release_source, PRIMARY, FAILURE, suppress, &mut code);
    code.push(W::End);
    code.extend([
        W::LocalGet(DISCARD),
        W::LocalGet(NEST),
        W::RefIsNull,
        W::I32Eqz,
        W::I32Or,
        W::If(BlockType::Empty),
    ]);
    code.extend(write(stream, STAGE, STORAGE, W::RefNull(NULL_REF)));
    code.push(W::End);
    code.extend([W::LocalGet(DISCARD), W::If(BlockType::Empty)]);
    for slot in [ARGUMENT, CURRENT] {
        code.extend(write(stream, STAGE, slot, W::RefNull(NULL_REF)));
    }
    code.extend([
        W::End,
        W::LocalGet(NEST),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    code.extend(write(stream, STAGE, NESTED, W::RefNull(NULL_REF)));
    catch_close(
        [W::LocalGet(NEST), W::Call(close)],
        PRIMARY,
        FAILURE,
        suppress,
        &mut code,
    );
    code.push(W::End);
    code.extend(field(stream, STAGE, PARENT));
    code.extend([
        W::LocalSet(STAGE),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(PRIMARY),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(PRIMARY),
        W::Throw(TAG),
        W::End,
    ]);
    Ok(code)
}

pub(super) fn catch_close(
    invoke: impl IntoIterator<Item = W<'static>>,
    primary: u32,
    failure: u32,
    suppress: u32,
    code: &mut Vec<W<'static>>,
) {
    emit_close(invoke, primary, failure, suppress, false, code);
}

// A mapped stream is a try-with-resources resource. A second throw of
// the same exception must reach Throwable.addSuppressed, unlike a pair
// of onClose handlers which keep the first exception in that case.
pub(super) fn close_resource(
    invoke: impl IntoIterator<Item = W<'static>>,
    primary: u32,
    failure: u32,
    suppress: u32,
    code: &mut Vec<W<'static>>,
) {
    emit_close(invoke, primary, failure, suppress, true, code);
}

fn emit_close(
    invoke: impl IntoIterator<Item = W<'static>>,
    primary: u32,
    failure: u32,
    suppress: u32,
    resource: bool,
    code: &mut Vec<W<'static>>,
) {
    code.push(W::Block(BlockType::Empty));
    exceptions::open_catch(code);
    code.extend(invoke);
    code.push(W::Br(2));
    exceptions::close_catch(code);
    code.extend([
        W::LocalSet(failure),
        W::LocalGet(primary),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(failure),
        W::LocalSet(primary),
        W::Else,
    ]);
    if !resource {
        code.extend([
            W::LocalGet(primary),
            W::LocalGet(failure),
            W::RefEq,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
    }
    code.extend([
        W::LocalGet(primary),
        W::LocalGet(failure),
        W::Call(suppress),
    ]);
    if !resource {
        code.push(W::End);
    }
    code.extend([W::End, W::End]);
}
