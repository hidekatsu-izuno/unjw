//! Reference-valued Java maps backed by WasmGC hash buckets and linked entries.

mod abstract_map;
pub(super) mod checked;
pub(in crate::wasm::bytecode) use checked::BASE as CHECKED_BASE;
mod concurrent;
mod defaults;
mod entry_comparator;
pub(in crate::wasm::bytecode) mod hashtable;
pub(in crate::wasm::bytecode) mod identity;
mod immutable;
mod linked;
mod partition;
mod properties;
pub(super) mod reverse_sorted;
mod set_from_map;
mod synchronized;
mod table;
mod traversal;
mod unmodifiable;
mod views;
mod weak;
pub(in crate::wasm::bytecode) mod wire;

pub(in crate::wasm::bytecode) use concurrent::{Reservation, ReservationBody};
pub(super) use concurrent::{
    FIELDS as CONCURRENT_FIELDS, TRAVERSER_FIELDS as CONCURRENT_TRAVERSER_FIELDS,
};
use entry_comparator::{COMPARE as ENTRY_COMPARE, NATURAL, WITH_COMPARATOR};
pub(super) use identity::spliterator::FIELDS as IDENTITY_SPLITERATOR_FIELDS;
pub(super) use linked::FIELDS as LINKED_FIELDS;
pub(in crate::wasm::bytecode) use properties::{
    DEFAULTS as PROPERTY_DEFAULTS, defaults_field_access, prepared_load,
};
pub(in crate::wasm::bytecode) use table::Helper;
pub(super) use table::raw_hash;
use table::{ConcurrentOperation, TableOperation};
use views::Iteration;
pub(super) use weak::{
    ENTRY_FIELDS as WEAK_ENTRY_FIELDS, FIELDS as WEAK_FIELDS,
    ITERATOR_FIELDS as WEAK_ITERATOR_FIELDS, SPLITERATOR_FIELDS as WEAK_SPLITERATOR_FIELDS,
};

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::java::classfile::{ABSTRACT, FINAL, MethodRef, PROTECTED, PUBLIC, STATIC};

use super::{Class, Class::*, HAS_NEXT, ITERATOR, NEXT};
use crate::wasm::bytecode::{
    Body,
    exceptions::{self, Builtin, PAYLOAD},
    link::{Linker, NULL_REF},
};

const TABLE: u32 = 0;
const SIZE: u32 = 1;
const MOD_COUNT: u32 = 2;
const THRESHOLD: u32 = 3;
const LOAD_FACTOR: u32 = 4;
const KEYS: u32 = 5;
const VALUES: u32 = 6;
const ENTRIES: u32 = 7;
const NODE_HASH: u32 = 0;
const NODE_KEY: u32 = 1;
const NODE_VALUE: u32 = 2;
const NODE_NEXT: u32 = 3;
const MAX_CAPACITY: i32 = 1 << 30;
const DEFAULT_LOAD: f32 = 0.75;

pub(super) const FIELDS: &[ValType] = &[
    PAYLOAD,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::F32,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
];
pub(super) const NODE_FIELDS: &[ValType] = &[ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD];
pub(super) const ITERATOR_FIELDS: &[ValType] = &[
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I32,
];

const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const HAS: &str = "(Ljava/lang/Object;)Z";
const PAIR: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
const MATCH: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Z";
const REPLACE: &str = "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Z";
const MAP: &str = "(Ljava/util/Map;)V";
const SET_VIEW: &str = "()Ljava/util/Set;";
const COLLECTION_VIEW: &str = "()Ljava/util/Collection;";
const SEQ_SET: &str = "()Ljava/util/SequencedSet;";
const SEQ_COLLECTION: &str = "()Ljava/util/SequencedCollection;";
const SEQ_MAP: &str = "()Ljava/util/SequencedMap;";
const ENTRY: &str = "()Ljava/util/Map$Entry;";
const FOR_EACH: &str = "(Ljava/util/function/BiConsumer;)V";
const REPLACE_ALL: &str = "(Ljava/util/function/BiFunction;)V";
const COMPUTE_FUNCTION: &str =
    "(Ljava/lang/Object;Ljava/util/function/Function;)Ljava/lang/Object;";
const COMPUTE_BINARY: &str =
    "(Ljava/lang/Object;Ljava/util/function/BiFunction;)Ljava/lang/Object;";
const MERGE: &str =
    "(Ljava/lang/Object;Ljava/lang/Object;Ljava/util/function/BiFunction;)Ljava/lang/Object;";

#[derive(Clone, Copy, Eq, PartialEq)]
pub(in crate::wasm::bytecode) enum Projection {
    Key,
    Value,
    Entry,
}

impl Projection {
    fn field(self) -> u32 {
        match self {
            Self::Key => KEYS,
            Self::Value => VALUES,
            Self::Entry => ENTRIES,
        }
    }

    fn class(self) -> Class {
        match self {
            Self::Key => HashKeys,
            Self::Value => HashValues,
            Self::Entry => HashEntries,
        }
    }

    fn identity_class(self) -> Class {
        match self {
            Self::Key => IdentityKeys,
            Self::Value => IdentityValues,
            Self::Entry => IdentityEntries,
        }
    }

    fn linked_class(self) -> Class {
        match self {
            Self::Key => LinkedKeys,
            Self::Value => LinkedValues,
            Self::Entry => LinkedEntries,
        }
    }

    fn from_view(class: Class) -> Self {
        match class {
            HashKeys | LinkedKeys | SequencedKeys | IdentityKeys | HashtableKeys => Self::Key,
            HashValues | LinkedValues | SequencedValues | IdentityValues | HashtableValues => {
                Self::Value
            }
            _ => Self::Entry,
        }
    }

    fn sequenced_view(self) -> (&'static str, &'static str) {
        match self {
            Self::Key => ("sequencedKeySet", SEQ_SET),
            Self::Value => ("sequencedValues", SEQ_COLLECTION),
            Self::Entry => ("sequencedEntrySet", SEQ_SET),
        }
    }

    fn ordinary_view(self) -> (&'static str, &'static str) {
        match self {
            Self::Key => ("keySet", SET_VIEW),
            Self::Value => ("values", COLLECTION_VIEW),
            Self::Entry => ("entrySet", SET_VIEW),
        }
    }

    fn sequenced_class(self) -> Class {
        match self {
            Self::Key => SequencedKeys,
            Self::Value => SequencedValues,
            Self::Entry => SequencedEntries,
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(in crate::wasm::bytecode) enum Key {
    Get,
    Contains,
    Default,
    Put,
    PutIfAbsent,
    Remove,
    RemoveMatch,
    Replace,
    ReplaceMatch,
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(in crate::wasm::bytecode) enum Compute {
    Absent,
    Present,
    Always,
    Merge,
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum EntryFields {
    Node,
    Hashtable,
    Snapshot,
    Simple,
    Tree,
}

impl EntryFields {
    fn key(self) -> u32 {
        if matches!(self, Self::Node | Self::Hashtable) {
            NODE_KEY
        } else {
            0
        }
    }

    fn access(self) -> u16 {
        if matches!(self, Self::Simple | Self::Hashtable | Self::Tree) {
            PUBLIC
        } else {
            PUBLIC | FINAL
        }
    }

    fn value(self) -> u32 {
        if matches!(self, Self::Tree) {
            super::tree_map::VALUE
        } else {
            self.key() + 1
        }
    }

    fn for_class(class: Class) -> Self {
        match class {
            HashNode | ConcurrentNode => Self::Node,
            HashtableEntry => Self::Hashtable,
            EntrySnapshot => Self::Snapshot,
            TreeMapEntry => Self::Tree,
            _ => Self::Simple,
        }
    }
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Abstract,
    AbstractInit,
    AbstractOp(abstract_map::Op),
    Partition(partition::Method),
    AbstractEmpty,
    AbstractString,
    EntryComparatorFactory(bool, bool),
    CompareEntries,
    Concurrent(concurrent::Method),
    Hashtable(hashtable::Method),
    Properties(properties::Method),
    Identity(identity::Method),
    IdentitySpliterator(identity::spliterator::Method),
    Immutable(immutable::Method),
    SetFromMap(set_from_map::Method),
    Synchronized(synchronized::Method),
    Weak(weak::Method),
    Unmodifiable(unmodifiable::Method),
    Checked(checked::Method),
    ReverseSorted(reverse_sorted::Method),
    DefaultKey(Key),
    DefaultCompute(Compute),
    DefaultTraverse(bool),
    Init {
        capacity: bool,
        factor: bool,
        copy: bool,
        ordered: bool,
    },
    ExpectedSize(bool),
    KeepEldest,
    Unsupported(bool),
    Reversed(bool),
    ReverseSetBridge,
    Position(bool),
    EdgeEntry {
        last: bool,
        remove: bool,
    },
    ReverseView(Projection),
    ReverseCollection(Projection),
    CollectionEdge {
        projection: Projection,
        last: bool,
        remove: bool,
    },
    ReverseDelegate(&'static str, &'static str),
    Traverse(traversal::Op),
    Apply(Key),
    Compute(Compute),
    Clone,
    PutAll,
    Size(bool),
    Clear,
    View(Projection),
    SequencedView(Projection),
    DefaultView(Projection),
    DefaultViewOperation(Projection, &'static str, &'static str),
    DefaultViewReverse(Projection),
    DefaultViewEdge {
        projection: Projection,
        last: bool,
        remove: bool,
    },
    Iterate(Projection, bool),
    ViewDelegate(&'static str, &'static str),
    ViewContains(Projection),
    ViewRemove(Projection, bool),
    IterNext,
    IterHasNext,
    IterRemove,
    EntryRead(bool, EntryFields),
    EntrySet(EntryFields),
    EntryEquals(EntryFields),
    EntryHash(EntryFields),
    EntryInit(bool),
    EntryText(EntryFields),
    HashCode,
    Equals,
}

impl Method {
    runtime_methods! {
        class, name, descriptor => Self;
        (Map, "get" | "remove", GET) => Self::Abstract,
        (Map, "containsKey" | "containsValue", HAS) => Self::Abstract,
        (Map, "put", PAIR) => Self::Abstract,
        (Map, "getOrDefault", PAIR) => Self::DefaultKey(Key::Default),
        (Map, "putIfAbsent", PAIR) => Self::DefaultKey(Key::PutIfAbsent),
        (Map, "replace", PAIR) => Self::DefaultKey(Key::Replace),
        (Map, "remove", MATCH) => Self::DefaultKey(Key::RemoveMatch),
        (Map, "replace", REPLACE) => Self::DefaultKey(Key::ReplaceMatch),
        (Map, "computeIfAbsent", COMPUTE_FUNCTION) => Self::DefaultCompute(Compute::Absent),
        (Map, "computeIfPresent", COMPUTE_BINARY) => Self::DefaultCompute(Compute::Present),
        (Map, "compute", COMPUTE_BINARY) => Self::DefaultCompute(Compute::Always),
        (Map, "merge", MERGE) => Self::DefaultCompute(Compute::Merge),
        (Map, "putAll", MAP) => Self::Abstract,
        (Map, "size" | "hashCode", "()I") => Self::Abstract,
        (Map, "isEmpty", "()Z") => Self::Abstract,
        (Map, "equals", HAS) => Self::Abstract,
        (Map, "clear", "()V") => Self::Abstract,
        (Map | SortedMap, "keySet" | "entrySet", SET_VIEW) => Self::Abstract,
        (Map | SortedMap, "values", COLLECTION_VIEW) => Self::Abstract,
        (Map, "forEach", FOR_EACH) => Self::DefaultTraverse(false),
        (Map, "replaceAll", REPLACE_ALL) => Self::DefaultTraverse(true),
        (SequencedMap, "reversed", SEQ_MAP) => Self::Abstract,
        (SequencedMap, "firstEntry" | "lastEntry" | "pollFirstEntry" | "pollLastEntry", ENTRY) => Self::EdgeEntry {
            last: matches!(name, "lastEntry" | "pollLastEntry"),
            remove: matches!(name, "pollFirstEntry" | "pollLastEntry"),
        },
        (SequencedMap | SortedMap | ConcurrentSkipListMap, "putFirst" | "putLast", PAIR) => Self::Unsupported(true),
        (SequencedMap, "sequencedKeySet" | "sequencedEntrySet", SEQ_SET) => Self::DefaultView(if name == "sequencedKeySet" { Projection::Key } else { Projection::Entry }),
        (SequencedMap, "sequencedValues", SEQ_COLLECTION) => Self::DefaultView(Projection::Value),
        (SequencedCollection, "reversed", SEQ_COLLECTION) => Self::Abstract,
        (SequencedSet, "reversed", SEQ_SET) => Self::Abstract,
        (SequencedSet, "reversed", SEQ_COLLECTION) => Self::ReverseSetBridge,
        (MapEntry, "getKey" | "getValue", NEXT) => Self::Abstract,
        (MapEntry, "setValue", GET) => Self::Abstract,
        (MapEntry, "equals", HAS) => Self::Abstract,
        (MapEntry, "hashCode", "()I") => Self::Abstract,
        (MapEntry, "comparingByKey" | "comparingByValue", NATURAL | WITH_COMPARATOR) =>
            Self::EntryComparatorFactory(name == "comparingByKey", descriptor == WITH_COMPARATOR),
        (EntryComparator, "compare", ENTRY_COMPARE) => Self::CompareEntries,
        (CollectorPartition | PartitionEntries | PartitionKeys | PartitionValues, "size", "()I") => Self::Partition(partition::Method::Size),
        (CollectorPartition, "get", GET) => Self::Partition(partition::Method::Key(true)),
        (CollectorPartition, "containsKey", HAS) => Self::Partition(partition::Method::Key(false)),
        (CollectorPartition, "containsValue", HAS) => Self::Partition(partition::Method::ContainsValue),
        (CollectorPartition, "put", PAIR) => Self::Unsupported(false),
        (CollectorPartition, "putAll", MAP) => Self::Partition(partition::Method::PutAll),
        (CollectorPartition, "remove", GET) => Self::Partition(partition::Method::Remove),
        (CollectorPartition | PartitionKeys | PartitionValues | PartitionEntries, "clear", "()V") => Self::Unsupported(false),
        (CollectorPartition, "keySet", SET_VIEW) => Self::Partition(partition::Method::View(PartitionKeys)),
        (CollectorPartition, "values", COLLECTION_VIEW) => Self::Partition(partition::Method::View(PartitionValues)),
        (CollectorPartition, "entrySet", SET_VIEW) => Self::Partition(partition::Method::View(PartitionEntries)),
        (PartitionKeys | PartitionValues | PartitionEntries, "iterator", ITERATOR) => Self::Partition(partition::Method::Iterate(class)),
        (PartitionIterator, "hasNext", HAS_NEXT) => Self::Partition(partition::Method::Next(false)),
        (PartitionIterator, "next", NEXT) => Self::Partition(partition::Method::Next(true)),
        (AbstractMap, "<init>", "()V") => Self::AbstractInit,
        (AbstractMap, "size", "()I") => Self::AbstractOp(abstract_map::Op::Size),
        (AbstractMap, "entrySet", SET_VIEW) => Self::Abstract,
        (AbstractMap, "containsKey", HAS) => Self::AbstractOp(abstract_map::Op::ContainsKey),
        (AbstractMap, "containsValue", HAS) => Self::AbstractOp(abstract_map::Op::ContainsValue),
        (AbstractMap, "get", GET) => Self::AbstractOp(abstract_map::Op::Get),
        (AbstractMap, "remove", GET) => Self::AbstractOp(abstract_map::Op::Remove),
        (AbstractMap, "clear", "()V") => Self::AbstractOp(abstract_map::Op::Clear),
        (AbstractMap, "put", PAIR) => Self::Unsupported(false),
        (AbstractMap, "putAll", MAP) => Self::AbstractOp(abstract_map::Op::PutAll),
        (AbstractMap, "keySet", SET_VIEW) => Self::AbstractOp(abstract_map::Op::Keys),
        (AbstractMap, "values", COLLECTION_VIEW) => Self::AbstractOp(abstract_map::Op::Values),
        (AbstractMap, "clone", NEXT) => Self::AbstractOp(abstract_map::Op::Clone),
        (AbstractMap | ConcurrentSkipListMap, "isEmpty", "()Z") => Self::AbstractEmpty,
        (AbstractMap | ConcurrentHashMap, "toString", "()Ljava/lang/String;") => Self::AbstractString,
        (AbstractMap | ConcurrentHashMap, "hashCode", "()I") => Self::HashCode,
        (AbstractMap | ConcurrentSkipListMap | ConcurrentHashMap, "equals", HAS) => Self::Equals,
        (HashMap | LinkedHashMap, "<init>", "()V" | "(I)V" | "(IF)V" | MAP) => Self::Init { capacity: matches!(descriptor, "(I)V" | "(IF)V"), factor: descriptor == "(IF)V", copy: descriptor == MAP, ordered: false },
        (LinkedHashMap, "<init>", "(IFZ)V") => Self::Init { capacity: true, factor: true, copy: false, ordered: true },
        (HashMap, "newHashMap", "(I)Ljava/util/HashMap;") => Self::ExpectedSize(false),
        (LinkedHashMap, "newLinkedHashMap", "(I)Ljava/util/LinkedHashMap;") => Self::ExpectedSize(true),
        (LinkedHashMap, "removeEldestEntry", "(Ljava/util/Map$Entry;)Z") => Self::KeepEldest,
        (LinkedHashMap | ReversedLinkedMap, "reversed", SEQ_MAP) => Self::Reversed(class == ReversedLinkedMap),
        (LinkedHashMap, "putFirst" | "putLast", PAIR) => Self::Position(name == "putLast"),
        (LinkedHashMap, "sequencedKeySet" | "sequencedEntrySet", SEQ_SET) => Self::SequencedView(if name == "sequencedKeySet" { Projection::Key } else { Projection::Entry }),
        (LinkedHashMap, "sequencedValues", SEQ_COLLECTION) => Self::SequencedView(Projection::Value),
        (ReversedLinkedMap, "firstEntry" | "lastEntry" | "pollFirstEntry" | "pollLastEntry", ENTRY) => Self::ReverseDelegate(
            match name { "firstEntry" => "lastEntry", "lastEntry" => "firstEntry", "pollFirstEntry" => "pollLastEntry", _ => "pollFirstEntry" },
            ENTRY,
        ),
        (ReversedLinkedMap, "putFirst" | "putLast", PAIR) => Self::ReverseDelegate(if name == "putFirst" { "putLast" } else { "putFirst" }, PAIR),
        (ReversedLinkedMap, "keySet", SET_VIEW) => Self::ReverseView(Projection::Key),
        (ReversedLinkedMap, "values", COLLECTION_VIEW) => Self::ReverseView(Projection::Value),
        (ReversedLinkedMap, "entrySet", SET_VIEW) => Self::ReverseView(Projection::Entry),
        (HashMap | LinkedHashMap | ReversedLinkedMap, "forEach", FOR_EACH) => Self::Traverse(traversal::Op::Visit),
        (HashMap | LinkedHashMap | ReversedLinkedMap, "replaceAll", REPLACE_ALL) => Self::Traverse(traversal::Op::Replace),
        (HashMap | LinkedHashMap, "get", GET) => Self::Apply(Key::Get),
        (HashMap, "containsKey", HAS) => Self::Apply(Key::Contains),
        (HashMap | LinkedHashMap, "containsValue", HAS) => Self::Traverse(traversal::Op::Contains),
        (HashMap | LinkedHashMap, "getOrDefault", PAIR) => Self::Apply(Key::Default),
        (HashMap, "put", PAIR) => Self::Apply(Key::Put),
        (HashMap, "putIfAbsent", PAIR) => Self::Apply(Key::PutIfAbsent),
        (HashMap, "remove", GET) => Self::Apply(Key::Remove),
        (HashMap, "remove", MATCH) => Self::Apply(Key::RemoveMatch),
        (HashMap, "replace", PAIR) => Self::Apply(Key::Replace),
        (HashMap, "replace", REPLACE) => Self::Apply(Key::ReplaceMatch),
        (HashMap, "computeIfAbsent", COMPUTE_FUNCTION) => Self::Compute(Compute::Absent),
        (HashMap, "computeIfPresent", COMPUTE_BINARY) => Self::Compute(Compute::Present),
        (HashMap, "compute", COMPUTE_BINARY) => Self::Compute(Compute::Always),
        (HashMap, "merge", MERGE) => Self::Compute(Compute::Merge),
        (HashMap, "clone", NEXT) => Self::Clone,
        (HashMap, "putAll", MAP) => Self::PutAll,
        (HashMap, "size", "()I") => Self::Size(false),
        (HashMap, "isEmpty", "()Z") => Self::Size(true),
        (HashMap | LinkedHashMap, "clear", "()V") => Self::Clear,
        (HashMap | LinkedHashMap, "keySet", SET_VIEW) => Self::View(Projection::Key),
        (HashMap | LinkedHashMap, "values", COLLECTION_VIEW) => Self::View(Projection::Value),
        (HashMap | LinkedHashMap, "entrySet", SET_VIEW) => Self::View(Projection::Entry),
        (HashKeys | HashValues | HashEntries | LinkedKeys | LinkedValues | LinkedEntries, "iterator", ITERATOR) => Self::Iterate(Projection::from_view(class), matches!(class, LinkedKeys | LinkedValues | LinkedEntries)),
        (HashKeys | HashValues | HashEntries | LinkedKeys | LinkedValues | LinkedEntries, "size", "()I") => Self::ViewDelegate("size", "()I"),
        (HashKeys | HashValues | HashEntries | LinkedKeys | LinkedValues | LinkedEntries, "isEmpty", "()Z") => Self::ViewDelegate("isEmpty", "()Z"),
        (HashKeys | HashValues | HashEntries | LinkedKeys | LinkedValues | LinkedEntries, "clear", "()V") => Self::ViewDelegate("clear", "()V"),
        (HashKeys | HashValues | HashEntries | LinkedKeys | LinkedValues | LinkedEntries, "contains", HAS) => Self::ViewContains(Projection::from_view(class)),
        (HashKeys | HashValues | HashEntries | LinkedKeys | LinkedValues | LinkedEntries, "remove", HAS) => Self::ViewRemove(Projection::from_view(class), class == LinkedValues),
        (LinkedKeys | LinkedEntries, "reversed", SEQ_SET) => Self::ReverseCollection(Projection::from_view(class)),
        (LinkedKeys | LinkedValues | LinkedEntries, "reversed", SEQ_COLLECTION) => Self::ReverseCollection(Projection::from_view(class)),
        (LinkedKeys | LinkedValues | LinkedEntries, "getFirst" | "getLast" | "removeFirst" | "removeLast", NEXT) => Self::CollectionEdge {
            projection: Projection::from_view(class),
            last: matches!(name, "getLast" | "removeLast"),
            remove: matches!(name, "removeFirst" | "removeLast"),
        },
        (LinkedKeys | LinkedValues | LinkedEntries, "addFirst" | "addLast", "(Ljava/lang/Object;)V") => Self::Unsupported(true),
        (SequencedKeys | SequencedEntries, "reversed", SEQ_SET) => Self::DefaultViewReverse(Projection::from_view(class)),
        (SequencedKeys | SequencedValues | SequencedEntries, "reversed", SEQ_COLLECTION) => Self::DefaultViewReverse(Projection::from_view(class)),
        (SequencedKeys | SequencedValues | SequencedEntries, "iterator", ITERATOR) => Self::DefaultViewOperation(Projection::from_view(class), "iterator", ITERATOR),
        (SequencedKeys | SequencedValues | SequencedEntries, "contains" | "remove", HAS) => Self::DefaultViewOperation(Projection::from_view(class), if name == "contains" { "contains" } else { "remove" }, HAS),
        (SequencedKeys | SequencedValues | SequencedEntries, "size", "()I") => Self::ViewDelegate("size", "()I"),
        (SequencedKeys | SequencedValues | SequencedEntries, "isEmpty", "()Z") => Self::ViewDelegate("isEmpty", "()Z"),
        (SequencedKeys | SequencedValues | SequencedEntries, "clear", "()V") => Self::ViewDelegate("clear", "()V"),
        (SequencedKeys | SequencedValues | SequencedEntries, "addFirst" | "addLast", "(Ljava/lang/Object;)V") => Self::Unsupported(true),
        (SequencedKeys | SequencedValues | SequencedEntries, "getFirst" | "getLast" | "removeFirst" | "removeLast", NEXT) => Self::DefaultViewEdge {
            projection: Projection::from_view(class),
            last: matches!(name, "getLast" | "removeLast"),
            remove: matches!(name, "removeFirst" | "removeLast"),
        },
        (HashIterator, "hasNext", HAS_NEXT) => Self::IterHasNext,
        (HashIterator, "next", NEXT) => Self::IterNext,
        (HashIterator, "remove", "()V") => Self::IterRemove,
        (HashNode | ConcurrentNode | HashtableEntry | EntrySnapshot | SimpleEntry | SimpleImmutableEntry | KeyValueHolder | TreeMapEntry | ReverseSortedMapEntry, "getKey" | "getValue", NEXT) => Self::EntryRead(name == "getKey", EntryFields::for_class(class)),
        (HashNode | SimpleEntry | TreeMapEntry, "setValue", GET) => Self::EntrySet(EntryFields::for_class(class)),
        (EntrySnapshot | SimpleImmutableEntry | KeyValueHolder | ConcurrentNode, "setValue", GET) => Self::Unsupported(false),
        (HashNode | ConcurrentNode | HashtableEntry | EntrySnapshot | SimpleEntry | SimpleImmutableEntry | KeyValueHolder | TreeMapEntry | ReverseSortedMapEntry, "equals", HAS) => Self::EntryEquals(EntryFields::for_class(class)),
        (HashNode | ConcurrentNode | EntrySnapshot | SimpleEntry | SimpleImmutableEntry | KeyValueHolder | TreeMapEntry | ReverseSortedMapEntry, "hashCode", "()I") => Self::EntryHash(EntryFields::for_class(class)),
        (SimpleEntry | SimpleImmutableEntry, "<init>", "(Ljava/lang/Object;Ljava/lang/Object;)V" | "(Ljava/util/Map$Entry;)V") => Self::EntryInit(descriptor == "(Ljava/util/Map$Entry;)V"),
        (HashNode | ConcurrentNode | HashtableEntry | EntrySnapshot | SimpleEntry | SimpleImmutableEntry | KeyValueHolder | TreeMapEntry | ReverseSortedMapEntry, "toString", "()Ljava/lang/String;") => Self::EntryText(EntryFields::for_class(class)),
    }

    pub fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(class, name, descriptor)
            .or_else(|| immutable::Method::find(class, name, descriptor).map(Self::Immutable))
            .or_else(|| concurrent::Method::find(class, name, descriptor).map(Self::Concurrent))
            .or_else(|| hashtable::Method::operation(class, name, descriptor).map(Self::Hashtable))
            .or_else(|| properties::Method::find(class, name, descriptor).map(Self::Properties))
            .or_else(|| {
                synchronized::Method::operation(class, name, descriptor).map(Self::Synchronized)
            })
            .or_else(|| identity::Method::operation(class, name, descriptor).map(Self::Identity))
            .or_else(|| {
                identity::spliterator::Method::operation(class, name, descriptor)
                    .map(Self::IdentitySpliterator)
            })
            .or_else(|| {
                set_from_map::Method::operation(class, name, descriptor).map(Self::SetFromMap)
            })
            .or_else(|| weak::Method::find(class, name, descriptor).map(Self::Weak))
            .or_else(|| {
                unmodifiable::Method::operation(class, name, descriptor).map(Self::Unmodifiable)
            })
            .or_else(|| checked::Method::find(class, name, descriptor).map(Self::Checked))
            .or_else(|| {
                reverse_sorted::Method::find(class, name, descriptor).map(Self::ReverseSorted)
            })
            .or_else(|| {
                (class == ReversedLinkedMap)
                    .then(|| {
                        Self::operation_signatures(Map).find(|&entry| entry == (name, descriptor))
                    })
                    .flatten()
                    .map(|(name, descriptor)| Self::ReverseDelegate(name, descriptor))
            })
    }

    pub fn signatures(
        class: Class,
    ) -> impl std::iter::Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(class)
            .chain(immutable::Method::signatures(class))
            .chain(concurrent::Method::signatures(class))
            .chain(hashtable::Method::operation_signatures(class))
            .chain(properties::Method::signatures(class))
            .chain(synchronized::Method::operation_signatures(class))
            .chain(identity::Method::operation_signatures(class))
            .chain(identity::spliterator::Method::signatures(class))
            .chain(set_from_map::Method::operation_signatures(class))
            .chain(weak::Method::signatures(class))
            .chain(unmodifiable::Method::operation_signatures(class))
            .chain(checked::Method::signatures(class))
            .chain(reverse_sorted::Method::signatures(class))
            .chain(
                (class == ReversedLinkedMap)
                    .then(|| Self::operation_signatures(Map))
                    .into_iter()
                    .flatten()
                    .filter(move |&(name, descriptor)| {
                        Self::operation(class, name, descriptor).is_none()
                    }),
            )
    }

    pub fn access(self) -> u16 {
        match self {
            Self::Abstract => PUBLIC | ABSTRACT,
            Self::Concurrent(method) => method.access(),
            Self::Hashtable(method) => method.access(),
            Self::Properties(method) => method.access(),
            Self::Synchronized(method) => method.access(),
            Self::Identity(method) => method.access(),
            Self::IdentitySpliterator(method) => method.access(),
            Self::Immutable(method) => method.access(),
            Self::SetFromMap(method) => method.access(),
            Self::Weak(method) => method.access(),
            Self::Unmodifiable(method) => method.access(),
            Self::Checked(method) => method.access(),
            Self::ReverseSorted(method) => method.access(),
            Self::AbstractInit | Self::AbstractOp(abstract_map::Op::Clone) => PROTECTED,
            Self::ExpectedSize(_) | Self::EntryComparatorFactory(..) => PUBLIC | STATIC,
            Self::KeepEldest => PROTECTED,
            Self::EntryRead(_, fields)
            | Self::EntrySet(fields)
            | Self::EntryEquals(fields)
            | Self::EntryHash(fields) => fields.access(),
            _ => PUBLIC,
        }
    }

    pub fn since(self) -> u16 {
        match self {
            Self::ReverseSorted(method) => method.since(),
            Self::ExpectedSize(_) => 19,
            Self::Unmodifiable(
                unmodifiable::Method::Factory(UnmodifiableSequencedMap)
                | unmodifiable::Method::Reversed,
            ) => 21,
            Self::Immutable(method) => method.since(),
            Self::Properties(method) => method.since(),
            Self::Synchronized(method) => method.since(),
            Self::Identity(method) => method.since(),
            Self::SetFromMap(method) => method.since(),
            Self::Weak(method) => method.since(),
            Self::Unsupported(true)
            | Self::Reversed(_)
            | Self::Position(_)
            | Self::EdgeEntry { .. }
            | Self::SequencedView(_)
            | Self::ReverseSetBridge
            | Self::ReverseView(_)
            | Self::ReverseCollection(_)
            | Self::CollectionEdge { .. }
            | Self::DefaultView(_)
            | Self::DefaultViewOperation(..)
            | Self::DefaultViewReverse(_)
            | Self::DefaultViewEdge { .. }
            | Self::ReverseDelegate(..) => 21,
            _ => 8,
        }
    }

    pub(super) fn backing_monitor(self) -> Option<u32> {
        match self {
            Self::Synchronized(method) => method.backing_monitor(),
            Self::Hashtable(method) => method.backing_monitor(),
            _ => None,
        }
    }

    pub fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let locals = match self {
            Self::Abstract => {
                code.push(W::Unreachable);
                Vec::new()
            }
            Self::AbstractInit => Vec::new(),
            Self::AbstractOp(op) => op.emit(class, linker, &mut code)?,
            Self::Partition(method) => method.emit(class, linker, &mut code)?,
            Self::EntryComparatorFactory(key, custom) => {
                entry_comparator::factory(key, custom, linker, &mut code);
                Vec::new()
            }
            Self::CompareEntries => entry_comparator::compare(class, linker, &mut code)?,
            Self::Concurrent(method) => return method.emit(class, linker, code),
            Self::Hashtable(method) => return method.emit(class, linker, code),
            Self::Properties(method) => return method.emit(class, linker, code),
            Self::Synchronized(method) => return method.emit(class, linker, code),
            Self::Identity(method) => return method.emit(class, linker, code),
            Self::IdentitySpliterator(method) => return method.emit(class, linker, code),
            Self::Immutable(method) => return method.emit(class, linker, code),
            Self::SetFromMap(method) => return method.emit(class, linker, code),
            Self::Weak(method) => return method.emit(class, linker, code),
            Self::Unmodifiable(method) => return method.emit(class, linker, code),
            Self::Checked(method) => return method.emit(class, linker, code),
            Self::ReverseSorted(method) => return method.emit(class, linker, code),
            Self::AbstractEmpty => {
                code.extend([
                    W::LocalGet(0),
                    W::Call(virtual_method(class, Map, "size", "()I", linker)?),
                    W::I32Eqz,
                ]);
                Vec::new()
            }
            Self::AbstractString => defaults::as_string(class, linker, &mut code)?,
            Self::DefaultKey(operation) => defaults::query(class, operation, linker, &mut code)?,
            Self::DefaultCompute(operation) => {
                defaults::compute(class, operation, linker, &mut code)?
            }
            Self::DefaultTraverse(replace) => {
                defaults::traverse(class, replace, linker, &mut code)?
            }
            Self::Init {
                capacity,
                factor,
                copy,
                ordered,
            } => initialize(class, capacity, factor, copy, ordered, linker, &mut code)?,
            Self::ExpectedSize(linked) => expected_size(class, linked, linker, &mut code)?,
            Self::KeepEldest => {
                code.push(W::I32Const(0));
                Vec::new()
            }
            Self::Unsupported(_) => {
                code.extend(exceptions::throw_new(
                    linker.exception(Builtin::UnsupportedOperationException),
                ));
                Vec::new()
            }
            Self::Reversed(from_view) => linked::reverse(class, from_view, linker, &mut code),
            Self::ReverseSetBridge => {
                code.extend([
                    W::LocalGet(0),
                    W::Call(virtual_method(
                        class,
                        SequencedSet,
                        "reversed",
                        SEQ_SET,
                        linker,
                    )?),
                ]);
                Vec::new()
            }
            Self::Position(last) => linked::position(class, last, linker, &mut code)?,
            Self::EdgeEntry { last, remove } => {
                linked::end_entry(class, last, remove, linker, &mut code)?
            }
            Self::ReverseView(projection) => {
                linked::reverse_view(class, projection, linker, &mut code)?
            }
            Self::ReverseCollection(projection) => {
                views::reverse_collection(class, projection, linker, &mut code)?
            }
            Self::CollectionEdge {
                projection,
                last,
                remove,
            } => views::collection_edge(class, projection, last, remove, linker, &mut code)?,
            Self::ReverseDelegate(name, descriptor) => {
                linked::delegate(class, name, descriptor, linker, &mut code)?
            }
            Self::Traverse(op) => op.emit(class, linker, &mut code)?,
            Self::Apply(Key::Put) => {
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::Call(linker.map_helper(Helper::Put(true))),
                ]);
                Vec::new()
            }
            Self::Apply(operation) => apply(
                class,
                operation,
                Storage::Hash { evict: true },
                linker,
                &mut code,
            )?,
            Self::Compute(operation) => compute(
                class,
                operation,
                Storage::Hash { evict: true },
                linker,
                &mut code,
            )?,
            Self::Clone => clone_map(class, linker, &mut code)?,
            Self::PutAll => put_all(class, Helper::Put(true), linker, &mut code)?,
            Self::Size(empty) => {
                read(class, SIZE, 0, &mut code);
                if empty {
                    code.push(W::I32Eqz);
                }
                Vec::new()
            }
            Self::Clear => {
                clear(class, table::Shape::Hash, linker, &mut code)?;
                Vec::new()
            }
            Self::View(projection) | Self::SequencedView(projection) => {
                views::view(class, projection, false, linker, &mut code)
            }
            Self::DefaultView(projection) => views::default_view(projection, linker, &mut code),
            Self::DefaultViewOperation(projection, name, descriptor) => {
                views::default_operation(class, projection, name, descriptor, linker, &mut code)?
            }
            Self::DefaultViewReverse(projection) => {
                views::default_reverse(class, projection, linker, &mut code)?
            }
            Self::DefaultViewEdge {
                projection,
                last,
                remove,
            } => views::default_edge(class, projection, last, remove, linker, &mut code)?,
            Self::Iterate(projection, ordered) => {
                let iteration = if ordered {
                    Iteration::Linked(class)
                } else {
                    Iteration::Hash
                };
                views::iterator(class, projection, iteration, linker, &mut code)?
            }
            Self::ViewDelegate(name, descriptor) => {
                read(class, 0, 0, &mut code);
                code.push(W::Call(virtual_method(
                    class, Map, name, descriptor, linker,
                )?));
                Vec::new()
            }
            Self::ViewContains(projection) => {
                views::contains(class, projection, Iteration::Hash, linker, &mut code)?
            }
            Self::ViewRemove(projection, ordered) => {
                let iteration = if ordered {
                    Iteration::Linked(class)
                } else {
                    Iteration::Hash
                };
                views::remove(class, projection, iteration, linker, &mut code)?
            }
            Self::IterHasNext => views::has_next(class, &mut code),
            Self::IterNext => views::next(class, Iteration::Hash, linker, &mut code)?,
            Self::IterRemove => views::remove_next(class, Iteration::Hash, linker, &mut code)?,
            Self::EntryRead(key, fields) => {
                read(
                    class,
                    if key { fields.key() } else { fields.value() },
                    0,
                    &mut code,
                );
                Vec::new()
            }
            Self::EntrySet(fields) => {
                exchange_value(class, fields.value(), 0, 1, &mut code);
                Vec::new()
            }
            Self::EntryEquals(fields) => {
                views::entry_equals(class, fields.key(), fields.value(), linker, &mut code)?
            }
            Self::EntryHash(fields) => {
                views::entry_hash(class, [fields.key(), fields.value()], linker, &mut code)?
            }
            Self::EntryInit(copy) => views::initialize_entry(class, copy, linker, &mut code)?,
            Self::EntryText(fields) => {
                for (field, local) in [(fields.key(), 1), (fields.value(), 2)] {
                    read(class, field, 0, &mut code);
                    code.push(W::LocalSet(local));
                }
                views::pair_text(1, 2, linker, &mut code)?;
                vec![PAYLOAD; 2]
            }
            Self::HashCode => views::map_hash(class, linker, &mut code)?,
            Self::Equals => views::map_equals(class, linker, &mut code)?,
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

fn initialize<R: Read + Seek>(
    class: u32,
    capacity: bool,
    factor: bool,
    copy: bool,
    ordered: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if capacity {
        code.extend([
            W::LocalGet(1),
            W::I32Const(0),
            W::I32LtS,
            W::If(BlockType::Empty),
        ]);
        code.extend(exceptions::throw_new(
            linker.exception(Builtin::IllegalArgumentException),
        ));
        code.push(W::End);
    }
    if factor {
        code.extend([
            W::LocalGet(2),
            W::F32Const(0.0.into()),
            W::F32Gt,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        code.extend(exceptions::throw_new(
            linker.exception(Builtin::IllegalArgumentException),
        ));
        code.push(W::End);
    }
    receiver(class, 0, code);
    code.extend([
        if factor {
            W::LocalGet(2)
        } else {
            W::F32Const(DEFAULT_LOAD.into())
        },
        set(class, LOAD_FACTOR),
    ]);
    if capacity {
        receiver(class, 0, code);
        table::capacity(1, code);
        code.push(set(class, THRESHOLD));
    }
    if ordered {
        receiver(class, 0, code);
        code.extend([W::LocalGet(3), set(class, linked::ACCESS_ORDER)]);
    }
    if copy {
        return put_all(class, Helper::Put(false), linker, code);
    }
    Ok(Vec::new())
}

fn expected_size<R: Read + Seek>(
    class: u32,
    linked: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    code.extend([
        W::LocalGet(0),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::IllegalArgumentException),
    ));
    linker.builtin_instance(Builtin::Collections(if linked {
        LinkedHashMap
    } else {
        HashMap
    }));
    code.extend([W::End, W::StructNewDefault(class), W::LocalSet(1)]);
    receiver(class, 1, code);
    code.extend([W::F32Const(DEFAULT_LOAD.into()), set(class, LOAD_FACTOR)]);
    code.extend([
        W::LocalGet(0),
        W::F64ConvertI32U,
        W::F64Const(f64::from(DEFAULT_LOAD).into()),
        W::F64Div,
        W::F64Ceil,
        W::I32TruncSatF64S,
        W::LocalSet(0),
    ]);
    receiver(class, 1, code);
    table::capacity(0, code);
    code.extend([set(class, THRESHOLD), W::LocalGet(1)]);
    Ok(vec![PAYLOAD])
}

#[derive(Clone, Copy)]
enum Storage {
    Hash { evict: bool },
    Identity,
    Hashtable,
    Concurrent,
    Weak,
}

impl Storage {
    fn hash(self) -> Helper {
        match self {
            Self::Identity => Helper::Identity(TableOperation::Hash),
            Self::Hashtable => Helper::Hashtable(TableOperation::Hash),
            Self::Weak => Helper::Weak(weak::Operation::Hash),
            _ => Helper::Hash,
        }
    }

    fn lookup(self) -> Helper {
        match self {
            Self::Hash { .. } => Helper::Lookup,
            Self::Identity => Helper::Identity(TableOperation::Lookup),
            Self::Hashtable => Helper::Hashtable(TableOperation::Lookup),
            Self::Concurrent => Helper::Concurrent(ConcurrentOperation::Lookup),
            Self::Weak => Helper::Weak(weak::Operation::Lookup),
        }
    }

    fn insert(self) -> Helper {
        match self {
            Self::Hash { evict } => Helper::Insert {
                evict,
                prepend: false,
            },
            Self::Identity => Helper::Identity(TableOperation::Insert),
            Self::Hashtable => Helper::Hashtable(TableOperation::Insert),
            Self::Concurrent => Helper::Concurrent(ConcurrentOperation::Insert),
            Self::Weak => Helper::Weak(weak::Operation::Insert),
        }
    }

    fn unlink(self) -> Helper {
        match self {
            Self::Hash { .. } => Helper::Unlink,
            Self::Identity => Helper::Identity(TableOperation::Unlink),
            Self::Hashtable => Helper::Hashtable(TableOperation::Unlink),
            Self::Concurrent => Helper::Concurrent(ConcurrentOperation::Unlink),
            Self::Weak => Helper::Weak(weak::Operation::Unlink(false)),
        }
    }
}

fn apply<R: Read + Seek>(
    class: u32,
    op: Key,
    storage: Storage,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let local = match op {
        Key::Get | Key::Contains | Key::Remove => 2,
        Key::ReplaceMatch => 4,
        _ => 3,
    };
    let (node, hash) = (local, local + 1);
    let shared = matches!(storage, Storage::Concurrent);
    let ordered = matches!(storage, Storage::Hash { .. });
    let weak = matches!(storage, Storage::Weak);
    let legacy = matches!(storage, Storage::Hashtable);
    if shared {
        concurrent::check_arguments(op, linker, code);
    }
    if legacy {
        hashtable::check_arguments(op, linker, code);
    }
    let node_type = linker
        .classes
        .load_builtin(Builtin::Collections(match storage {
            Storage::Weak => WeakEntry,
            Storage::Hashtable => HashtableEntry,
            Storage::Concurrent => ConcurrentNode,
            _ => HashNode,
        }));
    let value = if weak { weak::VALUE } else { NODE_VALUE };
    let lookup = linker.map_helper(storage.lookup());
    let spread = linker.map_helper(storage.hash());
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(1),
        W::Call(spread),
        W::LocalTee(hash),
    ]);
    let writing = shared && !matches!(op, Key::Get | Key::Default | Key::Contains);
    let recursive = hash + 1;
    if writing {
        concurrent::wait_for_update(class, Some(hash), linker, code);
        code.push(W::LocalSet(recursive));
    }
    let check_write = |linker: &mut Linker<R>, code: &mut Vec<W<'static>>| {
        if writing {
            code.push(W::LocalGet(recursive));
            concurrent::reject_recursive(linker, code);
        }
    };
    code.extend([
        W::Call(lookup),
        W::LocalTee(node),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    if matches!(op, Key::Put | Key::PutIfAbsent) {
        check_write(linker, code);
        code.extend([
            W::LocalGet(0),
            W::LocalGet(1),
            W::LocalGet(2),
            W::LocalGet(hash),
            W::Call(linker.map_helper(storage.insert())),
        ]);
    }
    code.extend([
        match op {
            Key::Default => W::LocalGet(2),
            Key::Contains | Key::RemoveMatch | Key::ReplaceMatch => W::I32Const(0),
            _ => W::RefNull(NULL_REF),
        },
        W::Return,
        W::End,
    ]);
    let mut locals = vec![PAYLOAD, ValType::I32];
    if writing {
        locals.push(ValType::I32);
    }
    match op {
        Key::Get | Key::Default => {
            if ordered {
                linked::touch(node, true, linker, code);
            }
            read(node_type, value, node, code);
        }
        Key::Contains => code.push(W::I32Const(1)),
        Key::Put | Key::PutIfAbsent | Key::Replace => {
            if ordered {
                linked::touch(node, false, linker, code);
            }
            if op == Key::PutIfAbsent && shared {
                read(node_type, value, node, code);
                return Ok(locals);
            }
            if op == Key::PutIfAbsent {
                read(node_type, value, node, code);
                code.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
                read(node_type, value, node, code);
                code.extend([W::Return, W::End]);
            }
            check_write(linker, code);
            exchange_value(node_type, value, node, 2, code);
        }
        Key::Remove => {
            check_write(linker, code);
            read(node_type, value, node, code);
            code.extend([
                W::LocalGet(0),
                W::LocalGet(node),
                W::Call(linker.map_helper(storage.unlink())),
            ]);
        }
        Key::RemoveMatch | Key::ReplaceMatch => {
            if legacy {
                read(node_type, value, node, code);
                code.push(W::LocalGet(2));
            } else {
                code.push(W::LocalGet(2));
                read(node_type, value, node, code);
            }
            code.extend([
                if matches!(storage, Storage::Identity) {
                    W::RefEq
                } else if legacy {
                    W::Call(hashtable::object_equals(linker)?)
                } else {
                    W::Call(objects_equal(class, linker)?)
                },
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::I32Const(0),
                W::Return,
                W::End,
            ]);
            check_write(linker, code);
            if op == Key::RemoveMatch {
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(node),
                    W::Call(linker.map_helper(storage.unlink())),
                ]);
            } else {
                receiver(node_type, node, code);
                code.extend([W::LocalGet(3), set(node_type, value)]);
                if ordered {
                    linked::touch(node, false, linker, code);
                }
            }
            code.push(W::I32Const(1));
        }
    }
    Ok(locals)
}

fn exchange_value(class: u32, field: u32, node: u32, replacement: u32, code: &mut Vec<W<'static>>) {
    read(class, field, node, code);
    receiver(class, node, code);
    code.extend([W::LocalGet(replacement), set(class, field)]);
}

fn compute<R: Read + Seek>(
    class: u32,
    op: Compute,
    storage: Storage,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let merge = op == Compute::Merge;
    let callback = if merge { 3 } else { 2 };
    let (hash, node, current, generation, result) = (
        callback + 1,
        callback + 2,
        callback + 3,
        callback + 4,
        callback + 5,
    );
    let node_type = linker.classes.load_builtin(Builtin::Collections(
        if matches!(storage, Storage::Hashtable) {
            HashtableEntry
        } else {
            HashNode
        },
    ));
    let lookup = linker.map_helper(storage.lookup());
    let spread = linker.map_helper(storage.hash());
    let legacy = matches!(storage, Storage::Hashtable);
    use crate::wasm::bytecode::documents::nonnull;
    if legacy {
        nonnull(callback, linker, code);
        nonnull(1, linker, code);
    } else {
        if merge {
            nonnull(2, linker, code);
        }
        nonnull(callback, linker, code);
    }
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(1),
        W::Call(spread),
        W::LocalTee(hash),
        W::Call(lookup),
        W::LocalTee(node),
    ]);
    code.extend([
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::RefNull(NULL_REF),
        W::Else,
    ]);
    read(node_type, NODE_VALUE, node, code);
    code.extend([W::End, W::LocalSet(current)]);
    if matches!(op, Compute::Present | Compute::Absent) {
        code.extend([W::LocalGet(current), W::RefIsNull]);
        if op == Compute::Absent {
            code.push(W::I32Eqz);
        }
        code.push(W::If(BlockType::Empty));
        if op == Compute::Absent && !legacy {
            linked::touch(node, false, linker, code);
        }
        code.extend([W::LocalGet(current), W::Return, W::End]);
    }
    let check_generation = linker.classes.target_release() >= 11;
    if check_generation {
        read(class, MOD_COUNT, 0, code);
        code.push(W::LocalSet(generation));
    }
    if merge {
        code.extend([
            W::LocalGet(current),
            W::RefIsNull,
            W::If(BlockType::Result(PAYLOAD)),
            W::LocalGet(2),
            W::Else,
        ]);
    }
    code.push(W::LocalGet(callback));
    let (function, descriptor) = if op == Compute::Absent {
        code.push(W::LocalGet(1));
        ("java/util/function/Function", GET)
    } else {
        code.extend(if merge {
            [W::LocalGet(current), W::LocalGet(2)]
        } else {
            [W::LocalGet(1), W::LocalGet(current)]
        });
        ("java/util/function/BiFunction", PAIR)
    };
    let apply = MethodRef {
        class: function.into(),
        name: "apply".into(),
        descriptor: descriptor.into(),
    };
    code.push(W::Call(linker.virtual_call(class, &apply, true)?.0));
    if merge {
        code.push(W::End);
    }
    code.push(W::LocalSet(result));
    if check_generation {
        read(class, MOD_COUNT, 0, code);
        code.extend([W::LocalGet(generation), W::I32Ne, W::If(BlockType::Empty)]);
        code.extend(exceptions::throw_new(
            linker.exception(Builtin::ConcurrentModificationException),
        ));
        code.push(W::End);
    } else {
        // User callbacks can change the table. Refresh the entry before writing back.
        code.extend([
            W::LocalGet(0),
            W::LocalGet(1),
            W::LocalGet(hash),
            W::Call(lookup),
            W::LocalSet(node),
        ]);
    }
    code.extend([W::LocalGet(result), W::RefIsNull, W::If(BlockType::Empty)]);
    if op != Compute::Absent {
        code.extend([
            W::LocalGet(node),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(0),
            W::LocalGet(node),
            W::Call(linker.map_helper(storage.unlink())),
            W::End,
        ]);
    }
    code.extend([W::RefNull(NULL_REF), W::Return, W::End]);
    code.extend([
        W::LocalGet(node),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(result),
        W::LocalGet(hash),
        W::Call(linker.map_helper(match storage {
            Storage::Hash { evict } => Helper::Insert {
                evict,
                prepend: true,
            },
            _ => storage.insert(),
        })),
        W::Else,
    ]);
    receiver(node_type, node, code);
    code.extend([W::LocalGet(result), set(node_type, NODE_VALUE)]);
    if !legacy {
        linked::touch(node, false, linker, code);
    }
    code.extend([W::End, W::LocalGet(result)]);
    Ok(vec![ValType::I32, PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD])
}

fn clone_map<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    // Preserve subclass state, load factor and access order. Rebuild the table
    // without sharing entries, linked order or views with the original.
    code.extend([
        W::LocalGet(0),
        W::LocalTee(1),
        W::Call(linker.object_clone()),
        W::LocalSet(0),
    ]);
    for field in [TABLE, KEYS, VALUES, ENTRIES] {
        receiver(class, 0, code);
        code.extend([W::RefNull(NULL_REF), set(class, field)]);
    }
    for field in [SIZE, THRESHOLD, MOD_COUNT] {
        receiver(class, 0, code);
        code.extend([W::I32Const(0), set(class, field)]);
    }
    linked::clear(linker, code);
    // As in the copy constructor, insertion must not invoke removeEldestEntry.
    let mut locals = vec![PAYLOAD];
    locals.extend(put_all(class, Helper::Put(false), linker, code)?);
    code.push(W::LocalGet(0));
    Ok(locals)
}

fn put_all<R: Read + Seek>(
    class: u32,
    put: Helper,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    // Locals 2 and 3 hold the iterator and entry in put_mappings.
    const COUNT: u32 = 4;
    let size = virtual_method(class, Map, "size", "()I", linker)?;
    code.extend([
        W::LocalGet(1),
        W::Call(size),
        W::LocalTee(COUNT),
        W::I32Const(0),
        W::I32GtS,
        W::If(BlockType::Empty),
    ]);
    read(class, TABLE, 0, code);
    code.extend([W::RefIsNull, W::If(BlockType::Empty)]);
    // Before allocation, threshold holds the requested initial capacity.
    // Preserve a larger capacity explicitly requested by the caller.
    code.push(W::LocalGet(COUNT));
    if linker.classes.target_release() >= 19 {
        code.push(W::F64ConvertI32S);
        read(class, LOAD_FACTOR, 0, code);
        code.extend([W::F64PromoteF32, W::F64Div, W::F64Ceil, W::I32TruncSatF64S]);
    } else {
        code.push(W::F32ConvertI32S);
        read(class, LOAD_FACTOR, 0, code);
        code.extend([
            W::F32Div,
            W::F32Const(1.0.into()),
            W::F32Add,
            W::I32TruncSatF32S,
        ]);
    }
    code.push(W::LocalTee(COUNT));
    read(class, THRESHOLD, 0, code);
    code.extend([W::I32GtS, W::If(BlockType::Empty)]);
    receiver(class, 0, code);
    table::capacity(COUNT, code);
    code.extend([set(class, THRESHOLD), W::End]);
    if matches!(put, Helper::Put(true)) {
        // Only putAll can have an allocated table. Resize before iterating,
        // including when the source shares the destination's backing storage.
        code.extend([W::Else, W::Loop(BlockType::Empty), W::LocalGet(COUNT)]);
        read(class, THRESHOLD, 0, code);
        code.extend([
            W::I32GtS,
            W::If(BlockType::Empty),
            W::LocalGet(0),
            W::Call(linker.map_helper(Helper::Resize)),
        ]);
        if linker.classes.target_release() >= 21 {
            code.push(W::Br(1));
        }
        code.extend([W::End, W::End]);
    }
    code.push(W::End);
    let put = linker.map_helper(put);
    let mut locals = put_mappings(class, put, linker, code)?;
    locals.push(ValType::I32);
    code.push(W::End);
    Ok(locals)
}

pub(super) fn put_mappings<R: Read + Seek>(
    class: u32,
    put: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let entry_set = virtual_method(class, Map, "entrySet", SET_VIEW, linker)?;
    let iterator = virtual_method(class, Set, "iterator", ITERATOR, linker)?;
    let next = virtual_method(class, Iterator, "next", NEXT, linker)?;
    let has_next = virtual_method(class, Iterator, "hasNext", HAS_NEXT, linker)?;
    let get_key = virtual_method(class, MapEntry, "getKey", NEXT, linker)?;
    let get_value = virtual_method(class, MapEntry, "getValue", NEXT, linker)?;
    code.extend([
        W::LocalGet(1),
        W::Call(entry_set),
        W::Call(iterator),
        W::LocalSet(2),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(2),
        W::Call(has_next),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(0),
        W::LocalGet(2),
        W::Call(next),
        W::LocalTee(3),
        W::Call(get_key),
        W::LocalGet(3),
        W::Call(get_value),
        W::Call(put),
        W::Drop,
        W::Br(0),
        W::End,
        W::End,
    ]);
    Ok(vec![PAYLOAD; 2])
}

fn clear<R: Read + Seek>(
    class: u32,
    shape: table::Shape,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let array = shape.array(linker)?;
    increment(class, MOD_COUNT, 0, code);
    read(class, SIZE, 0, code);
    code.push(W::If(BlockType::Empty));
    receiver(class, 0, code);
    code.extend([W::I32Const(0), set(class, SIZE)]);
    read(class, TABLE, 0, code);
    code.extend([cast(array), W::I32Const(0), W::RefNull(NULL_REF)]);
    read(class, TABLE, 0, code);
    code.extend([cast(array), W::ArrayLen, W::ArrayFill(array)]);
    if shape == table::Shape::Hash {
        linked::clear(linker, code);
    }
    code.push(W::End);
    Ok(())
}

pub(super) fn virtual_method<R: Read + Seek>(
    caller: u32,
    class: Class,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    let target = MethodRef {
        class: class.name().into(),
        name: name.into(),
        descriptor: descriptor.into(),
    };
    Ok(linker
        .virtual_call(caller, &target, class.is_interface())?
        .0)
}

pub(super) fn objects_equal<R: Read + Seek>(caller: u32, linker: &mut Linker<R>) -> Result<u32> {
    linker.call(
        caller,
        &MethodRef {
            class: Builtin::Objects.name().into(),
            name: "equals".into(),
            descriptor: MATCH.into(),
        },
        false,
    )
}

fn nodes<R: Read + Seek>(linker: &mut Linker<R>) -> Result<u32> {
    linker.classes.load("[Ljava/util/HashMap$Node;")
}

fn cast(class: u32) -> W<'static> {
    W::RefCastNonNull(HeapType::Concrete(class))
}

fn receiver(class: u32, local: u32, code: &mut Vec<W<'static>>) {
    code.extend([W::LocalGet(local), cast(class)]);
}

fn read(class: u32, field_index: u32, local: u32, code: &mut Vec<W<'static>>) {
    receiver(class, local, code);
    code.push(W::StructGet {
        struct_type_index: class,
        field_index,
    });
}

fn set(class: u32, field_index: u32) -> W<'static> {
    W::StructSet {
        struct_type_index: class,
        field_index,
    }
}

fn increment(class: u32, field: u32, local: u32, code: &mut Vec<W<'static>>) {
    receiver(class, local, code);
    read(class, field, local, code);
    code.extend([W::I32Const(1), W::I32Add, set(class, field)]);
}
