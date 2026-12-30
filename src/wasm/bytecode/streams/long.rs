//! LongStream methods over the shared single-use pipeline and primitive values.

mod buffer;
pub(super) mod multi;
mod pull;
mod terminal;

pub(super) use multi::pull as pull_multi;
pub(super) use pull::{advance_sources, advance_stage, finish};
pub(super) use terminal::collect_array;

use super::pipeline::{LONG_VALUE, STORAGE, source_with_longs};
use super::*;
use multi::{ACCEPT as MULTI_CALLBACK, DESCRIPTOR as MAP_MULTI};

const LONG_STREAM: &str = "()Ljava/util/stream/LongStream;";
const LONG_ITERATOR: &str = "()Ljava/util/PrimitiveIterator$OfLong;";
const LONG_OPTIONAL: &str = "()Ljava/util/OptionalLong;";
const LONG_CONSUMER: &str = "java/util/function/LongConsumer";
const LONG_PREDICATE: &str = "java/util/function/LongPredicate";
const LONG_OPERATOR: &str = "java/util/function/LongUnaryOperator";
const LONG_SUPPLIER: &str = "java/util/function/LongSupplier";
const LONG_FUN: &str = "java/util/function/LongFunction";
const LONG_ARRAY: &str = "[J";
const RANGE: &str = "(JJ)Ljava/util/stream/LongStream;";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Abstract(u16),
    Empty,
    One,
    Array(bool, bool),
    Range(bool),
    Generate(Stage, Class),
    Iterate(Stage, Class, bool),
    While(Stage, Class),
    Builder(buffer::Method),
    Multi(multi::Method),
    Stage(Stage, bool),
    SetParallel(bool),
    IsParallel,
    Close,
    OnClose,
    Iterator,
    HasNext,
    Next(bool),
    ForEachRemaining,
    Terminal(terminal::Method),
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (LongStream, "empty", LONG_STREAM) => Self::Empty,
        (LongStream, "of", "(J)Ljava/util/stream/LongStream;") => Self::One,
        (LongStream, "of", "([J)Ljava/util/stream/LongStream;") => Self::Array(false, true),
        (Arrays, "stream", "([J)Ljava/util/stream/LongStream;") => Self::Array(false, false),
        (Arrays, "stream", "([JII)Ljava/util/stream/LongStream;") => Self::Array(true, false),
        (LongStream, "range" | "rangeClosed", RANGE) => Self::Range(name == "rangeClosed"),
        (LongStream, "generate", "(Ljava/util/function/LongSupplier;)Ljava/util/stream/LongStream;") => Self::Generate(Stage::LongGenerate, LongPipeline),
        (LongStream, "iterate", "(JLjava/util/function/LongUnaryOperator;)Ljava/util/stream/LongStream;") => Self::Iterate(Stage::LongIterate, LongPipeline, false),
        (LongStream, "iterate", "(JLjava/util/function/LongPredicate;Ljava/util/function/LongUnaryOperator;)Ljava/util/stream/LongStream;") => Self::Iterate(Stage::LongIterate, LongPipeline, true),
        (IntStream, "generate", "(Ljava/util/function/IntSupplier;)Ljava/util/stream/IntStream;") => Self::Generate(Stage::IntGenerate, IntPipeline),
        (IntStream, "iterate", "(ILjava/util/function/IntUnaryOperator;)Ljava/util/stream/IntStream;") => Self::Iterate(Stage::IntIterate, IntPipeline, false),
        (IntStream, "iterate", "(ILjava/util/function/IntPredicate;Ljava/util/function/IntUnaryOperator;)Ljava/util/stream/IntStream;") => Self::Iterate(Stage::IntIterate, IntPipeline, true),
        (DoubleStream, "generate", "(Ljava/util/function/DoubleSupplier;)Ljava/util/stream/DoubleStream;") => Self::Generate(Stage::DoubleGenerate, DoublePipeline),
        (DoubleStream, "iterate", "(DLjava/util/function/DoubleUnaryOperator;)Ljava/util/stream/DoubleStream;") => Self::Iterate(Stage::DoubleIterate, DoublePipeline, false),
        (DoubleStream, "iterate", "(DLjava/util/function/DoublePredicate;Ljava/util/function/DoubleUnaryOperator;)Ljava/util/stream/DoubleStream;") => Self::Iterate(Stage::DoubleIterate, DoublePipeline, true),
        (Stream, "builder", "()Ljava/util/stream/Stream$Builder;") => Self::Builder(buffer::Method::New(ReferenceBuilderImpl)),
        (ReferenceBuilder, "add", "(Ljava/lang/Object;)Ljava/util/stream/Stream$Builder;") => Self::Builder(buffer::Method::Add(ReferenceBuilder)),
        (ReferenceBuilder, "accept", "(Ljava/lang/Object;)V") => Self::Abstract(8),
        (ReferenceBuilder, "build", "()Ljava/util/stream/Stream;") => Self::Abstract(8),
        (ReferenceBuilderImpl, "accept", "(Ljava/lang/Object;)V") => Self::Builder(buffer::Method::Accept(ReferenceBuilderImpl)),
        (ReferenceBuilderImpl, "build", "()Ljava/util/stream/Stream;") => Self::Builder(buffer::Method::Build(ReferenceBuilderImpl)),
        (IntStream, "builder", "()Ljava/util/stream/IntStream$Builder;") => Self::Builder(buffer::Method::New(IntBuilderImpl)),
        (IntBuilder, "add", "(I)Ljava/util/stream/IntStream$Builder;") => Self::Builder(buffer::Method::Add(IntBuilder)),
        (IntBuilder, "accept", "(I)V") => Self::Abstract(8),
        (IntBuilder, "build", "()Ljava/util/stream/IntStream;") => Self::Abstract(8),
        (IntBuilderImpl, "accept", "(I)V") => Self::Builder(buffer::Method::Accept(IntBuilderImpl)),
        (IntBuilderImpl, "build", "()Ljava/util/stream/IntStream;") => Self::Builder(buffer::Method::Build(IntBuilderImpl)),
        (DoubleStream, "builder", "()Ljava/util/stream/DoubleStream$Builder;") => Self::Builder(buffer::Method::New(DoubleBuilderImpl)),
        (DoubleBuilder, "add", "(D)Ljava/util/stream/DoubleStream$Builder;") => Self::Builder(buffer::Method::Add(DoubleBuilder)),
        (DoubleBuilder, "accept", "(D)V") => Self::Abstract(8),
        (DoubleBuilder, "build", "()Ljava/util/stream/DoubleStream;") => Self::Abstract(8),
        (DoubleBuilderImpl, "accept", "(D)V") => Self::Builder(buffer::Method::Accept(DoubleBuilderImpl)),
        (DoubleBuilderImpl, "build", "()Ljava/util/stream/DoubleStream;") => Self::Builder(buffer::Method::Build(DoubleBuilderImpl)),
        (LongStream, "builder", "()Ljava/util/stream/LongStream$Builder;") => Self::Builder(buffer::Method::New(LongBuilderImpl)),
        (LongBuilder, "add", "(J)Ljava/util/stream/LongStream$Builder;") => Self::Builder(buffer::Method::Add(LongBuilder)),
        (LongBuilder, "accept", "(J)V") => Self::Abstract(8),
        (LongBuilder, "build", "()Ljava/util/stream/LongStream;") => Self::Abstract(8),
        (LongBuilderImpl, "accept", "(J)V") => Self::Builder(buffer::Method::Accept(LongBuilderImpl)),
        (LongBuilderImpl, "build", "()Ljava/util/stream/LongStream;") => Self::Builder(buffer::Method::Build(LongBuilderImpl)),
        (LongOutputBuffer, "accept", "(J)V") => Self::Builder(buffer::Method::Accept(LongOutputBuffer)),
        (Stream, "mapMulti", "(Ljava/util/function/BiConsumer;)Ljava/util/stream/Stream;") => Self::Multi(multi::Method::Adapt(ReferenceMultiMapper)),
        (ReferenceMultiMapper, "apply", "(Ljava/lang/Object;)Ljava/lang/Object;") => Self::Multi(multi::Method::Expand(class)),
        (Stream, "mapMultiToInt", "(Ljava/util/function/BiConsumer;)Ljava/util/stream/IntStream;") => Self::Multi(multi::Method::Adapt(ReferenceToIntMultiMapper)),
        (ReferenceToIntMultiMapper, "apply", "(Ljava/lang/Object;)Ljava/lang/Object;") => Self::Multi(multi::Method::Expand(class)),
        (Stream, "mapMultiToLong", "(Ljava/util/function/BiConsumer;)Ljava/util/stream/LongStream;") => Self::Multi(multi::Method::Adapt(ReferenceToLongMultiMapper)),
        (ReferenceToLongMultiMapper, "apply", "(Ljava/lang/Object;)Ljava/lang/Object;") => Self::Multi(multi::Method::Expand(class)),
        (Stream, "mapMultiToDouble", "(Ljava/util/function/BiConsumer;)Ljava/util/stream/DoubleStream;") => Self::Multi(multi::Method::Adapt(ReferenceToDoubleMultiMapper)),
        (ReferenceToDoubleMultiMapper, "apply", "(Ljava/lang/Object;)Ljava/lang/Object;") => Self::Multi(multi::Method::Expand(class)),
        (IntStream, "mapMulti", "(Ljava/util/stream/IntStream$IntMapMultiConsumer;)Ljava/util/stream/IntStream;") => Self::Multi(multi::Method::Adapt(IntMultiMapper)),
        (IntMultiMapper, "apply", "(I)Ljava/lang/Object;") => Self::Multi(multi::Method::Expand(class)),
        (IntMapMultiConsumer, "accept", "(ILjava/util/function/IntConsumer;)V") => Self::Abstract(16),
        (DoubleStream, "mapMulti", "(Ljava/util/stream/DoubleStream$DoubleMapMultiConsumer;)Ljava/util/stream/DoubleStream;") => Self::Multi(multi::Method::Adapt(DoubleMultiMapper)),
        (DoubleMultiMapper, "apply", "(D)Ljava/lang/Object;") => Self::Multi(multi::Method::Expand(class)),
        (DoubleMapMultiConsumer, "accept", "(DLjava/util/function/DoubleConsumer;)V") => Self::Abstract(16),
        (LongStream, "mapMulti", MAP_MULTI) => Self::Multi(multi::Method::Default),
        (LongPipeline, "mapMulti", MAP_MULTI) => Self::Stage(Stage::LongMapMulti, true),
        (LongMapMultiConsumer, "accept", MULTI_CALLBACK) => Self::Abstract(16),
        (LongMultiFlatMapper, "apply", "(J)Ljava/lang/Object;") => Self::Multi(multi::Method::Apply),
        (LongMultiTerminal, "accept", "(J)V") => Self::Multi(multi::Method::AcceptTerminal(class)),
        (IntMultiTerminal, "accept", "(I)V") => Self::Multi(multi::Method::AcceptTerminal(class)),
        (DoubleMultiTerminal, "accept", "(D)V") => Self::Multi(multi::Method::AcceptTerminal(class)),
        (ReferenceMultiTerminal, "accept", "(Ljava/lang/Object;)V") => Self::Multi(multi::Method::AcceptTerminal(class)),
        (LongStream | LongPipeline, "map", "(Ljava/util/function/LongUnaryOperator;)Ljava/util/stream/LongStream;") => Self::Stage(Stage::LongMap, true),
        (LongStream | LongPipeline, "filter", "(Ljava/util/function/LongPredicate;)Ljava/util/stream/LongStream;") => Self::Stage(Stage::LongFilter, true),
        (LongStream | LongPipeline, "peek", "(Ljava/util/function/LongConsumer;)Ljava/util/stream/LongStream;") => Self::Stage(Stage::LongPeek, true),
        (LongStream | LongPipeline, "flatMap", "(Ljava/util/function/LongFunction;)Ljava/util/stream/LongStream;") => Self::Stage(Stage::LongFlatMap, true),
        (LongStream | LongPipeline, "takeWhile", "(Ljava/util/function/LongPredicate;)Ljava/util/stream/LongStream;") => Self::While(Stage::LongTakeWhile, class),
        (LongStream | LongPipeline, "dropWhile", "(Ljava/util/function/LongPredicate;)Ljava/util/stream/LongStream;") => Self::While(Stage::LongDropWhile, class),
        (IntStream | IntPipeline, "takeWhile", "(Ljava/util/function/IntPredicate;)Ljava/util/stream/IntStream;") => Self::While(Stage::IntTakeWhile, class),
        (IntStream | IntPipeline, "dropWhile", "(Ljava/util/function/IntPredicate;)Ljava/util/stream/IntStream;") => Self::While(Stage::IntDropWhile, class),
        (DoubleStream | DoublePipeline, "takeWhile", "(Ljava/util/function/DoublePredicate;)Ljava/util/stream/DoubleStream;") => Self::While(Stage::DoubleTakeWhile, class),
        (DoubleStream | DoublePipeline, "dropWhile", "(Ljava/util/function/DoublePredicate;)Ljava/util/stream/DoubleStream;") => Self::While(Stage::DoubleDropWhile, class),
        (LongStream | LongPipeline, "limit", "(J)Ljava/util/stream/LongStream;") => Self::Stage(Stage::LongLimit, true),
        (LongStream | LongPipeline, "skip", "(J)Ljava/util/stream/LongStream;") => Self::Stage(Stage::LongSkip, true),
        (LongStream | LongPipeline, "distinct", LONG_STREAM) => Self::Stage(Stage::LongDistinct, true),
        (LongStream | LongPipeline, "sorted", LONG_STREAM) => Self::Stage(Stage::LongSort, true),
        (LongStream | LongPipeline, "boxed", STREAM) => Self::Stage(Stage::BoxLong, false),
        (LongStream | LongPipeline, "mapToObj", "(Ljava/util/function/LongFunction;)Ljava/util/stream/Stream;") => Self::Stage(Stage::LongToObject, false),
        (Stream | Pipeline, "flatMapToLong", "(Ljava/util/function/Function;)Ljava/util/stream/LongStream;") => Self::Stage(Stage::FlatMapToLong, true),
        (Stream | Pipeline, "mapToLong", "(Ljava/util/function/ToLongFunction;)Ljava/util/stream/LongStream;") => Self::Stage(Stage::ObjectToLong, true),
        (LongPipeline, "unordered", BASE) => Self::Stage(Stage::LongUnordered, true),
        (LongStream | LongPipeline, "sequential" | "parallel", LONG_STREAM) => Self::SetParallel(name == "parallel"),
        (LongPipeline, "sequential" | "parallel", BASE) => Self::SetParallel(name == "parallel"),
        (LongPipeline, "isParallel", "()Z") => Self::IsParallel,
        (LongPipeline, "close", "()V") => Self::Close,
        (LongPipeline, "onClose", "(Ljava/lang/Runnable;)Ljava/util/stream/BaseStream;") => Self::OnClose,
        (LongStream | LongPipeline, "iterator", LONG_ITERATOR) => Self::Iterator,
        (LongPipeline, "iterator", ITERATOR) => Self::Iterator,
        (LongCursor, "hasNext", "()Z") => Self::HasNext,
        (LongCursor, "nextLong", "()J") => Self::Next(false),
        (LongCursor, "next", "()Ljava/lang/Long;" | OBJECT) => Self::Next(true),
        (LongCursor, "forEachRemaining", "(Ljava/util/function/LongConsumer;)V") => Self::ForEachRemaining,
        (LongStream | LongPipeline, "count", "()J") => Self::Terminal(terminal::Method::Count),
        (LongStream | LongPipeline, "sum", "()J") => Self::Terminal(terminal::Method::Sum),
        (IntStream | IntPipeline, "average", "()Ljava/util/OptionalDouble;") => Self::Terminal(terminal::Method::Average(IntPipeline)),
        (IntStream | IntPipeline, "summaryStatistics", "()Ljava/util/IntSummaryStatistics;") => Self::Terminal(terminal::Method::Statistics(IntPipeline)),
        (LongStream | LongPipeline, "average", "()Ljava/util/OptionalDouble;") => Self::Terminal(terminal::Method::Average(LongPipeline)),
        (LongStream | LongPipeline, "summaryStatistics", "()Ljava/util/LongSummaryStatistics;") => Self::Terminal(terminal::Method::Statistics(LongPipeline)),
        (LongStream | LongPipeline, "min" | "max", LONG_OPTIONAL) => Self::Terminal(terminal::Method::Extremum(name == "max")),
        (LongStream | LongPipeline, "findFirst" | "findAny", LONG_OPTIONAL) => Self::Terminal(terminal::Method::Find),
        (LongStream | LongPipeline, "forEach" | "forEachOrdered", "(Ljava/util/function/LongConsumer;)V") => Self::Terminal(terminal::Method::ForEach),
        (LongStream | LongPipeline, "anyMatch" | "allMatch" | "noneMatch", "(Ljava/util/function/LongPredicate;)Z") => Self::Terminal(terminal::Method::Match(name == "allMatch", name == "anyMatch")),
        (LongStream | LongPipeline, "toArray", "()[J") => Self::Terminal(terminal::Method::Array),
        (LongStream | LongPipeline, "reduce", "(JLjava/util/function/LongBinaryOperator;)J") => Self::Terminal(terminal::Method::Reduce(true)),
        (LongStream | LongPipeline, "reduce", "(Ljava/util/function/LongBinaryOperator;)Ljava/util/OptionalLong;") => Self::Terminal(terminal::Method::Reduce(false)),
        (IntStream | IntPipeline, "collect", "(Ljava/util/function/Supplier;Ljava/util/function/ObjIntConsumer;Ljava/util/function/BiConsumer;)Ljava/lang/Object;") => Self::Terminal(terminal::Method::Collect(IntPipeline)),
        (LongStream | LongPipeline, "collect", "(Ljava/util/function/Supplier;Ljava/util/function/ObjLongConsumer;Ljava/util/function/BiConsumer;)Ljava/lang/Object;") => Self::Terminal(terminal::Method::Collect(LongPipeline)),
        (DoubleStream | DoublePipeline, "collect", "(Ljava/util/function/Supplier;Ljava/util/function/ObjDoubleConsumer;Ljava/util/function/BiConsumer;)Ljava/lang/Object;") => Self::Terminal(terminal::Method::Collect(DoublePipeline)),
    }

    pub(super) fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        let method = Self::operation(class, name, descriptor)?;
        if matches!(class, Stream | LongStream | IntStream | DoubleStream)
            && method.flags() & STATIC == 0
            && !matches!(
                method,
                Self::Multi(multi::Method::Default | multi::Method::Adapt(_)) | Self::While(..)
            )
        {
            Some(Self::Abstract(method.since()))
        } else {
            Some(method)
        }
    }

    pub(super) fn flags(self) -> u16 {
        match self {
            Self::Abstract(_) => ABSTRACT,
            Self::Array(_, true) => STATIC | VARARGS,
            Self::Empty
            | Self::One
            | Self::Array(_, _)
            | Self::Range(_)
            | Self::Generate(..)
            | Self::Iterate(..)
            | Self::Builder(buffer::Method::New(_)) => STATIC,
            _ => 0,
        }
    }

    pub(super) fn since(self) -> u16 {
        match self {
            Self::Abstract(release) => release,
            Self::Iterate(_, _, true) | Self::While(..) => 9,
            Self::Multi(_) | Self::Stage(Stage::LongMapMulti, _) => 16,
            _ => 8,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let mut locals = Vec::new();
        match self {
            Self::Abstract(_) => code.push(W::Unreachable),
            Self::Builder(method) => locals = method.emit(linker, &mut code)?,
            Self::Multi(method) => locals = method.emit(linker, &mut code)?,
            Self::Empty | Self::One => {
                let present = matches!(self, Self::One);
                source_with_longs(
                    Stage::LongOne,
                    W::RefNull(NULL_REF),
                    (W::I32Const(0), W::I32Const(i32::from(present))),
                    (
                        if present {
                            W::LocalGet(0)
                        } else {
                            W::I64Const(0)
                        },
                        W::I64Const(0),
                    ),
                    linker,
                    &mut code,
                );
                wrap(linker, &mut code);
            }
            Self::Array(range, _) => {
                locals = array_source(range, linker, &mut code)?;
            }
            Self::Range(inclusive) => {
                locals = range_source(inclusive, linker, &mut code)?;
            }
            Self::Generate(stage, wrapper) => {
                nonnull(0, linker, &mut code);
                source_with_longs(
                    stage,
                    W::LocalGet(0),
                    (W::I32Const(0), W::I32Const(0)),
                    (W::I64Const(0), W::I64Const(i64::MAX)),
                    linker,
                    &mut code,
                );
                code.push(W::StructNew(instance(wrapper, linker)));
            }
            Self::Iterate(stage, wrapper, guarded) => {
                let mapper = if guarded { 2 } else { 1 };
                nonnull(mapper, linker, &mut code);
                if guarded {
                    nonnull(1, linker, &mut code);
                }
                let seed = mapper + 1;
                code.push(W::LocalGet(0));
                match stage {
                    Stage::IntIterate => code.push(W::I64ExtendI32S),
                    Stage::DoubleIterate => code.push(W::I64ReinterpretF64),
                    _ => {}
                }
                code.push(W::LocalSet(seed));
                locals.push(ValType::I64);
                source_with_longs(
                    stage,
                    W::LocalGet(mapper),
                    (W::I32Const(0), W::I32Const(0)),
                    (W::LocalGet(seed), W::I64Const(0)),
                    linker,
                    &mut code,
                );
                if guarded {
                    let source = seed + 1;
                    code.push(W::LocalSet(source));
                    code.extend(write(
                        instance(Pipeline, linker),
                        source,
                        STORAGE,
                        W::LocalGet(1),
                    ));
                    code.push(W::LocalGet(source));
                    locals.push(PAYLOAD);
                }
                code.push(W::StructNew(instance(wrapper, linker)));
            }
            Self::While(stage, owner) => {
                let wrapper = match owner {
                    IntStream | LongStream | DoubleStream => {
                        default_source(owner, linker, &mut code)?
                    }
                    _ => owner,
                };
                code.extend(field(instance(wrapper, linker), 0, 0));
                code.push(W::LocalSet(0));
                locals = pipeline::append(stage, linker, &mut code);
                code.push(W::StructNew(instance(wrapper, linker)));
            }
            Self::Stage(stage, returns_long) => {
                if stage == Stage::LongUnordered {
                    super::spliterator::return_if_unordered(LongPipeline, linker, &mut code);
                }
                if stage == Stage::LongSkip {
                    code.extend([
                        W::LocalGet(1),
                        W::I64Eqz,
                        W::If(BlockType::Empty),
                        W::LocalGet(0),
                        W::Return,
                        W::End,
                    ]);
                }
                if !matches!(stage, Stage::ObjectToLong | Stage::FlatMapToLong) {
                    code.extend(backing(0, linker));
                    code.push(W::LocalSet(0));
                }
                locals = pipeline::append(stage, linker, &mut code);
                if returns_long {
                    wrap(linker, &mut code);
                }
            }
            Self::SetParallel(parallel) => {
                code.extend(backing(0, linker));
                pipeline::set_wrapper_parallel(parallel, linker, &mut code);
            }
            Self::IsParallel => {
                code.extend(backing(0, linker));
                pipeline::read_parallel(linker, &mut code);
            }
            Self::OnClose => {
                code.extend(backing(0, linker));
                let on_close = call(
                    Base.name(),
                    "onClose",
                    "(Ljava/lang/Runnable;)Ljava/util/stream/BaseStream;",
                    linker,
                )?;
                code.extend([W::LocalGet(1), W::Call(on_close), W::Drop, W::LocalGet(0)]);
            }
            Self::Close => {
                code.extend(backing(0, linker));
                code.push(W::Call(linker.stream_helper(Helper::Close)));
            }
            Self::Iterator => {
                code.extend(backing(0, linker));
                code.push(W::LocalSet(0));
                locals = multi::cursor::create(LongStream, linker, &mut code)?;
            }
            Self::HasNext => {
                code.extend(field(instance(LongCursor, linker), 0, 0));
                code.push(W::Call(linker.stream_helper(Helper::HasNext)));
            }
            Self::Next(boxed) => {
                code.extend(field(instance(LongCursor, linker), 0, 0));
                code.extend([
                    W::Call(linker.stream_helper(Helper::Take)),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                ]);
                code.extend(exceptions::throw_new(
                    linker.exception(Builtin::NoSuchElementException),
                ));
                code.push(W::End);
                let next = instance(Pipeline, linker);
                code.extend(field(instance(LongCursor, linker), 0, 0));
                code.extend([
                    cast(next),
                    W::StructGet {
                        struct_type_index: next,
                        field_index: LONG_VALUE,
                    },
                ]);
                if boxed {
                    code.push(W::Call(linker.wrapper_factory(Primitive::Long)));
                }
            }
            Self::ForEachRemaining => {
                nonnull(1, linker, &mut code);
                let cursor = instance(LongCursor, linker);
                code.extend(field(cursor, 0, 0));
                code.push(W::LocalSet(0));
                let consume = call(LONG_CONSUMER, "accept", "(J)V", linker)?;
                let stream = instance(Pipeline, linker);
                terminal::each(0, linker.stream_helper(Helper::Take), &mut code, |code| {
                    code.push(W::LocalGet(1));
                    code.extend(field(stream, 0, LONG_VALUE));
                    code.push(W::Call(consume));
                });
            }
            Self::Terminal(op) => return op.emit(linker, code),
        }
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

pub(super) fn backing<R: Read + Seek>(local: u32, linker: &mut Linker<R>) -> [W<'static>; 3] {
    field(instance(LongPipeline, linker), local, 0)
}

pub(super) fn wrap<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.push(W::StructNew(instance(LongPipeline, linker)));
}

fn array_source<R: Read + Seek>(
    range: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let array = linker.classes.load(LONG_ARRAY)?;
    let length = pipeline::array_bounds(array, range, linker, code);
    pipeline::long_array(
        W::LocalGet(0),
        (
            if range {
                W::LocalGet(1)
            } else {
                W::I32Const(0)
            },
            W::LocalGet(if range { 2 } else { length }),
        ),
        W::I64Const(i64::from(super::long_split::ARRAY_FLAGS)),
        linker,
        code,
    );
    wrap(linker, code);
    Ok(vec![ValType::I32])
}

fn range_source<R: Read + Seek>(
    inclusive: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const MID: u32 = 2;
    let owner = linker.classes.load_builtin(Builtin::Streams(LongStream));
    let mut method = |name: &str, descriptor: &str| {
        linker.call(
            owner,
            &MethodRef {
                class: LongStream.name().into(),
                name: name.into(),
                descriptor: descriptor.into(),
            },
            true,
        )
    };
    let empty = method("empty", LONG_STREAM)?;
    let range = method("range", RANGE)?;
    let upper = if inclusive {
        method("rangeClosed", RANGE)?
    } else {
        range
    };
    let concat = method("concat", super::long_split::CONCAT)?;
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        if inclusive { W::I64GtS } else { W::I64GeS },
        W::If(BlockType::Empty),
        W::Call(empty),
        W::Return,
        W::End,
        W::LocalGet(1),
        W::LocalGet(0),
        W::I64Sub,
        W::LocalTee(MID),
    ]);
    if inclusive {
        code.extend([W::I64Const(1), W::I64Add]);
    }
    // A range larger than Long.MAX_VALUE is represented by concatenated ranges.
    code.extend([
        W::I64Const(0),
        if inclusive { W::I64LeS } else { W::I64LtS },
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::LocalGet(MID),
        W::I64Const(1),
        W::I64ShrU,
        W::I64Add,
        W::I64Const(1),
        W::I64Add,
        W::LocalSet(MID),
        W::LocalGet(0),
        W::LocalGet(MID),
        W::Call(range),
        W::LocalGet(MID),
        W::LocalGet(1),
        W::Call(upper),
        W::Call(concat),
        W::Return,
        W::End,
    ]);
    source_with_longs(
        Stage::LongRange,
        W::RefNull(NULL_REF),
        (W::I32Const(i32::from(inclusive)), W::I32Const(0)),
        (W::LocalGet(0), W::LocalGet(1)),
        linker,
        code,
    );
    wrap(linker, code);
    Ok(vec![ValType::I64])
}

// An application's stream may implement the interface without a unjw
// pipeline. Adapt its spliterator and propagate close to the original stream.
fn default_source<R: Read + Seek>(
    owner: Class,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Class> {
    let (wrapper, name, descriptor) = match owner {
        IntStream => (
            IntPipeline,
            "intStream",
            "(Ljava/util/Spliterator$OfInt;Z)Ljava/util/stream/IntStream;",
        ),
        LongStream => (
            LongPipeline,
            "longStream",
            "(Ljava/util/Spliterator$OfLong;Z)Ljava/util/stream/LongStream;",
        ),
        DoubleStream => (
            DoublePipeline,
            "doubleStream",
            "(Ljava/util/Spliterator$OfDouble;Z)Ljava/util/stream/DoubleStream;",
        ),
        _ => unreachable!(),
    };
    nonnull(1, linker, code);
    let factory = linker.call(
        0,
        &MethodRef {
            class: StreamSupport.name().into(),
            name: name.into(),
            descriptor: descriptor.into(),
        },
        false,
    )?;
    code.extend([
        W::LocalGet(0),
        W::Call(call(
            Base.name(),
            "spliterator",
            "()Ljava/util/Spliterator;",
            linker,
        )?),
        W::LocalGet(0),
        W::Call(call(Base.name(), "isParallel", "()Z", linker)?),
        W::Call(factory),
        W::LocalGet(0),
        W::StructNew(instance(LongInputClose, linker)),
        W::Call(call(
            Base.name(),
            "onClose",
            "(Ljava/lang/Runnable;)Ljava/util/stream/BaseStream;",
            linker,
        )?),
        W::LocalSet(0),
    ]);
    Ok(wrapper)
}
