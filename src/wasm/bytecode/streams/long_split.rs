//! Primitive spliterators, lazy source binding, and concatenation for primitive streams.

pub(super) mod concat;
mod split;

use super::*;
use crate::{
    java::classfile::{BRIDGE, SYNTHETIC},
    wasm::bytecode::{Signature, Value, exceptions::TAG},
};

use concat::Kind;
use pipeline::{ARGUMENT, KIND};
pub(super) use split::{estimate, flags};

pub(super) const SOURCES: [(Stage, Helper); 3] = [
    (Stage::LongSpliterator, Helper::ResolveLongSplit),
    (Stage::IntSpliterator, Helper::ResolveIntSplit),
    (Stage::DoubleSpliterator, Helper::ResolveDoubleSplit),
];

const SPLITERATOR: &str = "java/util/Spliterator";
const LONG_CONSUMER: &str = "java/util/function/LongConsumer";
const INT_SUPPORT: &str = "(Ljava/util/Spliterator$OfInt;Z)Ljava/util/stream/IntStream;";
const DOUBLE_SUPPORT: &str = "(Ljava/util/Spliterator$OfDouble;Z)Ljava/util/stream/DoubleStream;";
const SUPPORT: &str = "(Ljava/util/Spliterator$OfLong;Z)Ljava/util/stream/LongStream;";
const DEFERRED_SUPPORT: &str = "(Ljava/util/function/Supplier;IZ)Ljava/util/stream/LongStream;";
pub(super) const CONCAT: &str =
    "(Ljava/util/stream/LongStream;Ljava/util/stream/LongStream;)Ljava/util/stream/LongStream;";
const INT_SPLIT: &str = "()Ljava/util/Spliterator$OfInt;";
const DOUBLE_SPLIT: &str = "()Ljava/util/Spliterator$OfDouble;";
const LONG_SPLIT: &str = "()Ljava/util/Spliterator$OfLong;";
const PRIMITIVE_SPLIT: &str = "()Ljava/util/Spliterator$OfPrimitive;";
const GENERIC_SPLIT: &str = "()Ljava/util/Spliterator;";
const ADVANCE: &str = "(Ljava/util/function/LongConsumer;)Z";
const EACH: &str = "(Ljava/util/function/LongConsumer;)V";
const COMPARATOR: &str = "()Ljava/util/Comparator;";

pub(super) const DISTINCT: i32 = 0x1;
const SORTED: i32 = 0x4;
const ORDERED: i32 = 0x10;
pub(super) const SIZED: i32 = 0x40;
const NONNULL: i32 = 0x100;
const IMMUTABLE: i32 = 0x400;
const SUBSIZED: i32 = 0x4000;
pub(super) const SIZE_FLAGS: i32 = SIZED | SUBSIZED;
pub(super) const ORDERED_SIZED: i32 = ORDERED | SIZE_FLAGS;
pub(super) const ARRAY_FLAGS: i32 = ORDERED_SIZED | IMMUTABLE;
const SPLIT_SUPPLIER: u32 = 0;
const RESOLVED_SPLIT: u32 = 1;

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Abstract,
    View(Class),
    Support(Stage, bool),
    Concat(Kind),
    Advance(Class, bool),
    ConcatAdvance(Kind, bool),
    Each,
    PrimitiveEach,
    ConsumerBridge { boxed: bool, each: bool },
    SplitBridge(Class),
    TrySplit(Class),
    ConcatSplit(Kind),
    Estimate(Class),
    ConcatEstimate(Kind),
    Flags(Class),
    ConcatFlags(Kind),
    Comparator(Class),
    ConcatComparator(Kind),
    Delegate(Class, &'static str, &'static str),
    Capture(Class),
    Box,
    CloseInput,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (LongStream, "spliterator", LONG_SPLIT) => Self::Abstract,
        (LongPipeline, "spliterator", LONG_SPLIT | GENERIC_SPLIT) => Self::View(LongSplit),
        (IntStream, "spliterator", INT_SPLIT) => Self::Abstract,
        (DoubleStream, "spliterator", DOUBLE_SPLIT) => Self::Abstract,
        (IntPipeline, "spliterator", INT_SPLIT | GENERIC_SPLIT) => Self::View(IntSplit),
        (DoublePipeline, "spliterator", DOUBLE_SPLIT | GENERIC_SPLIT) => Self::View(DoubleSplit),
        (StreamSupport, "longStream", SUPPORT) => Self::Support(Stage::LongSpliterator,false),
        (StreamSupport, "longStream", DEFERRED_SUPPORT) => Self::Support(Stage::LongSpliterator,true),
        (LongStream, "concat", CONCAT) => Self::Concat(Kind::Long),
        (IntStream, "concat", "(Ljava/util/stream/IntStream;Ljava/util/stream/IntStream;)Ljava/util/stream/IntStream;") => Self::Concat(Kind::Int),
        (DoubleStream, "concat", "(Ljava/util/stream/DoubleStream;Ljava/util/stream/DoubleStream;)Ljava/util/stream/DoubleStream;") => Self::Concat(Kind::Double),
        (PrimitiveSpliterator, "trySplit", PRIMITIVE_SPLIT) => Self::Abstract,
        (PrimitiveSpliterator, "tryAdvance", "(Ljava/lang/Object;)Z") => Self::Abstract,
        (PrimitiveSpliterator, "forEachRemaining", "(Ljava/lang/Object;)V") => Self::PrimitiveEach,
        (PrimitiveSpliterator, "trySplit", GENERIC_SPLIT) => Self::SplitBridge(PrimitiveSpliterator),
        (LongSpliterator, "trySplit", LONG_SPLIT) => Self::Abstract,
        (LongSpliterator, "trySplit", PRIMITIVE_SPLIT | GENERIC_SPLIT) => Self::SplitBridge(LongSpliterator),
        (LongSpliterator, "tryAdvance", ADVANCE) => Self::Abstract,
        (LongSpliterator, "forEachRemaining", EACH) => Self::Each,
        (LongSpliterator, "tryAdvance", "(Ljava/lang/Object;)Z") => Self::ConsumerBridge { boxed: false, each: false },
        (LongSpliterator, "tryAdvance", "(Ljava/util/function/Consumer;)Z") => Self::ConsumerBridge { boxed: true, each: false },
        (LongSpliterator, "forEachRemaining", "(Ljava/lang/Object;)V") => Self::ConsumerBridge { boxed: false, each: true },
        (LongSpliterator, "forEachRemaining", "(Ljava/util/function/Consumer;)V") => Self::ConsumerBridge { boxed: true, each: true },
        (LongSplit, "tryAdvance", ADVANCE) => Self::Advance(class,false),
        (IntSplit, "tryAdvance", "(Ljava/util/function/IntConsumer;)Z") => Self::Advance(class,false),
        (DoubleSplit, "tryAdvance", "(Ljava/util/function/DoubleConsumer;)Z") => Self::Advance(class,false),
        (LongSplit, "forEachRemaining", EACH) => Self::Advance(class,true),
        (IntSplit, "forEachRemaining", "(Ljava/util/function/IntConsumer;)V") => Self::Advance(class,true),
        (DoubleSplit, "forEachRemaining", "(Ljava/util/function/DoubleConsumer;)V") => Self::Advance(class,true),
        (LongSplit, "trySplit", LONG_SPLIT) => Self::TrySplit(class),
        (IntSplit, "trySplit", INT_SPLIT) => Self::TrySplit(class),
        (DoubleSplit, "trySplit", DOUBLE_SPLIT) => Self::TrySplit(class),
        (IntSplit | LongSplit | DoubleSplit, "estimateSize", "()J") => Self::Estimate(class),
        (IntSplit | LongSplit | DoubleSplit, "characteristics", "()I") => Self::Flags(class),
        (IntSplit | LongSplit | DoubleSplit, "getComparator", COMPARATOR) => Self::Comparator(class),
        (LongConcatSplit, "tryAdvance", ADVANCE) => Self::ConcatAdvance(Kind::Long, false),
        (IntConcatSplit, "tryAdvance", "(Ljava/util/function/IntConsumer;)Z") => Self::ConcatAdvance(Kind::Int, false),
        (DoubleConcatSplit, "tryAdvance", "(Ljava/util/function/DoubleConsumer;)Z") => Self::ConcatAdvance(Kind::Double, false),
        (LongConcatSplit, "forEachRemaining", EACH) => Self::ConcatAdvance(Kind::Long, true),
        (IntConcatSplit, "forEachRemaining", "(Ljava/util/function/IntConsumer;)V") => Self::ConcatAdvance(Kind::Int, true),
        (DoubleConcatSplit, "forEachRemaining", "(Ljava/util/function/DoubleConsumer;)V") => Self::ConcatAdvance(Kind::Double, true),
        (LongConcatSplit, "trySplit", LONG_SPLIT) => Self::ConcatSplit(Kind::Long),
        (IntConcatSplit, "trySplit", INT_SPLIT) => Self::ConcatSplit(Kind::Int),
        (DoubleConcatSplit, "trySplit", DOUBLE_SPLIT) => Self::ConcatSplit(Kind::Double),
        (LongConcatSplit, "estimateSize", "()J") => Self::ConcatEstimate(Kind::Long),
        (IntConcatSplit, "estimateSize", "()J") => Self::ConcatEstimate(Kind::Int),
        (DoubleConcatSplit, "estimateSize", "()J") => Self::ConcatEstimate(Kind::Double),
        (LongConcatSplit, "characteristics", "()I") => Self::ConcatFlags(Kind::Long),
        (IntConcatSplit, "characteristics", "()I") => Self::ConcatFlags(Kind::Int),
        (DoubleConcatSplit, "characteristics", "()I") => Self::ConcatFlags(Kind::Double),
        (LongConcatSplit, "getComparator", COMPARATOR) => Self::ConcatComparator(Kind::Long),
        (IntConcatSplit, "getComparator", COMPARATOR) => Self::ConcatComparator(Kind::Int),
        (DoubleConcatSplit, "getComparator", COMPARATOR) => Self::ConcatComparator(Kind::Double),
        (DeferredIntSplit, "tryAdvance", "(Ljava/util/function/IntConsumer;)Z") => Self::Delegate(class, "tryAdvance", "(Ljava/util/function/IntConsumer;)Z"),
        (DeferredIntSplit, "forEachRemaining", "(Ljava/util/function/IntConsumer;)V") => Self::Delegate(class, "forEachRemaining", "(Ljava/util/function/IntConsumer;)V"),
        (DeferredIntSplit, "trySplit", INT_SPLIT) => Self::Delegate(class, "trySplit", INT_SPLIT),
        (DeferredDoubleSplit, "tryAdvance", "(Ljava/util/function/DoubleConsumer;)Z") => Self::Delegate(class, "tryAdvance", "(Ljava/util/function/DoubleConsumer;)Z"),
        (DeferredDoubleSplit, "forEachRemaining", "(Ljava/util/function/DoubleConsumer;)V") => Self::Delegate(class, "forEachRemaining", "(Ljava/util/function/DoubleConsumer;)V"),
        (DeferredDoubleSplit, "trySplit", DOUBLE_SPLIT) => Self::Delegate(class, "trySplit", DOUBLE_SPLIT),
        (DeferredLongSplit, "tryAdvance", ADVANCE) => Self::Delegate(class, "tryAdvance", ADVANCE),
        (DeferredLongSplit, "forEachRemaining", EACH) => Self::Delegate(class, "forEachRemaining", EACH),
        (DeferredLongSplit, "trySplit", LONG_SPLIT) => Self::Delegate(class, "trySplit", LONG_SPLIT),
        (DeferredIntSplit | DeferredDoubleSplit | DeferredLongSplit, "getExactSizeIfKnown", "()J") => Self::Delegate(class, "getExactSizeIfKnown", "()J"),
        (DeferredIntSplit | DeferredDoubleSplit | DeferredLongSplit, "estimateSize", "()J") => Self::Delegate(class, "estimateSize", "()J"),
        (DeferredIntSplit | DeferredDoubleSplit | DeferredLongSplit, "characteristics", "()I") => Self::Delegate(class, "characteristics", "()I"),
        (DeferredIntSplit | DeferredDoubleSplit | DeferredLongSplit, "getComparator", COMPARATOR) => Self::Delegate(class, "getComparator", COMPARATOR),
        (LongSplitCapture, "accept", "(J)V") => Self::Capture(class),
        (DoubleSplitCapture, "accept", "(D)V") => Self::Capture(class),
        (StreamSupport, "doubleStream", DOUBLE_SUPPORT) => Self::Support(Stage::DoubleSpliterator,false),
        (StreamSupport, "doubleStream", "(Ljava/util/function/Supplier;IZ)Ljava/util/stream/DoubleStream;") => Self::Support(Stage::DoubleSpliterator,true),
        (IntSplitCapture, "accept", "(I)V") => Self::Capture(class),
        (StreamSupport, "intStream", INT_SUPPORT) => Self::Support(Stage::IntSpliterator,false),
        (StreamSupport, "intStream", "(Ljava/util/function/Supplier;IZ)Ljava/util/stream/IntStream;") => Self::Support(Stage::IntSpliterator,true),
        (LongBoxedConsumer, "accept", "(J)V") => Self::Box,
        (LongInputClose, "run", "()V") => Self::CloseInput,
    }

    pub(super) fn flags(self) -> u16 {
        match self {
            Self::Abstract => ABSTRACT,
            Self::Support(..) | Self::Concat(_) => STATIC,
            Self::SplitBridge(_) | Self::ConsumerBridge { boxed: false, .. } => BRIDGE | SYNTHETIC,
            _ => 0,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let mut locals = Vec::new();
        match self {
            Self::Abstract => code.push(W::Unreachable),
            Self::View(view) => {
                let (wrapper, source) = match view {
                    IntSplit => (IntPipeline, Stage::IntSpliterator),
                    LongSplit => (LongPipeline, Stage::LongSpliterator),
                    DoubleSplit => (DoublePipeline, Stage::DoubleSpliterator),
                    _ => unreachable!(),
                };
                let stream = instance(Pipeline, linker);
                code.extend(field(instance(wrapper, linker), 0, 0));
                code.extend([W::LocalTee(0), W::Call(linker.stream_helper(Helper::Claim))]);
                if view == IntSplit && linker.classes.target_release() == 8 {
                    code.extend(field(stream, 0, KIND));
                    code.push(W::LocalSet(1));
                    locals.push(ValType::I32);
                    pipeline::any_stage(
                        1,
                        &[Stage::StringChars, Stage::StringCodePoints],
                        &mut code,
                    );
                    int::string_iterator_split(stream, linker, &mut code);
                    code.extend([W::Return, W::End]);
                }
                code.extend(field(stream, 0, KIND));
                code.extend([
                    W::I32Const(source as i32),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                code.extend(field(stream, 0, ARGUMENT));
                code.extend([W::Return, W::End]);
                super::spliterator::new_view(view, linker, &mut code);
            }
            Self::Support(stage, deferred) => locals = support(stage, deferred, linker, &mut code)?,
            Self::Concat(kind) => locals = concat::create(kind, linker, &mut code)?,
            Self::Advance(view, each) => {
                locals = super::spliterator::advance(view, each, linker, &mut code)?
            }
            Self::ConcatAdvance(kind, each) => {
                locals = concat::advance(kind, each, linker, &mut code)?;
            }
            Self::Each | Self::PrimitiveEach => {
                nonnull(1, linker, &mut code);
                let (owner, signature) = if matches!(self, Self::PrimitiveEach) {
                    (PrimitiveSpliterator, "(Ljava/lang/Object;)Z")
                } else {
                    (LongSpliterator, ADVANCE)
                };
                let advance = call(owner.name(), "tryAdvance", signature, linker)?;
                code.extend([
                    W::Loop(BlockType::Empty),
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(advance),
                    W::BrIf(0),
                    W::End,
                ]);
            }
            Self::ConsumerBridge { boxed, each } => bridge(boxed, each, linker, &mut code)?,
            Self::SplitBridge(owner) => {
                let descriptor = if owner == LongSpliterator {
                    LONG_SPLIT
                } else {
                    PRIMITIVE_SPLIT
                };
                code.extend([
                    W::LocalGet(0),
                    W::Call(call(owner.name(), "trySplit", descriptor, linker)?),
                ]);
            }
            Self::TrySplit(view) => {
                locals = super::spliterator::split_view(view, linker, &mut code)
            }
            Self::ConcatSplit(kind) => locals = concat::split(kind, linker, &mut code)?,
            Self::Estimate(view) | Self::Flags(view) | Self::Comparator(view) => {
                let view = instance(view, linker);
                super::spliterator::prepare_view(view, linker, &mut code);
                code.extend(field(view, 0, 0));
                code.push(W::Call(linker.stream_helper(
                    if matches!(self, Self::Estimate(_)) {
                        Helper::LongSplitEstimate
                    } else {
                        Helper::LongSplitFlags
                    },
                )));
                if matches!(self, Self::Comparator(_)) {
                    code.extend([
                        W::I32Const(SORTED),
                        W::I32And,
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                    ]);
                    code.extend(exceptions::throw_new(
                        linker.exception(Builtin::IllegalStateException),
                    ));
                    code.extend([W::End, W::RefNull(NULL_REF)]);
                }
            }
            Self::ConcatEstimate(kind) => {
                locals = concat::estimate(kind, linker, &mut code)?;
            }
            Self::ConcatFlags(kind) => concat::flags(kind, linker, &mut code)?,
            Self::ConcatComparator(kind) => {
                concat::comparator(kind, linker, &mut code)?;
            }
            Self::Delegate(kind, name, descriptor) => {
                let (resolve, owner) = match kind {
                    DeferredIntSplit => (Helper::ResolveIntSplit, collections::Class::IntSpliterator.name()),
                    DeferredDoubleSplit => (Helper::ResolveDoubleSplit, collections::Class::DoubleSpliterator.name()),
                    DeferredLongSplit => (Helper::ResolveLongSplit, LongSpliterator.name()),
                    _ => unreachable!(),
                };
                code.extend([W::LocalGet(0), W::Call(linker.stream_helper(resolve))]);
                if !descriptor.starts_with("()") {
                    code.push(W::LocalGet(1));
                }
                code.push(W::Call(call(owner, name, descriptor, linker)?));
            }
            Self::Capture(owner) => {
                code.extend(write(instance(owner, linker), 0, 0, W::LocalGet(1)))
            }
            Self::Box => {
                code.extend(field(instance(LongBoxedConsumer, linker), 0, 0));
                code.extend([
                    W::LocalGet(1),
                    W::Call(linker.wrapper_factory(Primitive::Long)),
                    W::Call(call(CONSUMER, "accept", "(Ljava/lang/Object;)V", linker)?),
                ]);
            }
            Self::CloseInput => {
                code.extend(field(instance(LongInputClose, linker), 0, 0));
                code.push(W::Call(call(Base.name(), "close", "()V", linker)?));
            }
        }
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

fn support<R: Read + Seek>(
    stage: Stage,
    deferred: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    nonnull(0, linker, code);
    let (split, flags, parallel, stream, locals) = if deferred {
        code.extend([
            W::LocalGet(0),
            W::RefNull(NULL_REF),
            W::StructNew(instance(
                match stage {
                    Stage::LongSpliterator => DeferredLongSplit,
                    Stage::IntSpliterator => DeferredIntSplit,
                    Stage::DoubleSpliterator => DeferredDoubleSplit,
                    _ => unreachable!(),
                },
                linker,
            )),
            W::LocalSet(3),
        ]);
        (3, 1, 2, 3, vec![PAYLOAD])
    } else {
        const FLAGS: u32 = 3;
        code.extend([
            W::LocalGet(0),
            W::Call(call(SPLITERATOR, "characteristics", "()I", linker)?),
            W::LocalTee(FLAGS),
            W::I32Const(SORTED),
            W::I32And,
            W::If(BlockType::Empty),
            W::LocalGet(0),
            W::Call(call(SPLITERATOR, "getComparator", COMPARATOR, linker)?),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(FLAGS),
            W::I32Const(!SORTED),
            W::I32And,
            W::LocalSet(FLAGS),
            W::End,
            W::End,
        ]);
        (0, FLAGS, 1, 2, vec![PAYLOAD, ValType::I32])
    };
    // The source has no positional fence. Keep its stream flags in that slot.
    pipeline::source(
        stage,
        W::LocalGet(split),
        W::I32Const(0),
        W::LocalGet(flags),
        linker,
        code,
    );
    code.push(W::LocalSet(stream));
    pipeline::set_parallel(stream, W::LocalGet(parallel), linker, code);
    code.push(W::LocalGet(stream));
    match stage {
        Stage::LongSpliterator => long::wrap(linker, code),
        Stage::IntSpliterator => int::wrap(linker, code),
        Stage::DoubleSpliterator => double::wrap(linker, code),
        _ => unreachable!(),
    }
    Ok(locals)
}

fn bridge<R: Read + Seek>(
    boxed: bool,
    each: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    nonnull(1, linker, code);
    let consumer = linker.classes.load(LONG_CONSUMER)?;
    code.push(W::LocalGet(1));
    if boxed {
        linker.type_test(consumer, code);
        code.extend([
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(1),
            W::StructNew(instance(LongBoxedConsumer, linker)),
            W::LocalSet(1),
            W::End,
        ]);
    } else {
        linker.checked_cast(consumer, 1, code);
        code.push(W::LocalSet(1));
    }
    let (name, descriptor) = if each {
        ("forEachRemaining", EACH)
    } else {
        ("tryAdvance", ADVANCE)
    };
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(call(LongSpliterator.name(), name, descriptor, linker)?),
    ]);
    Ok(())
}

pub(super) fn pull<R: Read + Seek>(
    stage: Stage,
    resolve: Helper,
    stream: u32,
    temporary: u32,
    value: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    use pipeline::STORAGE;
    let (capture, interface, descriptor) = match stage {
        Stage::LongSpliterator => (LongSplitCapture, LongSpliterator.name(), ADVANCE),
        Stage::IntSpliterator => (
            IntSplitCapture,
            "java/util/Spliterator$OfInt",
            "(Ljava/util/function/IntConsumer;)Z",
        ),
        Stage::DoubleSpliterator => (
            DoubleSplitCapture,
            "java/util/Spliterator$OfDouble",
            "(Ljava/util/function/DoubleConsumer;)Z",
        ),
        _ => unreachable!(),
    };
    let receiver = instance(capture, linker);
    code.extend(field(stream, 0, STORAGE));
    code.extend([
        W::LocalTee(temporary),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::StructNewDefault(receiver),
        W::LocalSet(temporary),
    ]);
    code.extend(write(stream, 0, STORAGE, W::LocalGet(temporary)));
    code.push(W::End);
    code.extend(field(stream, 0, ARGUMENT));
    code.extend([
        W::Call(linker.stream_helper(resolve)),
        W::LocalGet(temporary),
        W::Call(call(interface, "tryAdvance", descriptor, linker)?),
        W::I32Eqz,
    ]);
    pipeline::return_if_exhausted(code);
    code.extend(field(receiver, temporary, 0));
    match stage {
        Stage::IntSpliterator => code.push(W::I64ExtendI32S),
        Stage::DoubleSpliterator => code.push(W::I64ReinterpretF64),
        _ => {}
    }
    code.push(W::LocalSet(value));
    long::finish(stream, value, code);
    Ok(())
}

pub(super) fn release<R: Read + Seek>(linker: &mut Linker<R>) -> Result<(Signature, Body)> {
    let release_nested = linker.stream_helper(Helper::ReleaseNested);
    let inner = linker.stream_helper(Helper::ReleasePrimitiveSplit);
    let suppress = call(
        "java/lang/Throwable",
        "addSuppressed",
        "(Ljava/lang/Throwable;)V",
        linker,
    )?;
    let mut code = Vec::new();
    for (view, deferred, concat) in [
        (IntSplit, DeferredIntSplit, IntConcatSplit),
        (LongSplit, DeferredLongSplit, LongConcatSplit),
        (DoubleSplit, DeferredDoubleSplit, DoubleConcatSplit),
    ] {
        let view = instance(view, linker);
        let deferred = instance(deferred, linker);
        let concat = instance(concat, linker);
        code.extend([
            W::LocalGet(0),
            W::RefTestNonNull(HeapType::Concrete(view)),
            W::If(BlockType::Empty),
        ]);
        code.extend(field(view, 0, 0));
        code.extend([
            W::RefNull(NULL_REF),
            W::I32Const(1),
            W::Call(release_nested),
            W::Return,
            W::End,
            W::LocalGet(0),
            W::RefTestNonNull(HeapType::Concrete(deferred)),
            W::If(BlockType::Empty),
        ]);
        code.extend(field(deferred, 0, RESOLVED_SPLIT));
        code.extend([
            W::Call(inner),
            W::Return,
            W::End,
            W::LocalGet(0),
            W::RefTestNonNull(HeapType::Concrete(concat)),
            W::If(BlockType::Empty),
        ]);
        for input in [concat::LEFT, concat::RIGHT] {
            let mut release = field(concat, 0, input).to_vec();
            release.push(W::Call(inner));
            pipeline::catch_close(release, 1, 2, suppress, &mut code);
        }
        code.extend([
            W::LocalGet(1),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(1),
            W::Throw(TAG),
            W::End,
            W::Return,
            W::End,
        ]);
    }
    code.push(W::End);
    let split = linker
        .classes
        .load_builtin(Builtin::Streams(PrimitiveSpliterator));
    Ok((
        Signature {
            params: vec![Value::Ref(split)],
            result: None,
        },
        Body::new([PAYLOAD; 2], code),
    ))
}

pub(super) fn resolve<R: Read + Seek>(
    deferred: Class,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let class = instance(deferred, linker);
    let split = linker.classes.load_builtin(match deferred {
        DeferredIntSplit => Builtin::Collections(collections::Class::IntSpliterator),
        DeferredDoubleSplit => Builtin::Collections(collections::Class::DoubleSpliterator),
        DeferredLongSplit => Builtin::Streams(LongSpliterator),
        DeferredReferenceSplit => Builtin::Collections(collections::Class::Spliterator),
        _ => unreachable!(),
    });
    let get = call(SUPPLIER, "get", OBJECT, linker)?;
    let mut code = vec![
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(class)),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Return,
        W::End,
    ];
    code.extend(field(class, 0, RESOLVED_SPLIT));
    code.extend([W::LocalTee(1), W::RefIsNull, W::If(BlockType::Empty)]);
    code.extend(field(class, 0, SPLIT_SUPPLIER));
    code.push(W::Call(get));
    linker.checked_cast(split, 1, &mut code);
    code.push(W::LocalSet(1));
    code.extend(write(class, 0, RESOLVED_SPLIT, W::LocalGet(1)));
    code.extend([W::End, W::LocalGet(1), W::End]);
    Ok((
        Signature {
            params: vec![Value::Ref(split)],
            result: Some(Value::Ref(split)),
        },
        Body::new([PAYLOAD], code),
    ))
}
