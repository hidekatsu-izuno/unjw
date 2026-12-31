//! IntStream sources and terminals over the shared unboxed stream storage.

use super::{
    pipeline::{ARGUMENT, FENCE, LONG_VALUE, POSITION, each, source, source_with_longs},
    *,
};

const INT: &str = "()Ljava/util/stream/IntStream;";
const INT_ARRAY: &str = "([I)Ljava/util/stream/IntStream;";
const INT_RANGE: &str = "(II)Ljava/util/stream/IntStream;";
const EACH: &str = "(Ljava/util/function/IntConsumer;)V";
const MATCH: &str = "(Ljava/util/function/IntPredicate;)Z";
const OPTIONAL: &str = "()Ljava/util/OptionalInt;";
const MAP_TO_INT: &str = "(Ljava/util/function/ToIntFunction;)Ljava/util/stream/IntStream;";
const FILTER: &str = "(Ljava/util/function/IntPredicate;)Ljava/util/stream/IntStream;";
const MAP: &str = "(Ljava/util/function/IntUnaryOperator;)Ljava/util/stream/IntStream;";
const PEEK: &str = "(Ljava/util/function/IntConsumer;)Ljava/util/stream/IntStream;";
const MAP_TO_OBJECT: &str = "(Ljava/util/function/IntFunction;)Ljava/util/stream/Stream;";
const ON_CLOSE: &str = "(Ljava/lang/Runnable;)Ljava/util/stream/BaseStream;";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Abstract,
    One(bool),
    Array(bool),
    ArrayRange,
    Range(bool),
    ForEach,
    Count,
    Sum,
    Fold(bool),
    ToArray,
    Extremum(bool),
    Find,
    Match { stop: bool, matched: bool },
    Stage(Stage),
    Parallel(bool),
    IsParallel,
    Close,
    OnClose,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (IntStream, "empty", INT) => Self::One(false),
        (IntStream, "of", "(I)Ljava/util/stream/IntStream;") => Self::One(true),
        (IntStream, "of", INT_ARRAY) => Self::Array(true),
        (Arrays, "stream", "([III)Ljava/util/stream/IntStream;") => Self::ArrayRange,
        (Arrays, "stream", INT_ARRAY) => Self::Array(false),
        (IntStream, "range" | "rangeClosed", INT_RANGE) => Self::Range(name == "rangeClosed"),
        (Stream, "flatMapToInt", "(Ljava/util/function/Function;)Ljava/util/stream/IntStream;") => Self::Abstract,
        (Pipeline, "flatMapToInt", "(Ljava/util/function/Function;)Ljava/util/stream/IntStream;") => Self::Stage(Stage::FlatMapToInt),
        (IntStream, "flatMap", "(Ljava/util/function/IntFunction;)Ljava/util/stream/IntStream;") => Self::Abstract,
        (IntPipeline, "flatMap", "(Ljava/util/function/IntFunction;)Ljava/util/stream/IntStream;") => Self::Stage(Stage::IntFlatMap),
        (Stream, "mapToInt", MAP_TO_INT) => Self::Abstract,
        (Pipeline, "mapToInt", MAP_TO_INT) => Self::Stage(Stage::ObjectToInt),
        (IntStream, "filter", FILTER) => Self::Abstract,
        (IntPipeline, "filter", FILTER) => Self::Stage(Stage::IntFilter),
        (IntStream, "map", MAP) => Self::Abstract,
        (IntPipeline, "map", MAP) => Self::Stage(Stage::IntMap),
        (IntStream, "peek", PEEK) => Self::Abstract,
        (IntPipeline, "peek", PEEK) => Self::Stage(Stage::IntPeek),
        (IntStream, "boxed", STREAM) => Self::Abstract,
        (IntPipeline, "boxed", STREAM) => Self::Stage(Stage::BoxInt),
        (IntStream, "mapToObj", MAP_TO_OBJECT) => Self::Abstract,
        (IntPipeline, "mapToObj", MAP_TO_OBJECT) => Self::Stage(Stage::IntToObject),
        (IntStream, "forEach" | "forEachOrdered", EACH) => Self::Abstract,
        (IntPipeline, "forEach" | "forEachOrdered", EACH) => Self::ForEach,
        (IntStream, "count", "()J") => Self::Abstract,
        (IntPipeline, "count", "()J") => Self::Count,
        (IntStream, "reduce", "(ILjava/util/function/IntBinaryOperator;)I" | "(Ljava/util/function/IntBinaryOperator;)Ljava/util/OptionalInt;") => Self::Abstract,
        (IntPipeline, "reduce", "(ILjava/util/function/IntBinaryOperator;)I" | "(Ljava/util/function/IntBinaryOperator;)Ljava/util/OptionalInt;") => Self::Fold(descriptor.starts_with("(I")),
        (IntStream, "sum", "()I") => Self::Abstract,
        (IntPipeline, "sum", "()I") => Self::Sum,
        (IntStream, "toArray", "()[I") => Self::Abstract,
        (IntPipeline, "toArray", "()[I") => Self::ToArray,
        (IntStream, "min" | "max" | "findFirst" | "findAny", OPTIONAL) => Self::Abstract,
        (IntPipeline, "min" | "max", OPTIONAL) => Self::Extremum(name == "max"),
        (IntPipeline, "findFirst" | "findAny", OPTIONAL) => Self::Find,
        (IntStream, "anyMatch" | "allMatch" | "noneMatch", MATCH) => Self::Abstract,
        (IntPipeline, "anyMatch" | "allMatch" | "noneMatch", MATCH) =>
            Self::Match { stop: name != "allMatch", matched: name == "anyMatch" },
        (IntStream, "limit" | "skip", "(J)Ljava/util/stream/IntStream;") => Self::Abstract,
        (IntPipeline, "limit" | "skip", "(J)Ljava/util/stream/IntStream;") =>
            Self::Stage(if name == "limit" { Stage::IntLimit } else { Stage::IntSkip }),
        (IntStream, "sorted" | "distinct", INT) => Self::Abstract,
        (IntPipeline, "sorted" | "distinct", INT) =>
            Self::Stage(if name == "sorted" { Stage::IntSort } else { Stage::IntDistinct }),
        (IntStream, "parallel" | "sequential", INT) => Self::Abstract,
        (IntPipeline, "parallel" | "sequential", INT | BASE) => Self::Parallel(name == "parallel"),
        (IntPipeline, "unordered", BASE) => Self::Stage(Stage::LongUnordered),
        (IntPipeline, "isParallel", "()Z") => Self::IsParallel,
        (IntPipeline, "onClose", ON_CLOSE) => Self::OnClose,
        (IntPipeline, "close", "()V") => Self::Close,
    }

    pub(super) fn flags(self) -> u16 {
        match self {
            Self::Abstract => ABSTRACT,
            Self::Array(true) => STATIC | VARARGS,
            Self::ArrayRange | Self::Array(false) | Self::One(_) | Self::Range(_) => STATIC,
            _ => 0,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let locals = match self {
            Self::Abstract => {
                code.push(W::Unreachable);
                vec![]
            }
            Self::One(present) => {
                if present {
                    code.extend([W::LocalGet(0), W::I64ExtendI32S, W::LocalSet(1)]);
                }
                source_with_longs(
                    Stage::LongOne,
                    W::RefNull(NULL_REF),
                    (W::I32Const(0), W::I32Const(i32::from(present))),
                    (
                        if present {
                            W::LocalGet(1)
                        } else {
                            W::I64Const(0)
                        },
                        W::I64Const(0),
                    ),
                    linker,
                    &mut code,
                );
                wrap(linker, &mut code);
                if present { vec![ValType::I64] } else { vec![] }
            }
            Self::Array(_) | Self::ArrayRange => {
                let range = matches!(self, Self::ArrayRange);
                let array = linker.classes.load("[I")?;
                let length = pipeline::array_bounds(array, range, linker, &mut code);
                source(
                    Stage::IntArray,
                    W::LocalGet(0),
                    if range {
                        W::LocalGet(1)
                    } else {
                        W::I32Const(0)
                    },
                    W::LocalGet(if range { 2 } else { length }),
                    linker,
                    &mut code,
                );
                wrap(linker, &mut code);
                vec![ValType::I32]
            }
            Self::Range(closed) => {
                // Empty ranges use the empty source's characteristics and
                // never become ordered simply because they came from range().
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    if closed { W::I32GtS } else { W::I32GeS },
                    W::If(BlockType::Empty),
                ]);
                source_with_longs(
                    Stage::LongOne,
                    W::RefNull(NULL_REF),
                    (W::I32Const(0), W::I32Const(0)),
                    (W::I64Const(0), W::I64Const(0)),
                    linker,
                    &mut code,
                );
                wrap(linker, &mut code);
                code.extend([W::Return, W::End]);
                code.extend([
                    W::LocalGet(0),
                    W::I64ExtendI32S,
                    W::LocalSet(2),
                    W::LocalGet(1),
                    W::I64ExtendI32S,
                    W::LocalSet(3),
                ]);
                source_with_longs(
                    Stage::LongRange,
                    W::RefNull(NULL_REF),
                    (W::I32Const(i32::from(closed)), W::I32Const(0)),
                    (W::LocalGet(2), W::LocalGet(3)),
                    linker,
                    &mut code,
                );
                wrap(linker, &mut code);
                vec![ValType::I64; 2]
            }
            Self::Stage(stage) => {
                if stage == Stage::LongUnordered {
                    super::spliterator::return_if_unordered(IntPipeline, linker, &mut code);
                }
                if stage == Stage::IntSkip {
                    code.extend([
                        W::LocalGet(1),
                        W::I64Eqz,
                        W::If(BlockType::Empty),
                        W::LocalGet(0),
                        W::Return,
                        W::End,
                    ]);
                }
                if !matches!(stage, Stage::ObjectToInt | Stage::FlatMapToInt) {
                    backing(0, linker, &mut code);
                    code.push(W::LocalSet(0));
                }
                let locals = pipeline::append(stage, linker, &mut code);
                if !matches!(stage, Stage::BoxInt | Stage::IntToObject) {
                    wrap(linker, &mut code);
                }
                locals
            }
            Self::Parallel(parallel) => {
                backing(0, linker, &mut code);
                pipeline::set_wrapper_parallel(parallel, linker, &mut code);
                vec![]
            }
            Self::OnClose => {
                backing(0, linker, &mut code);
                code.extend([
                    W::LocalGet(1),
                    W::Call(call(Base.name(), "onClose", ON_CLOSE, linker)?),
                    W::Drop,
                    W::LocalGet(0),
                ]);
                vec![]
            }
            Self::IsParallel => {
                backing(0, linker, &mut code);
                pipeline::read_parallel(linker, &mut code);
                vec![]
            }
            Self::Close => {
                backing(0, linker, &mut code);
                code.push(W::Call(linker.stream_helper(Helper::Close)));
                vec![]
            }
            Self::ForEach
            | Self::Count
            | Self::Sum
            | Self::Fold(_)
            | Self::ToArray
            | Self::Extremum(_)
            | Self::Find
            | Self::Match { .. } => self.terminal(linker, &mut code)?,
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }

    fn terminal<R: Read + Seek>(
        self,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let args = match self {
            Self::Fold(true) => 3,
            Self::Fold(false) | Self::ForEach | Self::Match { .. } => 2,
            _ => 1,
        };
        if args > 1 {
            nonnull(args - 1, linker, code);
        }
        backing(0, linker, code);
        code.extend([W::LocalTee(0), W::Call(linker.stream_helper(Helper::Claim))]);
        let start = code.len();
        use long::multi::DirectTerminal;
        let direct = match self {
            Self::ForEach => Some(DirectTerminal::ForEach),
            Self::Find => Some(DirectTerminal::Find),
            Self::Fold(identity) => Some(DirectTerminal::Reduce(identity)),
            Self::Match { stop, matched } => Some(DirectTerminal::Match(!stop, matched)),
            _ => None,
        };
        let scratch = match direct {
            Some(terminal) => terminal.emit(IntStream, linker, code)?,
            None => Vec::new(),
        };
        let (result, mut locals) = match self {
            Self::Fold(identity) => (
                Some(if identity { ValType::I32 } else { PAYLOAD }),
                primitive_reduce(IntPipeline, identity, linker, code)?,
            ),
            Self::ToArray => {
                code.extend([
                    W::LocalGet(0),
                    W::Call(linker.stream_helper(Helper::CollectInt)),
                ]);
                (Some(PAYLOAD), vec![])
            }
            Self::Find | Self::Extremum(_) => (Some(PAYLOAD), self.optional(linker, code)),
            _ => self.reduce(linker, code)?,
        };
        debug_assert!(scratch.is_empty() || locals.is_empty() || matches!(self, Self::Fold(false)));
        locals.extend(scratch);
        use long::multi::Numeric;
        let numeric = match self {
            Self::Count => Some(Numeric::Count),
            Self::Sum => Some(Numeric::Sum),
            Self::Extremum(max) => Some(Numeric::Extremum(max)),
            _ => None,
        };
        if let Some(op) = numeric {
            op.prepend(IntStream, start, &mut locals, linker, code)?;
        }
        terminals::finish_traversal(start, args, result, &mut locals, linker, code);
        Ok(locals)
    }

    fn optional<R: Read + Seek>(
        self,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Vec<ValType> {
        let stream = instance(Pipeline, linker);
        let optional = instance(OptionalInt, linker);
        let take = linker.stream_helper(Helper::Take);
        code.extend([
            W::LocalGet(0),
            W::Call(take),
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::StructNewDefault(optional),
            W::Return,
            W::End,
        ]);
        let mut locals = Vec::new();
        if let Self::Extremum(maximum) = self {
            const BEST: u32 = 1;
            const CANDIDATE: u32 = 2;
            code.extend(field(stream, 0, LONG_VALUE));
            code.extend([W::I32WrapI64, W::LocalSet(BEST)]);
            each(0, take, code, |code| {
                code.extend(field(stream, 0, LONG_VALUE));
                code.extend([
                    W::I32WrapI64,
                    W::LocalTee(CANDIDATE),
                    W::LocalGet(BEST),
                    if maximum { W::I32GtS } else { W::I32LtS },
                    W::If(BlockType::Empty),
                    W::LocalGet(CANDIDATE),
                    W::LocalSet(BEST),
                    W::End,
                ]);
            });
            code.extend([W::I32Const(1), W::LocalGet(BEST)]);
            locals.extend([ValType::I32; 2]);
        } else {
            code.push(W::I32Const(1));
            code.extend(field(stream, 0, LONG_VALUE));
            code.push(W::I32WrapI64);
        }
        code.push(W::StructNew(optional));
        locals
    }

    fn reduce<R: Read + Seek>(
        self,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<(Option<ValType>, Vec<ValType>)> {
        let take = linker.stream_helper(Helper::Take);
        let stream = instance(Pipeline, linker);
        let operation = match self {
            Self::ForEach => Some(call(
                "java/util/function/IntConsumer",
                "accept",
                "(I)V",
                linker,
            )?),
            Self::Match { .. } => Some(call(
                "java/util/function/IntPredicate",
                "test",
                "(I)Z",
                linker,
            )?),
            _ => None,
        };
        if matches!(self, Self::Count) && linker.classes.target_release() >= 9 {
            code.extend([
                W::LocalGet(0),
                W::Call(linker.stream_helper(Helper::ExactSize)),
                W::LocalTee(1),
                W::I64Const(0),
                W::I64GeS,
                W::If(BlockType::Empty),
                W::LocalGet(1),
                W::Return,
                W::End,
                W::I64Const(0),
                W::LocalSet(1),
            ]);
        }
        each(0, take, code, |code| match self {
            Self::Count => code.extend([W::LocalGet(1), W::I64Const(1), W::I64Add, W::LocalSet(1)]),
            Self::Sum => {
                code.push(W::LocalGet(1));
                code.extend(field(stream, 0, LONG_VALUE));
                code.extend([W::I32WrapI64, W::I32Add, W::LocalSet(1)]);
            }
            Self::ForEach | Self::Match { .. } => {
                code.push(W::LocalGet(1));
                code.extend(field(stream, 0, LONG_VALUE));
                code.extend([W::I32WrapI64, W::Call(operation.unwrap())]);
                if let Self::Match { stop, matched } = self {
                    if !stop {
                        code.push(W::I32Eqz);
                    }
                    code.extend([
                        W::If(BlockType::Empty),
                        W::I32Const(i32::from(matched)),
                        W::Return,
                        W::End,
                    ]);
                }
            }
            _ => unreachable!("integer terminal"),
        });
        let value = match self {
            Self::Count => ValType::I64,
            Self::Sum => ValType::I32,
            Self::Match { matched, .. } => {
                code.push(W::I32Const(i32::from(!matched)));
                return Ok((Some(ValType::I32), vec![]));
            }
            _ => return Ok((None, vec![])),
        };
        code.push(W::LocalGet(1));
        Ok((Some(value), vec![value]))
    }
}

pub(in crate::wasm::bytecode) fn string_stream<R: Read + Seek>(
    points: bool,
    string: u32,
    chars: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> [ValType; 2] {
    code.extend(super::super::standard::text(0, string, chars));
    code.extend([W::LocalTee(1), cast(chars), W::ArrayLen, W::LocalSet(2)]);
    source(
        if points {
            Stage::StringCodePoints
        } else {
            Stage::StringChars
        },
        W::LocalGet(1),
        W::I32Const(0),
        W::LocalGet(2),
        linker,
        code,
    );
    wrap(linker, code);
    [PAYLOAD, ValType::I32]
}

// The guest stores UTF-16 even for compact strings. Check the original
// string once when size information is needed, never when creating a
// stream. LONG_FENCE is unused by character cursors and copied on split.
pub(super) fn code_point_size<R: Read + Seek>(
    stream: u32,
    cursor: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    use pipeline::LONG_FENCE;
    let chars = linker.classes.load("[C")?;
    code.extend(field(stream, 0, LONG_FENCE));
    code.extend([
        W::I64Eqz,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::LocalSet(cursor),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(cursor),
    ]);
    code.extend(field(stream, 0, FENCE));
    code.extend([W::I32GeU, W::BrIf(1)]);
    code.extend(field(stream, 0, ARGUMENT));
    code.extend([
        cast(chars),
        W::LocalGet(cursor),
        W::ArrayGetU(chars),
        W::I32Const(255),
        W::I32GtU,
        W::If(BlockType::Empty),
    ]);
    code.extend(write(stream, 0, LONG_FENCE, W::I64Const(-1)));
    code.extend([
        W::I64Const(-1),
        W::Return,
        W::End,
        W::LocalGet(cursor),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(cursor),
        W::Br(0),
        W::End,
        W::End,
    ]);
    code.extend(write(stream, 0, LONG_FENCE, W::I64Const(1)));
    code.push(W::End);
    code.extend(field(stream, 0, LONG_FENCE));
    code.extend([
        W::I64Const(0),
        W::I64LtS,
        W::If(BlockType::Empty),
        W::I64Const(-1),
        W::Return,
        W::End,
    ]);
    code.extend(field(stream, 0, FENCE));
    code.extend(field(stream, 0, POSITION));
    code.extend([W::I32Sub, W::I64ExtendI32U, W::Return]);
    Ok(())
}

// Java 8 uses the CharSequence iterator adapter. Construct it only when
// requesting a spliterator, keeping ordinary sequential traversal unboxed.
pub(super) fn string_iterator_split<R: Read + Seek>(
    stream: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let adapter = linker.builtin_instance(Builtin::Collections(
        collections::Class::IntIteratorSpliterator,
    ));
    code.extend([
        W::RefNull(NULL_REF),
        W::LocalGet(0),
        W::StructNew(instance(IntCursor, linker)),
        W::LocalGet(0),
        W::Call(linker.stream_helper(Helper::LongSplitEstimate)),
        W::LocalGet(0),
        W::Call(linker.stream_helper(Helper::LongSplitFlags)),
    ]);
    code.extend(field(stream, 0, pipeline::LONG_FENCE));
    code.extend([W::I32WrapI64, W::StructNew(adapter)]);
}

const CHAR_SEQUENCE: Builtin = Builtin::Language(super::super::language::Class::CharSequence);

pub(in crate::wasm::bytecode) fn sequence_stream<R: Read + Seek>(
    points: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    source(
        if points {
            Stage::SequenceCodePoints
        } else {
            Stage::SequenceChars
        },
        W::LocalGet(0),
        W::I32Const(0),
        W::I32Const(-1),
        linker,
        code,
    );
    wrap(linker, code);
}

// A mutable sequence can change before the terminal operation. Bind its
// length on first traversal or size query and read units through charAt.
pub(super) fn bind_sequence<R: Read + Seek>(
    stream: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let length = super::super::documents::virtual_call(CHAR_SEQUENCE, "length", "()I", linker)?;
    code.extend(field(stream, 0, FENCE));
    code.extend([
        W::I32Const(-1),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        cast(stream),
    ]);
    code.extend(field(stream, 0, ARGUMENT));
    code.extend([
        W::Call(length),
        W::StructSet {
            struct_type_index: stream,
            field_index: FENCE,
        },
        W::End,
    ]);
    Ok(())
}

pub(super) fn advance_sources<R: Read + Seek>(
    stream: u32,
    case: &impl Fn(Stage) -> [W<'static>; 4],
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    const VALUE: u32 = 5;
    const LOW: u32 = 6;
    let ints = linker.classes.load("[I")?;
    let chars = linker.classes.load("[C")?;
    let char_at = super::super::documents::virtual_call(CHAR_SEQUENCE, "charAt", "(I)C", linker)?;
    for (stage, array) in [
        (Stage::IntArray, ints),
        (Stage::StringChars, chars),
        (Stage::StringCodePoints, chars),
        (Stage::SequenceChars, chars),
        (Stage::SequenceCodePoints, chars),
    ] {
        code.extend(case(stage));
        let sequence = matches!(stage, Stage::SequenceChars | Stage::SequenceCodePoints);
        if sequence {
            bind_sequence(stream, linker, code)?;
        }
        let unit = |code: &mut Vec<W<'static>>| {
            if sequence {
                code.extend(field(stream, 0, ARGUMENT));
                code.extend(field(stream, 0, POSITION));
                code.push(W::Call(char_at));
            } else {
                read_unit(stream, array, stage != Stage::IntArray, code);
            }
        };
        code.extend(field(stream, 0, POSITION));
        code.extend(field(stream, 0, FENCE));
        code.push(W::I32GeU);
        pipeline::return_if_exhausted(code);
        unit(code);
        code.extend([W::I64ExtendI32S, W::LocalSet(VALUE)]);
        step(stream, code);
        if matches!(stage, Stage::StringCodePoints | Stage::SequenceCodePoints) {
            code.extend([
                W::LocalGet(VALUE),
                W::I64Const(0xd800),
                W::I64Sub,
                W::I64Const(0x400),
                W::I64LtU,
            ]);
            code.extend(field(stream, 0, POSITION));
            code.extend(field(stream, 0, FENCE));
            code.extend([W::I32LtU, W::I32And, W::If(BlockType::Empty)]);
            unit(code);
            code.extend([
                W::I32Const(0xdc00),
                W::I32Sub,
                W::LocalTee(LOW),
                W::I32Const(0x400),
                W::I32LtU,
                W::If(BlockType::Empty),
                W::LocalGet(VALUE),
                W::I64Const(0xd800),
                W::I64Sub,
                W::I64Const(10),
                W::I64Shl,
                W::LocalGet(LOW),
                W::I64ExtendI32U,
                W::I64Add,
                W::I64Const(0x10000),
                W::I64Add,
                W::LocalSet(VALUE),
            ]);
            step(stream, code);
            code.extend([W::End, W::End]);
        }
        super::long::finish(stream, VALUE, code);
        code.push(W::End);
    }
    Ok(())
}

fn read_unit(stream: u32, array: u32, utf16: bool, code: &mut Vec<W<'static>>) {
    code.extend(field(stream, 0, ARGUMENT));
    code.push(cast(array));
    code.extend(field(stream, 0, POSITION));
    code.push(if utf16 {
        W::ArrayGetU(array)
    } else {
        W::ArrayGet(array)
    });
}

fn step(stream: u32, code: &mut Vec<W<'static>>) {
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
}

fn backing<R: Read + Seek>(local: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.extend(field(instance(IntPipeline, linker), local, 0));
}

pub(super) fn wrap<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.push(W::StructNew(instance(IntPipeline, linker)));
}
