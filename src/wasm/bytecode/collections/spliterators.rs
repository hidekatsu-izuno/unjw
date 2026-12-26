//! Reference and primitive spliterators with lazy collection binding and batched splits.

mod primitive;
mod primitive_iterator;

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::java::classfile::{PUBLIC, STATIC};
use crate::wasm::bytecode::{
    Body, Value,
    boxing::Primitive,
    documents::{field, nonnull, virtual_call},
    exceptions::{self, Builtin, PAYLOAD},
    link::{Linker, NULL_REF},
    sam,
};

use super::{Class, Class::*, HAS_NEXT, ITERATOR, NEXT, sorted_set::COMPARATOR};

const SPLIT: &str = "()Ljava/util/Spliterator;";
const ADVANCE: &str = "(Ljava/util/function/Consumer;)Z";
const EACH: &str = "(Ljava/util/function/Consumer;)V";
const ACCEPT: &str = "(Ljava/lang/Object;)V";
const SORTED: i32 = 0x4;
pub(super) const DISTINCT: i32 = 0x1;
pub(super) const ORDERED: i32 = 0x10;
pub(super) const SIZED: i32 = 0x40 | 0x4000;
const CONCURRENT: i32 = 0x1000;
pub(super) const BATCH_UNIT: i32 = 1 << 10;
pub(super) const MAX_BATCH: i32 = 1 << 25;

const SOURCE: u32 = 0;
const CURSOR: u32 = 1;
const SIZE: u32 = 2;
const FLAGS: u32 = 3;
pub(in crate::wasm::bytecode) const BATCH: u32 = 4;
pub(super) const ITERATOR_FIELDS: &[ValType] =
    &[PAYLOAD, PAYLOAD, ValType::I64, ValType::I32, ValType::I32];

const ADAPTER_SOURCE: u32 = 0;
const ADAPTER_VALUE: u32 = 1;
const ADAPTER_READY: u32 = 2;
pub(super) const ADAPTER_FIELDS: &[ValType] = &[PAYLOAD, PAYLOAD, ValType::I32];

const STORAGE: u32 = 0;
const INDEX: u32 = 1;
const FENCE: u32 = 2;
// The array form shares the characteristics field index with the iterator form.
const ESTIMATE: u32 = 4;
pub(super) const ARRAY_FIELDS: &[ValType] = &[
    PAYLOAD,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I64,
];

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    AbstractInit,
    AbstractField(u32),
    DefaultIterator,
    DefaultCollection(i32),
    DefaultSortedSet(i32),
    SortedSetComparator,
    CollectionFactory,
    IteratorFactory(Class, bool),
    ArrayFactory(Class, bool),
    PrimitiveAdvance(Class, bool),
    ErasedAdvance(Class, bool),
    ErasedSplit,
    Primitive(primitive::Method),
    EmptyFactory(Class),
    EmptyBridge,
    EmptyAdvance(bool),
    EmptySplit,
    EmptyEstimate,
    EmptyCharacteristics,
    IteratorAdapter,
    AdapterAccept,
    AdapterHasNext,
    AdapterNext,
    AdapterRemaining,
    PrimitiveAdapter(Class, primitive_iterator::Method),
    IteratorAdvance(Class, bool),
    IteratorBridge(Class, bool),
    IteratorEstimate,
    IteratorSplit(Class),
    PrimitiveEstimate,
    IteratorSplitBridge(Class),
    AbstractSplitBridge(Class),
    ArrayAdvance(bool),
    ArrayEstimate,
    ArraySplit,
    Characteristics,
    Comparator,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (AbstractSpliterator | AbstractIntSpliterator | AbstractLongSpliterator | AbstractDoubleSpliterator, "<init>", "(JI)V") => Self::AbstractInit,
        (AbstractSpliterator | AbstractIntSpliterator | AbstractLongSpliterator | AbstractDoubleSpliterator, "estimateSize", "()J") => Self::AbstractField(0),
        (AbstractSpliterator | AbstractIntSpliterator | AbstractLongSpliterator | AbstractDoubleSpliterator, "characteristics", "()I") => Self::AbstractField(1),
        (AbstractSpliterator, "trySplit", SPLIT) => Self::IteratorSplit(class),
        (AbstractIntSpliterator, "trySplit", "()Ljava/util/Spliterator$OfInt;") => Self::IteratorSplit(class),
        (AbstractLongSpliterator, "trySplit", "()Ljava/util/Spliterator$OfLong;") => Self::IteratorSplit(class),
        (AbstractDoubleSpliterator, "trySplit", "()Ljava/util/Spliterator$OfDouble;") => Self::IteratorSplit(class),
        (AbstractIntSpliterator | AbstractLongSpliterator | AbstractDoubleSpliterator, "trySplit", "()Ljava/util/Spliterator$OfPrimitive;" | SPLIT) => Self::AbstractSplitBridge(class),
        (Iterable, "spliterator", SPLIT) => Self::DefaultIterator,
        (Collection, "spliterator", SPLIT) => Self::DefaultCollection(0),
        (Set, "spliterator", SPLIT) => Self::DefaultCollection(DISTINCT),
        (ReversedLinkedSet | ReverseSortedMapKeys | ReverseSortedMapEntries | SequencedKeys | SequencedEntries, "spliterator", SPLIT) => Self::DefaultCollection(ORDERED | DISTINCT),
        (ReverseSortedMapValues | SequencedValues, "spliterator", SPLIT) => Self::DefaultCollection(ORDERED),
        (ConcurrentKeySet, "spliterator", SPLIT) => Self::DefaultCollection(CONCURRENT | DISTINCT | 0x100), // NONNULL
        (List | ReversedDeque, "spliterator", SPLIT) => Self::DefaultCollection(ORDERED),
        (SortedSet, "spliterator", SPLIT) => Self::DefaultSortedSet(SIZED),
        (ConcurrentSkipListSet, "spliterator", SPLIT) => Self::DefaultSortedSet(CONCURRENT | 0x100),
        (SortedSetSpliterator, "getComparator", COMPARATOR) => Self::SortedSetComparator,
        (Spliterators, "spliterator", "(Ljava/util/Collection;I)Ljava/util/Spliterator;") => Self::CollectionFactory,
        (Spliterators, "spliterator", "(Ljava/util/Iterator;JI)Ljava/util/Spliterator;") => Self::IteratorFactory(IteratorSpliterator,true),
        (Spliterators, "spliteratorUnknownSize", "(Ljava/util/Iterator;I)Ljava/util/Spliterator;") => Self::IteratorFactory(IteratorSpliterator,false),
        (Spliterators, "spliterator", "([Ljava/lang/Object;I)Ljava/util/Spliterator;") => Self::ArrayFactory(ArraySpliterator, false),
        (Spliterators, "spliterator", "([Ljava/lang/Object;III)Ljava/util/Spliterator;") => Self::ArrayFactory(ArraySpliterator, true),
        (Spliterators, "emptyIntSpliterator", "()Ljava/util/Spliterator$OfInt;") => Self::EmptyFactory(EmptyIntSpliterator),
        (Spliterators, "spliterator", "(Ljava/util/PrimitiveIterator$OfInt;JI)Ljava/util/Spliterator$OfInt;") => Self::IteratorFactory(IntIteratorSpliterator,true),
        (Spliterators, "spliteratorUnknownSize", "(Ljava/util/PrimitiveIterator$OfInt;I)Ljava/util/Spliterator$OfInt;") => Self::IteratorFactory(IntIteratorSpliterator,false),
        (IntIteratorSpliterator, "trySplit", "()Ljava/util/Spliterator$OfInt;") => Self::IteratorSplit(class),
        (EmptyIntSpliterator, "trySplit", "()Ljava/util/Spliterator$OfInt;") => Self::EmptySplit,
        (IntIteratorSpliterator, "tryAdvance", "(Ljava/util/function/IntConsumer;)Z") => Self::IteratorAdvance(class,false),
        (EmptyIntSpliterator, "tryAdvance", "(Ljava/util/function/IntConsumer;)Z") => Self::EmptyAdvance(false),
        (IntIteratorSpliterator, "forEachRemaining", "(Ljava/util/function/IntConsumer;)V") => Self::IteratorAdvance(class,true),
        (EmptyIntSpliterator, "forEachRemaining", "(Ljava/util/function/IntConsumer;)V") => Self::EmptyAdvance(true),
        (Spliterators, "emptyLongSpliterator", "()Ljava/util/Spliterator$OfLong;") => Self::EmptyFactory(EmptyLongSpliterator),
        (Spliterators, "spliterator", "(Ljava/util/PrimitiveIterator$OfLong;JI)Ljava/util/Spliterator$OfLong;") => Self::IteratorFactory(LongIteratorSpliterator,true),
        (Spliterators, "spliteratorUnknownSize", "(Ljava/util/PrimitiveIterator$OfLong;I)Ljava/util/Spliterator$OfLong;") => Self::IteratorFactory(LongIteratorSpliterator,false),
        (LongIteratorSpliterator, "trySplit", "()Ljava/util/Spliterator$OfLong;") => Self::IteratorSplit(class),
        (EmptyLongSpliterator, "trySplit", "()Ljava/util/Spliterator$OfLong;") => Self::EmptySplit,
        (LongIteratorSpliterator, "tryAdvance", "(Ljava/util/function/LongConsumer;)Z") => Self::IteratorAdvance(class,false),
        (EmptyLongSpliterator, "tryAdvance", "(Ljava/util/function/LongConsumer;)Z") => Self::EmptyAdvance(false),
        (LongIteratorSpliterator, "forEachRemaining", "(Ljava/util/function/LongConsumer;)V") => Self::IteratorAdvance(class,true),
        (EmptyLongSpliterator, "forEachRemaining", "(Ljava/util/function/LongConsumer;)V") => Self::EmptyAdvance(true),
        (Spliterators, "emptyDoubleSpliterator", "()Ljava/util/Spliterator$OfDouble;") => Self::EmptyFactory(EmptyDoubleSpliterator),
        (Spliterators, "spliterator", "(Ljava/util/PrimitiveIterator$OfDouble;JI)Ljava/util/Spliterator$OfDouble;") => Self::IteratorFactory(DoubleIteratorSpliterator,true),
        (Spliterators, "spliteratorUnknownSize", "(Ljava/util/PrimitiveIterator$OfDouble;I)Ljava/util/Spliterator$OfDouble;") => Self::IteratorFactory(DoubleIteratorSpliterator,false),
        (DoubleIteratorSpliterator, "trySplit", "()Ljava/util/Spliterator$OfDouble;") => Self::IteratorSplit(class),
        (EmptyDoubleSpliterator, "trySplit", "()Ljava/util/Spliterator$OfDouble;") => Self::EmptySplit,
        (DoubleIteratorSpliterator, "tryAdvance", "(Ljava/util/function/DoubleConsumer;)Z") => Self::IteratorAdvance(class,false),
        (EmptyDoubleSpliterator, "tryAdvance", "(Ljava/util/function/DoubleConsumer;)Z") => Self::EmptyAdvance(false),
        (DoubleIteratorSpliterator, "forEachRemaining", "(Ljava/util/function/DoubleConsumer;)V") => Self::IteratorAdvance(class,true),
        (EmptyDoubleSpliterator, "forEachRemaining", "(Ljava/util/function/DoubleConsumer;)V") => Self::EmptyAdvance(true),
        (EmptyIntSpliterator | EmptyLongSpliterator | EmptyDoubleSpliterator, "trySplit", "()Ljava/util/Spliterator$OfPrimitive;") => Self::EmptyBridge,
        (IntIteratorSpliterator | LongIteratorSpliterator | DoubleIteratorSpliterator, "estimateSize", "()J") => Self::PrimitiveEstimate,
        (IntIteratorSpliterator | LongIteratorSpliterator | DoubleIteratorSpliterator, "tryAdvance", "(Ljava/lang/Object;)Z") => Self::IteratorBridge(class,false),
        (IntIteratorSpliterator | LongIteratorSpliterator | DoubleIteratorSpliterator, "forEachRemaining", ACCEPT) => Self::IteratorBridge(class,true),
        (IntIteratorSpliterator | LongIteratorSpliterator | DoubleIteratorSpliterator, "trySplit", "()Ljava/util/Spliterator$OfPrimitive;" | SPLIT) => Self::IteratorSplitBridge(class),
        (Spliterators, "emptySpliterator", SPLIT) => Self::EmptyFactory(EmptyReferenceSpliterator),
        (EmptySpliterator, "tryAdvance", "(Ljava/lang/Object;)Z") => Self::EmptyAdvance(false),
        (EmptySpliterator, "forEachRemaining", ACCEPT) => Self::EmptyAdvance(true),
        (EmptyReferenceSpliterator, "tryAdvance", ADVANCE) => Self::EmptyAdvance(false),
        (EmptyReferenceSpliterator, "forEachRemaining", EACH) => Self::EmptyAdvance(true),
        (EmptySpliterator, "trySplit", SPLIT) => Self::EmptySplit,
        (EmptySpliterator, "estimateSize", "()J") => Self::EmptyEstimate,
        (EmptySpliterator, "characteristics", "()I") => Self::EmptyCharacteristics,
        (Spliterators, "iterator", "(Ljava/util/Spliterator;)Ljava/util/Iterator;") => Self::IteratorAdapter,
        (SpliteratorIterator, "accept", ACCEPT) => Self::AdapterAccept,
        (SpliteratorIterator, "hasNext", HAS_NEXT) => Self::AdapterHasNext,
        (SpliteratorIterator, "next", NEXT) => Self::AdapterNext,
        (SpliteratorIterator, "forEachRemaining", EACH) => Self::AdapterRemaining,
        (IteratorSpliterator, "tryAdvance", ADVANCE) => Self::IteratorAdvance(IteratorSpliterator,false),
        (IteratorSpliterator, "forEachRemaining", EACH) => Self::IteratorAdvance(IteratorSpliterator,true),
        (IteratorSpliterator, "estimateSize", "()J") => Self::IteratorEstimate,
        (IteratorSpliterator, "trySplit", SPLIT) => Self::IteratorSplit(IteratorSpliterator),
        (Spliterators, "spliterator", "([II)Ljava/util/Spliterator$OfInt;") => Self::ArrayFactory(IntArraySpliterator, false),
        (Spliterators, "spliterator", "([IIII)Ljava/util/Spliterator$OfInt;") => Self::ArrayFactory(IntArraySpliterator, true),
        (IntArraySpliterator, "trySplit", "()Ljava/util/Spliterator$OfInt;") => Self::ArraySplit,
        (IntArraySpliterator, "tryAdvance", "(Ljava/util/function/IntConsumer;)Z") => Self::PrimitiveAdvance(IntArraySpliterator, false),
        (IntArraySpliterator, "forEachRemaining", "(Ljava/util/function/IntConsumer;)V") => Self::PrimitiveAdvance(IntArraySpliterator, true),
        (Spliterators, "spliterator", "([JI)Ljava/util/Spliterator$OfLong;") => Self::ArrayFactory(LongArraySpliterator, false),
        (Spliterators, "spliterator", "([JIII)Ljava/util/Spliterator$OfLong;") => Self::ArrayFactory(LongArraySpliterator, true),
        (LongArraySpliterator, "trySplit", "()Ljava/util/Spliterator$OfLong;") => Self::ArraySplit,
        (LongArraySpliterator, "tryAdvance", "(Ljava/util/function/LongConsumer;)Z") => Self::PrimitiveAdvance(LongArraySpliterator, false),
        (LongArraySpliterator, "forEachRemaining", "(Ljava/util/function/LongConsumer;)V") => Self::PrimitiveAdvance(LongArraySpliterator, true),
        (Spliterators, "spliterator", "([DI)Ljava/util/Spliterator$OfDouble;") => Self::ArrayFactory(DoubleArraySpliterator, false),
        (Spliterators, "spliterator", "([DIII)Ljava/util/Spliterator$OfDouble;") => Self::ArrayFactory(DoubleArraySpliterator, true),
        (DoubleArraySpliterator, "trySplit", "()Ljava/util/Spliterator$OfDouble;") => Self::ArraySplit,
        (DoubleArraySpliterator, "tryAdvance", "(Ljava/util/function/DoubleConsumer;)Z") => Self::PrimitiveAdvance(DoubleArraySpliterator, false),
        (DoubleArraySpliterator, "forEachRemaining", "(Ljava/util/function/DoubleConsumer;)V") => Self::PrimitiveAdvance(DoubleArraySpliterator, true),
        (IntArraySpliterator | LongArraySpliterator | DoubleArraySpliterator, "trySplit", "()Ljava/util/Spliterator$OfPrimitive;" | SPLIT) => Self::ErasedSplit,
        (IntArraySpliterator | LongArraySpliterator | DoubleArraySpliterator, "tryAdvance", "(Ljava/lang/Object;)Z") => Self::ErasedAdvance(class, false),
        (IntArraySpliterator | LongArraySpliterator | DoubleArraySpliterator, "forEachRemaining", "(Ljava/lang/Object;)V") => Self::ErasedAdvance(class, true),
        (ArraySpliterator, "tryAdvance", ADVANCE) => Self::ArrayAdvance(false),
        (ArraySpliterator, "forEachRemaining", EACH) => Self::ArrayAdvance(true),
        (ArraySpliterator | IntArraySpliterator | LongArraySpliterator | DoubleArraySpliterator, "estimateSize", "()J") => Self::ArrayEstimate,
        (ArraySpliterator, "trySplit", SPLIT) => Self::ArraySplit,
        (IteratorSpliterator | IntIteratorSpliterator | LongIteratorSpliterator | DoubleIteratorSpliterator | ArraySpliterator | IntArraySpliterator | LongArraySpliterator | DoubleArraySpliterator, "characteristics", "()I") => Self::Characteristics,
        (IteratorSpliterator | IntIteratorSpliterator | LongIteratorSpliterator | DoubleIteratorSpliterator | ArraySpliterator | IntArraySpliterator | LongArraySpliterator | DoubleArraySpliterator, "getComparator", "()Ljava/util/Comparator;") => Self::Comparator,
    }

    pub(super) fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(class, name, descriptor)
            .or_else(|| primitive::Method::operation(class, name, descriptor).map(Self::Primitive))
            .or_else(|| {
                primitive_iterator::Method::operation(class, name, descriptor)
                    .map(|method| Self::PrimitiveAdapter(class, method))
            })
    }

    pub(super) fn signatures(
        class: Class,
    ) -> impl std::iter::Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(class)
            .chain(primitive::Method::operation_signatures(class))
            .chain(primitive_iterator::Method::operation_signatures(class))
    }

    pub fn access(self) -> u16 {
        if matches!(self, Self::AbstractInit) {
            return crate::java::classfile::PROTECTED;
        }
        if matches!(
            self,
            Self::ErasedAdvance(..)
                | Self::ErasedSplit
                | Self::EmptyBridge
                | Self::IteratorBridge(..)
                | Self::AbstractSplitBridge(_)
                | Self::IteratorSplitBridge(_)
        ) {
            return PUBLIC | crate::java::classfile::BRIDGE | crate::java::classfile::SYNTHETIC;
        }
        if let Self::Primitive(method) = self {
            return method.access();
        }
        if let Self::PrimitiveAdapter(_, method) = self {
            return method.access();
        }
        PUBLIC
            | if matches!(
                self,
                Self::CollectionFactory
                    | Self::IteratorFactory(..)
                    | Self::ArrayFactory(..)
                    | Self::EmptyFactory(_)
                    | Self::IteratorAdapter
            ) {
                STATIC
            } else {
                0
            }
    }

    pub fn since(self) -> u16 {
        match self {
            Self::AdapterRemaining => 17,
            Self::PrimitiveAdapter(_, method) => method.since(),
            _ => 8,
        }
    }

    pub fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let locals = match self {
            Self::PrimitiveAdapter(owner, method) => {
                return method.emit(owner, class, linker, code);
            }
            Self::AbstractInit => {
                receiver(class, &mut code);
                code.extend([W::LocalGet(1), set(class, 0)]);
                receiver(class, &mut code);
                code.extend([
                    W::LocalGet(2),
                    W::I32Const(0x4000),
                    W::I32Const(0),
                    W::LocalGet(2),
                    W::I32Const(0x40),
                    W::I32And,
                    W::Select,
                    W::I32Or,
                    set(class, 1),
                ]);
                vec![]
            }
            Self::AbstractField(slot) => {
                field(class, slot, 0, &mut code);
                vec![]
            }
            Self::DefaultIterator => {
                code.extend([
                    W::RefNull(NULL_REF),
                    W::LocalGet(0),
                    W::Call(method(Iterable, "iterator", ITERATOR, linker)?),
                    W::I64Const(i64::MAX),
                    W::I32Const(0),
                    W::I32Const(0),
                    W::StructNew(instance(IteratorSpliterator, linker)),
                ]);
                Vec::new()
            }
            Self::DefaultCollection(_) | Self::CollectionFactory => {
                let flags = if let Self::DefaultCollection(flags) = self {
                    W::I32Const(flags)
                } else {
                    nonnull(0, linker, &mut code);
                    W::LocalGet(1)
                };
                code.extend([W::LocalGet(0), W::RefNull(NULL_REF), W::I64Const(0)]);
                sized_flags(flags, &mut code);
                code.extend([
                    W::I32Const(0),
                    W::StructNew(instance(IteratorSpliterator, linker)),
                ]);
                Vec::new()
            }
            Self::DefaultSortedSet(flags) => {
                code.extend([
                    W::LocalGet(0),
                    W::RefNull(NULL_REF),
                    W::I64Const(0),
                    W::I32Const(DISTINCT | SORTED | ORDERED | flags),
                    W::I32Const(0),
                    W::StructNew(instance(SortedSetSpliterator, linker)),
                ]);
                Vec::new()
            }
            Self::SortedSetComparator => {
                field(class, SOURCE, 0, &mut code);
                code.push(W::Call(method(
                    SortedSet,
                    "comparator",
                    COMPARATOR,
                    linker,
                )?));
                Vec::new()
            }
            Self::IteratorFactory(kind, known) => {
                nonnull(0, linker, &mut code);
                code.extend([W::RefNull(NULL_REF), W::LocalGet(0)]);
                if known {
                    code.push(W::LocalGet(1));
                    sized_flags(W::LocalGet(2), &mut code);
                } else {
                    code.extend([
                        W::I64Const(i64::MAX),
                        W::LocalGet(1),
                        W::I32Const(!SIZED),
                        W::I32And,
                    ]);
                }
                code.extend([W::I32Const(0), W::StructNew(instance(kind, linker))]);
                Vec::new()
            }
            Self::EmptyFactory(kind) => {
                let empty = instance(kind, linker);
                let key = format!("{}/instance", kind.name());
                let global = linker.builtin_global(&key, Value::Ref(empty));
                code.extend(
                    super::super::resource::singleton(empty, global, []).into_instructions(),
                );
                return Ok(Body::new([], code));
            }
            Self::EmptyAdvance(all) => {
                nonnull(1, linker, &mut code);
                if !all {
                    code.push(W::I32Const(0));
                }
                Vec::new()
            }
            Self::EmptySplit | Self::EmptyBridge => {
                code.push(W::RefNull(NULL_REF));
                Vec::new()
            }
            Self::EmptyEstimate => {
                code.push(W::I64Const(0));
                Vec::new()
            }
            Self::EmptyCharacteristics => {
                code.push(W::I32Const(SIZED));
                Vec::new()
            }
            Self::IteratorAdapter => {
                nonnull(0, linker, &mut code);
                code.extend([
                    W::LocalGet(0),
                    W::RefNull(NULL_REF),
                    W::I32Const(0),
                    W::StructNew(instance(SpliteratorIterator, linker)),
                ]);
                Vec::new()
            }
            Self::AdapterAccept => {
                receiver(class, &mut code);
                code.extend([W::I32Const(1), set(class, ADAPTER_READY)]);
                receiver(class, &mut code);
                code.extend([W::LocalGet(1), set(class, ADAPTER_VALUE)]);
                Vec::new()
            }
            Self::AdapterHasNext | Self::AdapterNext => {
                let advance = method(Spliterator, "tryAdvance", ADVANCE, linker)?;
                advance_adapter(class, advance, &mut code);
                if matches!(self, Self::AdapterNext) {
                    require_adapter_value(
                        class,
                        linker.classes.target_release() >= 17,
                        linker,
                        &mut code,
                    );
                }
                Vec::new()
            }
            Self::AdapterRemaining => {
                nonnull(1, linker, &mut code);
                field(class, ADAPTER_READY, 0, &mut code);
                code.extend([W::If(BlockType::Empty), W::LocalGet(1)]);
                take_adapter_value(class, true, &mut code);
                code.extend([W::Call(consumer(linker)?), W::End]);
                field(class, ADAPTER_SOURCE, 0, &mut code);
                code.extend([
                    W::LocalGet(1),
                    W::Call(method(Spliterator, "forEachRemaining", EACH, linker)?),
                ]);
                Vec::new()
            }
            Self::Primitive(method) => return method.emit(class, linker, code),
            Self::ArrayFactory(kind, range) => {
                array_factory(kind, range, None, linker, &mut code)?;
                vec![]
            }
            Self::PrimitiveAdvance(kind, all) | Self::ErasedAdvance(kind, all) => {
                if matches!(self, Self::ErasedAdvance(..)) {
                    // The compiler-generated bridge checks the callback before
                    // the typed implementation reads or advances its cursor.
                    let (_, name) = array_type(kind).unwrap();
                    let callback = linker.classes.load(name)?;
                    code.push(W::LocalGet(1));
                    linker.checked_cast(callback, 1, &mut code);
                    code.push(W::LocalSet(1));
                }
                array_advance(class, kind, all, linker, &mut code)?
            }
            Self::IteratorEstimate => {
                bind(class, 1, linker, &mut code)?;
                field(class, SIZE, 0, &mut code);
                vec![PAYLOAD]
            }
            Self::PrimitiveEstimate => {
                field(class, SIZE, 0, &mut code);
                vec![]
            }
            Self::IteratorAdvance(kind, all) | Self::IteratorBridge(kind, all) => {
                let source = IteratorSource::new(kind);
                if matches!(self, Self::IteratorBridge(..)) {
                    let callback = linker.classes.load_builtin(Builtin::Sam(source.callback));
                    code.push(W::LocalGet(1));
                    linker.checked_cast(callback, 1, &mut code);
                    code.push(W::LocalSet(1));
                }
                nonnull(1, linker, &mut code);
                source.bind(class, 2, linker, &mut code)?;
                if all {
                    code.extend([
                        W::LocalGet(2),
                        W::LocalGet(1),
                        W::Call(virtual_call(
                            source.iterator,
                            "forEachRemaining",
                            source.each,
                            linker,
                        )?),
                    ]);
                } else {
                    code.extend([
                        W::LocalGet(2),
                        W::Call(method(Iterator, "hasNext", HAS_NEXT, linker)?),
                        W::If(BlockType::Result(ValType::I32)),
                        W::LocalGet(1),
                        W::LocalGet(2),
                        W::Call(source.next(linker)?),
                        W::Call(virtual_call(
                            Builtin::Sam(source.callback),
                            "accept",
                            source.callback.descriptor,
                            linker,
                        )?),
                        W::I32Const(1),
                        W::Else,
                        W::I32Const(0),
                        W::End,
                    ]);
                }
                vec![PAYLOAD]
            }
            Self::AbstractSplitBridge(kind) => {
                // The erased methods must dispatch to overrides in application classes.
                let descriptor = match kind {
                    AbstractIntSpliterator => "()Ljava/util/Spliterator$OfInt;",
                    AbstractLongSpliterator => "()Ljava/util/Spliterator$OfLong;",
                    AbstractDoubleSpliterator => "()Ljava/util/Spliterator$OfDouble;",
                    _ => unreachable!(),
                };
                code.extend([
                    W::LocalGet(0),
                    W::Call(method(kind, "trySplit", descriptor, linker)?),
                ]);
                vec![]
            }
            Self::IteratorSplit(kind) | Self::IteratorSplitBridge(kind) => {
                iterator_split(class, kind, linker, &mut code)?
            }
            Self::ArrayEstimate => {
                field(class, ESTIMATE, 0, &mut code);
                code.extend([
                    W::LocalTee(1),
                    W::I64Const(-1),
                    W::I64Eq,
                    W::If(BlockType::Result(ValType::I64)),
                ]);
                field(class, FENCE, 0, &mut code);
                field(class, INDEX, 0, &mut code);
                code.extend([W::I32Sub, W::I64ExtendI32U, W::Else, W::LocalGet(1), W::End]);
                vec![ValType::I64]
            }
            Self::ArrayAdvance(all) => {
                array_advance(class, ArraySpliterator, all, linker, &mut code)?
            }
            Self::ArraySplit | Self::ErasedSplit => array_split(class, &mut code),
            Self::Characteristics => {
                field(class, FLAGS, 0, &mut code);
                Vec::new()
            }
            Self::Comparator => {
                field(class, FLAGS, 0, &mut code);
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
                Vec::new()
            }
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

fn take_adapter_value(class: u32, clear: bool, code: &mut Vec<W<'static>>) {
    receiver(class, code);
    code.extend([W::I32Const(0), set(class, ADAPTER_READY)]);
    field(class, ADAPTER_VALUE, 0, code);
    if clear {
        receiver(class, code);
        code.extend([W::RefNull(NULL_REF), set(class, ADAPTER_VALUE)]);
    }
}

fn advance_adapter(class: u32, advance: u32, code: &mut Vec<W<'static>>) {
    field(class, ADAPTER_READY, 0, code);
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    field(class, ADAPTER_SOURCE, 0, code);
    code.extend([W::LocalGet(0), W::Call(advance), W::Drop, W::End]);
    field(class, ADAPTER_READY, 0, code);
}

fn require_adapter_value<R: Read + Seek>(
    class: u32,
    clear: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::NoSuchElementException),
    ));
    code.push(W::End);
    take_adapter_value(class, clear, code);
}

fn sized_flags(flags: W<'static>, code: &mut Vec<W<'static>>) {
    code.extend([
        flags.clone(),
        W::I32Const(CONCURRENT),
        W::I32And,
        W::I32Eqz,
        W::If(BlockType::Result(ValType::I32)),
        flags.clone(),
        W::I32Const(SIZED),
        W::I32Or,
        W::Else,
        flags,
        W::End,
    ]);
}

fn bind<R: Read + Seek>(
    class: u32,
    cursor: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    field(class, CURSOR, 0, code);
    code.extend([W::LocalTee(cursor), W::RefIsNull, W::If(BlockType::Empty)]);
    receiver(class, code);
    field(class, SOURCE, 0, code);
    code.extend([
        W::Call(method(Collection, "iterator", ITERATOR, linker)?),
        W::LocalTee(cursor),
        set(class, CURSOR),
    ]);
    receiver(class, code);
    field(class, SOURCE, 0, code);
    code.extend([
        W::Call(method(Collection, "size", "()I", linker)?),
        W::I64ExtendI32S,
        set(class, SIZE),
        W::End,
    ]);
    Ok(())
}

struct IteratorSource {
    iterator: Builtin,
    callback: sam::Sam,
    next_name: &'static str,
    next_sig: &'static str,
    each: &'static str,
    array: Class,
}

impl IteratorSource {
    fn new(class: Class) -> Self {
        use crate::wasm::bytecode::streams;
        match class {
            AbstractSpliterator | IteratorSpliterator => Self {
                iterator: Builtin::Collections(Iterator),
                callback: sam::CONSUMER,
                next_name: "next",
                next_sig: NEXT,
                each: EACH,
                array: ArraySpliterator,
            },
            AbstractIntSpliterator | IntIteratorSpliterator => Self {
                iterator: Builtin::Streams(streams::Class::IntIterator),
                callback: sam::INT_CONSUMER,
                next_name: "nextInt",
                next_sig: "()I",
                each: "(Ljava/util/function/IntConsumer;)V",
                array: IntArraySpliterator,
            },
            AbstractLongSpliterator | LongIteratorSpliterator => Self {
                iterator: Builtin::Streams(streams::Class::LongIterator),
                callback: sam::LONG_CONSUMER,
                next_name: "nextLong",
                next_sig: "()J",
                each: "(Ljava/util/function/LongConsumer;)V",
                array: LongArraySpliterator,
            },
            AbstractDoubleSpliterator | DoubleIteratorSpliterator => Self {
                iterator: Builtin::Streams(streams::Class::DoubleIterator),
                callback: sam::DOUBLE_CONSUMER,
                next_name: "nextDouble",
                next_sig: "()D",
                each: "(Ljava/util/function/DoubleConsumer;)V",
                array: DoubleArraySpliterator,
            },
            _ => unreachable!(),
        }
    }

    fn next<R: Read + Seek>(&self, linker: &mut Linker<R>) -> Result<u32> {
        virtual_call(self.iterator, self.next_name, self.next_sig, linker)
    }

    fn bind<R: Read + Seek>(
        &self,
        class: u32,
        cursor: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<()> {
        if self.array == ArraySpliterator {
            return bind(class, cursor, linker, code);
        }
        // Only collection-backed reference sources can be lazily bound.
        field(class, CURSOR, 0, code);
        code.push(W::LocalSet(cursor));
        Ok(())
    }
}

fn iterator_split<R: Read + Seek>(
    class: u32,
    kind: Class,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const ITER: u32 = 1;
    const REMAINING: u32 = 2;
    const LIMIT: u32 = 3;
    const ARRAY: u32 = 4;
    const COUNT: u32 = 5;
    const SIZE_HINT: u32 = 6;
    let source = IteratorSource::new(kind);
    // The single-element adapters invoke the subclass's tryAdvance and
    // retain the result in its original JVM type, including null references.
    let adapter = match kind {
        AbstractSpliterator => Some((SpliteratorIterator, W::RefNull(NULL_REF))),
        AbstractIntSpliterator => Some((IntSpliteratorIterator, W::I32Const(0))),
        AbstractLongSpliterator => Some((LongSpliteratorIterator, W::I64Const(0))),
        AbstractDoubleSpliterator => Some((DoubleSpliteratorIterator, W::F64Const(0.0.into()))),
        _ => None,
    };
    let (size, flags, batch) = if let Some((adapter, zero)) = adapter {
        code.extend([
            W::LocalGet(0),
            zero,
            W::I32Const(0),
            W::StructNew(instance(adapter, linker)),
            W::LocalSet(ITER),
        ]);
        (0, 1, 2)
    } else {
        source.bind(class, ITER, linker, code)?;
        (SIZE, FLAGS, BATCH)
    };
    let target = source.array;
    let has_next = method(Iterator, "hasNext", HAS_NEXT, linker)?;
    let next = source.next(linker)?;
    let storage = storage_type(target, linker)?;
    let array = if target == ArraySpliterator {
        linker.classes.load("[Ljava/lang/Object;")?
    } else {
        storage
    };
    field(class, size, 0, code);
    code.extend([
        W::LocalTee(REMAINING),
        W::I64Const(1),
        W::I64LeS,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
        W::LocalGet(ITER),
        W::Call(has_next),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
    ]);
    field(class, batch, 0, code);
    code.extend([
        W::I32Const(BATCH_UNIT),
        W::I32Add,
        W::LocalTee(LIMIT),
        W::I32Const(MAX_BATCH),
        W::LocalGet(LIMIT),
        W::I32Const(MAX_BATCH),
        W::I32LtU,
        W::Select,
        W::LocalTee(LIMIT),
        W::LocalGet(REMAINING),
        W::I32WrapI64,
        W::LocalGet(LIMIT),
        W::I64ExtendI32U,
        W::LocalGet(REMAINING),
        W::I64LtU,
        W::Select,
        W::LocalTee(LIMIT),
        W::ArrayNewDefault(array),
        W::LocalSet(ARRAY),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(ARRAY),
        W::RefCastNonNull(HeapType::Concrete(storage)),
        W::LocalGet(COUNT),
        W::LocalGet(ITER),
        W::Call(next),
        W::ArraySet(storage),
        W::LocalGet(COUNT),
        W::I32Const(1),
        W::I32Add,
        W::LocalTee(COUNT),
        W::LocalGet(LIMIT),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(ITER),
        W::Call(has_next),
        W::BrIf(0),
        W::End,
        W::End,
    ]);
    receiver(class, code);
    code.extend([
        W::LocalGet(COUNT),
        set(class, batch),
        W::I64Const(-1),
        W::LocalSet(SIZE_HINT),
        W::LocalGet(REMAINING),
        W::I64Const(i64::MAX),
        W::I64Ne,
        W::If(BlockType::Empty),
    ]);
    receiver(class, code);
    code.extend([
        W::LocalGet(REMAINING),
        W::LocalGet(COUNT),
        W::I64ExtendI32U,
        W::I64Sub,
        set(class, size),
    ]);
    if linker.classes.target_release() >= 21 {
        code.extend([W::Else, W::I64Const(i64::MAX / 2), W::LocalSet(SIZE_HINT)]);
    }
    code.extend([
        W::End,
        W::LocalGet(ARRAY),
        W::I32Const(0),
        W::LocalGet(COUNT),
    ]);
    field(class, flags, 0, code);
    code.extend([
        W::LocalSet(LIMIT),
        W::LocalGet(SIZE_HINT),
        W::I64Const(-1),
        W::I64Eq,
        W::If(BlockType::Result(ValType::I32)),
        W::LocalGet(LIMIT),
        W::I32Const(SIZED),
        W::I32Or,
        W::Else,
        W::LocalGet(LIMIT),
        W::I32Const(!SIZED),
        W::I32And,
        W::End,
        W::LocalGet(SIZE_HINT),
        W::StructNew(instance(target, linker)),
    ]);
    Ok(vec![
        PAYLOAD,
        ValType::I64,
        ValType::I32,
        PAYLOAD,
        ValType::I32,
        ValType::I64,
    ])
}

fn array_type(kind: Class) -> Option<(Primitive, &'static str)> {
    match kind {
        ArraySpliterator => None,
        IntArraySpliterator => Some((Primitive::Int, "java/util/function/IntConsumer")),
        LongArraySpliterator => Some((Primitive::Long, "java/util/function/LongConsumer")),
        DoubleArraySpliterator => Some((Primitive::Double, "java/util/function/DoubleConsumer")),
        _ => unreachable!(),
    }
}

fn storage_type<R: Read + Seek>(kind: Class, linker: &mut Linker<R>) -> Result<u32> {
    match array_type(kind) {
        None => reference_storage(linker),
        Some((primitive, _)) => linker.classes.load(&format!("[{}", primitive.descriptor())),
    }
}

pub(in crate::wasm::bytecode) fn array_factory<R: Read + Seek>(
    kind: Class,
    range: bool,
    flags: Option<i32>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    nonnull(0, linker, code);
    let heap = storage_type(kind, linker)?;
    let length = [
        W::LocalGet(0),
        W::RefCastNonNull(HeapType::Concrete(heap)),
        W::ArrayLen,
    ];
    if range {
        code.extend([W::LocalGet(1), W::LocalGet(2), W::I32GtU]);
        code.extend(length.clone());
        code.extend([W::LocalGet(2), W::I32LtU, W::I32Or, W::If(BlockType::Empty)]);
        code.extend(exceptions::throw_new(
            linker.exception(Builtin::ArrayIndexOutOfBoundsException),
        ));
        code.push(W::End);
    }
    code.push(W::LocalGet(0));
    if range {
        code.extend([W::LocalGet(1), W::LocalGet(2)]);
    } else {
        code.push(W::I32Const(0));
        code.extend(length);
    }
    code.extend([
        flags
            .map(W::I32Const)
            .unwrap_or(W::LocalGet(if range { 3 } else { 1 })),
        W::I32Const(SIZED),
        W::I32Or,
        W::I64Const(-1),
        W::StructNew(instance(kind, linker)),
    ]);
    Ok(())
}

fn array_split(class: u32, code: &mut Vec<W<'static>>) -> Vec<ValType> {
    const LO: u32 = 1;
    const MID: u32 = 2;
    const PREFIX_SIZE: u32 = 3;
    field(class, INDEX, 0, code);
    code.push(W::LocalTee(LO));
    field(class, FENCE, 0, code);
    code.extend([
        W::I32Add,
        W::I32Const(1),
        W::I32ShrU,
        W::LocalTee(MID),
        W::LocalGet(LO),
        W::I32LeU,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
    ]);
    receiver(class, code);
    code.extend([W::LocalGet(MID), set(class, INDEX)]);
    field(class, ESTIMATE, 0, code);
    code.extend([
        W::LocalTee(PREFIX_SIZE),
        W::I64Const(-1),
        W::I64Ne,
        W::If(BlockType::Empty),
    ]);
    receiver(class, code);
    field(class, ESTIMATE, 0, code);
    code.extend([
        W::LocalGet(PREFIX_SIZE),
        W::I64Const(1),
        W::I64ShrU,
        W::LocalTee(PREFIX_SIZE),
        W::I64Sub,
        set(class, ESTIMATE),
        W::End,
    ]);
    field(class, STORAGE, 0, code);
    code.extend([W::LocalGet(LO), W::LocalGet(MID)]);
    field(class, FLAGS, 0, code);
    code.extend([W::LocalGet(PREFIX_SIZE), W::StructNew(class)]);
    vec![ValType::I32, ValType::I32, ValType::I64]
}

fn array_advance<R: Read + Seek>(
    class: u32,
    kind: Class,
    all: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const POSITION: u32 = 2;
    const LIMIT: u32 = 3;
    let storage = storage_type(kind, linker)?;
    let accept = if let Some((_, name)) = array_type(kind) {
        let callback = sam::Sam::by_name(name).unwrap();
        virtual_call(
            Builtin::Sam(callback),
            callback.method,
            callback.descriptor,
            linker,
        )?
    } else {
        consumer(linker)?
    };
    nonnull(1, linker, code);
    field(class, INDEX, 0, code);
    code.push(W::LocalTee(POSITION));
    field(class, FENCE, 0, code);
    code.extend([W::LocalTee(LIMIT), W::I32GeU, W::If(BlockType::Empty)]);
    if !all {
        code.push(W::I32Const(0));
    }
    code.extend([W::Return, W::End]);
    receiver(class, code);
    if all {
        code.push(W::LocalGet(LIMIT));
    } else {
        code.extend([W::LocalGet(POSITION), W::I32Const(1), W::I32Add]);
    }
    code.push(set(class, INDEX));
    if all {
        code.push(W::Loop(BlockType::Empty));
    }
    code.push(W::LocalGet(1));
    field(class, STORAGE, 0, code);
    code.extend([
        W::RefCastNonNull(HeapType::Concrete(storage)),
        W::LocalGet(POSITION),
        W::ArrayGet(storage),
    ]);
    code.push(W::Call(accept));
    if all {
        code.extend([
            W::LocalGet(POSITION),
            W::I32Const(1),
            W::I32Add,
            W::LocalTee(POSITION),
            W::LocalGet(LIMIT),
            W::I32LtU,
            W::BrIf(0),
            W::End,
        ]);
    } else {
        code.push(W::I32Const(1));
    }
    Ok(vec![ValType::I32, ValType::I32])
}

fn reference_storage<R: Read + Seek>(linker: &mut Linker<R>) -> Result<u32> {
    linker.classes.load("[Ljava/lang/Object;")?;
    Ok(linker.classes.reference_array().unwrap())
}

fn consumer<R: Read + Seek>(linker: &mut Linker<R>) -> Result<u32> {
    virtual_call(Builtin::Sam(sam::CONSUMER), "accept", ACCEPT, linker)
}

fn receiver(class: u32, code: &mut Vec<W<'static>>) {
    code.extend([W::LocalGet(0), W::RefCastNonNull(HeapType::Concrete(class))]);
}

fn set(class: u32, field_index: u32) -> W<'static> {
    W::StructSet {
        struct_type_index: class,
        field_index,
    }
}

fn instance<R: Read + Seek>(class: Class, linker: &mut Linker<R>) -> u32 {
    linker.builtin_instance(Builtin::Collections(class))
}

fn method<R: Read + Seek>(
    class: Class,
    name: &str,
    sig: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    virtual_call(Builtin::Collections(class), name, sig, linker)
}
