//! Bridges a Spliterator to the stream pipeline without eagerly consuming it.

mod buffered;
mod distinct;
mod fork;
pub(super) mod unordered;
pub(super) mod unordered_while;

use super::*;
use long_split::concat::{self, Kind};
use pipeline::{ARGUMENT, FENCE, KIND, LONG_FENCE, POSITION, Stage, any_stage};

pub(super) use fork::{prepare_split, split_pipeline};

const SOURCE: u32 = 0;
const VALUE: u32 = 1;
const READY: u32 = 2;
const SPLITERATOR: &str = "java/util/Spliterator";
const SPLIT: &str = "()Ljava/util/Spliterator;";
const SORTED: i32 = 4;
const SIZED: i32 = 0x40;
const ORDERED: i32 = 0x10;
const VIEW_STREAM: u32 = 0;
const PARALLEL: u32 = 1;
const RAW_SOURCE: u32 = 2;
const CACHE: u32 = 3;

pub(super) const FIELDS: &[ValType] = &[PAYLOAD, PAYLOAD, ValType::I32];
pub(super) const VIEW_FIELDS: &[ValType] = &[PAYLOAD, ValType::I32, ValType::I32, PAYLOAD];

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Stream,
    Supplied,
    DelegateText(Class),
    Delegate(&'static str, &'static str),
    View,
    HasNext,
    Next,
    Accept,
    Advance(bool),
    Estimate,
    Flags,
    Split,
    Comparator,
    Concat,
    ConcatAdvance(bool),
    ConcatEstimate,
    ConcatFlags,
    ConcatSplit,
    ConcatComparator,
    ConcatClose,
}

impl Method {
    pub fn emit<R: Read + Seek>(
        self,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let locals = match self {
            Self::Supplied => {
                nonnull(0, linker, code);
                code.extend([
                    W::LocalGet(0),
                    W::RefNull(NULL_REF),
                    W::StructNew(instance(DeferredReferenceSplit, linker)),
                    W::RefNull(NULL_REF),
                    W::I32Const(0),
                    W::StructNew(instance(SpliteratorCursor, linker)),
                    W::LocalSet(3),
                ]);
                pipeline::source(
                    Stage::ReferenceSpliterator,
                    W::LocalGet(3),
                    W::I32Const(0),
                    W::LocalGet(1),
                    linker,
                    code,
                );
                code.push(W::LocalTee(3));
                pipeline::set_parallel(3, W::LocalGet(2), linker, code);
                vec![PAYLOAD]
            }
            Self::DelegateText(class) => {
                use crate::wasm::bytecode::concat::{object_string, word};
                let resolve = match class {
                    DeferredIntSplit => Helper::ResolveIntSplit,
                    DeferredDoubleSplit => Helper::ResolveDoubleSplit,
                    DeferredLongSplit => Helper::ResolveLongSplit,
                    DeferredReferenceSplit => Helper::ResolveReferenceSplit,
                    _ => unreachable!(),
                };
                let prefix = format!("{}[", class.name().replace('/', "."));
                code.extend([
                    W::LocalGet(0),
                    W::Call(linker.stream_helper(resolve)),
                    W::LocalSet(1),
                    W::Call(word(&prefix, linker)),
                ]);
                object_string(1, linker, code)?;
                code.extend([
                    W::Call(word("]", linker)),
                    W::Call(linker.concatenate_strings(3)),
                ]);
                vec![PAYLOAD]
            }
            Self::Delegate(name, descriptor) => {
                code.extend([
                    W::LocalGet(0),
                    W::Call(linker.stream_helper(Helper::ResolveReferenceSplit)),
                ]);
                if !descriptor.starts_with("()") {
                    code.push(W::LocalGet(1));
                }
                code.push(W::Call(call(SPLITERATOR, name, descriptor, linker)?));
                Vec::new()
            }
            Self::Stream => {
                let cursor = instance(SpliteratorCursor, linker);
                const CURSOR: u32 = 2;
                const CHARACTERISTICS: u32 = 3;
                nonnull(0, linker, code);
                let characteristics = call(SPLITERATOR, "characteristics", "()I", linker)?;
                let comparator = call(
                    SPLITERATOR,
                    "getComparator",
                    "()Ljava/util/Comparator;",
                    linker,
                )?;
                code.extend([
                    W::LocalGet(0),
                    W::Call(characteristics),
                    W::LocalTee(CHARACTERISTICS),
                    W::I32Const(SORTED),
                    W::I32And,
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::Call(comparator),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(CHARACTERISTICS),
                    W::I32Const(!SORTED),
                    W::I32And,
                    W::LocalSet(CHARACTERISTICS),
                    W::End,
                    W::End,
                    W::LocalGet(0),
                    W::RefNull(NULL_REF),
                    W::I32Const(0),
                    W::StructNew(cursor),
                    W::LocalSet(CURSOR),
                ]);
                pipeline::source(
                    Stage::ReferenceSpliterator,
                    W::LocalGet(CURSOR),
                    W::I32Const(0),
                    W::LocalGet(CHARACTERISTICS),
                    linker,
                    code,
                );
                code.push(W::LocalTee(CURSOR));
                pipeline::set_parallel(CURSOR, W::LocalGet(1), linker, code);
                vec![PAYLOAD, ValType::I32]
            }
            Self::View => view(linker, code)?,
            Self::HasNext => {
                let cursor = instance(SpliteratorCursor, linker);
                if linker.classes.shared_builtin_state() {
                    // A transferred cursor holds the source, which may never
                    // have been allocated as a top-level object in this image.
                    // Keep the concat node and the array and collection leaves
                    // reachable where the terminal operation calls tryAdvance.
                    instance(ReferenceConcatSplit, linker);
                    for class in [
                        collections::Class::ArraySpliterator,
                        collections::Class::IteratorSpliterator,
                    ] {
                        linker.builtin_instance(Builtin::Collections(class));
                    }
                }
                let advance = call(
                    SPLITERATOR,
                    "tryAdvance",
                    "(Ljava/util/function/Consumer;)Z",
                    linker,
                )?;
                code.extend(field(cursor, 0, READY));
                code.extend([W::If(BlockType::Empty), W::I32Const(1), W::Return, W::End]);
                code.extend(field(cursor, 0, SOURCE));
                code.extend([W::LocalGet(0), W::Call(advance), W::LocalSet(1)]);
                code.extend(write(cursor, 0, READY, W::LocalGet(1)));
                code.push(W::LocalGet(1));
                vec![ValType::I32]
            }
            Self::Next => {
                let cursor = instance(SpliteratorCursor, linker);
                let has_next = call(ITER, "hasNext", "()Z", linker)?;
                code.extend([
                    W::LocalGet(0),
                    W::Call(has_next),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                ]);
                code.extend(exceptions::throw_new(
                    linker.exception(Builtin::NoSuchElementException),
                ));
                code.push(W::End);
                code.extend(field(cursor, 0, VALUE));
                code.extend(write(cursor, 0, VALUE, W::RefNull(NULL_REF)));
                code.extend(write(cursor, 0, READY, W::I32Const(0)));
                Vec::new()
            }
            Self::Accept => {
                let cursor = instance(SpliteratorCursor, linker);
                code.extend(write(cursor, 0, VALUE, W::LocalGet(1)));
                Vec::new()
            }
            Self::Advance(each) => advance(ReferenceSplit, each, linker, code)?,
            Self::Estimate | Self::Flags | Self::Comparator => {
                let view = instance(ReferenceSplit, linker);
                prepare_view(view, linker, code);
                code.extend(field(view, 0, VIEW_STREAM));
                let helper = if matches!(self, Self::Estimate) {
                    Helper::LongSplitEstimate
                } else {
                    Helper::LongSplitFlags
                };
                code.push(W::Call(linker.stream_helper(helper)));
                if matches!(self, Self::Comparator) {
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
                Vec::new()
            }
            Self::Split => split_view(ReferenceSplit, linker, code),
            Self::Concat => concat::create(Kind::Reference, linker, code)?,
            Self::ConcatAdvance(each) => concat::advance(Kind::Reference, each, linker, code)?,
            Self::ConcatEstimate => concat::estimate(Kind::Reference, linker, code)?,
            Self::ConcatFlags => {
                concat::flags(Kind::Reference, linker, code)?;
                Vec::new()
            }
            Self::ConcatSplit => concat::split(Kind::Reference, linker, code)?,
            Self::ConcatComparator => {
                concat::comparator(Kind::Reference, linker, code)?;
                Vec::new()
            }
            Self::ConcatClose => concat::close(linker, code)?,
        };
        Ok(locals)
    }
}

pub(super) fn reference_source<R: Read + Seek>(
    stream: u32,
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let cursor = instance(SpliteratorCursor, linker);
    code.extend(field(stream, local, ARGUMENT));
    code.extend([
        cast(cursor),
        W::StructGet {
            struct_type_index: cursor,
            field_index: SOURCE,
        },
    ]);
}

pub(super) fn unordered<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    return_if_unordered(Pipeline, linker, code);
    pipeline::append(Stage::Unordered, linker, code)
}

// unordered() is a no-op for an already unordered stream. Preserve the
// original wrapper so the caller can still consume that same instance.
pub(super) fn return_if_unordered<R: Read + Seek>(
    owner: Class,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    if owner == Pipeline {
        code.push(W::LocalGet(0));
    } else {
        code.extend(field(instance(owner, linker), 0, 0));
    }
    is_unordered(linker, code);
    code.extend([W::If(BlockType::Empty), W::LocalGet(0), W::Return, W::End]);
}

pub(super) fn is_unordered<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.extend([
        W::Call(linker.stream_helper(Helper::LongSplitFlags)),
        W::I32Const(ORDERED),
        W::I32And,
        W::I32Eqz,
    ]);
}

fn view<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let stream = instance(Pipeline, linker);
    code.extend([W::LocalGet(0), W::Call(linker.stream_helper(Helper::Claim))]);
    code.extend(field(stream, 0, KIND));
    code.push(W::LocalSet(1));
    any_stage(1, &[Stage::ReferenceSpliterator], code);
    reference_source(stream, 0, linker, code);
    code.extend([W::Return, W::End]);
    any_stage(1, &[Stage::Array], code);
    let array_factory = linker.call(
        0,
        &MethodRef {
            class: collections::Class::Spliterators.name().into(),
            name: "spliterator".into(),
            descriptor: "([Ljava/lang/Object;III)Ljava/util/Spliterator;".into(),
        },
        false,
    )?;
    for index in [ARGUMENT, POSITION, FENCE, LONG_FENCE] {
        code.extend(field(stream, 0, index));
    }
    code.extend([W::I32WrapI64, W::Call(array_factory), W::Return, W::End]);
    new_view(ReferenceSplit, linker, code);
    Ok(vec![ValType::I32])
}

// Capture the source shape before a blocking operation can replace its
// input with a buffer. A prefix of a wrapping spliterator is still wrapped.
pub(super) fn new_view<R: Read + Seek>(
    owner: Class,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.push(W::LocalGet(0));
    pipeline::is_parallel(linker, code);
    code.extend(field(instance(Pipeline, linker), 0, pipeline::PARENT));
    code.extend([
        W::RefIsNull,
        W::RefNull(NULL_REF),
        W::StructNew(instance(owner, linker)),
    ]);
}

pub(super) fn prepare_view<R: Read + Seek>(
    view: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend(field(view, 0, VIEW_STREAM));
    code.push(W::Call(linker.stream_helper(Helper::PrepareSplit)));
}

// Keep the original pipeline for sizing and splitting. Only traversal
// uses the lazy batch cursor. A view pointing to itself has been drained.
pub(super) fn advance<R: Read + Seek>(
    owner: Class,
    each: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let view = instance(owner, linker);
    let stream = instance(Pipeline, linker);
    let (output, consumer, signature) = match owner {
        ReferenceSplit => (Stream, CONSUMER, "(Ljava/lang/Object;)V"),
        IntSplit => (IntStream, "java/util/function/IntConsumer", "(I)V"),
        LongSplit => (LongStream, "java/util/function/LongConsumer", "(J)V"),
        DoubleSplit => (DoubleStream, "java/util/function/DoubleConsumer", "(D)V"),
        _ => unreachable!(),
    };
    nonnull(1, linker, code);
    code.extend(field(view, 0, CACHE));
    code.extend([W::LocalGet(0), W::RefEq, W::If(BlockType::Empty)]);
    if !each {
        code.push(W::I32Const(0));
    }
    code.extend([W::Return, W::End]);
    code.extend(field(view, 0, CACHE));
    code.extend([W::RefIsNull, W::If(BlockType::Empty)]);
    prepare_view(view, linker, code);
    let mut direct = Vec::new();
    let mut locals = if each {
        long::multi::DirectTerminal::ForEach.emit(output, linker, &mut direct)?
    } else {
        Vec::new()
    };
    if locals.is_empty() {
        locals.push(PAYLOAD);
    }
    let accept = call(consumer, "accept", signature, linker)?;
    if owner != ReferenceSplit {
        let remaining = 2 + locals.len() as u32;
        locals.push(ValType::I64);
        code.extend(field(view, 0, VIEW_STREAM));
        code.push(W::LocalSet(2));
        random_advance(owner, each, remaining, accept, linker, code)?;
    }
    if each {
        // A fresh forEachRemaining passes the action directly to the mapper.
        // Save the view across the optional fast path, which uses local 0.
        code.extend(write(view, 0, CACHE, W::LocalGet(0)));
        code.push(W::LocalGet(0));
        code.extend(field(view, 0, VIEW_STREAM));
        code.push(W::LocalSet(0));
        code.extend(direct);
        code.push(W::LocalSet(0));
        code.extend(field(view, 0, VIEW_STREAM));
        code.push(W::LocalSet(2));
    } else {
        code.extend(field(view, 0, VIEW_STREAM));
        code.extend([
            W::Call(linker.stream_helper(Helper::Batch(output))),
            W::LocalSet(2),
        ]);
    }
    code.extend(write(view, 0, CACHE, W::LocalGet(2)));
    code.push(W::End);
    code.extend(field(view, 0, CACHE));
    code.push(W::LocalSet(2));
    if each {
        code.extend([W::Block(BlockType::Empty), W::Loop(BlockType::Empty)]);
    }
    code.extend([
        W::LocalGet(2),
        W::Call(linker.stream_helper(Helper::Take)),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    code.extend(write(view, 0, CACHE, W::LocalGet(0)));
    if owner != ReferenceSplit {
        code.extend(field(view, 0, VIEW_STREAM));
        code.extend([
            W::RefNull(NULL_REF),
            W::I32Const(1),
            W::Call(linker.stream_helper(Helper::ReleaseNested)),
        ]);
    }
    if !each {
        code.push(W::I32Const(0));
    }
    code.extend([W::Return, W::End, W::LocalGet(1)]);
    if owner == ReferenceSplit {
        code.push(W::LocalGet(2));
        code.extend(pipeline::current(stream));
    } else {
        code.extend(field(stream, 2, pipeline::LONG_VALUE));
        match owner {
            IntSplit => code.push(W::I32WrapI64),
            DoubleSplit => code.push(W::F64ReinterpretI64),
            _ => {}
        }
    }
    code.push(W::Call(accept));
    if each {
        code.extend([W::Br(0), W::End, W::End]);
    } else {
        code.push(W::I32Const(1));
    }
    Ok(locals)
}

// A raw random spliterator commits a single draw after accept succeeds,
// but reserves the entire batch before any callback in forEachRemaining.
// Wrapped pipelines continue through the normal cursor and mapper path.
fn random_advance<R: Read + Seek>(
    owner: Class,
    each: bool,
    remaining: u32,
    accept: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    const SOURCE_STREAM: u32 = 2;
    let stream = instance(Pipeline, linker);
    code.extend(field(stream, SOURCE_STREAM, KIND));
    code.extend([
        W::I32Const(Stage::SizedGenerate as i32),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    code.extend(field(stream, SOURCE_STREAM, pipeline::REMAINING));
    code.extend([W::LocalTee(remaining), W::I64Eqz, W::If(BlockType::Empty)]);
    if !each {
        code.push(W::I32Const(0));
    }
    code.extend([W::Return, W::End]);
    if each {
        code.extend(write(
            stream,
            SOURCE_STREAM,
            pipeline::REMAINING,
            W::I64Const(0),
        ));
        code.push(W::Loop(BlockType::Empty));
    }
    code.push(W::LocalGet(1));
    code.extend(field(stream, SOURCE_STREAM, ARGUMENT));
    code.push(W::Call(call(
        "java/util/function/LongSupplier",
        "getAsLong",
        "()J",
        linker,
    )?));
    match owner {
        IntSplit => code.push(W::I32WrapI64),
        DoubleSplit => code.push(W::F64ReinterpretI64),
        _ => {}
    }
    code.extend([
        W::Call(accept),
        W::LocalGet(remaining),
        W::I64Const(1),
        W::I64Sub,
        W::LocalSet(remaining),
    ]);
    if each {
        code.extend([
            W::LocalGet(remaining),
            W::I64Eqz,
            W::I32Eqz,
            W::BrIf(0),
            W::End,
        ]);
    } else {
        code.extend(write(
            stream,
            SOURCE_STREAM,
            pipeline::REMAINING,
            W::LocalGet(remaining),
        ));
        code.push(W::I32Const(1));
    }
    code.extend([W::Return, W::End]);
    Ok(())
}

pub(super) fn split_view<R: Read + Seek>(
    owner: Class,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    let view = instance(owner, linker);
    code.extend(field(view, 0, PARALLEL));
    if linker.classes.target_release() >= 11 {
        code.extend(field(view, 0, CACHE));
        code.extend([W::RefIsNull, W::I32And]);
    }
    code.extend(field(view, 0, RAW_SOURCE));
    code.extend([W::I32Or, W::If(BlockType::Empty)]);
    prepare_view(view, linker, code);
    code.extend(field(view, 0, VIEW_STREAM));
    code.extend([
        W::Call(linker.stream_helper(Helper::SplitPipeline)),
        W::LocalTee(1),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(1),
    ]);
    code.extend(field(view, 0, PARALLEL));
    code.extend(field(view, 0, RAW_SOURCE));
    code.extend([
        W::RefNull(NULL_REF),
        W::StructNew(view),
        W::Return,
        W::End,
        W::End,
        W::RefNull(NULL_REF),
    ]);
    vec![PAYLOAD]
}

pub(super) fn exact_size<R: Read + Seek>(
    stream: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend(field(stream, 0, FENCE));
    code.extend([
        W::I32Const(SIZED),
        W::I32And,
        W::If(BlockType::Result(ValType::I64)),
    ]);
    reference_source(stream, 0, linker, code);
    code.extend([
        W::Call(call(SPLITERATOR, "getExactSizeIfKnown", "()J", linker)?),
        W::Else,
        W::I64Const(-1),
        W::End,
    ]);
    Ok(())
}
