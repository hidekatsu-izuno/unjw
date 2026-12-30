//! Reference streams and collectors backed by WasmGC and Java callbacks.

mod collector;
mod double;
mod double_statistics;
mod gatherer;
mod int;
mod int_sources;
mod long;
mod long_split;
mod long_statistics;
mod optional;
mod pipeline;
mod primitive_iterator;
mod sort;
mod spliterator;
mod string_lines;
mod terminals;

use std::io::{Read, Seek};

use anyhow::{Context, Result};
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::java::classfile::{ABSTRACT, FINAL, INTERFACE, MethodRef, PUBLIC, STATIC, VARARGS};

use super::{
    Body, arrays,
    boxing::Primitive,
    collections,
    documents::nonnull,
    exceptions::{self, Builtin, PAYLOAD},
    link::{Linker, NULL_REF},
};

pub(super) use collector::{CHARACTERISTICS, function_chain};
pub(super) use int_sources::int_source;
pub(super) use int::{sequence_stream, string_stream};
pub(super) use pipeline::{Helper, collection_stream, iterator_stream};
pub(super) use string_lines::string_lines;

pub(super) const SUPPLIED_STREAM: &str =
    "(Ljava/util/function/Supplier;IZ)Ljava/util/stream/Stream;";
const STREAM: &str = "()Ljava/util/stream/Stream;";
const BASE: &str = "()Ljava/util/stream/BaseStream;";
const ITERATOR: &str = "()Ljava/util/Iterator;";
const OPTIONAL: &str = "()Ljava/util/Optional;";
const OBJECT: &str = "()Ljava/lang/Object;";
const ARRAY: &str = "()[Ljava/lang/Object;";
const PREDICATE: &str = "java/util/function/Predicate";
const FUNCTION: &str = "java/util/function/Function";
const CONSUMER: &str = "java/util/function/Consumer";
const SUPPLIER: &str = "java/util/function/Supplier";
const BI_CONSUMER: &str = "java/util/function/BiConsumer";
const BI_FUNCTION: &str = "java/util/function/BiFunction";
const COLLECTION: &str = "java/util/Collection";
const ITER: &str = "java/util/Iterator";

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(in crate::wasm::bytecode) enum Class {
    GatherConcurrent,
    GatherQueue,
    GatherWork,
    GatherCleanup,
    BitSource,
    CharSource,
    BitIndices,
    BufferChars,
    GatherComposite,
    GatherPlan,
    GatherPair,
    GatherBridge,
    GatherStep,
    GatherGreedyStep,
    Gatherers,
    GatherFold,
    GatherScan,
    GatherFixed,
    GatherSliding,
    GatherState,
    Gatherer,
    Integrator,
    Greedy,
    Downstream,
    GathererImpl,
    GatherDefault,
    GatherStateless,
    GatherSink,
    GatherNode,
    Base,
    Stream,
    LongStream,
    IntStream,
    DoubleStream,
    IntPipeline,
    DoublePipeline,
    LongPipeline,
    ReferenceBuilder,
    ReferenceBuilderImpl,
    IntBuilder,
    IntBuilderImpl,
    DoubleBuilder,
    DoubleBuilderImpl,
    LongBuilder,
    LongBuilderImpl,
    IntMapMultiConsumer,
    DoubleMapMultiConsumer,
    ReferenceMultiMapper,
    ReferenceToIntMultiMapper,
    ReferenceToLongMultiMapper,
    ReferenceToDoubleMultiMapper,
    IntMultiMapper,
    DoubleMultiMapper,
    LongMapMultiConsumer,
    LongOutputBuffer,
    DateMapper,
    LongMultiFlatMapper,
    ReferenceMultiTerminal,
    IntMultiTerminal,
    DoubleMultiTerminal,
    LongMultiTerminal,
    PrimitiveIterator,
    LongIterator,
    DoubleIterator,
    DoubleCursor,
    IntIterator,
    IntCursor,
    LongCursor,
    PrimitiveSpliterator,
    LongSpliterator,
    IntSplit,
    DoubleSplit,
    LongSplit,
    LongConcatSplit,
    DoubleConcatSplit,
    IntConcatSplit,
    DeferredReferenceSplit,
    DeferredLongSplit,
    DeferredDoubleSplit,
    DeferredIntSplit,
    LongSplitCapture,
    DoubleSplitCapture,
    IntSplitCapture,
    LongBoxedConsumer,
    LongInputClose,
    OptionalInt,
    OptionalLong,
    OptionalDouble,
    IntSummaryStatistics,
    LongSummaryStatistics,
    DoubleSummaryStatistics,
    StreamSupport,
    Arrays,
    Pipeline,
    State,
    Cursor,
    SpliteratorCursor,
    ReferenceSplit,
    StringLinesSplit,
    ReferenceConcatSplit,
    ReferenceConcatClose,
    CloseHandler,
    Collector,
    CollectorImpl,
    Collectors,
    Characteristics,
    CollectionSupplier,
    CollectionAccumulator,
    CollectionCombiner,
    IdentityFinisher,
    ChainedFunction,
    JsonCollectors,
    JsonArraySupplier,
    JsonObjectSupplier,
    JsonArrayAccumulator,
    JsonEntryAccumulator,
    JsonMappedAccumulator,
    JsonGroupAccumulator,
    JsonGroupEntry,
    JsonArrayCombiner,
    JsonObjectCombiner,
    JsonGroupCombiner,
    JsonArrayFinish,
    JsonObjectFinish,
    JsonGroupFinish,
    NumericSupplier,
    FloatingSupplier,
    ReductionSupplier,
    TeeSupplier,
    PartitionSupplier,
    IntStatsSupplier,
    LongStatsSupplier,
    DoubleStatsSupplier,
    ReductionState,
    TeeState,
    NumericAccumulator,
    FloatingAccumulator,
    ReductionAccumulator,
    TeeAccumulator,
    PartitionAccumulator,
    IntStatsAccumulator,
    LongStatsAccumulator,
    DoubleStatsAccumulator,
    NumericCombiner,
    FloatingCombiner,
    ReductionCombiner,
    TeeCombiner,
    PartitionCombiner,
    IntStatsCombiner,
    LongStatsCombiner,
    DoubleStatsCombiner,
    NumericFinisher,
    FloatingFinisher,
    ReductionFinisher,
    TeeFinisher,
    PartitionFinisher,
    ListCopyFinisher,
    SetCopyFinisher,
    MapCopyFinisher,
    JoinSupplier,
    JoinAccumulator,
    JoinCombiner,
    JoinFinisher,
    GroupMapSupplier,
    GroupResultSupplier,
    GroupState,
    ConcurrentMapSupplier,
    GroupContainerFactory,
    GroupAccumulator,
    ConcurrentGroupAccumulator,
    GroupCombiner,
    GroupFinisher,
    GroupValueFinisher,
    AdaptedAccumulator,
    FlatAccumulator,
    FlatConsumer,
    UniqueMapAccumulator,
    MergingMapAccumulator,
    UniqueMapCombiner,
    DuplicateMapValueMerger,
}

impl Class {
    pub const ALL: &[Self] = &[
        Self::GatherConcurrent,
        Self::GatherQueue,
        Self::GatherWork,
        Self::GatherCleanup,
        Self::BitSource,
        Self::CharSource,
        Self::BitIndices,
        Self::BufferChars,
        Self::GatherComposite,
        Self::GatherPlan,
        Self::GatherPair,
        Self::GatherBridge,
        Self::GatherStep,
        Self::GatherGreedyStep,
        Self::Gatherers,
        Self::GatherFold,
        Self::GatherScan,
        Self::GatherFixed,
        Self::GatherSliding,
        Self::GatherState,
        Self::Gatherer,
        Self::Integrator,
        Self::Greedy,
        Self::Downstream,
        Self::GathererImpl,
        Self::GatherDefault,
        Self::GatherStateless,
        Self::GatherSink,
        Self::GatherNode,
        Self::Base,
        Self::Stream,
        Self::LongStream,
        Self::IntStream,
        Self::DoubleStream,
        Self::IntPipeline,
        Self::DoublePipeline,
        Self::LongPipeline,
        Self::ReferenceBuilder,
        Self::ReferenceBuilderImpl,
        Self::IntBuilder,
        Self::IntBuilderImpl,
        Self::DoubleBuilder,
        Self::DoubleBuilderImpl,
        Self::LongBuilder,
        Self::LongBuilderImpl,
        Self::IntMapMultiConsumer,
        Self::DoubleMapMultiConsumer,
        Self::ReferenceMultiMapper,
        Self::ReferenceToIntMultiMapper,
        Self::ReferenceToLongMultiMapper,
        Self::ReferenceToDoubleMultiMapper,
        Self::IntMultiMapper,
        Self::DoubleMultiMapper,
        Self::LongMapMultiConsumer,
        Self::LongOutputBuffer,
        Self::DateMapper,
        Self::LongMultiFlatMapper,
        Self::ReferenceMultiTerminal,
        Self::IntMultiTerminal,
        Self::DoubleMultiTerminal,
        Self::LongMultiTerminal,
        Self::PrimitiveIterator,
        Self::LongIterator,
        Self::DoubleIterator,
        Self::DoubleCursor,
        Self::IntIterator,
        Self::IntCursor,
        Self::LongCursor,
        Self::PrimitiveSpliterator,
        Self::LongSpliterator,
        Self::IntSplit,
        Self::DoubleSplit,
        Self::LongSplit,
        Self::LongConcatSplit,
        Self::DoubleConcatSplit,
        Self::IntConcatSplit,
        Self::DeferredReferenceSplit,
        Self::DeferredLongSplit,
        Self::DeferredDoubleSplit,
        Self::DeferredIntSplit,
        Self::LongSplitCapture,
        Self::DoubleSplitCapture,
        Self::IntSplitCapture,
        Self::LongBoxedConsumer,
        Self::LongInputClose,
        Self::OptionalInt,
        Self::OptionalLong,
        Self::OptionalDouble,
        Self::IntSummaryStatistics,
        Self::LongSummaryStatistics,
        Self::DoubleSummaryStatistics,
        Self::StreamSupport,
        Self::Arrays,
        Self::Pipeline,
        Self::State,
        Self::Cursor,
        Self::SpliteratorCursor,
        Self::ReferenceSplit,
        Self::StringLinesSplit,
        Self::ReferenceConcatSplit,
        Self::ReferenceConcatClose,
        Self::CloseHandler,
        Self::Collector,
        Self::CollectorImpl,
        Self::Collectors,
        Self::Characteristics,
        Self::CollectionSupplier,
        Self::CollectionAccumulator,
        Self::CollectionCombiner,
        Self::IdentityFinisher,
        Self::ChainedFunction,
        Self::JsonCollectors,
        Self::JsonArraySupplier,
        Self::JsonObjectSupplier,
        Self::JsonArrayAccumulator,
        Self::JsonEntryAccumulator,
        Self::JsonMappedAccumulator,
        Self::JsonGroupAccumulator,
        Self::JsonGroupEntry,
        Self::JsonArrayCombiner,
        Self::JsonObjectCombiner,
        Self::JsonGroupCombiner,
        Self::JsonArrayFinish,
        Self::JsonObjectFinish,
        Self::JsonGroupFinish,
        Self::NumericSupplier,
        Self::FloatingSupplier,
        Self::ReductionSupplier,
        Self::TeeSupplier,
        Self::PartitionSupplier,
        Self::IntStatsSupplier,
        Self::LongStatsSupplier,
        Self::DoubleStatsSupplier,
        Self::ReductionState,
        Self::TeeState,
        Self::NumericAccumulator,
        Self::FloatingAccumulator,
        Self::ReductionAccumulator,
        Self::TeeAccumulator,
        Self::PartitionAccumulator,
        Self::IntStatsAccumulator,
        Self::LongStatsAccumulator,
        Self::DoubleStatsAccumulator,
        Self::NumericCombiner,
        Self::FloatingCombiner,
        Self::ReductionCombiner,
        Self::TeeCombiner,
        Self::PartitionCombiner,
        Self::IntStatsCombiner,
        Self::LongStatsCombiner,
        Self::DoubleStatsCombiner,
        Self::NumericFinisher,
        Self::FloatingFinisher,
        Self::ReductionFinisher,
        Self::TeeFinisher,
        Self::PartitionFinisher,
        Self::ListCopyFinisher,
        Self::SetCopyFinisher,
        Self::MapCopyFinisher,
        Self::JoinSupplier,
        Self::JoinAccumulator,
        Self::JoinCombiner,
        Self::JoinFinisher,
        Self::GroupMapSupplier,
        Self::GroupResultSupplier,
        Self::GroupState,
        Self::ConcurrentMapSupplier,
        Self::GroupContainerFactory,
        Self::GroupAccumulator,
        Self::ConcurrentGroupAccumulator,
        Self::GroupCombiner,
        Self::GroupFinisher,
        Self::GroupValueFinisher,
        Self::AdaptedAccumulator,
        Self::FlatAccumulator,
        Self::FlatConsumer,
        Self::UniqueMapAccumulator,
        Self::MergingMapAccumulator,
        Self::UniqueMapCombiner,
        Self::DuplicateMapValueMerger,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::GatherConcurrent => "unjw/internal/GatherConcurrent",
            Self::GatherQueue => "unjw/internal/GatherQueue",
            Self::GatherWork => "unjw/internal/GatherWork",
            Self::GatherCleanup => "unjw/internal/GatherCleanup",
            Self::BitSource => "unjw/internal/BitSource",
            Self::CharSource => "unjw/internal/CharSource",
            Self::BitIndices => "unjw/internal/BitIndices",
            Self::BufferChars => "unjw/internal/BufferChars",
            Self::GatherComposite => "unjw/internal/GatherComposite",
            Self::GatherPlan => "unjw/internal/GatherPlan",
            Self::GatherPair => "unjw/internal/GatherPair",
            Self::GatherBridge => "unjw/internal/GatherBridge",
            Self::GatherStep => "unjw/internal/GatherStep",
            Self::GatherGreedyStep => "unjw/internal/GatherGreedyStep",
            Self::Gatherers => "java/util/stream/Gatherers",
            Self::GatherFold => "unjw/internal/GatherFold",
            Self::GatherScan => "unjw/internal/GatherScan",
            Self::GatherFixed => "unjw/internal/GatherFixed",
            Self::GatherSliding => "unjw/internal/GatherSliding",
            Self::GatherState => "unjw/internal/GatherState",
            Self::Gatherer => "java/util/stream/Gatherer",
            Self::Integrator => "java/util/stream/Gatherer$Integrator",
            Self::Greedy => "java/util/stream/Gatherer$Integrator$Greedy",
            Self::Downstream => "java/util/stream/Gatherer$Downstream",
            Self::GathererImpl => "unjw/internal/GathererImpl",
            Self::GatherDefault => "unjw/internal/GatherDefault",
            Self::GatherStateless => "unjw/internal/GatherStateless",
            Self::GatherSink => "unjw/internal/GatherSink",
            Self::GatherNode => "unjw/internal/GatherNode",
            Self::Base => "java/util/stream/BaseStream",
            Self::Stream => "java/util/stream/Stream",
            Self::LongStream => "java/util/stream/LongStream",
            Self::IntStream => "java/util/stream/IntStream",
            Self::DoubleStream => "java/util/stream/DoubleStream",
            Self::IntPipeline => "unjw/internal/IntStream",
            Self::DoublePipeline => "unjw/internal/DoubleStream",
            Self::LongPipeline => "unjw/internal/LongStream",
            Self::ReferenceBuilder => "java/util/stream/Stream$Builder",
            Self::ReferenceBuilderImpl => "unjw/internal/StreamBuilder",
            Self::IntBuilder => "java/util/stream/IntStream$Builder",
            Self::IntBuilderImpl => "unjw/internal/IntStreamBuilder",
            Self::DoubleBuilder => "java/util/stream/DoubleStream$Builder",
            Self::DoubleBuilderImpl => "unjw/internal/DoubleStreamBuilder",
            Self::LongBuilder => "java/util/stream/LongStream$Builder",
            Self::LongBuilderImpl => "unjw/internal/LongStreamBuilder",
            Self::IntMapMultiConsumer => "java/util/stream/IntStream$IntMapMultiConsumer",
            Self::DoubleMapMultiConsumer => "java/util/stream/DoubleStream$DoubleMapMultiConsumer",
            Self::ReferenceMultiMapper => "unjw/internal/ReferenceMultiMapper",
            Self::ReferenceToIntMultiMapper => "unjw/internal/ReferenceToIntMultiMapper",
            Self::ReferenceToLongMultiMapper => "unjw/internal/ReferenceToLongMultiMapper",
            Self::ReferenceToDoubleMultiMapper => "unjw/internal/ReferenceToDoubleMultiMapper",
            Self::IntMultiMapper => "unjw/internal/IntMultiMapper",
            Self::DoubleMultiMapper => "unjw/internal/DoubleMultiMapper",
            Self::LongMapMultiConsumer => "java/util/stream/LongStream$LongMapMultiConsumer",
            Self::LongOutputBuffer => "unjw/internal/LongStreamOutputBuffer",
            Self::DateMapper => "unjw/internal/DateMapper",
            Self::LongMultiFlatMapper => "unjw/internal/LongMapMultiFlatMapper",
            Self::ReferenceMultiTerminal => "unjw/internal/ReferenceMapMultiTerminal",
            Self::IntMultiTerminal => "unjw/internal/IntMapMultiTerminal",
            Self::DoubleMultiTerminal => "unjw/internal/DoubleMapMultiTerminal",
            Self::LongMultiTerminal => "unjw/internal/LongMapMultiTerminal",
            Self::PrimitiveIterator => "java/util/PrimitiveIterator",
            Self::LongIterator => "java/util/PrimitiveIterator$OfLong",
            Self::IntIterator => "java/util/PrimitiveIterator$OfInt",
            Self::IntCursor => "unjw/internal/IntStreamIterator",
            Self::DoubleIterator => "java/util/PrimitiveIterator$OfDouble",
            Self::DoubleCursor => "unjw/internal/DoubleStreamIterator",
            Self::LongCursor => "unjw/internal/LongStreamIterator",
            Self::PrimitiveSpliterator => "java/util/Spliterator$OfPrimitive",
            Self::LongSpliterator => "java/util/Spliterator$OfLong",
            Self::IntSplit => "unjw/internal/IntStreamSpliterator",
            Self::DoubleSplit => "unjw/internal/DoubleStreamSpliterator",
            Self::LongSplit => "unjw/internal/LongStreamSpliterator",
            Self::LongConcatSplit => "java/util/stream/Streams$ConcatSpliterator$OfLong",
            Self::DoubleConcatSplit => "java/util/stream/Streams$ConcatSpliterator$OfDouble",
            Self::IntConcatSplit => "java/util/stream/Streams$ConcatSpliterator$OfInt",
            Self::DeferredReferenceSplit => {
                "java/util/stream/StreamSpliterators$DelegatingSpliterator"
            }
            Self::DeferredLongSplit => {
                "java/util/stream/StreamSpliterators$DelegatingSpliterator$OfLong"
            }
            Self::LongSplitCapture => "unjw/internal/LongSpliteratorCapture",
            Self::DoubleSplitCapture => "unjw/internal/DoubleSpliteratorCapture",
            Self::DeferredDoubleSplit => {
                "java/util/stream/StreamSpliterators$DelegatingSpliterator$OfDouble"
            }
            Self::IntSplitCapture => "unjw/internal/IntSpliteratorCapture",
            Self::DeferredIntSplit => {
                "java/util/stream/StreamSpliterators$DelegatingSpliterator$OfInt"
            }
            Self::LongBoxedConsumer => "unjw/internal/LongBoxedConsumer",
            Self::LongInputClose => "unjw/internal/LongStreamCloseHandler",
            Self::OptionalInt => "java/util/OptionalInt",
            Self::OptionalLong => "java/util/OptionalLong",
            Self::OptionalDouble => "java/util/OptionalDouble",
            Self::IntSummaryStatistics => "java/util/IntSummaryStatistics",
            Self::LongSummaryStatistics => "java/util/LongSummaryStatistics",
            Self::DoubleSummaryStatistics => "java/util/DoubleSummaryStatistics",
            Self::StreamSupport => "java/util/stream/StreamSupport",
            Self::Arrays => "java/util/Arrays",
            Self::Pipeline => "unjw/internal/ReferenceStream",
            Self::State => "unjw/internal/StreamState",
            Self::Cursor => "unjw/internal/StreamIterator",
            Self::SpliteratorCursor => "unjw/internal/SpliteratorIterator",
            Self::StringLinesSplit => "unjw/internal/StringLinesSpliterator",
            Self::ReferenceSplit => "java/util/stream/StreamSpliterators$WrappingSpliterator",
            Self::ReferenceConcatSplit => "java/util/stream/Streams$ConcatSpliterator$OfRef",
            Self::ReferenceConcatClose => "unjw/internal/ReferenceStreamConcatClose",
            Self::CloseHandler => "unjw/internal/StreamCloseHandler",
            Self::Collector => "java/util/stream/Collector",
            Self::CollectorImpl => "java/util/stream/Collectors$CollectorImpl",
            Self::Collectors => "java/util/stream/Collectors",
            Self::Characteristics => "java/util/stream/Collector$Characteristics",
            Self::CollectionSupplier => "unjw/internal/CollectorCollectionSupplier",
            Self::CollectionAccumulator => "unjw/internal/CollectorCollectionAccumulator",
            Self::CollectionCombiner => "unjw/internal/CollectorCollectionCombiner",
            Self::IdentityFinisher => "unjw/internal/CollectorIdentityFinisher",
            Self::ChainedFunction => "unjw/internal/ChainedFunction",
            Self::JsonCollectors => "jakarta/json/stream/JsonCollectors",
            Self::JsonArraySupplier => "unjw/internal/JsonArraySupplier",
            Self::JsonObjectSupplier => "unjw/internal/JsonObjectSupplier",
            Self::JsonArrayAccumulator => "unjw/internal/JsonArrayAccumulator",
            Self::JsonEntryAccumulator => "unjw/internal/JsonEntryAccumulator",
            Self::JsonMappedAccumulator => "unjw/internal/JsonMappedAccumulator",
            Self::JsonGroupAccumulator => "unjw/internal/JsonGroupAccumulator",
            Self::JsonGroupEntry => "unjw/internal/JsonGroupEntry",
            Self::JsonArrayCombiner => "unjw/internal/JsonArrayCombiner",
            Self::JsonObjectCombiner => "unjw/internal/JsonObjectCombiner",
            Self::JsonGroupCombiner => "unjw/internal/JsonGroupCombiner",
            Self::JsonArrayFinish => "unjw/internal/JsonArrayFinish",
            Self::JsonObjectFinish => "unjw/internal/JsonObjectFinish",
            Self::JsonGroupFinish => "unjw/internal/JsonGroupFinish",
            Self::NumericSupplier => "unjw/internal/CollectorNumericSupplier",
            Self::FloatingSupplier => "unjw/internal/CollectorFloatingSupplier",
            Self::ReductionState => "unjw/internal/CollectorReductionState",
            Self::TeeState => "unjw/internal/CollectorTeeState",
            Self::ReductionSupplier => "unjw/internal/CollectorReductionSupplier",
            Self::TeeSupplier => "unjw/internal/CollectorTeeSupplier",
            Self::PartitionSupplier => "unjw/internal/CollectorPartitionSupplier",
            Self::IntStatsSupplier => "unjw/internal/CollectorIntStatsSupplier",
            Self::LongStatsSupplier => "unjw/internal/CollectorLongStatsSupplier",
            Self::DoubleStatsSupplier => "unjw/internal/CollectorDoubleStatsSupplier",
            Self::JoinSupplier => "unjw/internal/CollectorJoinSupplier",
            Self::NumericAccumulator => "unjw/internal/CollectorNumericAccumulator",
            Self::FloatingAccumulator => "unjw/internal/CollectorFloatingAccumulator",
            Self::ReductionAccumulator => "unjw/internal/CollectorReductionAccumulator",
            Self::TeeAccumulator => "unjw/internal/CollectorTeeAccumulator",
            Self::PartitionAccumulator => "unjw/internal/CollectorPartitionAccumulator",
            Self::IntStatsAccumulator => "unjw/internal/CollectorIntStatsAccumulator",
            Self::LongStatsAccumulator => "unjw/internal/CollectorLongStatsAccumulator",
            Self::DoubleStatsAccumulator => "unjw/internal/CollectorDoubleStatsAccumulator",
            Self::JoinAccumulator => "unjw/internal/CollectorJoinAccumulator",
            Self::NumericCombiner => "unjw/internal/CollectorNumericCombiner",
            Self::FloatingCombiner => "unjw/internal/CollectorFloatingCombiner",
            Self::ReductionCombiner => "unjw/internal/CollectorReductionCombiner",
            Self::TeeCombiner => "unjw/internal/CollectorTeeCombiner",
            Self::PartitionCombiner => "unjw/internal/CollectorPartitionCombiner",
            Self::IntStatsCombiner => "unjw/internal/CollectorIntStatsCombiner",
            Self::LongStatsCombiner => "unjw/internal/CollectorLongStatsCombiner",
            Self::DoubleStatsCombiner => "unjw/internal/CollectorDoubleStatsCombiner",
            Self::JoinCombiner => "unjw/internal/CollectorJoinCombiner",
            Self::NumericFinisher => "unjw/internal/CollectorNumericFinisher",
            Self::FloatingFinisher => "unjw/internal/CollectorFloatingFinisher",
            Self::ReductionFinisher => "unjw/internal/CollectorReductionFinisher",
            Self::TeeFinisher => "unjw/internal/CollectorTeeFinisher",
            Self::PartitionFinisher => "unjw/internal/CollectorPartitionFinisher",
            Self::ListCopyFinisher => "unjw/internal/CollectorListCopyFinisher",
            Self::SetCopyFinisher => "unjw/internal/CollectorSetCopyFinisher",
            Self::MapCopyFinisher => "unjw/internal/CollectorMapCopyFinisher",
            Self::JoinFinisher => "unjw/internal/CollectorJoinFinisher",
            Self::ConcurrentMapSupplier => "unjw/internal/CollectorConcurrentMapSupplier",
            Self::GroupMapSupplier => "unjw/internal/CollectorGroupMapSupplier",
            Self::GroupResultSupplier => "unjw/internal/CollectorGroupResultSupplier",
            Self::GroupState => "unjw/internal/CollectorGroupState",
            Self::GroupContainerFactory => "unjw/internal/CollectorGroupContainerFactory",
            Self::ConcurrentGroupAccumulator => {
                "unjw/internal/CollectorConcurrentGroupAccumulator"
            }
            Self::GroupAccumulator => "unjw/internal/CollectorGroupAccumulator",
            Self::GroupCombiner => "unjw/internal/CollectorGroupCombiner",
            Self::GroupFinisher => "unjw/internal/CollectorGroupFinisher",
            Self::GroupValueFinisher => "unjw/internal/CollectorGroupValueFinisher",
            Self::FlatAccumulator => "unjw/internal/CollectorFlatAccumulator",
            Self::FlatConsumer => "unjw/internal/CollectorFlatConsumer",
            Self::AdaptedAccumulator => "unjw/internal/CollectorAdaptedAccumulator",
            Self::UniqueMapAccumulator => "unjw/internal/CollectorUniqueMapAccumulator",
            Self::MergingMapAccumulator => "unjw/internal/CollectorMergingMapAccumulator",
            Self::UniqueMapCombiner => "unjw/internal/CollectorUniqueMapCombiner",
            Self::DuplicateMapValueMerger => "unjw/internal/CollectorDuplicateMapValueMerger",
        }
    }

    pub fn is_gatherer(self) -> bool {
        matches!(
            self,
            Self::Gatherers
                | Self::GatherConcurrent
                | Self::GatherQueue
                | Self::GatherWork
                | Self::GatherCleanup
                | Self::GatherComposite
                | Self::GatherPlan
                | Self::GatherPair
                | Self::GatherBridge
                | Self::GatherStep
                | Self::GatherGreedyStep
                | Self::GatherFold
                | Self::GatherScan
                | Self::GatherFixed
                | Self::GatherSliding
                | Self::GatherState
                | Self::Gatherer
                | Self::Integrator
                | Self::Greedy
                | Self::Downstream
                | Self::GathererImpl
                | Self::GatherDefault
                | Self::GatherStateless
                | Self::GatherSink
                | Self::GatherNode
        )
    }

    pub fn is_interface(self) -> bool {
        matches!(
            self,
            Self::GatherCleanup | Self::Gatherer | Self::Integrator | Self::Greedy | Self::Downstream | Self::Base
                | Self::Stream
                | Self::LongStream
                | Self::IntStream
                | Self::DoubleStream
                | Self::ReferenceBuilder
                | Self::IntBuilder
                | Self::DoubleBuilder
                | Self::LongBuilder
                | Self::LongMapMultiConsumer
                | Self::IntMapMultiConsumer
                | Self::DoubleMapMultiConsumer
                | Self::PrimitiveIterator
                | Self::IntIterator
                | Self::DoubleIterator
                | Self::LongIterator
                | Self::PrimitiveSpliterator
                | Self::LongSpliterator
                | Self::Collector
        )
    }

    pub fn access(self) -> u16 {
        match self {
            Self::GatherCleanup | Self::Gatherer | Self::Integrator | Self::Greedy | Self::Downstream | Self::Base
            | Self::Stream
            | Self::LongStream
            | Self::IntStream
            | Self::DoubleStream
            | Self::ReferenceBuilder
            | Self::IntBuilder
            | Self::DoubleBuilder
            | Self::LongBuilder
            | Self::LongMapMultiConsumer
            | Self::IntMapMultiConsumer
            | Self::DoubleMapMultiConsumer
            | Self::PrimitiveIterator
            | Self::IntIterator
            | Self::DoubleIterator
            | Self::LongIterator
            | Self::PrimitiveSpliterator
            | Self::LongSpliterator
            | Self::Collector => PUBLIC | ABSTRACT | INTERFACE,
            Self::Arrays
            | Self::Collectors
            | Self::IntSummaryStatistics
            | Self::LongSummaryStatistics
            | Self::DoubleSummaryStatistics => PUBLIC,
            Self::Characteristics => PUBLIC | FINAL | crate::java::classfile::ENUM,
            Self::Gatherers
            | Self::JsonCollectors
            | Self::StreamSupport
            | Self::OptionalInt
            | Self::OptionalLong
            | Self::OptionalDouble => PUBLIC | FINAL,
            _ => FINAL,
        }
    }

    pub fn parent(self) -> Builtin {
        match self {
            Self::Characteristics => Builtin::Enum,
            _ => Builtin::Object,
        }
    }

    pub fn interfaces(self) -> Vec<Builtin> {
        let target = match self {
            Self::GatherWork => Builtin::Sam(super::sam::RUNNABLE),
            Self::GatherPair | Self::GatherQueue => Builtin::Streams(Self::GatherCleanup),
            Self::GatherConcurrent | Self::GatherFold | Self::GatherScan | Self::GatherFixed | Self::GatherSliding => {
                return vec![
                    Builtin::Sam(super::sam::SUPPLIER),
                    Builtin::Streams(Self::Greedy),
                    Builtin::Sam(super::sam::BI_CONSUMER),
                ];
            }
            Self::GatherPlan => {
                return vec![
                    Builtin::Sam(super::sam::SUPPLIER),
                    Builtin::Sam(super::sam::BI_CONSUMER),
                    Builtin::Sam(super::sam::Sam::by_name("java/util/function/BinaryOperator").unwrap()),
                ];
            }
            Self::GatherGreedyStep => Builtin::Streams(Self::Greedy),
            Self::GatherStep | Self::Greedy => Builtin::Streams(Self::Integrator),
            Self::GatherComposite | Self::GathererImpl => Builtin::Streams(Self::Gatherer),
            Self::GatherBridge | Self::GatherSink => Builtin::Streams(Self::Downstream),
            Self::GatherDefault | Self::GatherStateless => {
                let binary = Builtin::Sam(super::sam::Sam::by_name("java/util/function/BinaryOperator").unwrap());
                if self == Self::GatherDefault {
                    return vec![binary, Builtin::Sam(super::sam::SUPPLIER), Builtin::Sam(super::sam::BI_CONSUMER)];
                }
                binary
            }
            Self::Base => Builtin::AutoCloseable,
            Self::Stream => Builtin::Streams(Self::Base),
            Self::LongStream => Builtin::Streams(Self::Base),
            Self::IntStream => Builtin::Streams(Self::Base),
            Self::DoubleStream => Builtin::Streams(Self::Base),
            Self::IntPipeline => Builtin::Streams(Self::IntStream),
            Self::DoublePipeline => Builtin::Streams(Self::DoubleStream),
            Self::LongPipeline => Builtin::Streams(Self::LongStream),
            Self::ReferenceBuilderImpl => Builtin::Streams(Self::ReferenceBuilder),
            Self::ReferenceBuilder => Builtin::Sam(super::sam::CONSUMER),
            Self::IntBuilderImpl => Builtin::Streams(Self::IntBuilder),
            Self::IntBuilder => Builtin::Sam(super::sam::INT_CONSUMER),
            Self::DoubleBuilderImpl => Builtin::Streams(Self::DoubleBuilder),
            Self::DoubleBuilder => Builtin::Sam(super::sam::DOUBLE_CONSUMER),
            Self::LongBuilderImpl => Builtin::Streams(Self::LongBuilder),
            Self::PrimitiveIterator => Builtin::Collections(collections::Class::Iterator),
            Self::IntCursor => Builtin::Streams(Self::IntIterator),
            Self::IntIterator => Builtin::Streams(Self::PrimitiveIterator),
            Self::DoubleCursor => Builtin::Streams(Self::DoubleIterator),
            Self::DoubleIterator => Builtin::Streams(Self::PrimitiveIterator),
            Self::LongIterator => Builtin::Streams(Self::PrimitiveIterator),
            Self::LongCursor => Builtin::Streams(Self::LongIterator),
            Self::PrimitiveSpliterator => Builtin::Collections(collections::Class::Spliterator),
            Self::StringLinesSplit
            | Self::ReferenceSplit
            | Self::ReferenceConcatSplit
            | Self::DeferredReferenceSplit => Builtin::Collections(collections::Class::Spliterator),
            Self::LongSpliterator => Builtin::Streams(Self::PrimitiveSpliterator),
            Self::LongSplit | Self::LongConcatSplit | Self::DeferredLongSplit => {
                Builtin::Streams(Self::LongSpliterator)
            }
            Self::BitSource | Self::CharSource => Builtin::Sam(super::sam::SUPPLIER),
            Self::BitIndices | Self::BufferChars | Self::IntSplit | Self::IntConcatSplit | Self::DeferredIntSplit => {
                Builtin::Collections(collections::Class::IntSpliterator)
            }
            Self::IntSplitCapture => Builtin::Sam(super::sam::INT_CONSUMER),
            Self::DoubleSplit | Self::DoubleConcatSplit | Self::DeferredDoubleSplit => {
                Builtin::Collections(collections::Class::DoubleSpliterator)
            }
            Self::DoubleSplitCapture => Builtin::Sam(super::sam::DOUBLE_CONSUMER),
            Self::LongSplitCapture
            | Self::LongBoxedConsumer
            | Self::LongBuilder
            | Self::LongOutputBuffer
            | Self::LongMultiTerminal => {
                Builtin::Sam(super::sam::Sam::by_name("java/util/function/LongConsumer").unwrap())
            }
            Self::ReferenceMultiMapper
            | Self::ReferenceToIntMultiMapper
            | Self::ReferenceToLongMultiMapper
            | Self::ReferenceToDoubleMultiMapper => Builtin::Sam(super::sam::FUNCTION),
            Self::IntMultiMapper => Builtin::Sam(super::sam::INT_FUNCTION),
            Self::DoubleMultiMapper => {
                Builtin::Sam(super::sam::Sam::by_name("java/util/function/DoubleFunction").unwrap())
            }
            Self::ReferenceMultiTerminal | Self::FlatConsumer => Builtin::Sam(super::sam::CONSUMER),
            Self::IntMultiTerminal => Builtin::Sam(super::sam::INT_CONSUMER),
            Self::DoubleMultiTerminal => Builtin::Sam(super::sam::DOUBLE_CONSUMER),
            Self::LongMultiFlatMapper | Self::DateMapper => {
                Builtin::Sam(super::sam::Sam::by_name("java/util/function/LongFunction").unwrap())
            }
            Self::LongInputClose | Self::ReferenceConcatClose => Builtin::Sam(super::sam::RUNNABLE),
            Self::IntSummaryStatistics => Builtin::Sam(super::sam::INT_CONSUMER),
            Self::LongSummaryStatistics => {
                return [
                    "java/util/function/LongConsumer",
                    "java/util/function/IntConsumer",
                ]
                .into_iter()
                .map(|name| Builtin::Sam(super::sam::Sam::by_name(name).unwrap()))
                .collect();
            }
            Self::DoubleSummaryStatistics => {
                Builtin::Sam(super::sam::Sam::by_name("java/util/function/DoubleConsumer").unwrap())
            }
            Self::Pipeline => Builtin::Streams(Self::Stream),
            Self::Cursor => Builtin::Collections(collections::Class::Iterator),
            Self::SpliteratorCursor => {
                return vec![
                    Builtin::Collections(collections::Class::Iterator),
                    Builtin::Sam(super::sam::CONSUMER),
                ];
            }
            Self::CollectorImpl => Builtin::Streams(Self::Collector),
            Self::CollectionSupplier
            | Self::NumericSupplier
            | Self::FloatingSupplier
            | Self::ReductionSupplier
            | Self::TeeSupplier
            | Self::PartitionSupplier
            | Self::IntStatsSupplier
            | Self::LongStatsSupplier
            | Self::DoubleStatsSupplier
            | Self::JoinSupplier
            | Self::JsonArraySupplier
            | Self::JsonObjectSupplier
            | Self::ConcurrentMapSupplier
            | Self::GroupResultSupplier
            | Self::GroupMapSupplier => Builtin::Sam(super::sam::Sam::by_name(SUPPLIER).unwrap()),
            Self::CollectionAccumulator
            | Self::NumericAccumulator
            | Self::FloatingAccumulator
            | Self::ReductionAccumulator
            | Self::TeeAccumulator
            | Self::PartitionAccumulator
            | Self::IntStatsAccumulator
            | Self::LongStatsAccumulator
            | Self::DoubleStatsAccumulator
            | Self::JoinAccumulator
            | Self::JsonArrayAccumulator
            | Self::JsonEntryAccumulator
            | Self::JsonMappedAccumulator
            | Self::JsonGroupAccumulator
            | Self::JsonGroupEntry
            | Self::GroupAccumulator
            | Self::ConcurrentGroupAccumulator
            | Self::AdaptedAccumulator
            | Self::FlatAccumulator
            | Self::UniqueMapAccumulator
            | Self::MergingMapAccumulator => {
                Builtin::Sam(super::sam::Sam::by_name(BI_CONSUMER).unwrap())
            }
            Self::CollectionCombiner
            | Self::NumericCombiner
            | Self::FloatingCombiner
            | Self::ReductionCombiner
            | Self::TeeCombiner
            | Self::PartitionCombiner
            | Self::IntStatsCombiner
            | Self::LongStatsCombiner
            | Self::DoubleStatsCombiner
            | Self::JoinCombiner
            | Self::JsonArrayCombiner
            | Self::JsonObjectCombiner
            | Self::JsonGroupCombiner
            | Self::GroupCombiner
            | Self::UniqueMapCombiner
            | Self::DuplicateMapValueMerger => {
                Builtin::Sam(super::sam::Sam::by_name("java/util/function/BinaryOperator").unwrap())
            }
            Self::IdentityFinisher
            | Self::ChainedFunction
            | Self::NumericFinisher
            | Self::FloatingFinisher
            | Self::ReductionFinisher
            | Self::TeeFinisher
            | Self::PartitionFinisher
            | Self::ListCopyFinisher
            | Self::SetCopyFinisher
            | Self::MapCopyFinisher
            | Self::JoinFinisher
            | Self::JsonArrayFinish
            | Self::JsonObjectFinish
            | Self::JsonGroupFinish
            | Self::GroupContainerFactory
            | Self::GroupFinisher => Builtin::Sam(super::sam::Sam::by_name(FUNCTION).unwrap()),
            Self::GroupValueFinisher => {
                Builtin::Sam(super::sam::Sam::by_name(BI_FUNCTION).unwrap())
            }
            _ => return Vec::new(),
        };
        vec![target]
    }

    pub fn fields(self) -> &'static [ValType] {
        match self {
            Self::BitSource | Self::CharSource => &[PAYLOAD],
            Self::BitIndices | Self::BufferChars => int_sources::FIELDS,
            Self::GatherConcurrent => &[ValType::I32, PAYLOAD],
            Self::GatherWork => &[PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32],
            Self::GatherQueue => &[PAYLOAD, PAYLOAD, ValType::I32],
            Self::GatherFold | Self::GatherScan => &[PAYLOAD; 2],
            Self::GatherFixed | Self::GatherSliding => &[ValType::I32],
            Self::GatherState => &[PAYLOAD, ValType::I32, ValType::I32],
            Self::GatherComposite | Self::GatherBridge => &[PAYLOAD; 3],
            Self::GatherPair => &[PAYLOAD, PAYLOAD, ValType::I32, ValType::I32],
            Self::GatherPlan => gatherer::PLAN_FIELDS,
            Self::GatherStep | Self::GatherGreedyStep => &[PAYLOAD],
            Self::GathererImpl => &[PAYLOAD; 4],
            Self::GatherSink => &[PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32],
            Self::GatherNode => &[PAYLOAD; 2],
            Self::DateMapper => &[PAYLOAD, ValType::I64, ValType::I64],
            Self::Pipeline => pipeline::FIELDS,
            Self::StringLinesSplit => &[PAYLOAD, ValType::I32, ValType::I32],
            Self::State => &[PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD, ValType::I32],
            Self::CloseHandler | Self::ReferenceConcatClose => &[PAYLOAD, PAYLOAD],
            Self::Cursor
            | Self::LongPipeline
            | Self::IntCursor
            | Self::DoubleCursor
            | Self::LongCursor
            | Self::IntPipeline
            | Self::DoublePipeline => &[PAYLOAD],
            Self::LongBoxedConsumer | Self::LongInputClose => &[PAYLOAD],
            Self::IntConcatSplit
            | Self::DoubleConcatSplit
            | Self::LongConcatSplit
            | Self::ReferenceConcatSplit => &[PAYLOAD, PAYLOAD, ValType::I32],
            Self::ReferenceSplit | Self::IntSplit | Self::LongSplit | Self::DoubleSplit => {
                spliterator::VIEW_FIELDS
            }
            Self::ReferenceBuilderImpl
            | Self::IntBuilderImpl
            | Self::DoubleBuilderImpl
            | Self::LongBuilderImpl
            | Self::LongOutputBuffer => &[PAYLOAD, ValType::I32],
            Self::ReferenceMultiMapper
            | Self::ReferenceToIntMultiMapper
            | Self::ReferenceToLongMultiMapper
            | Self::ReferenceToDoubleMultiMapper
            | Self::IntMultiMapper
            | Self::DoubleMultiMapper
            | Self::LongMultiFlatMapper => &[PAYLOAD],
            Self::ReferenceMultiTerminal => &[
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I64,
            ],
            Self::IntMultiTerminal => &[
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I64,
            ],
            Self::DoubleMultiTerminal => &[
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                ValType::F64,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I64,
            ],
            Self::LongMultiTerminal => &[
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                ValType::I64,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I64,
            ],
            Self::DeferredIntSplit
            | Self::DeferredDoubleSplit
            | Self::DeferredLongSplit
            | Self::DeferredReferenceSplit => &[PAYLOAD; 2],
            Self::LongSplitCapture => &[ValType::I64],
            Self::DoubleSplitCapture => &[ValType::F64],
            Self::IntSplitCapture => &[ValType::I32],
            Self::OptionalInt => &[ValType::I32, ValType::I32],
            Self::OptionalLong => &[ValType::I32, ValType::I64],
            Self::OptionalDouble => &[ValType::I32, ValType::F64],
            Self::IntSummaryStatistics | Self::LongSummaryStatistics => &[ValType::I64; 4],
            Self::DoubleSummaryStatistics => double_statistics::FIELDS,
            Self::SpliteratorCursor => spliterator::FIELDS,
            Self::CollectorImpl => &[PAYLOAD; 5],
            Self::ChainedFunction => &[PAYLOAD; 2],
            Self::CollectionSupplier => &[ValType::I32],
            Self::JsonMappedAccumulator | Self::JsonGroupAccumulator | Self::JsonGroupEntry => {
                &[PAYLOAD; 2]
            }
            Self::JsonGroupFinish => &[PAYLOAD],
            Self::FloatingSupplier
            | Self::FloatingCombiner
            | Self::FloatingFinisher
            | Self::NumericSupplier
            | Self::NumericCombiner
            | Self::NumericFinisher => &[ValType::I32],
            Self::NumericAccumulator => &[ValType::I32, PAYLOAD],
            Self::FloatingAccumulator => &[ValType::I32, PAYLOAD],
            Self::IntStatsAccumulator
            | Self::LongStatsAccumulator
            | Self::DoubleStatsAccumulator => &[PAYLOAD],
            Self::PartitionSupplier | Self::PartitionCombiner | Self::PartitionFinisher => {
                &[PAYLOAD]
            }
            Self::PartitionAccumulator => &[PAYLOAD; 2],
            Self::TeeState | Self::TeeSupplier | Self::TeeAccumulator | Self::TeeCombiner => {
                &[PAYLOAD; 2]
            }
            Self::TeeFinisher => &[PAYLOAD; 3],
            Self::ReductionState | Self::ReductionSupplier => &[ValType::I32, PAYLOAD],
            Self::ReductionAccumulator => &[PAYLOAD, ValType::I32, PAYLOAD],
            Self::ReductionCombiner => &[PAYLOAD],
            Self::ReductionFinisher => &[ValType::I32],
            Self::JoinSupplier => &[ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD],
            Self::JoinAccumulator | Self::JoinCombiner | Self::JoinFinisher => &[ValType::I32],
            Self::ConcurrentGroupAccumulator => &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32],
            Self::GroupAccumulator | Self::MergingMapAccumulator => &[PAYLOAD; 3],
            Self::UniqueMapAccumulator => &[PAYLOAD; 2],
            Self::FlatAccumulator | Self::FlatConsumer => &[PAYLOAD; 2],
            Self::AdaptedAccumulator => &[ValType::I32, PAYLOAD, PAYLOAD],
            Self::GroupState => &[PAYLOAD; 2],
            Self::GroupResultSupplier
            | Self::GroupContainerFactory
            | Self::GroupCombiner
            | Self::GroupFinisher
            | Self::GroupValueFinisher => &[PAYLOAD],
            _ => &[],
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Method {
    IntSource(Class, int_sources::Method),
    Gather(gatherer::Method),
    Abstract(u16),
    ArrayList,
    VarargsSource,
    ArraySource(bool),
    ArraySplit(collections::Class, bool),
    DeepArrayText,
    ArrayToString(Option<Primitive>),
    ArrayCopy(arrays::resize::Method),
    ArrayContent(arrays::content::Method),
    Empty,
    One(bool),
    DateAt,
    Generate,
    Iterate(bool),
    Stage(pipeline::Stage),
    Convert(Class, Stage, Class),
    SetParallel(bool),
    Unordered,
    IsParallel,
    OnClose,
    Close,
    Iterator,
    HasNext,
    Next,
    Spliterator(spliterator::Method),
    Lines(string_lines::Method),
    Terminal(terminals::Terminal),
    Collector(collector::Method),
    Long(long::Method),
    Int(int::Method),
    Double(double::Method),
    IteratorMethod(Class, primitive_iterator::Method),
    LongSplit(long_split::Method),
    Optional(optional::Method),
    IntegralStatistics(Class, long_statistics::Method),
    DoubleStatistics(double_statistics::Method),
}

use Class::*;
use pipeline::Stage;
use terminals::Terminal;

impl Method {
    runtime_methods! {
        class, name, descriptor => Self;
        (IntStream | IntPipeline, "mapToLong", "(Ljava/util/function/IntToLongFunction;)Ljava/util/stream/LongStream;") => Self::Convert(class, Stage::IntToLong, LongPipeline),
        (IntStream | IntPipeline, "mapToDouble", "(Ljava/util/function/IntToDoubleFunction;)Ljava/util/stream/DoubleStream;") => Self::Convert(class, Stage::IntToDouble, DoublePipeline),
        (LongStream | LongPipeline, "mapToInt", "(Ljava/util/function/LongToIntFunction;)Ljava/util/stream/IntStream;") => Self::Convert(class, Stage::LongToInt, IntPipeline),
        (LongStream | LongPipeline, "mapToDouble", "(Ljava/util/function/LongToDoubleFunction;)Ljava/util/stream/DoubleStream;") => Self::Convert(class, Stage::LongToDouble, DoublePipeline),
        (DoubleStream | DoublePipeline, "mapToInt", "(Ljava/util/function/DoubleToIntFunction;)Ljava/util/stream/IntStream;") => Self::Convert(class, Stage::DoubleToInt, IntPipeline),
        (DoubleStream | DoublePipeline, "mapToLong", "(Ljava/util/function/DoubleToLongFunction;)Ljava/util/stream/LongStream;") => Self::Convert(class, Stage::DoubleToLong, LongPipeline),
        (IntStream | IntPipeline, "asLongStream", "()Ljava/util/stream/LongStream;") => Self::Convert(class, Stage::WidenIntToLong, LongPipeline),
        (IntStream | IntPipeline, "asDoubleStream", "()Ljava/util/stream/DoubleStream;") => Self::Convert(class, Stage::WidenIntToDouble, DoublePipeline),
        (LongStream | LongPipeline, "asDoubleStream", "()Ljava/util/stream/DoubleStream;") => Self::Convert(class, Stage::WidenLongToDouble, DoublePipeline),
        (Arrays, "spliterator", "([I)Ljava/util/Spliterator$OfInt;") => Self::ArraySplit(collections::Class::IntArraySpliterator, false),
        (Arrays, "spliterator", "([III)Ljava/util/Spliterator$OfInt;") => Self::ArraySplit(collections::Class::IntArraySpliterator, true),
        (Arrays, "spliterator", "([J)Ljava/util/Spliterator$OfLong;") => Self::ArraySplit(collections::Class::LongArraySpliterator, false),
        (Arrays, "spliterator", "([JII)Ljava/util/Spliterator$OfLong;") => Self::ArraySplit(collections::Class::LongArraySpliterator, true),
        (Arrays, "spliterator", "([D)Ljava/util/Spliterator$OfDouble;") => Self::ArraySplit(collections::Class::DoubleArraySpliterator, false),
        (Arrays, "spliterator", "([DII)Ljava/util/Spliterator$OfDouble;") => Self::ArraySplit(collections::Class::DoubleArraySpliterator, true),
        (Arrays, "spliterator", "([Ljava/lang/Object;)Ljava/util/Spliterator;") => Self::ArraySplit(collections::Class::ArraySpliterator, false),
        (Arrays, "spliterator", "([Ljava/lang/Object;II)Ljava/util/Spliterator;") => Self::ArraySplit(collections::Class::ArraySpliterator, true),
        (Arrays, "asList", "([Ljava/lang/Object;)Ljava/util/List;") => Self::ArrayList,
        (Arrays, "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;") => Self::ArraySource(false),
        (Arrays, "stream", "([Ljava/lang/Object;II)Ljava/util/stream/Stream;") => Self::ArraySource(true),
        (Arrays, "deepToString", "([Ljava/lang/Object;)Ljava/lang/String;") => Self::DeepArrayText,
        (Arrays, "toString", "([Ljava/lang/Object;)Ljava/lang/String;") => Self::ArrayToString(None),
        (Arrays, "toString", "([Z)Ljava/lang/String;") => Self::ArrayToString(Some(Primitive::Boolean)),
        (Arrays, "toString", "([B)Ljava/lang/String;") => Self::ArrayToString(Some(Primitive::Byte)),
        (Arrays, "toString", "([S)Ljava/lang/String;") => Self::ArrayToString(Some(Primitive::Short)),
        (Arrays, "toString", "([C)Ljava/lang/String;") => Self::ArrayToString(Some(Primitive::Char)),
        (Arrays, "toString", "([I)Ljava/lang/String;") => Self::ArrayToString(Some(Primitive::Int)),
        (Arrays, "toString", "([J)Ljava/lang/String;") => Self::ArrayToString(Some(Primitive::Long)),
        (Arrays, "toString", "([F)Ljava/lang/String;") => Self::ArrayToString(Some(Primitive::Float)),
        (Arrays, "toString", "([D)Ljava/lang/String;") => Self::ArrayToString(Some(Primitive::Double)),
        (Stream, "empty", STREAM) => Self::Empty,
        (Stream, "of", "(Ljava/lang/Object;)Ljava/util/stream/Stream;") => Self::One(false),
        (Stream, "of", "([Ljava/lang/Object;)Ljava/util/stream/Stream;") => Self::VarargsSource,
        (Stream, "ofNullable", "(Ljava/lang/Object;)Ljava/util/stream/Stream;") => Self::One(true),
        (Stream, "iterate", "(Ljava/lang/Object;Ljava/util/function/UnaryOperator;)Ljava/util/stream/Stream;") => Self::Iterate(false),
        (Stream, "iterate", "(Ljava/lang/Object;Ljava/util/function/Predicate;Ljava/util/function/UnaryOperator;)Ljava/util/stream/Stream;") => Self::Iterate(true),
        (DateMapper, "apply", "(J)Ljava/lang/Object;") => Self::DateAt,
        (Stream, "generate", "(Ljava/util/function/Supplier;)Ljava/util/stream/Stream;") => Self::Generate,
        (Stream, "concat", "(Ljava/util/stream/Stream;Ljava/util/stream/Stream;)Ljava/util/stream/Stream;") => Self::Spliterator(spliterator::Method::Concat),
        (StreamSupport, "stream", SUPPLIED_STREAM) => Self::Spliterator(spliterator::Method::Supplied),
        (DeferredReferenceSplit, "tryAdvance", "(Ljava/util/function/Consumer;)Z") => Self::Spliterator(spliterator::Method::Delegate("tryAdvance", "(Ljava/util/function/Consumer;)Z")),
        (DeferredReferenceSplit, "forEachRemaining", "(Ljava/util/function/Consumer;)V") => Self::Spliterator(spliterator::Method::Delegate("forEachRemaining", "(Ljava/util/function/Consumer;)V")),
        (DeferredReferenceSplit, "trySplit", "()Ljava/util/Spliterator;") => Self::Spliterator(spliterator::Method::Delegate("trySplit", "()Ljava/util/Spliterator;")),
        (DeferredReferenceSplit, "getExactSizeIfKnown", "()J") => Self::Spliterator(spliterator::Method::Delegate("getExactSizeIfKnown", "()J")),
        (DeferredReferenceSplit | DeferredIntSplit | DeferredDoubleSplit | DeferredLongSplit, "toString", "()Ljava/lang/String;") => Self::Spliterator(spliterator::Method::DelegateText(class)),
        (DeferredReferenceSplit, "estimateSize", "()J") => Self::Spliterator(spliterator::Method::Delegate("estimateSize", "()J")),
        (DeferredReferenceSplit, "characteristics", "()I") => Self::Spliterator(spliterator::Method::Delegate("characteristics", "()I")),
        (DeferredReferenceSplit, "getComparator", "()Ljava/util/Comparator;") => Self::Spliterator(spliterator::Method::Delegate("getComparator", "()Ljava/util/Comparator;")),
        (StreamSupport, "stream", "(Ljava/util/Spliterator;Z)Ljava/util/stream/Stream;") => Self::Spliterator(spliterator::Method::Stream),
        (Base, "iterator", ITERATOR) => Self::Abstract(8),
        (Base, "spliterator", "()Ljava/util/Spliterator;") => Self::Abstract(8),
        (Base, "sequential" | "parallel" | "unordered", BASE) => Self::Abstract(8),
        (Base, "isParallel", "()Z") => Self::Abstract(8),
        (Base, "close", "()V") => Self::Abstract(8),
        (Base, "onClose", "(Ljava/lang/Runnable;)Ljava/util/stream/BaseStream;") => Self::Abstract(8),
        (Pipeline, "iterator", ITERATOR) => Self::Iterator,
        (Pipeline, "spliterator", "()Ljava/util/Spliterator;") => Self::Spliterator(spliterator::Method::View),
        (Pipeline, "sequential" | "parallel", BASE) => Self::SetParallel(name == "parallel"),
        (Pipeline, "unordered", BASE) => Self::Unordered,
        (Pipeline, "isParallel", "()Z") => Self::IsParallel,
        (Pipeline, "close", "()V") => Self::Close,
        (Pipeline, "onClose", "(Ljava/lang/Runnable;)Ljava/util/stream/BaseStream;") => Self::OnClose,
        (Cursor, "hasNext", "()Z") => Self::HasNext,
        (Cursor, "next", OBJECT) => Self::Next,
        (SpliteratorCursor, "hasNext", "()Z") => Self::Spliterator(spliterator::Method::HasNext),
        (SpliteratorCursor, "next", OBJECT) => Self::Spliterator(spliterator::Method::Next),
        (SpliteratorCursor, "accept", "(Ljava/lang/Object;)V") => Self::Spliterator(spliterator::Method::Accept),
        (StringLinesSplit, "tryAdvance", "(Ljava/util/function/Consumer;)Z") => Self::Lines(string_lines::Method::Advance),
        (StringLinesSplit, "forEachRemaining", "(Ljava/util/function/Consumer;)V") => Self::Lines(string_lines::Method::Each),
        (StringLinesSplit, "estimateSize", "()J") => Self::Lines(string_lines::Method::Estimate),
        (StringLinesSplit, "characteristics", "()I") => Self::Lines(string_lines::Method::Flags),
        (StringLinesSplit, "trySplit", "()Ljava/util/Spliterator;") => Self::Lines(string_lines::Method::Split),
        (ReferenceSplit, "tryAdvance", "(Ljava/util/function/Consumer;)Z") => Self::Spliterator(spliterator::Method::Advance(false)),
        (ReferenceSplit, "forEachRemaining", "(Ljava/util/function/Consumer;)V") => Self::Spliterator(spliterator::Method::Advance(true)),
        (ReferenceSplit, "estimateSize", "()J") => Self::Spliterator(spliterator::Method::Estimate),
        (ReferenceSplit, "characteristics", "()I") => Self::Spliterator(spliterator::Method::Flags),
        (ReferenceSplit, "trySplit", "()Ljava/util/Spliterator;") => Self::Spliterator(spliterator::Method::Split),
        (ReferenceSplit, "getComparator", "()Ljava/util/Comparator;") => Self::Spliterator(spliterator::Method::Comparator),
        (ReferenceConcatSplit, "tryAdvance", "(Ljava/util/function/Consumer;)Z") => Self::Spliterator(spliterator::Method::ConcatAdvance(false)),
        (ReferenceConcatSplit, "forEachRemaining", "(Ljava/util/function/Consumer;)V") => Self::Spliterator(spliterator::Method::ConcatAdvance(true)),
        (ReferenceConcatSplit, "estimateSize", "()J") => Self::Spliterator(spliterator::Method::ConcatEstimate),
        (ReferenceConcatSplit, "characteristics", "()I") => Self::Spliterator(spliterator::Method::ConcatFlags),
        (ReferenceConcatSplit, "trySplit", "()Ljava/util/Spliterator;") => Self::Spliterator(spliterator::Method::ConcatSplit),
        (ReferenceConcatSplit, "getComparator", "()Ljava/util/Comparator;") => Self::Spliterator(spliterator::Method::ConcatComparator),
        (ReferenceConcatClose, "run", "()V") => Self::Spliterator(spliterator::Method::ConcatClose),
        (Stream | Pipeline, "filter", "(Ljava/util/function/Predicate;)Ljava/util/stream/Stream;") => Self::Stage(Stage::Filter),
        (Stream | Pipeline, "map", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;") => Self::Stage(Stage::Map),
        (Stream | Pipeline, "peek", "(Ljava/util/function/Consumer;)Ljava/util/stream/Stream;") => Self::Stage(Stage::Peek),
        (Stream | Pipeline, "limit", "(J)Ljava/util/stream/Stream;") => Self::Stage(Stage::Limit),
        (Stream | Pipeline, "skip", "(J)Ljava/util/stream/Stream;") => Self::Stage(Stage::Skip),
        (Stream | Pipeline, "distinct", STREAM) => Self::Stage(Stage::Distinct),
        (Stream | Pipeline, "flatMap", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;") => Self::Stage(Stage::FlatMap),
        (Stream | Pipeline, "sorted", STREAM) => Self::Stage(Stage::SortNatural),
        (Stream | Pipeline, "sorted", "(Ljava/util/Comparator;)Ljava/util/stream/Stream;") => Self::Stage(Stage::Sort),
        (Stream | Pipeline, "takeWhile", "(Ljava/util/function/Predicate;)Ljava/util/stream/Stream;") => Self::Stage(Stage::TakeWhile),
        (Stream | Pipeline, "dropWhile", "(Ljava/util/function/Predicate;)Ljava/util/stream/Stream;") => Self::Stage(Stage::DropWhile),
        (Stream | Pipeline, "count", "()J") => Self::Terminal(Terminal::Count),
        (Stream | Pipeline, "findFirst" | "findAny", OPTIONAL) => Self::Terminal(Terminal::Find),
        (Stream | Pipeline, "anyMatch" | "allMatch" | "noneMatch", "(Ljava/util/function/Predicate;)Z") => Self::Terminal(Terminal::Match(name == "allMatch", name == "anyMatch")),
        (Stream | Pipeline, "forEach" | "forEachOrdered", "(Ljava/util/function/Consumer;)V") => Self::Terminal(Terminal::ForEach),
        (Stream | Pipeline, "toArray", ARRAY) => Self::Terminal(Terminal::ToArray),
        (Stream | Pipeline, "toArray", "(Ljava/util/function/IntFunction;)[Ljava/lang/Object;") => Self::Terminal(Terminal::TypedArray),
        (Stream | Pipeline, "toList", "()Ljava/util/List;") => Self::Terminal(Terminal::ToList),
        (Stream | Pipeline, "min" | "max", "(Ljava/util/Comparator;)Ljava/util/Optional;") => Self::Terminal(Terminal::Extreme(name == "max")),
        (Stream | Pipeline, "reduce", "(Ljava/lang/Object;Ljava/util/function/BiFunction;Ljava/util/function/BinaryOperator;)Ljava/lang/Object;") => Self::Terminal(Terminal::ReduceWithCombiner),
        (Stream | Pipeline, "reduce", "(Ljava/util/function/BinaryOperator;)Ljava/util/Optional;") => Self::Terminal(Terminal::Reduce(false)),
        (Stream | Pipeline, "reduce", "(Ljava/lang/Object;Ljava/util/function/BinaryOperator;)Ljava/lang/Object;") => Self::Terminal(Terminal::Reduce(true)),
        (Stream | Pipeline, "collect", "(Ljava/util/stream/Collector;)Ljava/lang/Object;") => Self::Terminal(Terminal::Collect(true)),
        (Stream | Pipeline, "collect", "(Ljava/util/function/Supplier;Ljava/util/function/BiConsumer;Ljava/util/function/BiConsumer;)Ljava/lang/Object;") => Self::Terminal(Terminal::Collect(false)),
    }

    pub fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        let method = Self::operation(class, name, descriptor)
            .or_else(|| {
                if class == Arrays {
                    arrays::resize::Method::find(name, descriptor)
                        .map(Self::ArrayCopy)
                        .or_else(|| {
                            arrays::content::Method::find(name, descriptor).map(Self::ArrayContent)
                        })
                } else {
                    None
                }
            })
            .or_else(|| int_sources::Method::operation(class, name, descriptor).map(|m| Self::IntSource(class, m)))
            .or_else(|| gatherer::Method::operation(class, name, descriptor).map(Self::Gather))
            .or_else(|| collector::Method::find(class, name, descriptor).map(Self::Collector))
            .or_else(|| long::Method::find(class, name, descriptor).map(Self::Long))
            .or_else(|| int::Method::operation(class, name, descriptor).map(Self::Int))
            .or_else(|| double::Method::operation(class, name, descriptor).map(Self::Double))
            .or_else(|| {
                primitive_iterator::Method::operation(class, name, descriptor)
                    .map(|method| Self::IteratorMethod(class, method))
            })
            .or_else(|| long_split::Method::operation(class, name, descriptor).map(Self::LongSplit))
            .or_else(|| optional::Method::find(class, name, descriptor).map(Self::Optional))
            .or_else(|| {
                long_statistics::Method::operation(class, name, descriptor)
                    .map(|method| Self::IntegralStatistics(class, method))
            })
            .or_else(|| {
                double_statistics::Method::operation(class, name, descriptor)
                    .map(Self::DoubleStatistics)
            })?;
        Some(
            if class == Stream && matches!(method, Self::Stage(_) | Self::Terminal(_))
                || matches!(class, IntStream | LongStream | DoubleStream)
                    && matches!(method, Self::Convert(..))
            {
                Self::Abstract(method.since())
            } else {
                method
            },
        )
    }

    pub fn signatures(class: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(class)
            .chain(int_sources::Method::operation_signatures(class))
            .chain(gatherer::Method::operation_signatures(class))
            .chain(collector::Method::operation_signatures(class))
            .chain(long::Method::operation_signatures(class))
            .chain(int::Method::operation_signatures(class))
            .chain(double::Method::operation_signatures(class))
            .chain(primitive_iterator::Method::operation_signatures(class))
            .chain(long_split::Method::operation_signatures(class))
            .chain(optional::Method::operation_signatures(class))
            .chain(long_statistics::Method::operation_signatures(class))
            .chain(double_statistics::Method::operation_signatures(class))
            .chain(
                (class == Arrays)
                    .then(arrays::resize::Method::signatures)
                    .into_iter()
                    .flatten(),
            )
            .chain(
                (class == Arrays)
                    .then(arrays::content::Method::signatures)
                    .into_iter()
                    .flatten(),
            )
    }

    pub fn access(self) -> u16 {
        PUBLIC
            | match self {
                Self::Gather(method) => method.flags(),
                Self::Abstract(_) => ABSTRACT,
                Self::ArrayList | Self::VarargsSource => STATIC | VARARGS,
                Self::ArraySource(_)
                | Self::ArraySplit(..)
                | Self::DeepArrayText
                | Self::ArrayToString(_)
                | Self::ArrayCopy(_)
                | Self::ArrayContent(_)
                | Self::Empty
                | Self::One(_)
                | Self::Spliterator(
                    spliterator::Method::Stream
                    | spliterator::Method::Supplied
                    | spliterator::Method::Concat,
                )
                | Self::Iterate(_)
                | Self::Generate => STATIC,
                Self::Collector(method) => method.flags(),
                Self::Long(method) => method.flags(),
                Self::Int(method) => method.flags(),
                Self::Double(method) => method.flags(),
                Self::IteratorMethod(_, method) => method.flags(),
                Self::LongSplit(method) => method.flags(),
                Self::Optional(method) => method.flags(),
                Self::IntegralStatistics(_, method) => method.flags(),
                Self::DoubleStatistics(method) => method.flags(),
                _ => 0,
            }
    }

    pub fn since(self) -> u16 {
        match self {
            Self::Gather(_) => 24,
            Self::Abstract(release) => release,
            Self::One(true)
            | Self::Iterate(true)
            | Self::Stage(Stage::TakeWhile | Stage::DropWhile) => 9,
            Self::Terminal(Terminal::ToList) => 16,
            Self::Lines(_) => 11,
            Self::Collector(method) => method.since(),
            Self::Long(method) => method.since(),
            Self::Optional(method) => method.since(),
            Self::IntegralStatistics(_, method) => method.since(),
            Self::DoubleStatistics(method) => method.since(),
            Self::ArrayContent(method) => method.since(),
            _ => 8,
        }
    }

    pub fn emit<R: Read + Seek>(
        self,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let locals = match self {
            Self::Abstract(_) => {
                code.push(W::Unreachable);
                Vec::new()
            }
            Self::ArrayList => {
                collections::array_list(linker, &mut code);
                Vec::new()
            }
            Self::ArraySplit(class, range) => {
                collections::spliterators::array_factory(
                    class,
                    range,
                    Some(long_split::ARRAY_FLAGS),
                    linker,
                    &mut code,
                )?;
                vec![]
            }
            Self::VarargsSource => pipeline::array_source(false, linker, &mut code)?,
            Self::ArraySource(range) => pipeline::array_source(range, linker, &mut code)?,
            Self::DeepArrayText => {
                code.extend([
                    W::LocalGet(0),
                    W::RefNull(super::link::NULL_REF),
                    W::Call(linker.deep_array_text()),
                ]);
                vec![]
            }
            Self::ArrayToString(primitive) => arrays::to_string(primitive, linker, &mut code)?,
            Self::ArrayCopy(operation) => operation.emit(linker, &mut code)?,
            Self::ArrayContent(operation) => operation.emit(linker, &mut code)?,
            Self::Empty | Self::One(_) => pipeline::stream_of(self, linker, &mut code)?,
            Self::Iterate(guarded) => pipeline::iterate(guarded, linker, &mut code),
            Self::DateAt => {
                let mapper = instance(DateMapper, linker);
                let date = super::local_date::Class::Date.builtin();
                // Day-only ranges are already bounded by two valid epoch days.
                let class = linker.builtin_instance(date);
                code.extend(field(mapper, 0, 1));
                code.extend([W::I64Eqz, W::If(BlockType::Empty)]);
                code.extend(field(mapper, 0, 0));
                code.extend([
                    cast(class),
                    W::StructGet {
                        struct_type_index: class,
                        field_index: 0,
                    },
                ]);
                code.extend(field(mapper, 0, 2));
                code.extend([
                    W::LocalGet(1),
                    W::I64Mul,
                    W::I64Add,
                    W::StructNew(class),
                    W::Return,
                    W::End,
                ]);
                code.extend(field(mapper, 0, 0));
                for (slot, name) in [(1, "plusMonths"), (2, "plusDays")] {
                    code.extend(field(mapper, 0, slot));
                    let add = super::documents::virtual_call(
                        date,
                        name,
                        "(J)Ljava/time/LocalDate;",
                        linker,
                    )?;
                    code.extend([W::LocalGet(1), W::I64Mul, W::Call(add)]);
                }
                vec![]
            }
            Self::Generate => {
                nonnull(0, linker, &mut code);
                pipeline::source_with_longs(
                    Stage::Generate,
                    W::LocalGet(0),
                    (W::I32Const(0), W::I32Const(0)),
                    (W::I64Const(0), W::I64Const(i64::MAX)),
                    linker,
                    &mut code,
                );
                Vec::new()
            }
            Self::IntSource(kind, method) => method.emit(kind, linker, &mut code)?,
            Self::Gather(method) => method.emit(linker, &mut code)?,
            Self::Stage(stage) => pipeline::append(stage, linker, &mut code),
            Self::Convert(source, stage, target) => {
                code.extend(field(instance(source, linker), 0, 0));
                code.push(W::LocalSet(0));
                let locals = pipeline::append(stage, linker, &mut code);
                code.push(W::StructNew(instance(target, linker)));
                locals
            }
            Self::Terminal(terminal) => return terminal.emit(linker, code),
            Self::Collector(method) => return method.emit(linker, code),
            Self::Long(method) => return method.emit(linker, code),
            Self::Int(method) => return method.emit(linker, code),
            Self::Double(method) => return method.emit(linker, code),
            Self::IteratorMethod(class, method) => return method.emit(class, linker, code),
            Self::LongSplit(method) => return method.emit(linker, code),
            Self::Optional(method) => return method.emit(linker, code),
            Self::IntegralStatistics(owner, method) => return method.emit(owner, linker, code),
            Self::DoubleStatistics(method) => return method.emit(linker, code),
            Self::SetParallel(parallel) => {
                pipeline::set_parallel(0, W::I32Const(i32::from(parallel)), linker, &mut code);
                code.push(W::LocalGet(0));
                Vec::new()
            }
            Self::Unordered => spliterator::unordered(linker, &mut code),
            Self::IsParallel => {
                pipeline::is_parallel(linker, &mut code);
                Vec::new()
            }
            Self::Spliterator(method) => method.emit(linker, &mut code)?,
            Self::Lines(method) => method.emit(linker, &mut code)?,
            Self::Close => {
                code.extend([W::LocalGet(0), W::Call(linker.stream_helper(Helper::Close))]);
                Vec::new()
            }
            Self::OnClose => pipeline::on_close(linker, &mut code),
            Self::Iterator => long::multi::cursor::create(Stream, linker, &mut code)?,
            Self::HasNext | Self::Next => {
                code.extend(field(instance(Cursor, linker), 0, 0));
                let helper = if matches!(self, Self::Next) {
                    Helper::Take
                } else {
                    Helper::HasNext
                };
                code.push(W::Call(linker.stream_helper(helper)));
                if matches!(self, Self::Next) {
                    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
                    code.extend(exceptions::throw_new(
                        linker.exception(Builtin::NoSuchElementException),
                    ));
                    code.push(W::End);
                    code.extend(field(instance(Cursor, linker), 0, 0));
                    code.extend(pipeline::current(instance(Pipeline, linker)));
                }
                Vec::new()
            }
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

// Collectors and terminal reductions share the null check and the
// left-biased tie handling of BinaryOperator.minBy/maxBy.
fn extreme_operator<R: Read + Seek>(
    max: bool,
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let target = linker.call(
        0,
        &MethodRef {
            class: "java/util/function/BinaryOperator".into(),
            name: if max { "maxBy" } else { "minBy" }.into(),
            descriptor: "(Ljava/util/Comparator;)Ljava/util/function/BinaryOperator;".into(),
        },
        true,
    )?;
    code.extend([W::LocalGet(local), W::Call(target), W::LocalSet(local)]);
    Ok(())
}

fn instance<R: Read + Seek>(class: Class, linker: &mut Linker<R>) -> u32 {
    linker.builtin_instance(Builtin::Streams(class))
}

fn field(class: u32, local: u32, slot: u32) -> [W<'static>; 3] {
    [
        W::LocalGet(local),
        cast(class),
        W::StructGet {
            struct_type_index: class,
            field_index: slot,
        },
    ]
}

fn write(class: u32, local: u32, slot: u32, value: W<'static>) -> [W<'static>; 4] {
    [
        W::LocalGet(local),
        cast(class),
        value,
        W::StructSet {
            struct_type_index: class,
            field_index: slot,
        },
    ]
}

fn cast(class: u32) -> W<'static> {
    W::RefCastNonNull(HeapType::Concrete(class))
}

fn call<R: Read + Seek>(
    owner: &str,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    let class = linker.classes.load(owner)?;
    let reference = MethodRef {
        class: owner.into(),
        name: name.into(),
        descriptor: descriptor.into(),
    };
    Ok(linker
        .virtual_call(0, &reference, linker.classes.is_interface(class))?
        .0)
}

fn construct<R: Read + Seek>(
    class: collections::Class,
    linker: &mut Linker<R>,
) -> Result<(u32, u32)> {
    let owner = linker.builtin_instance(Builtin::Collections(class));
    let reference = MethodRef {
        class: class.name().into(),
        name: "<init>".into(),
        descriptor: "()V".into(),
    };
    let initialize = linker
        .construct(owner, &reference, owner, owner)?
        .context("missing collection constructor")?;
    Ok((owner, initialize))
}

fn references<R: Read + Seek>(linker: &mut Linker<R>) -> Result<u32> {
    linker.classes.load("[Ljava/lang/Object;")?;
    Ok(linker
        .classes
        .reference_array()
        .expect("reference array storage"))
}

pub(super) fn random_source<R: Read + Seek>(
    kind: collections::random::stream::Kind,
    supplier: u32,
    size: Option<W<'static>>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    use collections::random::stream::Kind;
    pipeline::source_with_longs(
        if size.is_some() {
            Stage::SizedGenerate
        } else {
            Stage::LongGenerate
        },
        W::LocalGet(supplier),
        (W::I32Const(0), W::I32Const(0)),
        match size {
            Some(length) => (length, W::I64Const(0)),
            None => (W::I64Const(0), W::I64Const(i64::MAX)),
        },
        linker,
        code,
    );
    match kind {
        Kind::Int => int::wrap(linker, code),
        Kind::Long => long::wrap(linker, code),
        Kind::Double => double::wrap(linker, code),
    }
}

fn primitive_reduce<R: Read + Seek>(
    wrapper: Class,
    identity: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (operator, total) = if identity { (2, 1) } else { (1, 2) };
    let stream = instance(Pipeline, linker);
    let (class, ty, interface, method, signature) = match wrapper {
        IntPipeline => (
            OptionalInt,
            ValType::I32,
            "java/util/function/IntBinaryOperator",
            "applyAsInt",
            "(II)I",
        ),
        DoublePipeline => (
            OptionalDouble,
            ValType::F64,
            "java/util/function/DoubleBinaryOperator",
            "applyAsDouble",
            "(DD)D",
        ),
        _ => unreachable!(),
    };
    let optional = instance(class, linker);
    let take = linker.stream_helper(Helper::Take);
    let operation = call(interface, method, signature, linker)?;
    let value = |code: &mut Vec<W<'static>>| {
        code.extend(field(stream, 0, pipeline::LONG_VALUE));
        code.push(if wrapper == IntPipeline {
            W::I32WrapI64
        } else {
            W::F64ReinterpretI64
        });
    };
    if !identity {
        code.extend([
            W::LocalGet(0),
            W::Call(take),
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::StructNewDefault(optional),
            W::Return,
            W::End,
        ]);
        value(code);
        code.push(W::LocalSet(total));
    }
    pipeline::each(0, take, code, |code| {
        code.extend([W::LocalGet(operator), W::LocalGet(total)]);
        value(code);
        code.extend([W::Call(operation), W::LocalSet(total)]);
    });
    if identity {
        code.push(W::LocalGet(total));
        Ok(vec![])
    } else {
        code.extend([W::I32Const(1), W::LocalGet(total), W::StructNew(optional)]);
        Ok(vec![ty])
    }
}
