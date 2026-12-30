//! DoubleStream over the shared primitive pipeline, with raw floating-point storage.

use super::{
    pipeline::{LONG_VALUE, PARENT, each, source, source_with_longs},
    *,
};
use crate::wasm::bytecode::{instant::static_call, language};

const DOUBLE: &str = "()Ljava/util/stream/DoubleStream;";
const DOUBLE_ARRAY: &str = "([D)Ljava/util/stream/DoubleStream;";
const MAP_TO_DOUBLE: &str =
    "(Ljava/util/function/ToDoubleFunction;)Ljava/util/stream/DoubleStream;";
const FILTER: &str = "(Ljava/util/function/DoublePredicate;)Ljava/util/stream/DoubleStream;";
const MAP: &str = "(Ljava/util/function/DoubleUnaryOperator;)Ljava/util/stream/DoubleStream;";
const PEEK: &str = "(Ljava/util/function/DoubleConsumer;)Ljava/util/stream/DoubleStream;";
const MAP_TO_OBJECT: &str = "(Ljava/util/function/DoubleFunction;)Ljava/util/stream/Stream;";
const SLICE: &str = "(J)Ljava/util/stream/DoubleStream;";
const OPTIONAL: &str = "()Ljava/util/OptionalDouble;";
const EACH: &str = "(Ljava/util/function/DoubleConsumer;)V";
const MATCH: &str = "(Ljava/util/function/DoublePredicate;)Z";
const REDUCE: &str = "(Ljava/util/function/DoubleBinaryOperator;)Ljava/util/OptionalDouble;";
const REDUCE_WITH_IDENTITY: &str = "(DLjava/util/function/DoubleBinaryOperator;)D";
const STATISTICS: &str = "()Ljava/util/DoubleSummaryStatistics;";
const ON_CLOSE: &str = "(Ljava/lang/Runnable;)Ljava/util/stream/BaseStream;";
const MATH: Builtin = Builtin::Language(language::Class::Math);

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Abstract,
    One(bool),
    Array(bool),
    ArrayRange,
    Stage(Stage),
    Parallel(bool),
    IsParallel,
    Close,
    OnClose,
    Count,
    ArrayResult,
    Find,
    Extremum(bool),
    Sum,
    Average,
    Reduce(bool),
    Statistics,
    ForEach,
    Match { stop: bool, matched: bool },
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (DoubleStream, "empty", DOUBLE) => Self::One(false),
        (DoubleStream, "of", "(D)Ljava/util/stream/DoubleStream;") => Self::One(true),
        (DoubleStream, "of", DOUBLE_ARRAY) => Self::Array(true),
        (Arrays, "stream", "([DII)Ljava/util/stream/DoubleStream;") => Self::ArrayRange,
        (Arrays, "stream", DOUBLE_ARRAY) => Self::Array(false),
        (Stream, "flatMapToDouble", "(Ljava/util/function/Function;)Ljava/util/stream/DoubleStream;") => Self::Abstract,
        (Pipeline, "flatMapToDouble", "(Ljava/util/function/Function;)Ljava/util/stream/DoubleStream;") => Self::Stage(Stage::FlatMapToDouble),
        (DoubleStream, "flatMap", "(Ljava/util/function/DoubleFunction;)Ljava/util/stream/DoubleStream;") => Self::Abstract,
        (DoublePipeline, "flatMap", "(Ljava/util/function/DoubleFunction;)Ljava/util/stream/DoubleStream;") => Self::Stage(Stage::DoubleFlatMap),
        (Stream, "mapToDouble", MAP_TO_DOUBLE) => Self::Abstract,
        (Pipeline, "mapToDouble", MAP_TO_DOUBLE) => Self::Stage(Stage::ObjectToDouble),
        (DoubleStream, "filter", FILTER) => Self::Abstract,
        (DoublePipeline, "filter", FILTER) => Self::Stage(Stage::DoubleFilter),
        (DoubleStream, "map", MAP) => Self::Abstract,
        (DoublePipeline, "map", MAP) => Self::Stage(Stage::DoubleMap),
        (DoubleStream, "peek", PEEK) => Self::Abstract,
        (DoublePipeline, "peek", PEEK) => Self::Stage(Stage::DoublePeek),
        (DoubleStream, "distinct" | "sorted", DOUBLE) => Self::Abstract,
        (DoublePipeline, "distinct", DOUBLE) => Self::Stage(Stage::DoubleDistinct),
        (DoublePipeline, "sorted", DOUBLE) => Self::Stage(Stage::DoubleSort),
        (DoubleStream, "boxed", STREAM) => Self::Abstract,
        (DoublePipeline, "boxed", STREAM) => Self::Stage(Stage::BoxDouble),
        (DoubleStream, "mapToObj", MAP_TO_OBJECT) => Self::Abstract,
        (DoublePipeline, "mapToObj", MAP_TO_OBJECT) => Self::Stage(Stage::DoubleToObject),
        (DoubleStream, "limit" | "skip", SLICE) => Self::Abstract,
        (DoublePipeline, "limit" | "skip", SLICE) =>
            Self::Stage(if name == "limit" { Stage::DoubleLimit } else { Stage::DoubleSkip }),
        (DoublePipeline, "unordered", BASE) => Self::Stage(Stage::LongUnordered),
        (DoubleStream, "parallel" | "sequential", DOUBLE) => Self::Abstract,
        (DoublePipeline, "parallel" | "sequential", DOUBLE | BASE) => Self::Parallel(name == "parallel"),
        (DoublePipeline, "isParallel", "()Z") => Self::IsParallel,
        (DoublePipeline, "onClose", ON_CLOSE) => Self::OnClose,
        (DoublePipeline, "close", "()V") => Self::Close,
        (DoubleStream, "count", "()J") => Self::Abstract,
        (DoublePipeline, "count", "()J") => Self::Count,
        (DoubleStream, "toArray", "()[D") => Self::Abstract,
        (DoublePipeline, "toArray", "()[D") => Self::ArrayResult,
        (DoubleStream, "findFirst" | "findAny" | "min" | "max" | "average", OPTIONAL) => Self::Abstract,
        (DoublePipeline, "findFirst" | "findAny", OPTIONAL) => Self::Find,
        (DoublePipeline, "min" | "max", OPTIONAL) => Self::Extremum(name == "max"),
        (DoublePipeline, "average", OPTIONAL) => Self::Average,
        (DoubleStream, "sum", "()D") => Self::Abstract,
        (DoublePipeline, "sum", "()D") => Self::Sum,
        (DoubleStream, "reduce", REDUCE | REDUCE_WITH_IDENTITY) => Self::Abstract,
        (DoublePipeline, "reduce", REDUCE | REDUCE_WITH_IDENTITY) => Self::Reduce(descriptor == REDUCE_WITH_IDENTITY),
        (DoubleStream, "summaryStatistics", STATISTICS) => Self::Abstract,
        (DoublePipeline, "summaryStatistics", STATISTICS) => Self::Statistics,
        (DoubleStream, "forEach" | "forEachOrdered", EACH) => Self::Abstract,
        (DoublePipeline, "forEach" | "forEachOrdered", EACH) => Self::ForEach,
        (DoubleStream, "anyMatch" | "allMatch" | "noneMatch", MATCH) => Self::Abstract,
        (DoublePipeline, "anyMatch" | "allMatch" | "noneMatch", MATCH) =>
            Self::Match { stop: name != "allMatch", matched: name == "anyMatch" },
    }

    pub(super) fn flags(self) -> u16 {
        match self {
            Self::Abstract => ABSTRACT,
            Self::Array(true) => STATIC | VARARGS,
            Self::One(_) | Self::ArrayRange | Self::Array(false) => STATIC,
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
                    code.extend([W::LocalGet(0), W::I64ReinterpretF64, W::LocalSet(1)]);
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
                let array = linker.classes.load("[D")?;
                let length = pipeline::array_bounds(array, range, linker, &mut code);
                source(
                    Stage::DoubleArray,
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
            Self::Stage(stage) => {
                if stage == Stage::LongUnordered {
                    super::spliterator::return_if_unordered(DoublePipeline, linker, &mut code);
                }
                if stage == Stage::DoubleSkip {
                    code.extend([
                        W::LocalGet(1),
                        W::I64Eqz,
                        W::If(BlockType::Empty),
                        W::LocalGet(0),
                        W::Return,
                        W::End,
                    ]);
                }
                if !matches!(stage, Stage::ObjectToDouble | Stage::FlatMapToDouble) {
                    backing(linker, &mut code);
                    code.push(W::LocalSet(0));
                }
                let locals = pipeline::append(stage, linker, &mut code);
                if !matches!(stage, Stage::BoxDouble | Stage::DoubleToObject) {
                    wrap(linker, &mut code);
                }
                locals
            }
            Self::Parallel(parallel) => {
                backing(linker, &mut code);
                pipeline::set_wrapper_parallel(parallel, linker, &mut code);
                vec![]
            }
            Self::IsParallel => {
                backing(linker, &mut code);
                pipeline::read_parallel(linker, &mut code);
                vec![]
            }
            Self::OnClose => {
                backing(linker, &mut code);
                code.extend([
                    W::LocalGet(1),
                    W::Call(call(Base.name(), "onClose", ON_CLOSE, linker)?),
                    W::Drop,
                    W::LocalGet(0),
                ]);
                vec![]
            }
            Self::Close => {
                backing(linker, &mut code);
                code.push(W::Call(linker.stream_helper(Helper::Close)));
                vec![]
            }
            _ => self.terminal(linker, &mut code)?,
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
            Self::Reduce(true) => 3,
            Self::Reduce(false) | Self::ForEach | Self::Match { .. } => 2,
            _ => 1,
        };
        backing(linker, code);
        code.push(W::LocalSet(0));
        let claim = linker.stream_helper(Helper::Claim);
        if matches!(self, Self::ForEach) {
            code.extend([W::LocalGet(1), W::RefIsNull, W::If(BlockType::Empty)]);
            // A sequential source head claims its spliterator before checking the action.
            code.extend(field(instance(Pipeline, linker), 0, PARENT));
            code.push(W::RefIsNull);
            pipeline::is_parallel(linker, code);
            code.extend([
                W::I32Eqz,
                W::I32And,
                W::If(BlockType::Empty),
                W::LocalGet(0),
                W::Call(claim),
                W::End,
            ]);
            code.extend(exceptions::throw_new(
                linker.exception(Builtin::NullPointerException),
            ));
            code.push(W::End);
        } else if args > 1 {
            nonnull(args - 1, linker, code);
        }
        code.extend([W::LocalGet(0), W::Call(claim)]);
        let start = code.len();
        use long::multi::DirectTerminal;
        let direct = match self {
            Self::ForEach => Some(DirectTerminal::ForEach),
            Self::Find => Some(DirectTerminal::Find),
            Self::Reduce(identity) => Some(DirectTerminal::Reduce(identity)),
            Self::Match { stop, matched } => Some(DirectTerminal::Match(!stop, matched)),
            _ => None,
        };
        let scratch = match direct {
            Some(terminal) => terminal.emit(DoubleStream, linker, code)?,
            None => Vec::new(),
        };
        let (result, mut locals) = match self {
            Self::Count => (Some(ValType::I64), count(linker, code)),
            Self::ArrayResult => {
                code.extend([
                    W::LocalGet(0),
                    W::Call(linker.stream_helper(Helper::CollectDouble)),
                ]);
                (Some(PAYLOAD), vec![])
            }
            Self::Find | Self::Extremum(_) => (Some(PAYLOAD), self.select(linker, code)?),
            Self::Sum => (Some(ValType::F64), compensated(false, linker, code)),
            Self::Average => (Some(PAYLOAD), compensated(true, linker, code)),
            Self::Reduce(identity) => (
                Some(if identity { ValType::F64 } else { PAYLOAD }),
                primitive_reduce(DoublePipeline, identity, linker, code)?,
            ),
            Self::Statistics => (Some(PAYLOAD), statistics(linker, code)?),
            Self::ForEach | Self::Match { .. } => (self.consume(linker, code)?, vec![]),
            _ => unreachable!("double terminal"),
        };
        debug_assert!(
            scratch.is_empty() || locals.is_empty() || matches!(self, Self::Reduce(false))
        );
        locals.extend(scratch);
        use long::multi::Numeric;
        let numeric = match self {
            Self::Count => Some(Numeric::Count),
            Self::Sum => Some(Numeric::Sum),
            Self::Extremum(max) => Some(Numeric::Extremum(max)),
            Self::Average => Some(Numeric::Average),
            Self::Statistics => Some(Numeric::Statistics),
            _ => None,
        };
        if let Some(op) = numeric {
            op.prepend(DoubleStream, start, &mut locals, linker, code)?;
        }
        terminals::finish_traversal(start, args, result, &mut locals, linker, code);
        Ok(locals)
    }

    fn consume<R: Read + Seek>(
        self,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Option<ValType>> {
        let (interface, method, signature) = if matches!(self, Self::ForEach) {
            ("java/util/function/DoubleConsumer", "accept", "(D)V")
        } else {
            ("java/util/function/DoublePredicate", "test", "(D)Z")
        };
        let operation = call(interface, method, signature, linker)?;
        let stream = instance(Pipeline, linker);
        each(0, linker.stream_helper(Helper::Take), code, |code| {
            code.push(W::LocalGet(1));
            value(stream, code);
            code.push(W::Call(operation));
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
        });
        if let Self::Match { matched, .. } = self {
            code.push(W::I32Const(i32::from(!matched)));
            Ok(Some(ValType::I32))
        } else {
            Ok(None)
        }
    }

    fn select<R: Read + Seek>(
        self,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        const BEST: u32 = 1;
        let stream = instance(Pipeline, linker);
        let optional = instance(OptionalDouble, linker);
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
        let locals = if let Self::Extremum(maximum) = self {
            let operation = static_call(
                instance(DoublePipeline, linker),
                MATH,
                if maximum { "max" } else { "min" },
                "(DD)D",
                linker,
            )?;
            value(stream, code);
            code.push(W::LocalSet(BEST));
            each(0, take, code, |code| {
                code.push(W::LocalGet(BEST));
                value(stream, code);
                code.extend([W::Call(operation), W::LocalSet(BEST)]);
            });
            code.extend([W::I32Const(1), W::LocalGet(BEST)]);
            vec![ValType::F64]
        } else {
            code.push(W::I32Const(1));
            value(stream, code);
            vec![]
        };
        code.push(W::StructNew(optional));
        Ok(locals)
    }
}

fn count<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) -> Vec<ValType> {
    const COUNT: u32 = 1;
    if linker.classes.target_release() >= 9 {
        code.extend([
            W::LocalGet(0),
            W::Call(linker.stream_helper(Helper::ExactSize)),
            W::LocalTee(COUNT),
            W::I64Const(0),
            W::I64GeS,
            W::If(BlockType::Empty),
            W::LocalGet(COUNT),
            W::Return,
            W::End,
            W::I64Const(0),
            W::LocalSet(COUNT),
        ]);
    }
    each(0, linker.stream_helper(Helper::Take), code, |code| {
        code.extend([
            W::LocalGet(COUNT),
            W::I64Const(1),
            W::I64Add,
            W::LocalSet(COUNT),
        ]);
    });
    code.push(W::LocalGet(COUNT));
    vec![ValType::I64]
}

fn statistics<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const STATISTICS: u32 = 1;
    let stream = instance(Pipeline, linker);
    let class = instance(DoubleSummaryStatistics, linker);
    let accept = call(DoubleSummaryStatistics.name(), "accept", "(D)V", linker)?;
    double_statistics::empty(class, code);
    code.push(W::LocalSet(STATISTICS));
    each(0, linker.stream_helper(Helper::Take), code, |code| {
        code.push(W::LocalGet(STATISTICS));
        value(stream, code);
        code.push(W::Call(accept));
    });
    code.push(W::LocalGet(STATISTICS));
    Ok(vec![PAYLOAD])
}

fn compensated<R: Read + Seek>(
    average: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    const SUM: u32 = 1;
    const COMPENSATION: u32 = 2;
    const SIMPLE: u32 = 3;
    const COUNT: u32 = 4;
    let [scalar, adjusted, next] = std::array::from_fn(|i| COUNT + i as u32 + u32::from(average));
    let stream = instance(Pipeline, linker);
    each(0, linker.stream_helper(Helper::Take), code, |code| {
        value(stream, code);
        code.extend([
            W::LocalSet(scalar),
            W::LocalGet(SIMPLE),
            W::LocalGet(scalar),
            W::F64Add,
            W::LocalSet(SIMPLE),
            W::LocalGet(scalar),
        ]);
        double_statistics::compensation(
            [W::LocalGet(SUM)],
            [W::LocalGet(COMPENSATION)],
            adjusted,
            next,
            code,
        );
        code.extend([
            W::LocalSet(COMPENSATION),
            W::LocalGet(next),
            W::LocalSet(SUM),
        ]);
        if average {
            code.extend([
                W::LocalGet(COUNT),
                W::F64Const(1.0.into()),
                W::F64Add,
                W::LocalSet(COUNT),
            ]);
        }
    });
    if average {
        code.extend([
            W::LocalGet(COUNT),
            W::F64Const(0.0.into()),
            W::F64Eq,
            W::If(BlockType::Empty),
            W::StructNewDefault(instance(OptionalDouble, linker)),
            W::Return,
            W::End,
            W::I32Const(1),
        ]);
    }
    double_statistics::compensated_total(
        [W::LocalGet(SUM)],
        [W::LocalGet(COMPENSATION)],
        [W::LocalGet(SIMPLE)],
        next,
        linker.classes.target_release() >= 9,
        code,
    );
    if average {
        code.extend([
            W::LocalGet(COUNT),
            W::F64Div,
            W::StructNew(instance(OptionalDouble, linker)),
        ]);
    }
    vec![ValType::F64; next as usize]
}

fn value(stream: u32, code: &mut Vec<W<'static>>) {
    code.extend(field(stream, 0, LONG_VALUE));
    code.push(W::F64ReinterpretI64);
}

fn backing<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.extend(field(instance(DoublePipeline, linker), 0, 0));
}

pub(super) fn wrap<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.push(W::StructNew(instance(DoublePipeline, linker)));
}
