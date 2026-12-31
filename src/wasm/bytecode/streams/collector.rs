//! Mutable reduction contracts for reference streams.

use super::super::sam::FUNCTION_CHAIN;
use super::*;
mod flat_mapping;
mod grouping;
mod joining;
mod json;
mod numeric;
mod partition;
mod reducing;
mod summary;
mod teeing;
mod to_map;
mod unmodifiable;

use partition::DOWNSTREAM as PARTITION_DOWNSTREAM;
use to_map::{CUSTOM_MAP, MERGING, UNIQUE};

pub(in crate::wasm::bytecode) const CHARACTERISTICS: &[&str] =
    &["CONCURRENT", "UNORDERED", "IDENTITY_FINISH"];

const COLLECTOR: &str = "()Ljava/util/stream/Collector;";
pub(super) const CHAR_SET: &str = "()Ljava/util/Set;";
pub(super) const SUPPLY: &str = "()Ljava/util/function/Supplier;";
pub(super) const ACCUMULATE: &str = "()Ljava/util/function/BiConsumer;";
pub(super) const COMBINE: &str = "()Ljava/util/function/BinaryOperator;";
pub(super) const FINISH: &str = "()Ljava/util/function/Function;";
const DECLARED: &str = "(Ljava/util/function/Supplier;Ljava/util/function/BiConsumer;Ljava/util/function/BinaryOperator;[Ljava/util/stream/Collector$Characteristics;)Ljava/util/stream/Collector;";
const TRANSFORM: &str = "(Ljava/util/function/Supplier;Ljava/util/function/BiConsumer;Ljava/util/function/BinaryOperator;Ljava/util/function/Function;[Ljava/util/stream/Collector$Characteristics;)Ljava/util/stream/Collector;";
const GROUP_DEFAULT: &str = "(Ljava/util/function/Function;)Ljava/util/stream/Collector;";
const GROUP_DOWNSTREAM: &str =
    "(Ljava/util/function/Function;Ljava/util/stream/Collector;)Ljava/util/stream/Collector;";
const GROUP_FACTORY: &str = "(Ljava/util/function/Function;Ljava/util/function/Supplier;Ljava/util/stream/Collector;)Ljava/util/stream/Collector;";
const COLLECTING_AND_THEN: &str =
    "(Ljava/util/stream/Collector;Ljava/util/function/Function;)Ljava/util/stream/Collector;";
const APPLY: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const APPLY_TWO: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
const ACCEPT_TWO: &str = "(Ljava/lang/Object;Ljava/lang/Object;)V";
pub(super) const IDENTITY_FINISH: &str = "IDENTITY_FINISH";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Adapter {
    Map,
    Filter,
    FlatMap,
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Abstract,
    Field(u32),
    Collection(bool),
    Summary(Class),
    SummaryCallback(Class),
    Partition(bool),
    PartitionCallback(Class),
    Tee,
    TeeCallback(Class),
    Unmodifiable(Class, u32),
    CopyFinish(Class),
    ToCollection,
    CollectingAndThen,
    ApplyChain,
    Of(bool),
    SupplyCollection,
    Add,
    AddAll,
    Identity,
    Values,
    ValueOf,
    JsonFactory(json::Factory),
    JsonCallback(Class),
    Reduction(reducing::Factory),
    ReductionCallback(Class),
    Numeric(numeric::Kind),
    NumericCallback(Class),
    Join(u32),
    JoinCallback(joining::Callback),
    Group(u8, bool),
    GroupCallback(grouping::Callback),
    ToMap(u32),
    ToConcurrentMap(u32),
    MapCallback(to_map::Callback),
    Adapt(Adapter),
    FlatAccumulate,
    FlatAccept,
    AdaptedAccumulate,
}

impl Method {
    runtime_methods! {
        class, name, descriptor => Self;
        (Collector, "of", DECLARED | TRANSFORM) => Self::Of(descriptor == TRANSFORM),
        (Collector, "supplier", SUPPLY) => Self::Abstract,
        (Collector, "accumulator", ACCUMULATE) => Self::Abstract,
        (Collector, "combiner", COMBINE) => Self::Abstract,
        (Collector, "finisher", FINISH) => Self::Abstract,
        (Collector, "characteristics", CHAR_SET) => Self::Abstract,
        (CollectorImpl, "supplier", SUPPLY) => Self::Field(0),
        (CollectorImpl, "accumulator", ACCUMULATE) => Self::Field(1),
        (CollectorImpl, "combiner", COMBINE) => Self::Field(2),
        (CollectorImpl, "finisher", FINISH) => Self::Field(3),
        (CollectorImpl, "characteristics", CHAR_SET) => Self::Field(4),
        (Collectors, "toCollection", "(Ljava/util/function/Supplier;)Ljava/util/stream/Collector;") => Self::ToCollection,
        (Collectors, "collectingAndThen", COLLECTING_AND_THEN) => Self::CollectingAndThen,
        (ChainedFunction, "apply", APPLY) => Self::ApplyChain,
        (Collectors, "toUnmodifiableList", COLLECTOR) => Self::Unmodifiable(ListCopyFinisher,0),
        (Collectors, "toUnmodifiableSet", COLLECTOR) => Self::Unmodifiable(SetCopyFinisher,0),
        (Collectors, "toUnmodifiableMap", UNIQUE | MERGING) => Self::Unmodifiable(MapCopyFinisher,if descriptor==UNIQUE{2}else{3}),
        (ListCopyFinisher | SetCopyFinisher | MapCopyFinisher, "apply", APPLY) => Self::CopyFinish(class),
        (Collectors, "teeing", "(Ljava/util/stream/Collector;Ljava/util/stream/Collector;Ljava/util/function/BiFunction;)Ljava/util/stream/Collector;") => Self::Tee,
        (TeeSupplier, "get", OBJECT) => Self::TeeCallback(class),
        (TeeAccumulator, "accept", ACCEPT_TWO) => Self::TeeCallback(class),
        (TeeCombiner, "apply", APPLY_TWO) => Self::TeeCallback(class),
        (TeeFinisher, "apply", APPLY) => Self::TeeCallback(class),
        (Collectors, "toList" | "toSet", COLLECTOR) => Self::Collection(name == "toSet"),
        (CollectionSupplier, "get", OBJECT) => Self::SupplyCollection,
        (CollectionAccumulator, "accept", "(Ljava/lang/Object;Ljava/lang/Object;)V") => Self::Add,
        (CollectionCombiner, "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;") => Self::AddAll,
        (IdentityFinisher, "apply", "(Ljava/lang/Object;)Ljava/lang/Object;") => Self::Identity,
        (Characteristics, "values", "()[Ljava/util/stream/Collector$Characteristics;") => Self::Values,
        (Characteristics, "valueOf", "(Ljava/lang/String;)Ljava/util/stream/Collector$Characteristics;") => Self::ValueOf,
        (JsonCollectors, "toJsonArray", COLLECTOR) => Self::JsonFactory(json::Factory::Array),
        (JsonCollectors, "toJsonObject", COLLECTOR) => Self::JsonFactory(json::Factory::Entries),
        (JsonCollectors, "toJsonObject", UNIQUE) => Self::JsonFactory(json::Factory::Mapped),
        (JsonCollectors, "groupingBy", GROUP_DEFAULT | GROUP_DOWNSTREAM) => Self::JsonFactory(json::Factory::Group(descriptor == GROUP_DEFAULT)),
        (JsonArraySupplier | JsonObjectSupplier, "get", OBJECT) => Self::JsonCallback(class),
        (JsonArrayAccumulator | JsonEntryAccumulator | JsonMappedAccumulator | JsonGroupAccumulator | JsonGroupEntry, "accept", ACCEPT_TWO) => Self::JsonCallback(class),
        (JsonArrayCombiner | JsonObjectCombiner | JsonGroupCombiner, "apply", APPLY_TWO) => Self::JsonCallback(class),
        (JsonArrayFinish | JsonObjectFinish | JsonGroupFinish, "apply", APPLY) => Self::JsonCallback(class),
        (Collectors, "summingDouble", "(Ljava/util/function/ToDoubleFunction;)Ljava/util/stream/Collector;") => Self::Numeric(numeric::Kind::SumDouble),
        (Collectors, "averagingDouble", "(Ljava/util/function/ToDoubleFunction;)Ljava/util/stream/Collector;") => Self::Numeric(numeric::Kind::AverageDouble),
        (Collectors, "minBy" | "maxBy", "(Ljava/util/Comparator;)Ljava/util/stream/Collector;") => Self::Reduction(reducing::Factory::Extreme(name=="maxBy")),
        (Collectors, "reducing", "(Ljava/util/function/BinaryOperator;)Ljava/util/stream/Collector;") => Self::Reduction(reducing::Factory::Optional),
        (Collectors, "reducing", "(Ljava/lang/Object;Ljava/util/function/BinaryOperator;)Ljava/util/stream/Collector;") => Self::Reduction(reducing::Factory::Seeded),
        (Collectors, "reducing", "(Ljava/lang/Object;Ljava/util/function/Function;Ljava/util/function/BinaryOperator;)Ljava/util/stream/Collector;") => Self::Reduction(reducing::Factory::Mapped),
        (ReductionSupplier, "get", OBJECT) => Self::ReductionCallback(class),
        (ReductionAccumulator, "accept", ACCEPT_TWO) => Self::ReductionCallback(class),
        (ReductionCombiner, "apply", APPLY_TWO) => Self::ReductionCallback(class),
        (ReductionFinisher, "apply", APPLY) => Self::ReductionCallback(class),
        (Collectors, "summarizingInt", "(Ljava/util/function/ToIntFunction;)Ljava/util/stream/Collector;") => Self::Summary(IntSummaryStatistics),
        (Collectors, "summarizingLong", "(Ljava/util/function/ToLongFunction;)Ljava/util/stream/Collector;") => Self::Summary(LongSummaryStatistics),
        (Collectors, "summarizingDouble", "(Ljava/util/function/ToDoubleFunction;)Ljava/util/stream/Collector;") => Self::Summary(DoubleSummaryStatistics),
        (IntStatsSupplier | LongStatsSupplier | DoubleStatsSupplier, "get", OBJECT) => Self::SummaryCallback(class),
        (IntStatsAccumulator | LongStatsAccumulator | DoubleStatsAccumulator, "accept", ACCEPT_TWO) => Self::SummaryCallback(class),
        (IntStatsCombiner | LongStatsCombiner | DoubleStatsCombiner, "apply", APPLY_TWO) => Self::SummaryCallback(class),
        (Collectors, "partitioningBy", "(Ljava/util/function/Predicate;)Ljava/util/stream/Collector;") => Self::Partition(false),
        (Collectors, "partitioningBy", PARTITION_DOWNSTREAM) => Self::Partition(true),
        (PartitionSupplier, "get", OBJECT) => Self::PartitionCallback(class),
        (PartitionAccumulator, "accept", ACCEPT_TWO) => Self::PartitionCallback(class),
        (PartitionCombiner, "apply", APPLY_TWO) => Self::PartitionCallback(class),
        (PartitionFinisher, "apply", APPLY) => Self::PartitionCallback(class),
        (Collectors, "counting", COLLECTOR) => Self::Numeric(numeric::Kind::Count),
        (Collectors, "summingInt", "(Ljava/util/function/ToIntFunction;)Ljava/util/stream/Collector;") => Self::Numeric(numeric::Kind::SumInt),
        (Collectors, "summingLong", "(Ljava/util/function/ToLongFunction;)Ljava/util/stream/Collector;") => Self::Numeric(numeric::Kind::SumLong),
        (Collectors, "averagingInt", "(Ljava/util/function/ToIntFunction;)Ljava/util/stream/Collector;") => Self::Numeric(numeric::Kind::AverageInt),
        (Collectors, "averagingLong", "(Ljava/util/function/ToLongFunction;)Ljava/util/stream/Collector;") => Self::Numeric(numeric::Kind::AverageLong),
        (NumericSupplier, "get", OBJECT) => Self::NumericCallback(class),
        (FloatingSupplier, "get", OBJECT) => Self::NumericCallback(class),
        (NumericAccumulator, "accept", ACCEPT_TWO) => Self::NumericCallback(class),
        (FloatingAccumulator, "accept", ACCEPT_TWO) => Self::NumericCallback(class),
        (NumericCombiner, "apply", APPLY_TWO) => Self::NumericCallback(class),
        (FloatingCombiner, "apply", APPLY_TWO) => Self::NumericCallback(class),
        (NumericFinisher, "apply", APPLY) => Self::NumericCallback(class),
        (FloatingFinisher, "apply", APPLY) => Self::NumericCallback(class),
        (Collectors, "joining", COLLECTOR) => Self::Join(0),
        (Collectors, "joining", "(Ljava/lang/CharSequence;)Ljava/util/stream/Collector;") => Self::Join(1),
        (Collectors, "joining", "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Ljava/util/stream/Collector;") => Self::Join(3),
        (JoinSupplier, "get", OBJECT) => Self::JoinCallback(joining::Callback::Supply),
        (JoinAccumulator, "accept", "(Ljava/lang/Object;Ljava/lang/Object;)V") => Self::JoinCallback(joining::Callback::Accumulate),
        (JoinCombiner, "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;") => Self::JoinCallback(joining::Callback::Combine),
        (JoinFinisher, "apply", "(Ljava/lang/Object;)Ljava/lang/Object;") => Self::JoinCallback(joining::Callback::Finish),
        (Collectors, "groupingBy" | "groupingByConcurrent", GROUP_DEFAULT) => Self::Group(1,name=="groupingByConcurrent"),
        (Collectors, "groupingBy" | "groupingByConcurrent", GROUP_DOWNSTREAM) => Self::Group(2,name=="groupingByConcurrent"),
        (Collectors, "groupingBy" | "groupingByConcurrent", GROUP_FACTORY) => Self::Group(3,name=="groupingByConcurrent"),
        (GroupResultSupplier, "get", OBJECT) => Self::GroupCallback(grouping::Callback::SupplyResult),
        (GroupMapSupplier, "get", OBJECT) => Self::GroupCallback(grouping::Callback::Supply),
        (GroupContainerFactory, "apply", APPLY) => Self::GroupCallback(grouping::Callback::Container),
        (GroupAccumulator | ConcurrentGroupAccumulator, "accept", ACCEPT_TWO) => Self::GroupCallback(grouping::Callback::Accumulate(class==ConcurrentGroupAccumulator)),
        (GroupCombiner, "apply", APPLY_TWO) => Self::GroupCallback(grouping::Callback::Combine),
        (GroupFinisher, "apply", APPLY) => Self::GroupCallback(grouping::Callback::Finish),
        (GroupValueFinisher, "apply", APPLY_TWO) => Self::GroupCallback(grouping::Callback::FinishValue),
        (Collectors, "toConcurrentMap", UNIQUE) => Self::ToConcurrentMap(2),
        (Collectors, "toConcurrentMap", MERGING) => Self::ToConcurrentMap(3),
        (Collectors, "toConcurrentMap", CUSTOM_MAP) => Self::ToConcurrentMap(4),
        (ConcurrentMapSupplier, "get", OBJECT) => Self::MapCallback(to_map::Callback::ConcurrentSupply),
        (Collectors, "toMap", UNIQUE) => Self::ToMap(2),
        (Collectors, "toMap", MERGING) => Self::ToMap(3),
        (Collectors, "toMap", CUSTOM_MAP) => Self::ToMap(4),
        (UniqueMapAccumulator | MergingMapAccumulator, "accept", ACCEPT_TWO) => Self::MapCallback(to_map::Callback::Accumulate { unique: class == UniqueMapAccumulator }),
        (UniqueMapCombiner, "apply", APPLY_TWO) => Self::MapCallback(to_map::Callback::CombineUnique),
        (DuplicateMapValueMerger, "apply", APPLY_TWO) => Self::MapCallback(to_map::Callback::RejectDuplicate),
        (Collectors, "mapping", GROUP_DOWNSTREAM) => Self::Adapt(Adapter::Map),
        (Collectors, "filtering", "(Ljava/util/function/Predicate;Ljava/util/stream/Collector;)Ljava/util/stream/Collector;") => Self::Adapt(Adapter::Filter),
        (Collectors, "flatMapping", GROUP_DOWNSTREAM) => Self::Adapt(Adapter::FlatMap),
        (FlatAccumulator, "accept", ACCEPT_TWO) => Self::FlatAccumulate,
        (FlatConsumer, "accept", "(Ljava/lang/Object;)V") => Self::FlatAccept,
        (AdaptedAccumulator, "accept", ACCEPT_TWO) => Self::AdaptedAccumulate,
    }

    pub fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(class, name, descriptor)
    }

    pub fn flags(self) -> u16 {
        match self {
            Self::Abstract => ABSTRACT,
            Self::Of(_) => STATIC | VARARGS,
            Self::Collection(_)
            | Self::Unmodifiable(_, _)
            | Self::Summary(_)
            | Self::Partition(_)
            | Self::Tee
            | Self::ToCollection
            | Self::CollectingAndThen
            | Self::JsonFactory(_)
            | Self::Reduction(_)
            | Self::Numeric(_)
            | Self::Join(_)
            | Self::Group(_, _)
            | Self::ToConcurrentMap(_)
            | Self::ToMap(_)
            | Self::Adapt(_)
            | Self::Values
            | Self::ValueOf => STATIC,
            _ => 0,
        }
    }

    pub fn since(self) -> u16 {
        match self {
            Self::Tee | Self::TeeCallback(_) => 12,
            Self::Adapt(Adapter::Filter | Adapter::FlatMap)
            | Self::FlatAccumulate
            | Self::FlatAccept => 9,
            Self::Unmodifiable(_, _) | Self::CopyFinish(_) => 10,
            _ => 8,
        }
    }

    pub fn emit<R: Read + Seek>(
        self,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let mut locals = Vec::new();
        match self {
            Self::Abstract => code.push(W::Unreachable),
            Self::Field(slot) => code.extend(field(instance(CollectorImpl, linker), 0, slot)),
            Self::Unmodifiable(class, params) => {
                unmodifiable::factory(class, params, linker, &mut code)?
            }
            Self::CopyFinish(class) => locals = unmodifiable::finish(class, linker, &mut code)?,
            Self::Summary(stats) => summary::factory(stats, linker, &mut code)?,
            Self::SummaryCallback(class) => locals = summary::callback(class, linker, &mut code)?,
            Self::Partition(downstream) => {
                locals = partition::factory(downstream, linker, &mut code)?
            }
            Self::PartitionCallback(class) => {
                locals = partition::callback(class, linker, &mut code)?
            }
            Self::Tee => locals = teeing::factory(linker, &mut code)?,
            Self::TeeCallback(class) => locals = teeing::callback(class, linker, &mut code)?,
            Self::Collection(set) => {
                code.extend([
                    W::I32Const(i32::from(set)),
                    W::StructNew(instance(CollectionSupplier, linker)),
                ]);
                emit_collection(set, 0, linker, &mut code)?;
                locals.push(PAYLOAD);
            }
            Self::ToCollection => {
                nonnull(0, linker, &mut code);
                code.push(W::LocalGet(0));
                emit_collection(false, 1, linker, &mut code)?;
                locals.push(PAYLOAD);
            }
            Self::CollectingAndThen => locals = collecting_and_then(linker, &mut code)?,
            Self::ApplyChain => apply_chain(linker, &mut code)?,
            Self::Of(finisher) => locals = emit_of(finisher, linker, &mut code)?,
            Self::SupplyCollection => {
                code.extend(field(instance(CollectionSupplier, linker), 0, 0));
                code.extend([W::If(BlockType::Result(PAYLOAD))]);
                new_collection(collections::Class::HashSet, 1, linker, &mut code)?;
                code.extend([W::LocalGet(1), W::Else]);
                new_collection(collections::Class::ArrayList, 1, linker, &mut code)?;
                code.extend([W::LocalGet(1), W::End]);
                locals.push(PAYLOAD);
            }
            Self::Add | Self::AddAll => {
                let (name, signature) = if matches!(self, Self::Add) {
                    ("add", "(Ljava/lang/Object;)Z")
                } else {
                    ("addAll", "(Ljava/util/Collection;)Z")
                };
                let collection = linker.classes.load(COLLECTION)?;
                code.push(W::LocalGet(1));
                linker.checked_cast(collection, 3, &mut code);
                code.push(W::LocalGet(2));
                if matches!(self, Self::AddAll) {
                    linker.checked_cast(collection, 3, &mut code);
                }
                code.extend([W::Call(call(COLLECTION, name, signature, linker)?), W::Drop]);
                if matches!(self, Self::AddAll) {
                    code.push(W::LocalGet(1));
                }
                locals.push(PAYLOAD);
            }
            Self::Identity => code.push(W::LocalGet(1)),
            Self::Values => {
                super::super::enums::values(Builtin::Streams(Characteristics), linker, &mut code)?
            }
            Self::ValueOf => {
                super::super::enums::value_of(Builtin::Streams(Characteristics), linker, &mut code)
            }
            Self::Reduction(factory) => factory.emit(linker, &mut code)?,
            Self::ReductionCallback(class) => {
                locals = reducing::callback(class, linker, &mut code)?
            }
            Self::Numeric(kind) => kind.factory(linker, &mut code)?,
            Self::NumericCallback(class) => locals = numeric::callback(class, linker, &mut code)?,
            Self::Join(params) => joining::factory(params, linker, &mut code)?,
            Self::JsonFactory(factory) => locals = factory.emit(linker, &mut code)?,
            Self::JsonCallback(class) => locals = json::callback(class, linker, &mut code)?,
            Self::JoinCallback(callback) => locals = callback.emit(linker, &mut code)?,
            Self::Group(params, concurrent) => {
                locals = grouping::factory(params, concurrent, linker, &mut code)?
            }
            Self::GroupCallback(callback) => locals = callback.emit(linker, &mut code)?,
            Self::ToConcurrentMap(params) => {
                locals = to_map::concurrent_factory(params, linker, &mut code)?
            }
            Self::ToMap(params) => to_map::factory(params, linker, &mut code)?,
            Self::MapCallback(callback) => locals = callback.emit(linker, &mut code)?,
            Self::Adapt(adapter) => locals = adapt(adapter, linker, &mut code)?,
            Self::FlatAccumulate => locals = flat_mapping::accumulate(linker, &mut code)?,
            Self::FlatAccept => locals = flat_mapping::accept(linker, &mut code)?,
            Self::AdaptedAccumulate => adapted_accumulate(linker, &mut code)?,
        }
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

pub(in crate::wasm::bytecode) fn function_chain<R: Read + Seek>(
    compose: bool,
    linker: &mut Linker<R>,
    mut code: Vec<W<'static>>,
) -> Body {
    nonnull(1, linker, &mut code);
    let (first, second) = if compose { (1, 0) } else { (0, 1) };
    code.extend([
        W::LocalGet(first),
        W::LocalGet(second),
        W::StructNew(instance(ChainedFunction, linker)),
        W::End,
    ]);
    Body::new([], code)
}

fn apply_chain<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) -> Result<()> {
    let chain = instance(ChainedFunction, linker);
    let apply = call(FUNCTION, "apply", APPLY, linker)?;
    code.extend(field(chain, 0, 1));
    code.extend(field(chain, 0, 0));
    code.extend([W::LocalGet(1), W::Call(apply), W::Call(apply)]);
    Ok(())
}

fn collecting_and_then<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const FLAGS: u32 = 2;
    const SET: &str = "java/util/Set";
    const ELEMENT: &str = "(Ljava/lang/Object;)Z";
    nonnull(0, linker, code);
    code.extend([
        W::LocalGet(0),
        W::Call(call(Collector.name(), "characteristics", CHAR_SET, linker)?),
        W::LocalTee(FLAGS),
    ]);
    characteristic(IDENTITY_FINISH, linker, code);
    code.extend([
        W::Call(call(SET, "contains", ELEMENT, linker)?),
        W::If(BlockType::Empty),
        W::LocalGet(FLAGS),
        W::Call(call(SET, "size", "()I", linker)?),
        W::I32Const(1),
        W::I32Eq,
        W::If(BlockType::Result(PAYLOAD)),
        W::Call(empty_set(linker)?),
        W::Else,
        W::LocalGet(FLAGS),
        W::Call(static_method(
            "java/util/EnumSet",
            "copyOf",
            "(Ljava/util/Collection;)Ljava/util/EnumSet;",
            linker,
        )?),
        W::LocalTee(FLAGS),
    ]);
    characteristic(IDENTITY_FINISH, linker, code);
    code.extend([
        W::Call(call(SET, "remove", ELEMENT, linker)?),
        W::Drop,
        W::LocalGet(FLAGS),
    ]);
    unmodifiable_set(linker, code)?;
    code.extend([W::End, W::LocalSet(FLAGS), W::End]);
    for (method, descriptor) in [
        ("supplier", SUPPLY),
        ("accumulator", ACCUMULATE),
        ("combiner", COMBINE),
        ("finisher", FINISH),
    ] {
        code.extend([
            W::LocalGet(0),
            W::Call(call(Collector.name(), method, descriptor, linker)?),
        ]);
    }
    code.extend([
        W::LocalGet(1),
        W::Call(call(FUNCTION, "andThen", FUNCTION_CHAIN, linker)?),
        W::LocalGet(FLAGS),
        W::StructNew(instance(CollectorImpl, linker)),
    ]);
    Ok(vec![PAYLOAD])
}

fn adapt<R: Read + Seek>(
    adapter: Adapter,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    nonnull(1, linker, code);
    code.extend([
        W::LocalGet(1),
        W::Call(call(Collector.name(), "accumulator", ACCUMULATE, linker)?),
        W::LocalSet(2),
        W::LocalGet(1),
        W::Call(call(Collector.name(), "supplier", SUPPLY, linker)?),
    ]);
    let class = match adapter {
        Adapter::FlatMap => FlatAccumulator,
        Adapter::Filter | Adapter::Map => {
            code.push(W::I32Const(i32::from(matches!(adapter, Adapter::Filter))));
            AdaptedAccumulator
        }
    };
    code.extend([
        W::LocalGet(0),
        W::LocalGet(2),
        W::StructNew(instance(class, linker)),
    ]);
    for (method, descriptor) in [
        ("combiner", COMBINE),
        ("finisher", FINISH),
        ("characteristics", CHAR_SET),
    ] {
        code.extend([
            W::LocalGet(1),
            W::Call(call(Collector.name(), method, descriptor, linker)?),
        ]);
    }
    code.push(W::StructNew(instance(CollectorImpl, linker)));
    Ok(vec![PAYLOAD])
}

fn adapted_accumulate<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let adapter = instance(AdaptedAccumulator, linker);
    code.extend(field(adapter, 0, 0));
    code.push(W::If(BlockType::Empty));
    code.extend(field(adapter, 0, 1));
    code.extend([
        W::LocalGet(2),
        W::Call(call(PREDICATE, "test", "(Ljava/lang/Object;)Z", linker)?),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::Return,
        W::End,
        W::Else,
    ]);
    code.extend(field(adapter, 0, 1));
    code.extend([
        W::LocalGet(2),
        W::Call(call(FUNCTION, "apply", APPLY, linker)?),
        W::LocalSet(2),
        W::End,
    ]);
    code.extend(field(adapter, 0, 2));
    code.extend([
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(call(BI_CONSUMER, "accept", ACCEPT_TWO, linker)?),
    ]);
    Ok(())
}

pub(super) fn new_collection<R: Read + Seek>(
    class: collections::Class,
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let (class, init) = construct(class, linker)?;
    code.extend([
        W::StructNewDefault(class),
        W::LocalTee(local),
        W::Call(init),
    ]);
    Ok(())
}

pub(super) fn characteristic<R: Read + Seek>(
    name: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let builtin = Builtin::Streams(Characteristics);
    let field = linker.object_constant(builtin, name);
    code.extend([
        W::Call(linker.initialize(field.owner)),
        W::GlobalGet(field.index),
    ]);
}

fn emit_collection<R: Read + Seek>(
    unordered: bool,
    set: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    for class in [CollectionAccumulator, CollectionCombiner, IdentityFinisher] {
        code.push(W::StructNewDefault(instance(class, linker)));
    }
    new_collection(collections::Class::HashSet, set, linker, code)?;
    let add = call("java/util/HashSet", "add", "(Ljava/lang/Object;)Z", linker)?;
    code.push(W::LocalGet(set));
    characteristic(IDENTITY_FINISH, linker, code);
    code.extend([W::Call(add), W::Drop]);
    if unordered {
        code.push(W::LocalGet(set));
        characteristic("UNORDERED", linker, code);
        code.extend([W::Call(add), W::Drop]);
    }
    finish_factory(set, linker, code)
}

fn emit_of<R: Read + Seek>(
    finisher: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (flags, set, index) = if finisher { (4, 5, 6) } else { (3, 4, 5) };
    for param in 0..=flags {
        nonnull(param, linker, code);
    }
    code.extend((0..3).map(W::LocalGet));
    code.push(if finisher {
        W::LocalGet(3)
    } else {
        W::StructNewDefault(instance(IdentityFinisher, linker))
    });
    new_collection(collections::Class::HashSet, set, linker, code)?;
    let add = call("java/util/HashSet", "add", "(Ljava/lang/Object;)Z", linker)?;
    if !finisher {
        code.push(W::LocalGet(set));
        characteristic(IDENTITY_FINISH, linker, code);
        code.extend([W::Call(add), W::Drop]);
    }
    let array = references(linker)?;
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(index),
        W::LocalGet(flags),
        cast(array),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(set),
        W::LocalGet(flags),
        cast(array),
        W::LocalGet(index),
        W::ArrayGet(array),
    ]);
    exceptions::check_nonnull(
        code,
        flags + 3,
        linker.exception(Builtin::NullPointerException),
    );
    code.extend([
        W::Call(add),
        W::Drop,
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(index),
        W::Br(0),
        W::End,
        W::End,
    ]);
    finish_factory(set, linker, code)?;
    Ok(vec![PAYLOAD, ValType::I32, PAYLOAD])
}

fn identity_finish<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.push(W::StructNewDefault(instance(IdentityFinisher, linker)));
    characteristic(IDENTITY_FINISH, linker, code);
    code.extend([
        W::Call(static_method(
            "java/util/Collections",
            "singleton",
            "(Ljava/lang/Object;)Ljava/util/Set;",
            linker,
        )?),
        W::StructNew(instance(CollectorImpl, linker)),
    ]);
    Ok(())
}

fn finish_factory<R: Read + Seek>(
    set: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.push(W::LocalGet(set));
    unmodifiable_set(linker, code)?;
    code.push(W::StructNew(instance(CollectorImpl, linker)));
    Ok(())
}

fn unmodifiable_set<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let owner = linker.classes.load("java/util/Collections")?;
    let wrap = MethodRef {
        class: "java/util/Collections".into(),
        name: "unmodifiableSet".into(),
        descriptor: "(Ljava/util/Set;)Ljava/util/Set;".into(),
    };
    code.push(W::Call(linker.call(owner, &wrap, false)?));
    Ok(())
}

fn empty_set<R: Read + Seek>(linker: &mut Linker<R>) -> Result<u32> {
    static_method("java/util/Collections", "emptySet", CHAR_SET, linker)
}

fn static_method<R: Read + Seek>(
    class: &str,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    let owner = linker.classes.load(class)?;
    linker.call(
        owner,
        &MethodRef {
            class: class.into(),
            name: name.into(),
            descriptor: descriptor.into(),
        },
        false,
    )
}
