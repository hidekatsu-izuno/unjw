//! Runtime implementations for standard collections and traversal.

pub(super) mod bit_set;
mod checked_type;
pub(super) mod concurrent_queue;
pub(super) mod concurrent_sorted_map;
mod concurrent_sorted_set;
pub(super) mod copy_on_write;
mod copy_on_write_set;
mod currency;
pub(super) mod deque;
pub(super) mod empty;
pub(super) mod enum_map;
pub(super) mod enum_set;
pub(super) use enum_set::from_ordinal_bits;
mod list;
pub use list::compile_array_list_step;
pub(super) use list::{ELEMENTS as ARRAY_LIST_ELEMENTS, SIZE as ARRAY_LIST_SIZE};
pub(super) mod locale;
pub(super) use list::MOD_COUNT as LIST_MOD_COUNT;
pub(super) use list::linked::{
    FIRST as LINKED_LIST_FIRST, ITEM as LINKED_LIST_ITEM, NEXT as LINKED_LIST_NEXT,
    SIZE as LINKED_LIST_SIZE,
};
pub(super) use list::vector;
pub(super) mod map;
pub(super) mod priority_queue;
pub(super) use priority_queue::remove_identity as priority_queue_remove_identity;
mod queue;
pub(super) mod random;
mod removal_marks;
pub(super) mod resource_bundle;
mod scanner;
pub(super) mod set;
mod singleton;
mod singleton_set;
mod sorted_set;
pub(super) mod spliterators;
mod string_tokenizer;
mod tree_map;
mod tree_set;
pub(super) mod trees_wire;
mod unmodifiable;
mod utility;
pub(super) mod uuid;

pub(super) use set::from_array as set_from_array;

pub(super) use bit_set::Helper as BitSetHelper;
pub(super) use deque::Helper as DequeHelper;
pub(super) use list::Helper as ListHelper;
pub(super) use resource_bundle::BUNDLE_PARENT;
pub(super) use singleton::{array_list, singleton_list, snapshot_list, stream_list};
pub(super) use tree_set::Helper as TreeSetHelper;

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::java::classfile::{ABSTRACT, ENUM, FINAL, INTERFACE, MethodRef, PUBLIC};

use super::{
    Body,
    exceptions::{self, Builtin, PAYLOAD},
    link::Linker,
};

const HAS_NEXT: &str = "()Z";
const NEXT: &str = "()Ljava/lang/Object;";
pub(super) const ENUMERATION: &str = "()Ljava/util/Enumeration;";
const ITERATOR: &str = "()Ljava/util/Iterator;";
const CONSUMER: &str = "java/util/function/Consumer";

pub(super) fn constructor<R: Read + Seek>(
    caller: u32,
    builtin: Builtin,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<(u32, u32)> {
    use anyhow::Context;
    let class = linker.builtin_instance(builtin);
    let target = MethodRef {
        class: builtin.name().into(),
        name: "<init>".into(),
        descriptor: descriptor.into(),
    };
    let initializer = linker
        .construct(caller, &target, class, class)?
        .context("expected a built-in constructor")?;
    Ok((class, initializer))
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Class {
    Enumeration,
    StringTokenizer,
    Scanner,
    ScannerStream,
    Uuid,
    Random,
    RandomWrapper,
    RandomGenerator,
    RandomGeneratorFactory,
    L32X64,
    InternalL32X64,
    L64X128,
    InternalL64X128,
    L64X128StarStar,
    InternalL64X128StarStar,
    L64X256,
    L64X1024,
    L128X128,
    L128X256,
    L128X1024,
    InternalL64X256,
    InternalL64X1024,
    InternalL128X128,
    InternalL128X256,
    InternalL128X1024,
    StreamableGenerator,
    JumpableGenerator,
    LeapableGenerator,
    ArbitrarilyJumpableGenerator,
    JumpSupplier,
    Xoroshiro128,
    InternalXoroshiro128,
    Xoshiro256,
    InternalXoshiro256,
    SplittableGenerator,
    GeneratorSpliterator,
    RandomSupplier,
    SplittableRandom,
    SplitRandomSupplier,
    ArrayEnumeration,
    CompoundEnumeration,
    ResourceSupplier,
    Iterator,
    EnumerationIterator,
    IteratorEnumeration,
    Iterable,
    Collection,
    SequencedCollection,
    SequencedSet,
    SortedSet,
    NavigableSet,
    SortedMap,
    NavigableMap,
    TreeMap,
    TreeMapRange,
    TreeMapAscendingRange,
    TreeMapDescendingRange,
    TreeMapKeys,
    TreeMapValues,
    TreeMapEntries,
    TreeMapEntry,
    TreeMapKeyIterator,
    TreeMapDescendingIterator,
    TreeMapValueIterator,
    TreeMapEntryIterator,
    TreeSet,
    TreeSetState,
    TreeSetBounds,
    TreeSetNode,
    TreeSetIterator,
    TreeSetDescendingIterator,
    TreeSetRangeIterator,
    TreeSetDescendingRangeIterator,
    TreeSetSpliterator,
    TreeSetDescendingSpliterator,
    List,
    Set,
    ArraySet,
    HashSet,
    LinkedHashSet,
    ReversedLinkedSet,
    AbstractSet,
    BitSet,
    EnumSet,
    RegularEnumSet,
    JumboEnumSet,
    EnumSetIterator,
    UnmodifiableSet,
    UnmodifiableSortedSet,
    UnmodifiableNavigableSet,
    UnmodifiableIterator,
    UnmodifiableSequencedCollection,
    UnmodifiableSequencedSet,
    UnmodifiableSequencedMap,
    UnmodifiableCollection,
    UnmodifiableList,
    UnmodifiableRandomAccessList,
    UnmodifiableListIterator,
    CheckedCollection,
    CheckedSet,
    CheckedSortedSet,
    CheckedNavigableSet,
    CheckedList,
    CheckedRandomAccessList,
    CheckedIterator,
    CheckedListIterator,
    CheckedListOperator,
    SynchronizedMap,
    SynchronizedSortedMap,
    SynchronizedNavigableMap,
    SynchronizedSortedSet,
    SynchronizedNavigableSet,
    SynchronizedCollection,
    SynchronizedSet,
    SynchronizedList,
    SynchronizedRandomAccessList,
    ImmutableSet,
    ListIterator,
    RandomAccess,
    AbstractCollection,
    AbstractList,
    AbstractSequentialList,
    AbstractListIterator,
    AbstractListListIterator,
    AbstractSubList,
    CopyOnWriteSubList,
    AbstractRandomAccessSubList,
    AbstractSubListIterator,
    Queue,
    Deque,
    AbstractQueue,
    AsLifoQueue,
    CheckedQueue,
    ConcurrentLinkedQueue,
    ConcurrentLinkedQueueNode,
    ConcurrentLinkedQueueIterator,
    ConcurrentLinkedQueueSpliterator,
    PriorityQueue,
    PriorityQueueIterator,
    PriorityQueueSpliterator,
    ArrayDeque,
    ArrayDequeIterator,
    ArrayDequeDescendingIterator,
    ArrayDequeAppendConsumer,
    ReversedDeque,
    Spliterator,
    Spliterators,
    AbstractSpliterator,
    AbstractIntSpliterator,
    AbstractLongSpliterator,
    AbstractDoubleSpliterator,
    SpliteratorIterator,
    LongSpliteratorIterator,
    DoubleSpliteratorIterator,
    IntSpliteratorIterator,
    EmptySpliterator,
    EmptyReferenceSpliterator,
    IteratorSpliterator,
    IntIteratorSpliterator,
    EmptyIntSpliterator,
    LongIteratorSpliterator,
    EmptyLongSpliterator,
    DoubleIteratorSpliterator,
    EmptyDoubleSpliterator,
    SortedSetSpliterator,
    ReverseSortedSet,
    ReverseSortedRange,
    ReverseSortedIterator,
    ReverseSortedRangeIterator,
    ReverseSortedMap,
    ReverseSortedMapRange,
    ReverseSortedMapKeys,
    ReverseSortedMapValues,
    ReverseSortedMapEntries,
    AbstractMapKeys,
    AbstractMapValues,
    ReverseSortedMapRangeEntries,
    ReverseSortedMapKeyIterator,
    ReverseSortedMapValueIterator,
    ReverseSortedMapEntryIterator,
    AbstractMapKeyIterator,
    AbstractMapValueIterator,
    ReverseSortedMapRangeIterator,
    ReverseSortedMapEntry,
    ArraySpliterator,
    IntSpliterator,
    DoubleSpliterator,
    DoubleBoxedConsumer,
    IntBoxedConsumer,
    IntArraySpliterator,
    LongArraySpliterator,
    DoubleArraySpliterator,
    ArrayDequeSpliterator,
    ResourceBundle,
    BundleControl,
    BundleControlProvider,
    BundleProvider,
    AbstractBundleProvider,
    ListResourceBundle,
    PropertyResourceBundle,
    Locale,
    FilteringMode,
    LocaleCategory,
    IsoCountryCode,
    IllformedLocaleException,
    LanguageRange,
    LocaleBuilder,
    Currency,
    ResourceBundleEnumeration,
    BundleCacheEntry,
    BundleSearchFailure,
    ArrayList,
    CopyOnWriteArrayList,
    CopyOnWriteArraySet,
    CopyOnWriteIterator,
    ArrayListSubList,
    ArrayListSubListIterator,
    VectorSpliterator,
    ArrayListSpliterator,
    ArrayListSubListSpliterator,
    ReversedList,
    ReversedRandomAccessList,
    ReversedListIterator,
    ReversedListListIterator,
    ReversedListOrdering,
    LinkedList,
    ReversedLinkedList,
    LinkedListNode,
    LinkedListIterator,
    LinkedListDescendingIterator,
    LinkedListSpliterator,
    ArrayListIterator,
    ArrayListListIterator,
    Vector,
    Stack,
    VectorIterator,
    VectorListIterator,
    VectorEnumeration,
    Collections,
    SetFromMap,
    SequencedSetFromMap,
    EmptyList,
    EmptySet,
    EmptyMap,
    SingletonMap,
    CollectorPartition,
    PartitionEntries,
    PartitionKeys,
    PartitionValues,
    PartitionIterator,
    CollSer,
    ImmutableMap1,
    ImmutableMapN,
    ImmutableMapKeys,
    ImmutableMapValues,
    ImmutableMapEntries,
    ImmutableMapSingleEntry,
    ImmutableMapIterator,
    KeyValueHolder,
    EmptyIterator,
    EmptyListIterator,
    EmptyEnumeration,
    CopiesList,
    CopiesFunction,
    SingletonList,
    SingletonSet,
    SingletonSetIterator,
    SingletonSetSpliterator,
    ImmutableList,
    ImmutableCollections,
    List12,
    ListN,
    ArraysList,
    SingletonListIterator,
    Map,
    SequencedMap,
    MapEntry,
    EntryComparator,
    UnmodifiableMap,
    UnmodifiableSortedMap,
    UnmodifiableNavigableMap,
    EmptyNavigableMap,
    EmptyNavigableSet,
    UnmodifiableEntrySet,
    UnmodifiableEntryIterator,
    UnmodifiableEntry,
    CheckedMap,
    CheckedSortedMap,
    CheckedNavigableMap,
    CheckedEntrySet,
    CheckedEntryIterator,
    CheckedEntry,
    CheckedMapFunction,
    CheckedMapBiFunction,
    AbstractMap,
    ConcurrentMap,
    ConcurrentNavigableMap,
    ConcurrentSkipListMap,
    SkipListSubMap,
    ConcurrentSkipListSet,
    SkipListKeys,
    SkipListValues,
    SkipListEntries,
    SkipListIterator,
    ConcurrentReplaceAllAction,
    ConcurrentHashMap,
    ConcurrentCollectionView,
    ConcurrentKeySet,
    ConcurrentValues,
    ConcurrentEntries,
    ConcurrentTraverser,
    ConcurrentIterator,
    ConcurrentKeyIterator,
    ConcurrentValueIterator,
    ConcurrentEntryIterator,
    ConcurrentEntry,
    EnumMap,
    EnumMapKeys,
    EnumMapValues,
    EnumMapEntries,
    EnumMapIterator,
    EnumMapKeyIterator,
    EnumMapValueIterator,
    EnumMapEntryIterator,
    EnumMapEntry,
    HashMap,
    HashNode,
    ConcurrentNode,
    IdentityHashMap,
    IdentityKeys,
    IdentityValues,
    IdentityEntries,
    IdentityIterator,
    IdentityKeyIterator,
    IdentityValueIterator,
    IdentityEntryIterator,
    IdentityEntry,
    IdentitySpliterator,
    IdentityKeySpliterator,
    IdentityValueSpliterator,
    IdentityEntrySpliterator,
    Dictionary,
    Hashtable,
    HashtableKeys,
    HashtableValues,
    HashtableEntries,
    HashtableEntry,
    HashtableEnumerator,
    Properties,
    PropertiesEntries,
    WeakHashMap,
    WeakEntry,
    WeakKeys,
    WeakValues,
    WeakEntries,
    WeakIterator,
    WeakSpliterator,
    WeakKeySpliterator,
    WeakValueSpliterator,
    WeakEntrySpliterator,
    LinkedHashMap,
    LinkedHashEntry,
    ReversedLinkedMap,
    LinkedKeys,
    LinkedValues,
    LinkedEntries,
    SequencedKeys,
    SequencedValues,
    SequencedEntries,
    EntrySnapshot,
    SimpleEntry,
    SimpleImmutableEntry,
    HashKeys,
    HashValues,
    HashEntries,
    HashIterator,
}

impl Class {
    pub const ALL: &'static [Self] = &[
        Self::Enumeration,
        Self::StringTokenizer,
        Self::Scanner,
        Self::ScannerStream,
        Self::Uuid,
        Self::Random,
        Self::RandomWrapper,
        Self::RandomGenerator,
        Self::RandomGeneratorFactory,
        Self::L32X64,
        Self::InternalL32X64,
        Self::L64X128,
        Self::InternalL64X128,
        Self::L64X128StarStar,
        Self::InternalL64X128StarStar,
        Self::L64X256,
        Self::L64X1024,
        Self::L128X128,
        Self::L128X256,
        Self::L128X1024,
        Self::InternalL64X256,
        Self::InternalL64X1024,
        Self::InternalL128X128,
        Self::InternalL128X256,
        Self::InternalL128X1024,
        Self::StreamableGenerator,
        Self::JumpableGenerator,
        Self::LeapableGenerator,
        Self::ArbitrarilyJumpableGenerator,
        Self::JumpSupplier,
        Self::Xoroshiro128,
        Self::InternalXoroshiro128,
        Self::Xoshiro256,
        Self::InternalXoshiro256,
        Self::SplittableGenerator,
        Self::GeneratorSpliterator,
        Self::RandomSupplier,
        Self::SplittableRandom,
        Self::SplitRandomSupplier,
        Self::ArrayEnumeration,
        Self::CompoundEnumeration,
        Self::ResourceSupplier,
        Self::Iterator,
        Self::EnumerationIterator,
        Self::IteratorEnumeration,
        Self::Iterable,
        Self::Collection,
        Self::SequencedCollection,
        Self::SequencedSet,
        Self::SortedSet,
        Self::NavigableSet,
        Self::SortedMap,
        Self::NavigableMap,
        Self::TreeMap,
        Self::TreeMapRange,
        Self::TreeMapAscendingRange,
        Self::TreeMapDescendingRange,
        Self::TreeMapKeys,
        Self::TreeMapValues,
        Self::TreeMapEntries,
        Self::TreeMapEntry,
        Self::TreeMapKeyIterator,
        Self::TreeMapDescendingIterator,
        Self::TreeMapValueIterator,
        Self::TreeMapEntryIterator,
        Self::TreeSet,
        Self::TreeSetState,
        Self::TreeSetBounds,
        Self::TreeSetNode,
        Self::TreeSetIterator,
        Self::TreeSetDescendingIterator,
        Self::TreeSetRangeIterator,
        Self::TreeSetDescendingRangeIterator,
        Self::TreeSetSpliterator,
        Self::TreeSetDescendingSpliterator,
        Self::List,
        Self::Set,
        Self::ArraySet,
        Self::HashSet,
        Self::LinkedHashSet,
        Self::ReversedLinkedSet,
        Self::AbstractSet,
        Self::BitSet,
        Self::EnumSet,
        Self::RegularEnumSet,
        Self::JumboEnumSet,
        Self::EnumSetIterator,
        Self::UnmodifiableSet,
        Self::UnmodifiableSortedSet,
        Self::UnmodifiableNavigableSet,
        Self::UnmodifiableIterator,
        Self::UnmodifiableSequencedCollection,
        Self::UnmodifiableSequencedSet,
        Self::UnmodifiableSequencedMap,
        Self::UnmodifiableCollection,
        Self::UnmodifiableList,
        Self::UnmodifiableRandomAccessList,
        Self::UnmodifiableListIterator,
        Self::CheckedCollection,
        Self::CheckedSet,
        Self::CheckedSortedSet,
        Self::CheckedNavigableSet,
        Self::CheckedList,
        Self::CheckedRandomAccessList,
        Self::CheckedIterator,
        Self::CheckedListIterator,
        Self::CheckedListOperator,
        Self::SynchronizedMap,
        Self::SynchronizedSortedMap,
        Self::SynchronizedNavigableMap,
        Self::SynchronizedSortedSet,
        Self::SynchronizedNavigableSet,
        Self::SynchronizedCollection,
        Self::SynchronizedSet,
        Self::SynchronizedList,
        Self::SynchronizedRandomAccessList,
        Self::ImmutableSet,
        Self::ListIterator,
        Self::RandomAccess,
        Self::AbstractCollection,
        Self::AbstractList,
        Self::AbstractSequentialList,
        Self::AbstractListIterator,
        Self::AbstractListListIterator,
        Self::AbstractSubList,
        Self::CopyOnWriteSubList,
        Self::AbstractRandomAccessSubList,
        Self::AbstractSubListIterator,
        Self::Queue,
        Self::Deque,
        Self::AbstractQueue,
        Self::AsLifoQueue,
        Self::CheckedQueue,
        Self::ConcurrentLinkedQueue,
        Self::ConcurrentLinkedQueueNode,
        Self::ConcurrentLinkedQueueIterator,
        Self::ConcurrentLinkedQueueSpliterator,
        Self::PriorityQueue,
        Self::PriorityQueueIterator,
        Self::PriorityQueueSpliterator,
        Self::ArrayDeque,
        Self::ArrayDequeIterator,
        Self::ArrayDequeDescendingIterator,
        Self::ArrayDequeAppendConsumer,
        Self::ReversedDeque,
        Self::Spliterator,
        Self::Spliterators,
        Self::AbstractSpliterator,
        Self::AbstractIntSpliterator,
        Self::AbstractLongSpliterator,
        Self::AbstractDoubleSpliterator,
        Self::SpliteratorIterator,
        Self::LongSpliteratorIterator,
        Self::DoubleSpliteratorIterator,
        Self::IntSpliteratorIterator,
        Self::EmptySpliterator,
        Self::EmptyReferenceSpliterator,
        Self::IteratorSpliterator,
        Self::IntIteratorSpliterator,
        Self::EmptyIntSpliterator,
        Self::LongIteratorSpliterator,
        Self::EmptyLongSpliterator,
        Self::DoubleIteratorSpliterator,
        Self::EmptyDoubleSpliterator,
        Self::SortedSetSpliterator,
        Self::ReverseSortedSet,
        Self::ReverseSortedRange,
        Self::ReverseSortedIterator,
        Self::ReverseSortedRangeIterator,
        Self::ReverseSortedMap,
        Self::ReverseSortedMapRange,
        Self::ReverseSortedMapKeys,
        Self::ReverseSortedMapValues,
        Self::ReverseSortedMapEntries,
        Self::AbstractMapKeys,
        Self::AbstractMapValues,
        Self::ReverseSortedMapRangeEntries,
        Self::ReverseSortedMapKeyIterator,
        Self::ReverseSortedMapValueIterator,
        Self::ReverseSortedMapEntryIterator,
        Self::AbstractMapKeyIterator,
        Self::AbstractMapValueIterator,
        Self::ReverseSortedMapRangeIterator,
        Self::ReverseSortedMapEntry,
        Self::ArraySpliterator,
        Self::IntSpliterator,
        Self::DoubleSpliterator,
        Self::DoubleBoxedConsumer,
        Self::IntBoxedConsumer,
        Self::IntArraySpliterator,
        Self::LongArraySpliterator,
        Self::DoubleArraySpliterator,
        Self::ArrayDequeSpliterator,
        Self::ResourceBundle,
        Self::BundleControl,
        Self::BundleControlProvider,
        Self::BundleProvider,
        Self::AbstractBundleProvider,
        Self::ListResourceBundle,
        Self::PropertyResourceBundle,
        Self::Locale,
        Self::FilteringMode,
        Self::LocaleCategory,
        Self::IsoCountryCode,
        Self::IllformedLocaleException,
        Self::LanguageRange,
        Self::LocaleBuilder,
        Self::Currency,
        Self::ResourceBundleEnumeration,
        Self::BundleCacheEntry,
        Self::BundleSearchFailure,
        Self::ArrayList,
        Self::CopyOnWriteArrayList,
        Self::CopyOnWriteArraySet,
        Self::CopyOnWriteIterator,
        Self::ArrayListSubList,
        Self::ArrayListSubListIterator,
        Self::VectorSpliterator,
        Self::ArrayListSpliterator,
        Self::ArrayListSubListSpliterator,
        Self::ReversedList,
        Self::ReversedRandomAccessList,
        Self::ReversedListIterator,
        Self::ReversedListListIterator,
        Self::ReversedListOrdering,
        Self::LinkedList,
        Self::ReversedLinkedList,
        Self::LinkedListNode,
        Self::LinkedListIterator,
        Self::LinkedListDescendingIterator,
        Self::LinkedListSpliterator,
        Self::ArrayListIterator,
        Self::ArrayListListIterator,
        Self::Vector,
        Self::Stack,
        Self::VectorIterator,
        Self::VectorListIterator,
        Self::VectorEnumeration,
        Self::Collections,
        Self::SetFromMap,
        Self::SequencedSetFromMap,
        Self::EmptyList,
        Self::EmptySet,
        Self::EmptyMap,
        Self::SingletonMap,
        Self::CollectorPartition,
        Self::PartitionEntries,
        Self::PartitionKeys,
        Self::PartitionValues,
        Self::PartitionIterator,
        Self::CollSer,
        Self::ImmutableMap1,
        Self::ImmutableMapN,
        Self::ImmutableMapKeys,
        Self::ImmutableMapValues,
        Self::ImmutableMapEntries,
        Self::ImmutableMapSingleEntry,
        Self::ImmutableMapIterator,
        Self::KeyValueHolder,
        Self::EmptyIterator,
        Self::EmptyListIterator,
        Self::EmptyEnumeration,
        Self::CopiesList,
        Self::CopiesFunction,
        Self::SingletonList,
        Self::SingletonSet,
        Self::SingletonSetIterator,
        Self::SingletonSetSpliterator,
        Self::ImmutableList,
        Self::ImmutableCollections,
        Self::List12,
        Self::ListN,
        Self::ArraysList,
        Self::SingletonListIterator,
        Self::Map,
        Self::SequencedMap,
        Self::MapEntry,
        Self::EntryComparator,
        Self::UnmodifiableMap,
        Self::UnmodifiableSortedMap,
        Self::UnmodifiableNavigableMap,
        Self::EmptyNavigableMap,
        Self::EmptyNavigableSet,
        Self::UnmodifiableEntrySet,
        Self::UnmodifiableEntryIterator,
        Self::UnmodifiableEntry,
        Self::CheckedMap,
        Self::CheckedSortedMap,
        Self::CheckedNavigableMap,
        Self::CheckedEntrySet,
        Self::CheckedEntryIterator,
        Self::CheckedEntry,
        Self::CheckedMapFunction,
        Self::CheckedMapBiFunction,
        Self::AbstractMap,
        Self::ConcurrentMap,
        Self::ConcurrentNavigableMap,
        Self::ConcurrentSkipListMap,
        Self::SkipListSubMap,
        Self::ConcurrentSkipListSet,
        Self::SkipListKeys,
        Self::SkipListValues,
        Self::SkipListEntries,
        Self::SkipListIterator,
        Self::ConcurrentReplaceAllAction,
        Self::ConcurrentHashMap,
        Self::ConcurrentCollectionView,
        Self::ConcurrentKeySet,
        Self::ConcurrentValues,
        Self::ConcurrentEntries,
        Self::ConcurrentTraverser,
        Self::ConcurrentIterator,
        Self::ConcurrentKeyIterator,
        Self::ConcurrentValueIterator,
        Self::ConcurrentEntryIterator,
        Self::ConcurrentEntry,
        Self::EnumMap,
        Self::EnumMapKeys,
        Self::EnumMapValues,
        Self::EnumMapEntries,
        Self::EnumMapIterator,
        Self::EnumMapKeyIterator,
        Self::EnumMapValueIterator,
        Self::EnumMapEntryIterator,
        Self::EnumMapEntry,
        Self::HashMap,
        Self::HashNode,
        Self::ConcurrentNode,
        Self::IdentityHashMap,
        Self::IdentityKeys,
        Self::IdentityValues,
        Self::IdentityEntries,
        Self::IdentityIterator,
        Self::IdentityKeyIterator,
        Self::IdentityValueIterator,
        Self::IdentityEntryIterator,
        Self::IdentityEntry,
        Self::IdentitySpliterator,
        Self::IdentityKeySpliterator,
        Self::IdentityValueSpliterator,
        Self::IdentityEntrySpliterator,
        Self::Dictionary,
        Self::Hashtable,
        Self::HashtableKeys,
        Self::HashtableValues,
        Self::HashtableEntries,
        Self::HashtableEntry,
        Self::HashtableEnumerator,
        Self::Properties,
        Self::PropertiesEntries,
        Self::WeakHashMap,
        Self::WeakEntry,
        Self::WeakKeys,
        Self::WeakValues,
        Self::WeakEntries,
        Self::WeakIterator,
        Self::WeakSpliterator,
        Self::WeakKeySpliterator,
        Self::WeakValueSpliterator,
        Self::WeakEntrySpliterator,
        Self::LinkedHashMap,
        Self::LinkedHashEntry,
        Self::ReversedLinkedMap,
        Self::LinkedKeys,
        Self::LinkedValues,
        Self::LinkedEntries,
        Self::SequencedKeys,
        Self::SequencedValues,
        Self::SequencedEntries,
        Self::EntrySnapshot,
        Self::SimpleEntry,
        Self::SimpleImmutableEntry,
        Self::HashKeys,
        Self::HashValues,
        Self::HashEntries,
        Self::HashIterator,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Enumeration => "java/util/Enumeration",
            Self::StringTokenizer => "java/util/StringTokenizer",
            Self::Scanner => "java/util/Scanner",
            Self::ScannerStream => "unjw/internal/ScannerSpliterator",
            Self::Uuid => "java/util/UUID",
            Self::Random => "java/util/Random",
            Self::RandomWrapper => "java/util/Random$RandomWrapper",
            Self::JumpableGenerator => "java/util/random/RandomGenerator$JumpableGenerator",
            Self::LeapableGenerator => "java/util/random/RandomGenerator$LeapableGenerator",
            Self::ArbitrarilyJumpableGenerator => {
                "java/util/random/RandomGenerator$ArbitrarilyJumpableGenerator"
            }
            Self::JumpSupplier => "unjw/internal/JumpSupplier",
            Self::Xoroshiro128 => "jdk/random/Xoroshiro128PlusPlus",
            Self::InternalXoroshiro128 => "jdk/internal/random/Xoroshiro128PlusPlus",
            Self::Xoshiro256 => "jdk/random/Xoshiro256PlusPlus",
            Self::InternalXoshiro256 => "jdk/internal/random/Xoshiro256PlusPlus",
            Self::StreamableGenerator => "java/util/random/RandomGenerator$StreamableGenerator",
            Self::SplittableGenerator => "java/util/random/RandomGenerator$SplittableGenerator",
            Self::GeneratorSpliterator => "unjw/internal/GeneratorSpliterator",
            Self::RandomGenerator => "java/util/random/RandomGenerator",
            Self::L64X256 => "jdk/random/L64X256MixRandom",
            Self::L64X1024 => "jdk/random/L64X1024MixRandom",
            Self::L128X128 => "jdk/random/L128X128MixRandom",
            Self::L128X256 => "jdk/random/L128X256MixRandom",
            Self::L128X1024 => "jdk/random/L128X1024MixRandom",
            Self::InternalL64X256 => "jdk/internal/random/L64X256MixRandom",
            Self::InternalL64X1024 => "jdk/internal/random/L64X1024MixRandom",
            Self::InternalL128X128 => "jdk/internal/random/L128X128MixRandom",
            Self::InternalL128X256 => "jdk/internal/random/L128X256MixRandom",
            Self::InternalL128X1024 => "jdk/internal/random/L128X1024MixRandom",
            Self::L64X128StarStar => "jdk/random/L64X128StarStarRandom",
            Self::InternalL64X128StarStar => "jdk/internal/random/L64X128StarStarRandom",
            Self::L64X128 => "jdk/random/L64X128MixRandom",
            Self::InternalL64X128 => "jdk/internal/random/L64X128MixRandom",
            Self::L32X64 => "jdk/random/L32X64MixRandom",
            Self::InternalL32X64 => "jdk/internal/random/L32X64MixRandom",
            Self::RandomGeneratorFactory => "java/util/random/RandomGeneratorFactory",
            Self::SplittableRandom => "java/util/SplittableRandom",
            Self::SplitRandomSupplier => "unjw/internal/SplitRandomSupplier",
            Self::RandomSupplier => "unjw/internal/RandomSupplier",
            Self::ArrayEnumeration => "unjw/internal/ArrayEnumeration",
            Self::CompoundEnumeration => "unjw/internal/CompoundEnumeration",
            Self::ResourceSupplier => "unjw/internal/ResourceSupplier",
            Self::Iterator => "java/util/Iterator",
            Self::EnumerationIterator => "unjw/internal/EnumerationIterator",
            Self::IteratorEnumeration => "java/util/Collections$3",
            Self::Iterable => "java/lang/Iterable",
            Self::Collection => "java/util/Collection",
            Self::SequencedCollection => "java/util/SequencedCollection",
            Self::SequencedSet => "java/util/SequencedSet",
            Self::SortedSet => "java/util/SortedSet",
            Self::NavigableSet => "java/util/NavigableSet",
            Self::SortedMap => "java/util/SortedMap",
            Self::NavigableMap => "java/util/NavigableMap",
            Self::TreeMap => "java/util/TreeMap",
            Self::TreeMapRange => "java/util/TreeMap$NavigableSubMap",
            Self::TreeMapAscendingRange => "java/util/TreeMap$AscendingSubMap",
            Self::TreeMapDescendingRange => "java/util/TreeMap$DescendingSubMap",
            Self::TreeMapKeys => "java/util/TreeMap$KeySet",
            Self::TreeMapValues => "java/util/TreeMap$Values",
            Self::TreeMapEntries => "java/util/TreeMap$EntrySet",
            Self::TreeMapEntry => "java/util/TreeMap$Entry",
            Self::TreeMapKeyIterator => "unjw/internal/TreeMapKeyIterator",
            Self::TreeMapDescendingIterator => "unjw/internal/TreeMapDescendingKeyIterator",
            Self::TreeMapValueIterator => "java/util/TreeMap$ValueIterator",
            Self::TreeMapEntryIterator => "java/util/TreeMap$EntryIterator",
            Self::TreeSet => "java/util/TreeSet",
            Self::TreeSetState => "unjw/internal/TreeSetState",
            Self::TreeSetBounds => "unjw/internal/TreeSetBounds",
            Self::TreeSetNode => "unjw/internal/TreeNode",
            Self::TreeSetIterator => "java/util/TreeMap$KeyIterator",
            Self::TreeSetDescendingIterator => "java/util/TreeMap$DescendingKeyIterator",
            Self::TreeSetRangeIterator => "java/util/TreeMap$NavigableSubMap$SubMapKeyIterator",
            Self::TreeSetDescendingRangeIterator => {
                "java/util/TreeMap$NavigableSubMap$DescendingSubMapKeyIterator"
            }
            Self::TreeSetSpliterator => "java/util/TreeMap$KeySpliterator",
            Self::TreeSetDescendingSpliterator => "java/util/TreeMap$DescendingKeySpliterator",
            Self::List => "java/util/List",
            Self::Set => "java/util/Set",
            Self::ArraySet => "unjw/internal/ArraySet",
            Self::HashSet => "java/util/HashSet",
            Self::LinkedHashSet => "java/util/LinkedHashSet",
            Self::ReversedLinkedSet => "java/util/LinkedHashSet$1ReverseLinkedHashSetView",
            Self::AbstractSet => "java/util/AbstractSet",
            Self::BitSet => "java/util/BitSet",
            Self::EnumSet => "java/util/EnumSet",
            Self::RegularEnumSet => "java/util/RegularEnumSet",
            Self::JumboEnumSet => "java/util/JumboEnumSet",
            Self::EnumSetIterator => "unjw/internal/EnumSetIterator",
            Self::UnmodifiableSet => "java/util/Collections$UnmodifiableSet",
            Self::UnmodifiableSortedSet => "java/util/Collections$UnmodifiableSortedSet",
            Self::UnmodifiableNavigableSet => "java/util/Collections$UnmodifiableNavigableSet",
            Self::UnmodifiableIterator => "unjw/internal/UnmodifiableIterator",
            Self::UnmodifiableSequencedCollection => {
                "java/util/Collections$UnmodifiableSequencedCollection"
            }
            Self::UnmodifiableSequencedSet => "java/util/Collections$UnmodifiableSequencedSet",
            Self::UnmodifiableSequencedMap => "java/util/Collections$UnmodifiableSequencedMap",
            Self::UnmodifiableCollection => "java/util/Collections$UnmodifiableCollection",
            Self::UnmodifiableList => "java/util/Collections$UnmodifiableList",
            Self::UnmodifiableRandomAccessList => {
                "java/util/Collections$UnmodifiableRandomAccessList"
            }
            Self::UnmodifiableListIterator => "java/util/Collections$UnmodifiableList$1",
            Self::CheckedCollection => "java/util/Collections$CheckedCollection",
            Self::CheckedSet => "java/util/Collections$CheckedSet",
            Self::CheckedSortedSet => "java/util/Collections$CheckedSortedSet",
            Self::CheckedNavigableSet => "java/util/Collections$CheckedNavigableSet",
            Self::CheckedList => "java/util/Collections$CheckedList",
            Self::CheckedRandomAccessList => "java/util/Collections$CheckedRandomAccessList",
            Self::CheckedIterator => "java/util/Collections$CheckedCollection$1",
            Self::CheckedListIterator => "java/util/Collections$CheckedList$1",
            Self::CheckedListOperator => "unjw/internal/CheckedListOperator",
            Self::SynchronizedMap => "java/util/Collections$SynchronizedMap",
            Self::SynchronizedSortedMap => "java/util/Collections$SynchronizedSortedMap",
            Self::SynchronizedNavigableMap => "java/util/Collections$SynchronizedNavigableMap",
            Self::SynchronizedSortedSet => "java/util/Collections$SynchronizedSortedSet",
            Self::SynchronizedNavigableSet => "java/util/Collections$SynchronizedNavigableSet",
            Self::SynchronizedCollection => "java/util/Collections$SynchronizedCollection",
            Self::SynchronizedSet => "java/util/Collections$SynchronizedSet",
            Self::SynchronizedList => "java/util/Collections$SynchronizedList",
            Self::SynchronizedRandomAccessList => {
                "java/util/Collections$SynchronizedRandomAccessList"
            }
            Self::ImmutableSet => "unjw/internal/ImmutableSet",
            Self::ListIterator => "java/util/ListIterator",
            Self::RandomAccess => "java/util/RandomAccess",
            Self::AbstractCollection => "java/util/AbstractCollection",
            Self::AbstractList => "java/util/AbstractList",
            Self::AbstractSequentialList => "java/util/AbstractSequentialList",
            Self::AbstractListIterator => "java/util/AbstractList$Itr",
            Self::AbstractListListIterator => "java/util/AbstractList$ListItr",
            Self::CopyOnWriteSubList => "java/util/concurrent/CopyOnWriteArrayList$COWSubList",
            Self::AbstractSubList => "java/util/AbstractList$SubList",
            Self::AbstractRandomAccessSubList => "java/util/AbstractList$RandomAccessSubList",
            Self::AbstractSubListIterator => "java/util/AbstractList$SubList$1",
            Self::Queue => "java/util/Queue",
            Self::Deque => "java/util/Deque",
            Self::AbstractQueue => "java/util/AbstractQueue",
            Self::AsLifoQueue => "java/util/Collections$AsLIFOQueue",
            Self::CheckedQueue => "java/util/Collections$CheckedQueue",
            Self::ConcurrentLinkedQueue => "java/util/concurrent/ConcurrentLinkedQueue",
            Self::ConcurrentLinkedQueueNode => "java/util/concurrent/ConcurrentLinkedQueue$Node",
            Self::ConcurrentLinkedQueueIterator => "java/util/concurrent/ConcurrentLinkedQueue$Itr",
            Self::ConcurrentLinkedQueueSpliterator => {
                "java/util/concurrent/ConcurrentLinkedQueue$CLQSpliterator"
            }
            Self::PriorityQueue => "java/util/PriorityQueue",
            Self::PriorityQueueIterator => "java/util/PriorityQueue$Itr",
            Self::PriorityQueueSpliterator => "java/util/PriorityQueue$PriorityQueueSpliterator",
            Self::ArrayDeque => "java/util/ArrayDeque",
            Self::ArrayDequeIterator => "java/util/ArrayDeque$DeqIterator",
            Self::ArrayDequeDescendingIterator => "java/util/ArrayDeque$DescendingIterator",
            Self::ArrayDequeAppendConsumer => "unjw/internal/ArrayDequeAppendConsumer",
            Self::ReversedDeque => "java/util/ReverseOrderDequeView",
            Self::Spliterator => "java/util/Spliterator",
            Self::Spliterators => "java/util/Spliterators",
            Self::AbstractSpliterator => "java/util/Spliterators$AbstractSpliterator",
            Self::AbstractIntSpliterator => "java/util/Spliterators$AbstractIntSpliterator",
            Self::AbstractLongSpliterator => "java/util/Spliterators$AbstractLongSpliterator",
            Self::AbstractDoubleSpliterator => "java/util/Spliterators$AbstractDoubleSpliterator",
            Self::SpliteratorIterator => "java/util/Spliterators$1Adapter",
            Self::IntSpliteratorIterator => "java/util/Spliterators$2Adapter",
            Self::DoubleSpliteratorIterator => "java/util/Spliterators$4Adapter",
            Self::LongSpliteratorIterator => "java/util/Spliterators$3Adapter",
            Self::EmptySpliterator => "java/util/Spliterators$EmptySpliterator",
            Self::EmptyReferenceSpliterator => "java/util/Spliterators$EmptySpliterator$OfRef",
            Self::IteratorSpliterator => "java/util/Spliterators$IteratorSpliterator",
            Self::IntIteratorSpliterator => "java/util/Spliterators$IntIteratorSpliterator",
            Self::EmptyIntSpliterator => "java/util/Spliterators$EmptySpliterator$OfInt",
            Self::LongIteratorSpliterator => "java/util/Spliterators$LongIteratorSpliterator",
            Self::EmptyLongSpliterator => "java/util/Spliterators$EmptySpliterator$OfLong",
            Self::DoubleIteratorSpliterator => "java/util/Spliterators$DoubleIteratorSpliterator",
            Self::EmptyDoubleSpliterator => "java/util/Spliterators$EmptySpliterator$OfDouble",

            Self::SortedSetSpliterator => "java/util/SortedSet$1",
            Self::ReverseSortedSet => "java/util/ReverseOrderSortedSetView",
            Self::ReverseSortedRange => "java/util/ReverseOrderSortedSetView$Subset",
            Self::ReverseSortedIterator => "java/util/ReverseOrderSortedSetView$1",
            Self::ReverseSortedRangeIterator => "java/util/ReverseOrderSortedSetView$Subset$1",
            Self::ReverseSortedMap => "java/util/ReverseOrderSortedMapView",
            Self::ReverseSortedMapRange => "java/util/ReverseOrderSortedMapView$Submap",
            Self::ReverseSortedMapKeys => "java/util/ReverseOrderSortedMapView$1",
            Self::ReverseSortedMapValues => "java/util/ReverseOrderSortedMapView$2",
            Self::ReverseSortedMapEntries => "java/util/ReverseOrderSortedMapView$3",
            Self::AbstractMapKeys => "java/util/AbstractMap$1",
            Self::AbstractMapValues => "java/util/AbstractMap$2",
            Self::ReverseSortedMapRangeEntries => "java/util/ReverseOrderSortedMapView$Submap$2",
            Self::ReverseSortedMapKeyIterator => "java/util/ReverseOrderSortedMapView$4",
            Self::ReverseSortedMapValueIterator => "java/util/ReverseOrderSortedMapView$5",
            Self::ReverseSortedMapEntryIterator => "java/util/ReverseOrderSortedMapView$6",
            Self::AbstractMapKeyIterator => "java/util/AbstractMap$1$1",
            Self::AbstractMapValueIterator => "java/util/AbstractMap$2$1",
            Self::ReverseSortedMapRangeIterator => "java/util/ReverseOrderSortedMapView$Submap$1",
            Self::ReverseSortedMapEntry => "java/util/ReverseOrderSortedMapView$ViewEntry",
            Self::ArraySpliterator => "java/util/Spliterators$ArraySpliterator",
            Self::IntSpliterator => "java/util/Spliterator$OfInt",
            Self::IntBoxedConsumer => "unjw/internal/IntBoxedConsumer",
            Self::DoubleBoxedConsumer => "unjw/internal/DoubleBoxedConsumer",
            Self::DoubleSpliterator => "java/util/Spliterator$OfDouble",
            Self::IntArraySpliterator => "java/util/Spliterators$IntArraySpliterator",
            Self::LongArraySpliterator => "java/util/Spliterators$LongArraySpliterator",
            Self::DoubleArraySpliterator => "java/util/Spliterators$DoubleArraySpliterator",

            Self::ArrayDequeSpliterator => "java/util/ArrayDeque$DeqSpliterator",
            Self::ResourceBundle => "java/util/ResourceBundle",
            Self::BundleControl => "java/util/ResourceBundle$Control",
            Self::BundleControlProvider => "java/util/spi/ResourceBundleControlProvider",
            Self::BundleProvider => "java/util/spi/ResourceBundleProvider",
            Self::AbstractBundleProvider => "java/util/spi/AbstractResourceBundleProvider",
            Self::ListResourceBundle => "java/util/ListResourceBundle",
            Self::PropertyResourceBundle => "java/util/PropertyResourceBundle",
            Self::Locale => "java/util/Locale",
            Self::IsoCountryCode => "java/util/Locale$IsoCountryCode",
            Self::FilteringMode => "java/util/Locale$FilteringMode",
            Self::LocaleCategory => "java/util/Locale$Category",
            Self::IllformedLocaleException => "java/util/IllformedLocaleException",
            Self::LanguageRange => "java/util/Locale$LanguageRange",
            Self::LocaleBuilder => "java/util/Locale$Builder",
            Self::Currency => "java/util/Currency",
            Self::ResourceBundleEnumeration => "sun/util/ResourceBundleEnumeration",
            Self::BundleCacheEntry => "unjw/internal/ResourceBundleCacheEntry",
            Self::BundleSearchFailure => "unjw/internal/ResourceBundleSearchFailure",
            Self::ArrayList => "java/util/ArrayList",
            Self::CopyOnWriteArrayList => "java/util/concurrent/CopyOnWriteArrayList",
            Self::CopyOnWriteArraySet => "java/util/concurrent/CopyOnWriteArraySet",
            Self::CopyOnWriteIterator => "java/util/concurrent/CopyOnWriteArrayList$COWIterator",
            Self::ArrayListSubList => "java/util/ArrayList$SubList",
            Self::ArrayListSubListIterator => "java/util/ArrayList$SubList$1",
            Self::VectorSpliterator => "java/util/Vector$VectorSpliterator",
            Self::ArrayListSpliterator => "java/util/ArrayList$ArrayListSpliterator",
            Self::ArrayListSubListSpliterator => "java/util/ArrayList$SubList$2",
            Self::ReversedList => "java/util/ReverseOrderListView",
            Self::ReversedRandomAccessList => "java/util/ReverseOrderListView$Rand",
            Self::ReversedListIterator => "java/util/ReverseOrderListView$DescendingIterator",
            Self::ReversedListListIterator => {
                "java/util/ReverseOrderListView$DescendingListIterator"
            }
            Self::ReversedListOrdering => "unjw/internal/ReverseListComparator",
            Self::LinkedList => "java/util/LinkedList",
            Self::ReversedLinkedList => "java/util/LinkedList$ReverseOrderLinkedListView",
            Self::LinkedListNode => "java/util/LinkedList$Node",
            Self::LinkedListIterator => "java/util/LinkedList$ListItr",
            Self::LinkedListDescendingIterator => "java/util/LinkedList$DescendingIterator",
            Self::LinkedListSpliterator => "java/util/LinkedList$LLSpliterator",
            Self::ArrayListIterator => "java/util/ArrayList$Itr",
            Self::ArrayListListIterator => "java/util/ArrayList$ListItr",
            Self::Vector => "java/util/Vector",
            Self::Stack => "java/util/Stack",
            Self::VectorIterator => "java/util/Vector$Itr",
            Self::VectorListIterator => "java/util/Vector$ListItr",
            Self::VectorEnumeration => "java/util/Vector$1",
            Self::Collections => "java/util/Collections",
            Self::SetFromMap => "java/util/Collections$SetFromMap",
            Self::SequencedSetFromMap => "java/util/Collections$SequencedSetFromMap",
            Self::EmptyList => "java/util/Collections$EmptyList",
            Self::EmptySet => "java/util/Collections$EmptySet",
            Self::EmptyMap => "java/util/Collections$EmptyMap",
            Self::SingletonMap => "java/util/Collections$SingletonMap",
            Self::CollectorPartition => "java/util/stream/Collectors$Partition",
            Self::PartitionEntries => "java/util/stream/Collectors$Partition$1",
            Self::PartitionKeys => "unjw/internal/PartitionKeys",
            Self::PartitionValues => "unjw/internal/PartitionValues",
            Self::PartitionIterator => "unjw/internal/PartitionIterator",
            Self::CollSer => "java/util/CollSer",
            Self::ImmutableMap1 => "java/util/ImmutableCollections$Map1",
            Self::ImmutableMapN => "java/util/ImmutableCollections$MapN",
            Self::ImmutableMapKeys => "unjw/internal/ImmutableMapKeys",
            Self::ImmutableMapValues => "unjw/internal/ImmutableMapValues",
            Self::ImmutableMapEntries => "java/util/ImmutableCollections$MapN$1",
            Self::ImmutableMapSingleEntry => "unjw/internal/ImmutableMapSingleEntry",
            Self::ImmutableMapIterator => "java/util/ImmutableCollections$MapN$MapNIterator",
            Self::KeyValueHolder => "java/util/KeyValueHolder",
            Self::EmptyIterator => "java/util/Collections$EmptyIterator",
            Self::EmptyListIterator => "java/util/Collections$EmptyListIterator",
            Self::EmptyEnumeration => "java/util/Collections$EmptyEnumeration",
            Self::CopiesList => "java/util/Collections$CopiesList",
            Self::CopiesFunction => "unjw/internal/CopiesFunction",
            Self::SingletonList => "java/util/Collections$SingletonList",
            Self::SingletonSet => "java/util/Collections$SingletonSet",
            Self::SingletonSetIterator => "java/util/Collections$1",
            Self::SingletonSetSpliterator => "java/util/Collections$2",
            Self::ImmutableList => "unjw/internal/ImmutableList",
            Self::ImmutableCollections => "java/util/ImmutableCollections",
            Self::List12 => "java/util/ImmutableCollections$List12",
            Self::ListN => "java/util/ImmutableCollections$ListN",
            Self::ArraysList => "java/util/Arrays$ArrayList",
            Self::SingletonListIterator => "unjw/internal/SingletonListIterator",
            Self::Map => "java/util/Map",
            Self::SequencedMap => "java/util/SequencedMap",
            Self::MapEntry => "java/util/Map$Entry",
            Self::EntryComparator => "unjw/internal/MapEntryComparator",
            Self::UnmodifiableMap => "java/util/Collections$UnmodifiableMap",
            Self::UnmodifiableSortedMap => "java/util/Collections$UnmodifiableSortedMap",
            Self::UnmodifiableNavigableMap => "java/util/Collections$UnmodifiableNavigableMap",
            Self::EmptyNavigableMap => {
                "java/util/Collections$UnmodifiableNavigableMap$EmptyNavigableMap"
            }
            Self::EmptyNavigableSet => {
                "java/util/Collections$UnmodifiableNavigableSet$EmptyNavigableSet"
            }
            Self::UnmodifiableEntrySet => {
                "java/util/Collections$UnmodifiableMap$UnmodifiableEntrySet"
            }
            Self::UnmodifiableEntryIterator => {
                "java/util/Collections$UnmodifiableMap$UnmodifiableEntrySet$1"
            }
            Self::UnmodifiableEntry => {
                "java/util/Collections$UnmodifiableMap$UnmodifiableEntrySet$UnmodifiableEntry"
            }
            Self::CheckedMap => "java/util/Collections$CheckedMap",
            Self::CheckedSortedMap => "java/util/Collections$CheckedSortedMap",
            Self::CheckedNavigableMap => "java/util/Collections$CheckedNavigableMap",
            Self::CheckedEntrySet => "java/util/Collections$CheckedMap$CheckedEntrySet",
            Self::CheckedEntryIterator => "java/util/Collections$CheckedMap$CheckedEntrySet$1",
            Self::CheckedEntry => "java/util/Collections$CheckedMap$CheckedEntrySet$CheckedEntry",
            Self::CheckedMapFunction => "unjw/internal/CheckedMapFunction",
            Self::CheckedMapBiFunction => "unjw/internal/CheckedMapBiFunction",
            Self::AbstractMap => "java/util/AbstractMap",
            Self::ConcurrentMap => "java/util/concurrent/ConcurrentMap",
            Self::ConcurrentNavigableMap => "java/util/concurrent/ConcurrentNavigableMap",
            Self::ConcurrentSkipListMap => "java/util/concurrent/ConcurrentSkipListMap",
            Self::SkipListSubMap => "java/util/concurrent/ConcurrentSkipListMap$SubMap",
            Self::ConcurrentSkipListSet => "java/util/concurrent/ConcurrentSkipListSet",
            Self::SkipListKeys => "java/util/concurrent/ConcurrentSkipListMap$KeySet",
            Self::SkipListValues => "java/util/concurrent/ConcurrentSkipListMap$Values",
            Self::SkipListEntries => "java/util/concurrent/ConcurrentSkipListMap$EntrySet",
            Self::SkipListIterator => "unjw/internal/ConcurrentSortedMapIterator",
            Self::ConcurrentReplaceAllAction => "unjw/internal/ConcurrentReplaceAllAction",
            Self::ConcurrentHashMap => "java/util/concurrent/ConcurrentHashMap",
            Self::ConcurrentCollectionView => {
                "java/util/concurrent/ConcurrentHashMap$CollectionView"
            }
            Self::ConcurrentKeySet => "java/util/concurrent/ConcurrentHashMap$KeySetView",
            Self::ConcurrentValues => "java/util/concurrent/ConcurrentHashMap$ValuesView",
            Self::ConcurrentEntries => "java/util/concurrent/ConcurrentHashMap$EntrySetView",
            Self::ConcurrentTraverser => "java/util/concurrent/ConcurrentHashMap$Traverser",
            Self::ConcurrentIterator => "java/util/concurrent/ConcurrentHashMap$BaseIterator",
            Self::ConcurrentKeyIterator => "java/util/concurrent/ConcurrentHashMap$KeyIterator",
            Self::ConcurrentValueIterator => "java/util/concurrent/ConcurrentHashMap$ValueIterator",
            Self::ConcurrentEntryIterator => "java/util/concurrent/ConcurrentHashMap$EntryIterator",
            Self::ConcurrentEntry => "java/util/concurrent/ConcurrentHashMap$MapEntry",
            Self::EnumMap => "java/util/EnumMap",
            Self::EnumMapKeys => "java/util/EnumMap$KeySet",
            Self::EnumMapValues => "java/util/EnumMap$Values",
            Self::EnumMapEntries => "java/util/EnumMap$EntrySet",
            Self::EnumMapIterator => "java/util/EnumMap$EnumMapIterator",
            Self::EnumMapKeyIterator => "java/util/EnumMap$KeyIterator",
            Self::EnumMapValueIterator => "java/util/EnumMap$ValueIterator",
            Self::EnumMapEntryIterator => "java/util/EnumMap$EntryIterator",
            Self::EnumMapEntry => "java/util/EnumMap$EntryIterator$Entry",
            Self::HashMap => "java/util/HashMap",
            Self::HashNode => "java/util/HashMap$Node",
            Self::ConcurrentNode => "java/util/concurrent/ConcurrentHashMap$Node",
            Self::IdentityHashMap => "java/util/IdentityHashMap",
            Self::IdentityKeys => "java/util/IdentityHashMap$KeySet",
            Self::IdentityValues => "java/util/IdentityHashMap$Values",
            Self::IdentityEntries => "java/util/IdentityHashMap$EntrySet",
            Self::IdentityIterator => "java/util/IdentityHashMap$IdentityHashMapIterator",
            Self::IdentityKeyIterator => "java/util/IdentityHashMap$KeyIterator",
            Self::IdentityValueIterator => "java/util/IdentityHashMap$ValueIterator",
            Self::IdentityEntryIterator => "java/util/IdentityHashMap$EntryIterator",
            Self::IdentityEntry => "java/util/IdentityHashMap$EntryIterator$Entry",
            Self::IdentitySpliterator => "java/util/IdentityHashMap$IdentityHashMapSpliterator",
            Self::IdentityKeySpliterator => "java/util/IdentityHashMap$KeySpliterator",
            Self::IdentityValueSpliterator => "java/util/IdentityHashMap$ValueSpliterator",
            Self::IdentityEntrySpliterator => "java/util/IdentityHashMap$EntrySpliterator",
            Self::Dictionary => "java/util/Dictionary",
            Self::Hashtable => "java/util/Hashtable",
            Self::HashtableKeys => "java/util/Hashtable$KeySet",
            Self::HashtableValues => "java/util/Hashtable$ValueCollection",
            Self::HashtableEntries => "java/util/Hashtable$EntrySet",
            Self::HashtableEntry => "java/util/Hashtable$Entry",
            Self::HashtableEnumerator => "java/util/Hashtable$Enumerator",
            Self::Properties => "java/util/Properties",
            Self::PropertiesEntries => "java/util/Properties$EntrySet",
            Self::WeakHashMap => "java/util/WeakHashMap",
            Self::WeakEntry => "java/util/WeakHashMap$Entry",
            Self::WeakKeys => "java/util/WeakHashMap$KeySet",
            Self::WeakValues => "java/util/WeakHashMap$Values",
            Self::WeakEntries => "java/util/WeakHashMap$EntrySet",
            Self::WeakIterator => "unjw/internal/WeakHashMapIterator",
            Self::WeakSpliterator => "java/util/WeakHashMap$WeakHashMapSpliterator",
            Self::WeakKeySpliterator => "java/util/WeakHashMap$KeySpliterator",
            Self::WeakValueSpliterator => "java/util/WeakHashMap$ValueSpliterator",
            Self::WeakEntrySpliterator => "java/util/WeakHashMap$EntrySpliterator",
            Self::LinkedHashMap => "java/util/LinkedHashMap",
            Self::LinkedHashEntry => "java/util/LinkedHashMap$Entry",
            Self::ReversedLinkedMap => "java/util/LinkedHashMap$ReversedLinkedHashMapView",
            Self::LinkedKeys => "java/util/LinkedHashMap$LinkedKeySet",
            Self::LinkedValues => "java/util/LinkedHashMap$LinkedValues",
            Self::LinkedEntries => "java/util/LinkedHashMap$LinkedEntrySet",
            Self::SequencedKeys => "java/util/SequencedMap$1SeqKeySet",
            Self::SequencedValues => "java/util/SequencedMap$1SeqValues",
            Self::SequencedEntries => "java/util/SequencedMap$1SeqEntrySet",
            Self::EntrySnapshot => "jdk/internal/util/NullableKeyValueHolder",
            Self::SimpleEntry => "java/util/AbstractMap$SimpleEntry",
            Self::SimpleImmutableEntry => "java/util/AbstractMap$SimpleImmutableEntry",
            Self::HashKeys => "java/util/HashMap$KeySet",
            Self::HashValues => "java/util/HashMap$Values",
            Self::HashEntries => "java/util/HashMap$EntrySet",
            Self::HashIterator => "unjw/internal/HashMapIterator",
        }
    }

    pub fn since(self) -> u16 {
        if matches!(self, Self::ScannerStream | Self::IsoCountryCode) {
            return 9;
        }
        if matches!(
            self,
            Self::InternalL32X64
                | Self::InternalL64X128
                | Self::InternalL64X128StarStar
                | Self::InternalL64X256
                | Self::InternalL64X1024
                | Self::InternalL128X128
                | Self::InternalL128X256
                | Self::InternalL128X1024
                | Self::InternalXoroshiro128
                | Self::InternalXoshiro256
        ) {
            return 25;
        }
        if self == Self::RandomWrapper {
            return 21;
        }
        if matches!(
            self,
            Self::RandomGenerator
                | Self::StreamableGenerator
                | Self::JumpableGenerator
                | Self::LeapableGenerator
                | Self::ArbitrarilyJumpableGenerator
                | Self::SplittableGenerator
                | Self::GeneratorSpliterator
                | Self::RandomGeneratorFactory
                | Self::L32X64
                | Self::L64X128
                | Self::L64X128StarStar
                | Self::L64X256
                | Self::L64X1024
                | Self::L128X128
                | Self::L128X256
                | Self::L128X1024
                | Self::Xoroshiro128
                | Self::Xoshiro256
                | Self::JumpSupplier
        ) {
            return 17;
        }
        if matches!(
            self,
            Self::SequencedCollection
                | Self::SequencedSet
                | Self::SequencedMap
                | Self::UnmodifiableSequencedCollection
                | Self::UnmodifiableSequencedSet
                | Self::UnmodifiableSequencedMap
                | Self::SequencedSetFromMap
                | Self::ReversedLinkedSet
                | Self::ReversedLinkedMap
                | Self::EntrySnapshot
                | Self::SequencedKeys
                | Self::SequencedValues
                | Self::SequencedEntries
                | Self::ReversedDeque
                | Self::ReversedLinkedList
                | Self::ReversedList
                | Self::ReversedRandomAccessList
                | Self::ReversedListIterator
                | Self::ReversedListListIterator
                | Self::ReversedListOrdering
                | Self::ReverseSortedSet
                | Self::ReverseSortedRange
                | Self::ReverseSortedIterator
                | Self::ReverseSortedRangeIterator
                | Self::ReverseSortedMap
                | Self::ReverseSortedMapRange
                | Self::ReverseSortedMapKeys
                | Self::ReverseSortedMapValues
                | Self::ReverseSortedMapEntries
                | Self::ReverseSortedMapRangeEntries
                | Self::ReverseSortedMapKeyIterator
                | Self::ReverseSortedMapValueIterator
                | Self::ReverseSortedMapEntryIterator
                | Self::ReverseSortedMapRangeIterator
                | Self::ReverseSortedMapEntry
        ) {
            21
        } else if matches!(
            self,
            Self::ArrayDequeAppendConsumer
                | Self::ArrayListSubListSpliterator
                | Self::PropertiesEntries
        ) {
            11
        } else if matches!(
            self,
            Self::ResourceSupplier
                | Self::BundleProvider
                | Self::AbstractBundleProvider
                | Self::ImmutableCollections
                | Self::List12
                | Self::ListN
                | Self::CollSer
                | Self::ImmutableMap1
                | Self::ImmutableMapN
                | Self::ImmutableMapKeys
                | Self::ImmutableMapValues
                | Self::ImmutableMapEntries
                | Self::ImmutableMapSingleEntry
                | Self::ImmutableMapIterator
                | Self::KeyValueHolder
        ) {
            9
        } else {
            8
        }
    }

    pub fn is_interface(self) -> bool {
        matches!(
            self,
            Self::Enumeration
                | Self::BundleControlProvider
                | Self::BundleProvider
                | Self::RandomGenerator
                | Self::StreamableGenerator
                | Self::JumpableGenerator
                | Self::LeapableGenerator
                | Self::ArbitrarilyJumpableGenerator
                | Self::SplittableGenerator
                | Self::Iterator
                | Self::Iterable
                | Self::Collection
                | Self::SequencedCollection
                | Self::SequencedSet
                | Self::List
                | Self::Set
                | Self::SortedSet
                | Self::SortedMap
                | Self::NavigableMap
                | Self::NavigableSet
                | Self::Queue
                | Self::Deque
                | Self::Spliterator
                | Self::IntSpliterator
                | Self::DoubleSpliterator
                | Self::ListIterator
                | Self::RandomAccess
                | Self::Map
                | Self::ConcurrentMap
                | Self::ConcurrentNavigableMap
                | Self::SequencedMap
                | Self::MapEntry
        )
    }

    pub fn access(self) -> u16 {
        match self {
            class if class.is_interface() => PUBLIC | ABSTRACT | INTERFACE,
            Self::IsoCountryCode => PUBLIC | ABSTRACT | ENUM | crate::java::classfile::STATIC,
            Self::FilteringMode => PUBLIC | FINAL | ENUM | crate::java::classfile::STATIC,
            Self::LocaleCategory => PUBLIC | FINAL | ENUM,
            Self::IllformedLocaleException => PUBLIC,
            Self::LanguageRange | Self::LocaleBuilder => PUBLIC | FINAL | crate::java::classfile::STATIC,
            Self::RandomWrapper => FINAL,
            Self::CollectorPartition => FINAL,
            Self::PartitionKeys
            | Self::PartitionValues
            | Self::PartitionEntries
            | Self::PartitionIterator => 0,
            Self::Scanner => PUBLIC | FINAL,
            Self::ScannerStream => FINAL,
            Self::BundleControl => PUBLIC | crate::java::classfile::STATIC,
            Self::AbstractCollection
            | Self::AbstractList
            | Self::AbstractSequentialList
            | Self::AbstractQueue
            | Self::ResourceBundle
            | Self::AbstractBundleProvider
            | Self::ListResourceBundle
            | Self::AbstractSet
            | Self::Dictionary
            | Self::EnumSet
            | Self::AbstractMap => PUBLIC | ABSTRACT,
            Self::StringTokenizer
            | Self::Random
            | Self::ArrayList
            | Self::CopyOnWriteArrayList
            | Self::CopyOnWriteArraySet
            | Self::LinkedList
            | Self::ArrayDeque
            | Self::ConcurrentLinkedQueue
            | Self::PriorityQueue
            | Self::TreeMap
            | Self::TreeSet
            | Self::Vector
            | Self::Stack
            | Self::HashSet
            | Self::BitSet
            | Self::LinkedHashSet
            | Self::HashMap
            | Self::Hashtable
            | Self::Properties
            | Self::IdentityHashMap
            | Self::WeakHashMap
            | Self::ConcurrentHashMap
            | Self::ConcurrentSkipListMap
            | Self::ConcurrentSkipListSet
            | Self::EnumMap
            | Self::PropertyResourceBundle
            | Self::ResourceBundleEnumeration
            | Self::LinkedHashMap => PUBLIC,
            Self::ArraysList
            | Self::IntArraySpliterator
            | Self::DoubleArraySpliterator
            | Self::LongArraySpliterator => FINAL,
            Self::Spliterators | Self::Uuid => PUBLIC | FINAL,
            Self::EmptySpliterator => ABSTRACT,
            Self::AbstractSpliterator
            | Self::AbstractIntSpliterator
            | Self::AbstractLongSpliterator
            | Self::AbstractDoubleSpliterator => PUBLIC | ABSTRACT,
            Self::EmptyReferenceSpliterator
            | Self::EmptyIntSpliterator
            | Self::EmptyLongSpliterator
            | Self::EmptyDoubleSpliterator
            | Self::IntIteratorSpliterator
            | Self::LongIteratorSpliterator
            | Self::DoubleIteratorSpliterator => FINAL,
            Self::EmptyList
            | Self::EmptySet
            | Self::SingletonSet
            | Self::EmptyMap
            | Self::SingletonMap
            | Self::EmptyIterator
            | Self::EmptyListIterator
            | Self::EmptyEnumeration
            | Self::UnmodifiableSet
            | Self::UnmodifiableSortedSet
            | Self::UnmodifiableNavigableSet
            | Self::SpliteratorIterator
            | Self::IntSpliteratorIterator
            | Self::DoubleSpliteratorIterator
            | Self::LongSpliteratorIterator
            | Self::IteratorSpliterator
            | Self::SortedSetSpliterator
            | Self::ReverseSortedSet
            | Self::ReverseSortedRange
            | Self::ReverseSortedIterator
            | Self::ReverseSortedRangeIterator
            | Self::ReverseSortedMap
            | Self::ReverseSortedMapRange
            | Self::ReverseSortedMapKeys
            | Self::ReverseSortedMapValues
            | Self::ReverseSortedMapEntries
            | Self::AbstractMapKeys
            | Self::AbstractMapValues
            | Self::ReverseSortedMapRangeEntries
            | Self::ReverseSortedMapKeyIterator
            | Self::ReverseSortedMapValueIterator
            | Self::ReverseSortedMapEntryIterator
            | Self::AbstractMapKeyIterator
            | Self::AbstractMapValueIterator
            | Self::ReverseSortedMapRangeIterator
            | Self::ReverseSortedMapEntry
            | Self::IteratorEnumeration => 0,
            Self::AbstractListIterator
            | Self::AbstractListListIterator
            | Self::AbstractSubList
            | Self::CopyOnWriteSubList
            | Self::AbstractRandomAccessSubList
            | Self::AbstractSubListIterator
            | Self::ArrayListSubList
            | Self::ArrayListSubListIterator
            | Self::ArrayListSubListSpliterator
            | Self::ReversedList
            | Self::ReversedRandomAccessList
            | Self::ReversedListIterator
            | Self::ReversedListListIterator
            | Self::ArrayListIterator
            | Self::ArrayListListIterator
            | Self::LinkedListIterator
            | Self::LinkedListDescendingIterator
            | Self::ReversedLinkedList
            | Self::VectorIterator
            | Self::VectorListIterator
            | Self::VectorEnumeration
            | Self::EnumMapKeys
            | Self::EnumMapValues
            | Self::EnumMapEntries
            | Self::EnumMapKeyIterator
            | Self::EnumMapValueIterator
            | Self::EnumMapEntryIterator
            | Self::EnumMapEntry => 0,
            Self::EnumMapIterator => ABSTRACT,
            Self::IdentityIterator => ABSTRACT,
            Self::IdentityKeys
            | Self::IdentityValues
            | Self::IdentityEntries
            | Self::IdentityKeyIterator
            | Self::IdentityValueIterator
            | Self::IdentityEntryIterator
            | Self::IdentityEntry
            | Self::IdentitySpliterator => 0,
            Self::IdentityKeySpliterator
            | Self::IdentityValueSpliterator
            | Self::IdentityEntrySpliterator => FINAL,
            Self::SetFromMap | Self::SequencedSetFromMap | Self::ReversedLinkedSet => 0,
            Self::HashtableKeys
            | Self::HashtableValues
            | Self::HashtableEntries
            | Self::HashtableEnumerator
            | Self::HashtableEntry
            | Self::PropertiesEntries
            | Self::SynchronizedMap
            | Self::SynchronizedSortedMap
            | Self::SynchronizedNavigableMap
            | Self::SynchronizedSortedSet
            | Self::SynchronizedNavigableSet
            | Self::SynchronizedCollection
            | Self::SynchronizedList
            | Self::SynchronizedRandomAccessList
            | Self::SynchronizedSet => 0,
            Self::ConcurrentCollectionView => ABSTRACT,
            Self::ConcurrentTraverser | Self::ConcurrentIterator => 0,
            Self::ConcurrentValues
            | Self::ConcurrentEntries
            | Self::ConcurrentEntry
            | Self::ConcurrentKeyIterator
            | Self::ConcurrentValueIterator
            | Self::ConcurrentEntryIterator => FINAL,
            Self::UnmodifiableCollection
            | Self::UnmodifiableList
            | Self::CopiesList
            | Self::CheckedQueue
            | Self::AsLifoQueue
            | Self::CheckedCollection
            | Self::CheckedSet
            | Self::CheckedSortedSet
            | Self::CheckedNavigableSet
            | Self::CheckedList
            | Self::CheckedRandomAccessList
            | Self::CheckedIterator
            | Self::CheckedListIterator
            | Self::UnmodifiableRandomAccessList => 0,
            Self::UnmodifiableListIterator => FINAL,
            Self::HashKeys | Self::HashValues | Self::HashEntries | Self::HashIterator => FINAL,
            Self::WeakEntry
            | Self::WeakKeys
            | Self::WeakValues
            | Self::WeakEntries
            | Self::WeakIterator
            | Self::WeakSpliterator => 0,
            Self::WeakKeySpliterator | Self::WeakValueSpliterator | Self::WeakEntrySpliterator => {
                FINAL
            }
            Self::EntrySnapshot => PUBLIC | FINAL,
            Self::EntryComparator => FINAL,
            Self::SimpleEntry | Self::SimpleImmutableEntry => PUBLIC,
            Self::CollSer | Self::ImmutableMap1 | Self::ImmutableMapN | Self::KeyValueHolder => {
                FINAL
            }
            Self::ImmutableMapKeys
            | Self::ImmutableMapValues
            | Self::ImmutableMapEntries
            | Self::ImmutableMapSingleEntry
            | Self::ImmutableMapIterator => 0,
            Self::LinkedKeys
            | Self::LinkedValues
            | Self::LinkedEntries
            | Self::SequencedKeys
            | Self::SequencedValues
            | Self::SequencedEntries => FINAL,
            Self::RegularEnumSet | Self::JumboEnumSet | Self::EnumSetIterator => FINAL,
            Self::HashNode
            | Self::ConcurrentNode
            | Self::LinkedHashEntry
            | Self::ReversedLinkedMap => 0,
            Self::LinkedListNode => 0,
            Self::ArrayDequeIterator | Self::ArrayDequeDescendingIterator | Self::ReversedDeque => {
                0
            }
            Self::ArrayDequeSpliterator
            | Self::VectorSpliterator
            | Self::ArrayListSpliterator
            | Self::CopyOnWriteIterator => FINAL,
            Self::TreeMapEntry | Self::TreeMapAscendingRange | Self::TreeMapDescendingRange => {
                FINAL
            }
            Self::TreeMapRange => ABSTRACT,
            Self::UnmodifiableMap
            | Self::UnmodifiableSortedMap
            | Self::UnmodifiableNavigableMap
            | Self::EmptyNavigableMap
            | Self::EmptyNavigableSet
            | Self::UnmodifiableSequencedCollection
            | Self::UnmodifiableSequencedSet
            | Self::UnmodifiableSequencedMap => 0,
            Self::CheckedMap | Self::CheckedSortedMap | Self::CheckedNavigableMap => 0,
            Self::TreeMapKeys
            | Self::TreeMapValues
            | Self::TreeMapEntries
            | Self::TreeMapKeyIterator
            | Self::TreeMapDescendingIterator
            | Self::TreeMapValueIterator
            | Self::TreeMapEntryIterator => 0,
            Self::SkipListSubMap
            | Self::SkipListKeys
            | Self::SkipListValues
            | Self::SkipListEntries
            | Self::SkipListIterator => 0,
            Self::PriorityQueueIterator
            | Self::ConcurrentLinkedQueueNode
            | Self::ConcurrentLinkedQueueIterator
            | Self::ConcurrentLinkedQueueSpliterator
            | Self::PriorityQueueSpliterator
            | Self::TreeSetRangeIterator
            | Self::TreeSetDescendingRangeIterator
            | Self::TreeSetSpliterator
            | Self::TreeSetDescendingSpliterator
            | Self::LinkedListSpliterator
            | Self::ImmutableCollections
            | Self::List12
            | Self::ListN => FINAL,
            Self::ArrayDequeAppendConsumer | Self::ConcurrentReplaceAllAction => {
                FINAL | crate::java::classfile::SYNTHETIC
            }
            _ => PUBLIC | FINAL,
        }
    }

    pub fn parent(self) -> Builtin {
        Builtin::Collections(match self {
            Self::RandomWrapper => Self::Random,
            Self::LocaleCategory | Self::FilteringMode | Self::IsoCountryCode => return Builtin::Enum,
            Self::IllformedLocaleException => return Builtin::RuntimeException,
            Self::ArrayList
            | Self::ArrayListSubList
            | Self::AbstractSubList
            | Self::CopyOnWriteSubList
            | Self::Vector
            | Self::CopiesList
            | Self::SingletonList
            | Self::ImmutableList
            | Self::List12
            | Self::ListN
            | Self::ArraysList
            | Self::EmptyList => Self::AbstractList,
            Self::Stack => Self::Vector,
            Self::PriorityQueue | Self::ConcurrentLinkedQueue | Self::AsLifoQueue => {
                Self::AbstractQueue
            }
            Self::AbstractSequentialList => Self::AbstractList,
            Self::LinkedList => Self::AbstractSequentialList,
            Self::ReversedLinkedList => Self::LinkedList,
            Self::AbstractRandomAccessSubList => Self::AbstractSubList,
            Self::AbstractList | Self::AbstractQueue | Self::AbstractSet | Self::ArrayDeque => {
                Self::AbstractCollection
            }
            Self::AbstractListListIterator => Self::AbstractListIterator,
            Self::ListResourceBundle | Self::PropertyResourceBundle => Self::ResourceBundle,
            Self::HashSet | Self::EnumSet | Self::TreeSet => Self::AbstractSet,
            Self::ReverseSortedRange => Self::AbstractSet,
            Self::ReverseSortedMap | Self::ReverseSortedMapRange => Self::AbstractMap,
            Self::ReverseSortedMapKeys
            | Self::ReverseSortedMapEntries
            | Self::AbstractMapKeys
            | Self::ReverseSortedMapRangeEntries => Self::AbstractSet,
            Self::ReverseSortedMapValues | Self::AbstractMapValues => {
                Self::AbstractCollection
            }
            Self::UnmodifiableEntrySet => Self::AbstractSet,
            Self::LinkedHashSet => Self::HashSet,
            Self::UnmodifiableList
            | Self::UnmodifiableSet
            | Self::UnmodifiableSequencedCollection => Self::UnmodifiableCollection,
            Self::UnmodifiableSequencedSet => Self::UnmodifiableSequencedCollection,
            Self::UnmodifiableSequencedMap => Self::UnmodifiableMap,
            Self::UnmodifiableSortedSet => Self::UnmodifiableSet,
            Self::UnmodifiableNavigableSet => Self::UnmodifiableSortedSet,
            Self::SortedSetSpliterator => Self::IteratorSpliterator,
            Self::EmptyReferenceSpliterator
            | Self::EmptyIntSpliterator
            | Self::EmptyLongSpliterator
            | Self::EmptyDoubleSpliterator => Self::EmptySpliterator,
            Self::UnmodifiableRandomAccessList => Self::UnmodifiableList,
            Self::CheckedList | Self::CheckedSet | Self::CheckedQueue => Self::CheckedCollection,
            Self::CheckedSortedSet => Self::CheckedSet,
            Self::CheckedNavigableSet => Self::CheckedSortedSet,
            Self::CheckedRandomAccessList => Self::CheckedList,
            Self::ReversedRandomAccessList => Self::ReversedList,
            Self::SynchronizedSet | Self::SynchronizedList => Self::SynchronizedCollection,
            Self::SynchronizedRandomAccessList => Self::SynchronizedList,
            Self::SynchronizedSortedSet => Self::SynchronizedSet,
            Self::SynchronizedNavigableSet => Self::SynchronizedSortedSet,
            Self::SynchronizedSortedMap => Self::SynchronizedMap,
            Self::SynchronizedNavigableMap => Self::SynchronizedSortedMap,
            Self::Hashtable => Self::Dictionary,
            Self::Properties => Self::Hashtable,
            Self::SetFromMap | Self::ReversedLinkedSet => Self::AbstractSet,
            Self::SequencedSetFromMap => Self::SetFromMap,
            Self::RegularEnumSet | Self::JumboEnumSet => Self::EnumSet,
            Self::ImmutableSet
            | Self::EmptySet
            | Self::SingletonSet
            | Self::CopyOnWriteArraySet
            | Self::ConcurrentSkipListSet => Self::AbstractSet,
            Self::HashMap
            | Self::IdentityHashMap
            | Self::WeakHashMap
            | Self::ConcurrentHashMap
            | Self::ConcurrentSkipListMap
            | Self::SkipListSubMap
            | Self::EnumMap
            | Self::TreeMap
            | Self::TreeMapRange
            | Self::ReversedLinkedMap
            | Self::EmptyMap
            | Self::SingletonMap
            | Self::ImmutableMap1
            | Self::CollectorPartition
            | Self::ImmutableMapN => Self::AbstractMap,
            Self::PartitionKeys | Self::PartitionEntries => Self::AbstractSet,
            Self::PartitionValues => Self::AbstractCollection,
            Self::ImmutableMapKeys | Self::ImmutableMapEntries | Self::ImmutableMapSingleEntry => {
                Self::AbstractSet
            }
            Self::TreeMapKeys | Self::TreeMapEntries => Self::AbstractSet,
            Self::TreeMapValues => Self::AbstractCollection,
            Self::TreeMapAscendingRange | Self::TreeMapDescendingRange => Self::TreeMapRange,
            Self::UnmodifiableSortedMap => Self::UnmodifiableMap,
            Self::UnmodifiableNavigableMap => Self::UnmodifiableSortedMap,
            Self::EmptyNavigableMap => Self::UnmodifiableNavigableMap,
            Self::EmptyNavigableSet => Self::UnmodifiableNavigableSet,
            Self::CheckedSortedMap => Self::CheckedMap,
            Self::CheckedNavigableMap => Self::CheckedSortedMap,
            Self::SkipListKeys | Self::SkipListEntries => Self::AbstractSet,
            Self::SkipListValues => Self::AbstractCollection,
            Self::ImmutableMapValues => Self::AbstractCollection,
            Self::EmptyListIterator => Self::EmptyIterator,
            Self::LinkedHashMap => Self::HashMap,
            Self::LinkedHashEntry => Self::HashNode,
            Self::WeakEntry => return Builtin::Reference(super::references::Class::Weak),
            Self::WeakKeySpliterator | Self::WeakValueSpliterator | Self::WeakEntrySpliterator => {
                Self::WeakSpliterator
            }
            Self::HashKeys
            | Self::HashtableKeys
            | Self::HashtableEntries
            | Self::IdentityKeys
            | Self::IdentityEntries
            | Self::WeakKeys
            | Self::WeakEntries
            | Self::EnumMapKeys
            | Self::EnumMapEntries
            | Self::HashEntries
            | Self::LinkedKeys
            | Self::LinkedEntries
            | Self::SequencedKeys
            | Self::SequencedEntries => Self::AbstractSet,
            Self::HashValues
            | Self::HashtableValues
            | Self::IdentityValues
            | Self::WeakValues
            | Self::EnumMapValues
            | Self::LinkedValues
            | Self::SequencedValues => Self::AbstractCollection,
            Self::ArrayListListIterator => Self::ArrayListIterator,
            Self::VectorListIterator => Self::VectorIterator,
            Self::EnumMapKeyIterator | Self::EnumMapValueIterator | Self::EnumMapEntryIterator => {
                Self::EnumMapIterator
            }
            Self::ConcurrentKeySet | Self::ConcurrentValues | Self::ConcurrentEntries => {
                Self::ConcurrentCollectionView
            }
            Self::ConcurrentKeyIterator
            | Self::ConcurrentValueIterator
            | Self::ConcurrentEntryIterator => Self::ConcurrentIterator,
            Self::ConcurrentIterator => Self::ConcurrentTraverser,
            Self::IdentityKeyIterator
            | Self::IdentityValueIterator
            | Self::IdentityEntryIterator => Self::IdentityIterator,
            Self::IdentityKeySpliterator
            | Self::IdentityValueSpliterator
            | Self::IdentityEntrySpliterator => Self::IdentitySpliterator,
            _ => return Builtin::Object,
        })
    }

    pub fn interfaces(self, release: u16) -> &'static [Builtin] {
        use Builtin::Collections;
        match self {
            Self::AbstractBundleProvider => &[Collections(Self::BundleProvider)],
            Self::Random if release >= 17 => {
                &[Collections(Self::RandomGenerator), Builtin::Serializable]
            }
            Self::RandomWrapper => &[Collections(Self::RandomGenerator)],
            Self::Random => &[Builtin::Serializable],
            Self::SplittableRandom if release >= 17 => &[
                Collections(Self::RandomGenerator),
                Collections(Self::SplittableGenerator),
            ],
            Self::JumpSupplier => &[Builtin::Sam(super::sam::SUPPLIER)],
            Self::SplittableGenerator | Self::JumpableGenerator => {
                &[Collections(Self::StreamableGenerator)]
            }
            Self::LeapableGenerator => &[Collections(Self::JumpableGenerator)],
            Self::ArbitrarilyJumpableGenerator
            | Self::Xoroshiro128
            | Self::InternalXoroshiro128
            | Self::Xoshiro256
            | Self::InternalXoshiro256 => &[Collections(Self::LeapableGenerator)],
            Self::StreamableGenerator => &[Collections(Self::RandomGenerator)],
            Self::L32X64
            | Self::InternalL32X64
            | Self::L64X128
            | Self::InternalL64X128
            | Self::L64X128StarStar
            | Self::InternalL64X128StarStar
            | Self::L64X256
            | Self::InternalL64X256
            | Self::L64X1024
            | Self::InternalL64X1024
            | Self::L128X128
            | Self::InternalL128X128
            | Self::L128X256
            | Self::InternalL128X256
            | Self::L128X1024
            | Self::InternalL128X1024 => &[Collections(Self::SplittableGenerator)],
            Self::GeneratorSpliterator => &[Collections(Self::Spliterator)],
            Self::SplitRandomSupplier | Self::RandomSupplier => {
                &[Builtin::Sam(super::sam::LONG_SUPPLIER)]
            }
            Self::Scanner => &[Collections(Self::Iterator), Builtin::Closeable],
            Self::ScannerStream => &[
                Collections(Self::Spliterator),
                Builtin::Sam(super::sam::RUNNABLE),
            ],
            Self::Uuid => &[
                Builtin::Serializable,
                Builtin::Crypto(super::crypto::Class::Comparable),
            ],
            Self::StringTokenizer
            | Self::ArrayEnumeration
            | Self::CompoundEnumeration
            | Self::EmptyEnumeration
            | Self::IteratorEnumeration
            | Self::ResourceBundleEnumeration
            | Self::VectorEnumeration => &[Collections(Self::Enumeration)],
            Self::ResourceSupplier => &[Builtin::Sam(super::sam::SUPPLIER)],
            Self::EnumerationIterator
            | Self::AbstractListIterator
            | Self::ArrayListIterator
            | Self::ReversedListIterator
            | Self::LinkedListDescendingIterator
            | Self::ArrayDequeIterator
            | Self::ConcurrentLinkedQueueIterator
            | Self::PriorityQueueIterator
            | Self::TreeSetIterator
            | Self::TreeSetDescendingIterator
            | Self::ArrayDequeDescendingIterator
            | Self::VectorIterator
            | Self::EnumSetIterator
            | Self::EnumMapIterator
            | Self::EmptyIterator
            | Self::SingletonSetIterator
            | Self::ListIterator
            | Self::UnmodifiableEntryIterator
            | Self::CheckedIterator
            | Self::CheckedEntryIterator
            | Self::ReverseSortedIterator
            | Self::ReverseSortedRangeIterator
            | Self::ReverseSortedMapKeyIterator
            | Self::ReverseSortedMapValueIterator
            | Self::ReverseSortedMapEntryIterator
            | Self::AbstractMapKeyIterator
            | Self::AbstractMapValueIterator
            | Self::ReverseSortedMapRangeIterator
            | Self::UnmodifiableIterator => &[Collections(Self::Iterator)],
            Self::TreeSetRangeIterator | Self::TreeSetDescendingRangeIterator => {
                &[Collections(Self::Iterator), Collections(Self::Spliterator)]
            }
            Self::IntSpliterator | Self::DoubleSpliterator => &[Builtin::Streams(
                super::streams::Class::PrimitiveSpliterator,
            )],
            Self::IntBoxedConsumer => &[Builtin::Sam(super::sam::INT_CONSUMER)],
            Self::DoubleBoxedConsumer => &[Builtin::Sam(super::sam::DOUBLE_CONSUMER)],
            Self::AbstractIntSpliterator
            | Self::IntIteratorSpliterator
            | Self::EmptyIntSpliterator
            | Self::IntArraySpliterator => &[Collections(Self::IntSpliterator)],
            Self::AbstractDoubleSpliterator
            | Self::DoubleIteratorSpliterator
            | Self::EmptyDoubleSpliterator
            | Self::DoubleArraySpliterator => &[Collections(Self::DoubleSpliterator)],
            Self::AbstractLongSpliterator
            | Self::LongIteratorSpliterator
            | Self::EmptyLongSpliterator
            | Self::LongArraySpliterator => {
                &[Builtin::Streams(super::streams::Class::LongSpliterator)]
            }
            Self::SpliteratorIterator => &[
                Collections(Self::Iterator),
                Builtin::Sam(super::sam::CONSUMER),
            ],
            Self::IntSpliteratorIterator => &[
                Builtin::Streams(super::streams::Class::IntIterator),
                Builtin::Sam(super::sam::INT_CONSUMER),
            ],
            Self::DoubleSpliteratorIterator => &[
                Builtin::Streams(super::streams::Class::DoubleIterator),
                Builtin::Sam(super::sam::DOUBLE_CONSUMER),
            ],
            Self::LongSpliteratorIterator => &[
                Builtin::Streams(super::streams::Class::LongIterator),
                Builtin::Sam(super::sam::LONG_CONSUMER),
            ],
            Self::AbstractListListIterator
            | Self::AbstractSubListIterator
            | Self::ArrayListSubListIterator
            | Self::ArrayListListIterator
            | Self::ReversedListListIterator
            | Self::LinkedListIterator
            | Self::VectorListIterator => &[Collections(Self::ListIterator)],
            Self::SingletonListIterator
            | Self::UnmodifiableListIterator
            | Self::CheckedListIterator
            | Self::EmptyListIterator => &[Collections(Self::ListIterator)],
            Self::Collection => &[Collections(Self::Iterable)],
            Self::AbstractCollection | Self::SequencedCollection => {
                &[Collections(Self::Collection)]
            }
            Self::List if release >= 21 => &[Collections(Self::SequencedCollection)],
            Self::SequencedSet => &[
                Collections(Self::SequencedCollection),
                Collections(Self::Set),
            ],
            Self::SortedSet if release >= 21 => {
                &[Collections(Self::Set), Collections(Self::SequencedSet)]
            }
            Self::SortedSet => &[Collections(Self::Set)],
            Self::ReverseSortedSet | Self::ReverseSortedRange => &[Collections(Self::SortedSet)],
            Self::ReverseSortedMap | Self::ReverseSortedMapRange => &[Collections(Self::SortedMap)],
            Self::ReverseSortedMapEntry => &[Collections(Self::MapEntry)],
            Self::NavigableSet => &[Collections(Self::SortedSet)],
            Self::SortedMap if release >= 21 => &[Collections(Self::SequencedMap)],
            Self::SortedMap => &[Collections(Self::Map)],
            Self::NavigableMap => &[Collections(Self::SortedMap)],
            Self::TreeMap => &[
                Collections(Self::NavigableMap),
                Builtin::Cloneable,
                Builtin::Serializable,
            ],
            Self::TreeMapRange => &[Collections(Self::NavigableMap), Builtin::Serializable],
            Self::TreeMapKeys => &[Collections(Self::NavigableSet)],
            Self::TreeMapEntry => &[Collections(Self::MapEntry)],
            Self::TreeMapKeyIterator
            | Self::TreeMapDescendingIterator
            | Self::TreeMapValueIterator
            | Self::TreeMapEntryIterator => &[Collections(Self::Iterator)],
            Self::TreeSet => &[
                Collections(Self::NavigableSet),
                Builtin::Cloneable,
                Builtin::Serializable,
            ],
            Self::List | Self::Queue | Self::Set => &[Collections(Self::Collection)],
            Self::Deque if release >= 21 => &[
                Collections(Self::Queue),
                Collections(Self::SequencedCollection),
            ],
            Self::Deque => &[Collections(Self::Queue)],
            Self::ArrayDeque => &[
                Collections(Self::Deque),
                Builtin::Cloneable,
                Builtin::Serializable,
            ],
            Self::ReversedDeque => &[Collections(Self::Deque)],
            Self::ReversedList => &[Collections(Self::List)],
            Self::ReversedRandomAccessList => &[Collections(Self::RandomAccess)],
            Self::ReversedListOrdering => &[Builtin::Sam(super::sam::COMPARATOR)],
            Self::ArrayDequeSpliterator
            | Self::ConcurrentLinkedQueueSpliterator
            | Self::PriorityQueueSpliterator
            | Self::TreeSetSpliterator
            | Self::TreeSetDescendingSpliterator
            | Self::LinkedListSpliterator
            | Self::VectorSpliterator
            | Self::ArrayListSpliterator
            | Self::ArrayListSubListSpliterator
            | Self::SingletonSetSpliterator
            | Self::IdentityKeySpliterator
            | Self::IdentityValueSpliterator
            | Self::IdentityEntrySpliterator
            | Self::WeakKeySpliterator
            | Self::WeakValueSpliterator
            | Self::WeakEntrySpliterator
            | Self::EmptyReferenceSpliterator
            | Self::AbstractSpliterator
            | Self::IteratorSpliterator
            | Self::ArraySpliterator => &[Collections(Self::Spliterator)],
            Self::ArrayDequeAppendConsumer => &[Builtin::Sam(super::sam::CONSUMER)],
            Self::AbstractQueue => &[Collections(Self::Queue)],
            Self::AsLifoQueue | Self::CheckedQueue => {
                &[Collections(Self::Queue), Builtin::Serializable]
            }
            Self::ConcurrentLinkedQueue => &[Collections(Self::Queue), Builtin::Serializable],
            Self::PriorityQueue => &[Builtin::Serializable],
            Self::ArraySet | Self::AbstractSet => &[Collections(Self::Set)],
            Self::SetFromMap => &[Collections(Self::Set), Builtin::Serializable],
            Self::SequencedSetFromMap | Self::ReversedLinkedSet => {
                &[Collections(Self::SequencedSet)]
            }
            Self::UnmodifiableSet => &[Collections(Self::Set), Builtin::Serializable],
            Self::UnmodifiableSortedSet => &[Collections(Self::SortedSet), Builtin::Serializable],
            Self::UnmodifiableNavigableSet => {
                &[Collections(Self::NavigableSet), Builtin::Serializable]
            }
            Self::UnmodifiableSequencedCollection => &[
                Collections(Self::SequencedCollection),
                Builtin::Serializable,
            ],
            Self::UnmodifiableSequencedSet => {
                &[Collections(Self::SequencedSet), Builtin::Serializable]
            }
            Self::UnmodifiableSequencedMap => {
                &[Collections(Self::SequencedMap), Builtin::Serializable]
            }
            Self::UnmodifiableCollection => &[Collections(Self::Collection), Builtin::Serializable],
            Self::SynchronizedSortedMap => &[Collections(Self::SortedMap)],
            Self::SynchronizedNavigableMap => &[Collections(Self::NavigableMap)],
            Self::SynchronizedSortedSet => &[Collections(Self::SortedSet)],
            Self::SynchronizedNavigableSet => &[Collections(Self::NavigableSet)],
            Self::SynchronizedCollection => &[Collections(Self::Collection), Builtin::Serializable],
            Self::SynchronizedSet | Self::PropertiesEntries => &[Collections(Self::Set)],
            Self::UnmodifiableList => &[Collections(Self::List)],
            Self::UnmodifiableRandomAccessList => &[Collections(Self::RandomAccess)],
            Self::CheckedCollection => &[Collections(Self::Collection), Builtin::Serializable],
            Self::CheckedSet => &[Collections(Self::Set), Builtin::Serializable],
            Self::CheckedSortedSet => &[Collections(Self::SortedSet), Builtin::Serializable],
            Self::CheckedNavigableSet => &[Collections(Self::NavigableSet), Builtin::Serializable],
            Self::CheckedList | Self::SynchronizedList => &[Collections(Self::List)],
            Self::CheckedRandomAccessList | Self::SynchronizedRandomAccessList => {
                &[Collections(Self::RandomAccess)]
            }
            Self::CopiesFunction => &[Builtin::Sam(super::sam::INT_FUNCTION)],
            Self::CheckedListOperator => &[Builtin::Sam(super::sam::UNARY_OPERATOR)],
            Self::ImmutableSet
            | Self::EmptySet
            | Self::EmptyMap
            | Self::SingletonSet
            | Self::SingletonMap
            | Self::CollSer
            | Self::ImmutableMap1
            | Self::ImmutableMapN => &[Builtin::Serializable],
            Self::BitSet | Self::EnumSet => &[Builtin::Cloneable, Builtin::Serializable],
            Self::Locale => &[Builtin::Cloneable, Builtin::Serializable],
            Self::EnumMap => &[Builtin::Serializable, Builtin::Cloneable],
            Self::LinkedHashSet if release >= 21 => &[
                Collections(Self::SequencedSet),
                Builtin::Cloneable,
                Builtin::Serializable,
            ],
            Self::HashSet | Self::LinkedHashSet => &[
                Collections(Self::Set),
                Builtin::Cloneable,
                Builtin::Serializable,
            ],
            Self::CopiesList
            | Self::SingletonList
            | Self::ImmutableList
            | Self::List12
            | Self::ListN
            | Self::ArraysList
            | Self::EmptyList => &[Collections(Self::RandomAccess), Builtin::Serializable],
            Self::AbstractList => &[Collections(Self::List)],
            Self::AbstractMap | Self::SequencedMap => &[Collections(Self::Map)],
            Self::UnmodifiableMap | Self::CheckedMap | Self::SynchronizedMap => {
                &[Collections(Self::Map), Builtin::Serializable]
            }
            Self::UnmodifiableSortedMap => &[Collections(Self::SortedMap)],
            Self::UnmodifiableNavigableMap => {
                &[Collections(Self::NavigableMap), Builtin::Serializable]
            }
            Self::EmptyNavigableMap | Self::EmptyNavigableSet => &[Builtin::Serializable],
            Self::CheckedSortedMap => &[Collections(Self::SortedMap), Builtin::Serializable],
            Self::CheckedNavigableMap => &[Collections(Self::NavigableMap), Builtin::Serializable],
            Self::UnmodifiableEntrySet => &[Builtin::Serializable],
            Self::UnmodifiableEntry | Self::CheckedEntry => &[Collections(Self::MapEntry)],
            Self::CheckedEntrySet => &[Collections(Self::Set)],
            Self::CheckedMapFunction => &[Builtin::Sam(super::sam::FUNCTION)],
            Self::CheckedMapBiFunction => &[Builtin::Sam(super::sam::BI_FUNCTION)],
            Self::ConcurrentMap => &[Collections(Self::Map)],
            Self::ConcurrentNavigableMap => &[
                Collections(Self::ConcurrentMap),
                Collections(Self::NavigableMap),
            ],
            Self::SkipListSubMap => &[Collections(Self::ConcurrentNavigableMap), Builtin::Serializable],
            Self::ConcurrentSkipListMap => &[
                Collections(Self::ConcurrentNavigableMap),
                Builtin::Cloneable,
                Builtin::Serializable,
            ],
            Self::ConcurrentSkipListSet => &[
                Collections(Self::NavigableSet),
                Builtin::Cloneable,
                Builtin::Serializable,
            ],
            Self::SkipListKeys => &[Collections(Self::NavigableSet)],
            Self::SkipListIterator => &[Collections(Self::Iterator)],
            Self::ConcurrentReplaceAllAction => &[Builtin::Sam(super::sam::BI_CONSUMER)],
            Self::ConcurrentHashMap => &[Collections(Self::ConcurrentMap), Builtin::Serializable],
            Self::ConcurrentCollectionView => {
                &[Collections(Self::Collection), Builtin::Serializable]
            }
            Self::ConcurrentKeySet | Self::ConcurrentEntries => &[Collections(Self::Set)],
            Self::ConcurrentKeyIterator | Self::ConcurrentValueIterator => {
                &[Collections(Self::Iterator), Collections(Self::Enumeration)]
            }
            Self::ConcurrentEntryIterator => &[Collections(Self::Iterator)],
            Self::ConcurrentEntry => &[Collections(Self::MapEntry)],
            Self::LinkedHashMap if release >= 21 => &[Collections(Self::SequencedMap)],
            Self::LinkedHashMap => &[Collections(Self::Map)],
            Self::ReversedLinkedMap => &[Collections(Self::SequencedMap)],
            Self::LinkedKeys | Self::LinkedEntries if release >= 21 => {
                &[Collections(Self::SequencedSet)]
            }
            Self::LinkedValues if release >= 21 => &[Collections(Self::SequencedCollection)],
            Self::SequencedKeys | Self::SequencedEntries => &[Collections(Self::SequencedSet)],
            Self::SequencedValues => &[Collections(Self::SequencedCollection)],
            Self::IdentityHashMap => &[
                Collections(Self::Map),
                Builtin::Serializable,
                Builtin::Cloneable,
            ],
            Self::HashMap | Self::Hashtable => &[
                Collections(Self::Map),
                Builtin::Cloneable,
                Builtin::Serializable,
            ],
            Self::WeakHashMap => &[Collections(Self::Map)],
            Self::HashNode
            | Self::ConcurrentNode
            | Self::HashtableEntry
            | Self::IdentityEntry
            | Self::WeakEntry
            | Self::EntrySnapshot
            | Self::KeyValueHolder
            | Self::EnumMapEntry => &[Collections(Self::MapEntry)],
            Self::SimpleEntry | Self::SimpleImmutableEntry => {
                &[Collections(Self::MapEntry), Builtin::Serializable]
            }
            Self::EntryComparator => &[Builtin::Sam(super::sam::COMPARATOR), Builtin::Serializable],
            Self::Currency => &[Builtin::Serializable],
            Self::HashIterator | Self::IdentityIterator | Self::WeakIterator => {
                &[Collections(Self::Iterator)]
            }
            Self::CollectorPartition => &[Collections(Self::Map)],
            Self::PartitionIterator | Self::ImmutableMapIterator => &[Collections(Self::Iterator)],
            Self::HashtableEnumerator => {
                &[Collections(Self::Iterator), Collections(Self::Enumeration)]
            }
            Self::ArrayList | Self::Vector | Self::CopyOnWriteArrayList => &[
                Collections(Self::List),
                Collections(Self::RandomAccess),
                Builtin::Cloneable,
                Builtin::Serializable,
            ],
            Self::CopyOnWriteArraySet => &[Builtin::Serializable],
            Self::ArrayListSubList => &[Collections(Self::RandomAccess)],
            Self::CopyOnWriteIterator => &[Collections(Self::ListIterator)],
            Self::AbstractRandomAccessSubList | Self::CopyOnWriteSubList => &[Collections(Self::RandomAccess)],
            Self::LinkedList => &[
                Collections(Self::List),
                Collections(Self::Deque),
                Builtin::Cloneable,
                Builtin::Serializable,
            ],
            _ => &[],
        }
    }

    pub fn fields(self) -> &'static [ValType] {
        match self {
            Self::TreeSet => tree_set::FIELDS,
            Self::TreeMap => tree_map::FIELDS,
            Self::TreeMapRange => tree_map::RANGE_FIELDS,
            Self::TreeMapKeys | Self::TreeMapValues | Self::TreeMapEntries => tree_map::VIEW_FIELDS,
            Self::TreeMapEntry => tree_map::ENTRY_FIELDS,
            Self::EntryComparator => &[ValType::I32, PAYLOAD],
            Self::TreeMapKeyIterator
            | Self::TreeMapDescendingIterator
            | Self::TreeMapValueIterator
            | Self::TreeMapEntryIterator => tree_map::ITERATOR_FIELDS,
            Self::TreeSetState => tree_set::STATE_FIELDS,
            Self::TreeSetBounds => tree_set::BOUNDS_FIELDS,
            Self::TreeSetNode => tree_set::NODE_FIELDS,
            Self::TreeSetIterator | Self::TreeSetDescendingIterator => tree_set::ITERATOR_FIELDS,
            Self::TreeSetRangeIterator | Self::TreeSetDescendingRangeIterator => {
                tree_set::RANGE_ITERATOR_FIELDS
            }
            Self::TreeSetSpliterator | Self::TreeSetDescendingSpliterator => {
                tree_set::SPLITERATOR_FIELDS
            }
            Self::ArrayEnumeration => &[PAYLOAD, ValType::I32, ValType::I32],
            Self::StringTokenizer => string_tokenizer::FIELDS,
            Self::Scanner => scanner::FIELDS,
            Self::ScannerStream => scanner::STREAM_FIELDS,
            Self::Uuid => &[ValType::I64, ValType::I64],
            Self::RandomWrapper => &[PAYLOAD],
            Self::Random => random::FIELDS,
            Self::RandomGeneratorFactory => &[ValType::I32],
            Self::JumpSupplier => &[PAYLOAD, ValType::I32, ValType::F64],
            Self::Xoroshiro128 | Self::InternalXoroshiro128 => &[ValType::I64; 2],
            Self::Xoshiro256 | Self::InternalXoshiro256 => &[ValType::I64; 4],
            Self::SplittableRandom => &[ValType::I64; 2],
            Self::L32X64 | Self::InternalL32X64 => &[ValType::I32; 4],
            Self::L64X128
            | Self::InternalL64X128
            | Self::L64X128StarStar
            | Self::InternalL64X128StarStar => &[ValType::I64; 4],
            Self::L64X256 | Self::InternalL64X256 | Self::L128X128 | Self::InternalL128X128 => {
                &[ValType::I64; 6]
            }
            Self::L128X256 | Self::InternalL128X256 => &[ValType::I64; 8],
            Self::L128X1024 | Self::InternalL128X1024 => &[
                ValType::I64,
                ValType::I64,
                ValType::I64,
                ValType::I64,
                PAYLOAD,
                ValType::I32,
            ],
            Self::L64X1024 | Self::InternalL64X1024 => {
                &[ValType::I64, ValType::I64, PAYLOAD, ValType::I32]
            }
            Self::GeneratorSpliterator => {
                &[PAYLOAD, PAYLOAD, ValType::I64, ValType::I64, ValType::I64]
            }
            Self::SplitRandomSupplier | Self::RandomSupplier => {
                &[PAYLOAD, ValType::I32, ValType::I64, ValType::I64]
            }
            Self::CompoundEnumeration | Self::IteratorEnumeration => &[PAYLOAD; 2],
            Self::ResourceSupplier => &[PAYLOAD; 2],
            Self::EnumerationIterator
            | Self::ArraySet
            | Self::HashSet
            | Self::ImmutableSet
            | Self::UnmodifiableCollection
            | Self::UnmodifiableListIterator
            | Self::UnmodifiableEntrySet
            | Self::UnmodifiableEntryIterator
            | Self::UnmodifiableEntry
            | Self::CheckedIterator => &[PAYLOAD],
            Self::UnmodifiableIterator => &[PAYLOAD, ValType::I32],
            Self::AsLifoQueue | Self::CopiesFunction => &[PAYLOAD],
            Self::CheckedCollection => list::checked::VIEW_FIELDS,
            Self::CheckedListIterator | Self::CheckedListOperator => list::checked::FIELDS,
            Self::UnmodifiableMap => &[PAYLOAD; 4],
            Self::CheckedMap => map::checked::FIELDS,
            Self::CheckedEntrySet | Self::CheckedEntryIterator | Self::CheckedEntry => {
                map::checked::ENTRY_FIELDS
            }
            Self::CheckedMapFunction => map::checked::FUNCTION_FIELDS,
            Self::CheckedMapBiFunction => map::checked::BI_FUNCTION_FIELDS,
            Self::CollSer => &[ValType::I32, PAYLOAD],
            Self::SingletonMap => &[PAYLOAD; 5],
            Self::CollectorPartition | Self::ImmutableMap1 => &[PAYLOAD; 4],
            Self::PartitionKeys | Self::PartitionValues | Self::PartitionEntries => &[PAYLOAD],
            Self::PartitionIterator => &[PAYLOAD, PAYLOAD, ValType::I32],
            Self::ImmutableMapN => &[PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD],
            Self::ImmutableMapKeys
            | Self::ImmutableMapValues
            | Self::ImmutableMapEntries
            | Self::ImmutableMapSingleEntry => &[PAYLOAD],
            Self::ImmutableMapIterator => &[PAYLOAD, ValType::I32, ValType::I32, ValType::I32],
            Self::KeyValueHolder => &[PAYLOAD; 2],
            Self::SynchronizedCollection | Self::Properties => &[PAYLOAD; 2],
            Self::SynchronizedList => &[PAYLOAD],
            Self::SynchronizedMap => &[PAYLOAD; 5],
            Self::SetFromMap | Self::ReversedLinkedSet => &[PAYLOAD; 2],
            Self::AbstractList => &[ValType::I32],
            Self::AbstractBundleProvider => &[PAYLOAD],
            Self::ResourceBundle => &[PAYLOAD; 4],
            Self::BundleControl => &[PAYLOAD, ValType::I32],
            Self::ListResourceBundle | Self::PropertyResourceBundle => &[PAYLOAD],
            Self::Locale => &[PAYLOAD; 5],
            Self::IllformedLocaleException => &[ValType::I32],
            Self::LanguageRange => &[PAYLOAD, ValType::F64, ValType::I32],
            Self::LocaleBuilder => &[ValType::Ref(wasm_encoder::RefType::EXTERNREF)],
            Self::Currency => currency::FIELDS,
            Self::ResourceBundleEnumeration => &[PAYLOAD; 4],
            Self::BundleCacheEntry => &[
                PAYLOAD,
                PAYLOAD,
                ValType::Ref(wasm_encoder::RefType::EXTERNREF),
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I64,
                ValType::I64,
            ],
            Self::BundleSearchFailure => &[PAYLOAD, PAYLOAD, ValType::I32],
            Self::BitSet => bit_set::FIELDS,
            Self::EnumSet => enum_set::FIELDS,
            Self::EnumSetIterator => enum_set::ITERATOR_FIELDS,
            Self::EnumMap => enum_map::FIELDS,
            Self::EnumMapKeys | Self::EnumMapValues | Self::EnumMapEntries => &[PAYLOAD],
            Self::EnumMapIterator => enum_map::ITERATOR_FIELDS,
            Self::EnumMapEntryIterator => &[PAYLOAD],
            Self::EnumMapEntry => &[PAYLOAD, ValType::I32],
            Self::ArrayList => &[PAYLOAD, ValType::I32],
            Self::CopyOnWriteArrayList => copy_on_write::FIELDS,
            Self::CopyOnWriteSubList => copy_on_write::VIEW_FIELDS,
            Self::CopyOnWriteArraySet => copy_on_write_set::FIELDS,
            Self::CopyOnWriteIterator => copy_on_write::ITERATOR_FIELDS,
            Self::ArrayListSubList => &[PAYLOAD, PAYLOAD, ValType::I32, ValType::I32],
            Self::AbstractSubList => list::abstract_sublist::FIELDS,
            Self::AbstractSubListIterator => list::abstract_sublist::CURSOR_FIELDS,
            Self::ReversedList => list::reverse::FIELDS,
            Self::ReverseSortedSet => sorted_set::reverse::VIEW_FIELDS,
            Self::ReverseSortedRange => sorted_set::reverse::RANGE_FIELDS,
            Self::ReverseSortedIterator => sorted_set::reverse::CURSOR_FIELDS,
            Self::ReverseSortedRangeIterator => sorted_set::reverse::FILTER_FIELDS,
            Self::ReverseSortedMap => map::reverse_sorted::FIELDS,
            Self::ReverseSortedMapRange => map::reverse_sorted::RANGE_FIELDS,
            Self::ReverseSortedMapKeys
            | Self::ReverseSortedMapValues
            | Self::ReverseSortedMapEntries
            | Self::AbstractMapKeys
            | Self::AbstractMapValues
            | Self::ReverseSortedMapRangeEntries
            | Self::AbstractMapKeyIterator
            | Self::AbstractMapValueIterator => map::reverse_sorted::VIEW_FIELDS,
            Self::ReverseSortedMapKeyIterator => map::reverse_sorted::KEY_FIELDS,
            Self::ReverseSortedMapValueIterator | Self::ReverseSortedMapEntryIterator => {
                map::reverse_sorted::PROJECTED_FIELDS
            }
            Self::ReverseSortedMapRangeIterator => map::reverse_sorted::FILTER_FIELDS,
            Self::ReverseSortedMapEntry => map::reverse_sorted::ENTRY_FIELDS,
            Self::ReversedListIterator | Self::ReversedListListIterator => {
                list::reverse::CURSOR_FIELDS
            }
            Self::ReversedListOrdering => &[PAYLOAD],
            Self::LinkedList => &[ValType::I32, PAYLOAD, PAYLOAD],
            Self::ReversedLinkedList => list::linked::REVERSED_FIELDS,
            Self::ArrayDeque => deque::FIELDS,
            Self::ConcurrentLinkedQueue => concurrent_queue::FIELDS,
            Self::ConcurrentLinkedQueueNode => concurrent_queue::NODE_FIELDS,
            Self::ConcurrentLinkedQueueIterator => concurrent_queue::ITERATOR_FIELDS,
            Self::ConcurrentLinkedQueueSpliterator => concurrent_queue::SPLITERATOR_FIELDS,
            Self::PriorityQueue => priority_queue::FIELDS,
            Self::PriorityQueueIterator => priority_queue::ITERATOR_FIELDS,
            Self::PriorityQueueSpliterator => priority_queue::SPLITERATOR_FIELDS,
            Self::ArrayDequeIterator | Self::ArrayDequeDescendingIterator => deque::ITERATOR_FIELDS,
            Self::ArrayDequeSpliterator => deque::SPLITERATOR_FIELDS,
            Self::VectorSpliterator => list::VECTOR_SPLIT_FIELDS,
            Self::ArrayListSpliterator | Self::ArrayListSubListSpliterator => {
                list::SPLITERATOR_FIELDS
            }
            Self::SpliteratorIterator => spliterators::ADAPTER_FIELDS,
            Self::IntSpliteratorIterator => &[PAYLOAD, ValType::I32, ValType::I32],
            Self::DoubleSpliteratorIterator => &[PAYLOAD, ValType::F64, ValType::I32],
            Self::LongSpliteratorIterator => &[PAYLOAD, ValType::I64, ValType::I32],
            Self::AbstractSpliterator
            | Self::AbstractIntSpliterator
            | Self::AbstractLongSpliterator
            | Self::AbstractDoubleSpliterator => &[ValType::I64, ValType::I32, ValType::I32],
            Self::IteratorSpliterator
            | Self::IntIteratorSpliterator
            | Self::LongIteratorSpliterator
            | Self::DoubleIteratorSpliterator => spliterators::ITERATOR_FIELDS,
            Self::ArraySpliterator
            | Self::IntArraySpliterator
            | Self::LongArraySpliterator
            | Self::DoubleArraySpliterator => spliterators::ARRAY_FIELDS,
            Self::IntBoxedConsumer => &[PAYLOAD],
            Self::DoubleBoxedConsumer => &[PAYLOAD],
            Self::ReversedDeque | Self::ArrayDequeAppendConsumer => &[PAYLOAD],
            Self::LinkedListNode => &[PAYLOAD; 3],
            Self::LinkedListIterator => &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, ValType::I32],
            Self::LinkedListDescendingIterator => &[PAYLOAD],
            Self::LinkedListSpliterator => list::linked::SPLITERATOR_FIELDS,
            Self::Vector => &[PAYLOAD, ValType::I32, ValType::I32],
            Self::VectorEnumeration => &[PAYLOAD, ValType::I32],
            Self::CopiesList => &[ValType::I32, PAYLOAD],
            Self::SingletonList | Self::ImmutableList | Self::List12 | Self::ArraysList => {
                &[PAYLOAD]
            }
            Self::ListN => &[PAYLOAD, ValType::I32],
            Self::SingletonSet => &[PAYLOAD],
            Self::SingletonSetIterator | Self::SingletonSetSpliterator => &[PAYLOAD, ValType::I32],
            Self::SingletonListIterator => &[PAYLOAD, ValType::I32, ValType::I32],
            Self::AbstractListIterator
            | Self::ArrayListIterator
            | Self::ArrayListSubListIterator
            | Self::VectorIterator => &[PAYLOAD, ValType::I32, ValType::I32, ValType::I32],
            Self::HashMap | Self::IdentityHashMap | Self::Hashtable => map::FIELDS,
            Self::WeakHashMap => map::WEAK_FIELDS,
            Self::ConcurrentHashMap => map::CONCURRENT_FIELDS,
            Self::ConcurrentSkipListMap => concurrent_sorted_map::FIELDS,
            Self::SkipListSubMap => concurrent_sorted_map::SUB_FIELDS,
            Self::ConcurrentSkipListSet => concurrent_sorted_set::FIELDS,
            Self::SkipListKeys | Self::SkipListValues | Self::SkipListEntries => {
                concurrent_sorted_map::VIEW_FIELDS
            }
            Self::SkipListIterator => concurrent_sorted_map::ITERATOR_FIELDS,
            Self::ConcurrentReplaceAllAction => &[PAYLOAD; 2],
            Self::ConcurrentCollectionView | Self::ConcurrentKeySet => &[PAYLOAD],
            Self::ConcurrentTraverser => map::CONCURRENT_TRAVERSER_FIELDS,
            Self::ConcurrentIterator => &[PAYLOAD; 2],
            Self::ConcurrentEntry => &[PAYLOAD; 3],
            Self::HashNode | Self::ConcurrentNode | Self::HashtableEntry => map::NODE_FIELDS,
            Self::WeakEntry => map::WEAK_ENTRY_FIELDS,
            Self::LinkedHashMap => map::LINKED_FIELDS,
            Self::LinkedHashEntry => &[PAYLOAD, PAYLOAD],
            Self::ReversedLinkedMap => &[PAYLOAD],
            Self::LinkedKeys | Self::LinkedValues | Self::LinkedEntries => &[PAYLOAD, ValType::I32],
            Self::EntrySnapshot | Self::SimpleEntry | Self::SimpleImmutableEntry => {
                &[PAYLOAD, PAYLOAD]
            }
            Self::SequencedKeys | Self::SequencedValues | Self::SequencedEntries => &[PAYLOAD],
            Self::HashKeys
            | Self::HashValues
            | Self::HashEntries
            | Self::IdentityKeys
            | Self::IdentityValues
            | Self::IdentityEntries
            | Self::HashtableKeys
            | Self::HashtableValues
            | Self::HashtableEntries
            | Self::PropertiesEntries
            | Self::IdentityEntryIterator
            | Self::IdentityEntry
            | Self::WeakKeys
            | Self::WeakValues
            | Self::WeakEntries => &[PAYLOAD],
            Self::HashIterator | Self::IdentityIterator | Self::HashtableEnumerator => {
                map::ITERATOR_FIELDS
            }
            Self::IdentitySpliterator => map::IDENTITY_SPLITERATOR_FIELDS,
            Self::WeakIterator => map::WEAK_ITERATOR_FIELDS,
            Self::WeakSpliterator => map::WEAK_SPLITERATOR_FIELDS,
            _ => &[],
        }
    }
}

use Class::*;

#[derive(Clone, Copy)]
pub(super) enum Method {
    Abstract,
    StringTokenizer(string_tokenizer::Method),
    Scanner(scanner::Method),
    Uuid(uuid::Method),
    HasMore,
    NextElement,
    AsIterator,
    DelegateHasMore,
    DelegateNext,
    CompoundEnumeration(bool),
    ResourceSupplier,
    Remove,
    ForEachRemaining,
    AddAll,
    Stream(bool),
    List(list::Method),
    CopyOnWrite(copy_on_write::Method),
    CopyOnWriteSet(copy_on_write_set::Method),
    Queue(queue::Method),
    ConcurrentQueue(concurrent_queue::Method),
    PriorityQueue(priority_queue::Method),
    Deque(deque::Method),
    Locale(locale::Method),
    Currency(currency::Method),
    ResourceBundle(resource_bundle::Method),
    Set(set::Method),
    BitSet(bit_set::Method),
    EnumSet(enum_set::Method),
    EnumMap(enum_map::Method),
    Empty(empty::Method),
    Map(map::Method),
    Singleton(singleton::Method),
    SingletonSet(singleton_set::Method),
    SortedSet(sorted_set::Method),
    TreeMap(tree_map::Method),
    ConcurrentSortedMap(concurrent_sorted_map::Method),
    ConcurrentSortedSet(concurrent_sorted_set::Method),
    TreeSet(tree_set::Method),
    Spliterators(spliterators::Method),
    Unmodifiable(unmodifiable::Method),
    Utility(utility::Method),
    Random(random::Method),
}

impl Method {
    runtime_methods! {
        class, name, descriptor => Self;
        (RandomGenerator, "nextLong", "()J") => Self::Abstract,
        (JumpableGenerator, "copy", "()Ljava/util/random/RandomGenerator$JumpableGenerator;") => Self::Abstract,
        (LeapableGenerator, "copy", "()Ljava/util/random/RandomGenerator$LeapableGenerator;") => Self::Abstract,
        (ArbitrarilyJumpableGenerator, "copy", "()Ljava/util/random/RandomGenerator$ArbitrarilyJumpableGenerator;") => Self::Abstract,
        (JumpableGenerator, "jump", "()V") => Self::Abstract,
        (JumpableGenerator, "jumpDistance", "()D") => Self::Abstract,
        (LeapableGenerator, "leap", "()V") => Self::Abstract,
        (LeapableGenerator, "leapDistance", "()D") => Self::Abstract,
        (ArbitrarilyJumpableGenerator, "jumpPowerOfTwo", "(I)V") => Self::Abstract,
        (ArbitrarilyJumpableGenerator, "jump", "(D)V") => Self::Abstract,
        (StreamableGenerator, "rngs", "()Ljava/util/stream/Stream;") => Self::Abstract,
        (SplittableGenerator, "split", "()Ljava/util/random/RandomGenerator$SplittableGenerator;" | "(Ljava/util/random/RandomGenerator$SplittableGenerator;)Ljava/util/random/RandomGenerator$SplittableGenerator;") => Self::Abstract,
        (SplittableGenerator, "splits", "(J)Ljava/util/stream/Stream;" | "(Ljava/util/random/RandomGenerator$SplittableGenerator;)Ljava/util/stream/Stream;" | "(JLjava/util/random/RandomGenerator$SplittableGenerator;)Ljava/util/stream/Stream;") => Self::Abstract,
        (Enumeration, "hasMoreElements", HAS_NEXT) => Self::Abstract,
        (Enumeration, "nextElement", NEXT) => Self::Abstract,
        (Enumeration, "asIterator", ITERATOR) => Self::AsIterator,
        (ArrayEnumeration, "hasMoreElements", HAS_NEXT) => Self::HasMore,
        (ArrayEnumeration, "nextElement", NEXT) => Self::NextElement,
        (AbstractList, "get", "(I)Ljava/lang/Object;") => Self::Abstract,
        (Iterable | NavigableSet, "iterator", ITERATOR) => Self::Abstract,
        (Iterator, "hasNext", HAS_NEXT) => Self::Abstract,
        (Iterator, "next", NEXT) => Self::Abstract,
        (Iterator, "remove", "()V") => Self::Remove,
        (Iterator, "forEachRemaining", "(Ljava/util/function/Consumer;)V") => Self::ForEachRemaining,
        (Collections, "addAll", "(Ljava/util/Collection;[Ljava/lang/Object;)Z") => Self::AddAll,
        (Collection | ReversedDeque, "stream" | "parallelStream", "()Ljava/util/stream/Stream;") => Self::Stream(name == "parallelStream"),
        (EnumerationIterator, "hasNext", HAS_NEXT) => Self::DelegateHasMore,
        (EnumerationIterator, "next", NEXT) => Self::DelegateNext,
        (CompoundEnumeration, "hasMoreElements", HAS_NEXT) => Self::CompoundEnumeration(false),
        (CompoundEnumeration, "nextElement", NEXT) => Self::CompoundEnumeration(true),
        (ResourceSupplier, "get", NEXT) => Self::ResourceSupplier,
    }

    pub fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(class, name, descriptor)
            .or_else(|| uuid::Method::operation(class, name, descriptor).map(Self::Uuid))
            .or_else(|| random::Method::find(class, name, descriptor).map(Self::Random))
            .or_else(|| {
                string_tokenizer::Method::operation(class, name, descriptor)
                    .map(Self::StringTokenizer)
            })
            .or_else(|| scanner::Method::operation(class, name, descriptor).map(Self::Scanner))
            .or_else(|| list::Method::find(class, name, descriptor).map(Self::List))
            .or_else(|| {
                copy_on_write::Method::operation(class, name, descriptor).map(Self::CopyOnWrite)
            })
            .or_else(|| {
                copy_on_write_set::Method::operation(class, name, descriptor)
                    .map(Self::CopyOnWriteSet)
            })
            .or_else(|| queue::Method::find(class, name, descriptor).map(Self::Queue))
            .or_else(|| {
                concurrent_queue::Method::find(class, name, descriptor).map(Self::ConcurrentQueue)
            })
            .or_else(|| {
                priority_queue::Method::find(class, name, descriptor).map(Self::PriorityQueue)
            })
            .or_else(|| deque::Method::find(class, name, descriptor).map(Self::Deque))
            .or_else(|| locale::Method::find(class, name, descriptor).map(Self::Locale))
            .or_else(|| currency::Method::operation(class, name, descriptor).map(Self::Currency))
            .or_else(|| {
                resource_bundle::Method::find(class, name, descriptor).map(Self::ResourceBundle)
            })
            .or_else(|| set::Method::find(class, name, descriptor).map(Self::Set))
            .or_else(|| sorted_set::Method::find(class, name, descriptor).map(Self::SortedSet))
            .or_else(|| tree_map::Method::operation(class, name, descriptor).map(Self::TreeMap))
            .or_else(|| {
                concurrent_sorted_map::Method::operation(class, name, descriptor)
                    .map(Self::ConcurrentSortedMap)
            })
            .or_else(|| {
                concurrent_sorted_set::Method::operation(class, name, descriptor)
                    .map(Self::ConcurrentSortedSet)
            })
            .or_else(|| tree_set::Method::lookup(class, name, descriptor).map(Self::TreeSet))
            .or_else(|| bit_set::Method::operation(class, name, descriptor).map(Self::BitSet))
            .or_else(|| enum_set::Method::find(class, name, descriptor).map(Self::EnumSet))
            .or_else(|| enum_map::Method::find(class, name, descriptor).map(Self::EnumMap))
            .or_else(|| empty::Method::find(class, name, descriptor).map(Self::Empty))
            .or_else(|| map::Method::find(class, name, descriptor).map(Self::Map))
            .or_else(|| singleton::Method::find(class, name, descriptor).map(Self::Singleton))
            .or_else(|| {
                singleton_set::Method::operation(class, name, descriptor).map(Self::SingletonSet)
            })
            .or_else(|| spliterators::Method::find(class, name, descriptor).map(Self::Spliterators))
            .or_else(|| unmodifiable::Method::find(class, name, descriptor).map(Self::Unmodifiable))
            .or_else(|| utility::Method::operation(class, name, descriptor).map(Self::Utility))
    }

    pub fn signatures(
        class: Class,
    ) -> impl std::iter::Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(class)
            .chain(uuid::Method::operation_signatures(class))
            .chain(string_tokenizer::Method::operation_signatures(class))
            .chain(scanner::Method::operation_signatures(class))
            .chain(list::Method::signatures(class))
            .chain(copy_on_write::Method::operation_signatures(class))
            .chain(copy_on_write_set::Method::operation_signatures(class))
            .chain(queue::Method::operation_signatures(class))
            .chain(concurrent_queue::Method::signatures(class))
            .chain(priority_queue::Method::signatures(class))
            .chain(deque::Method::signatures(class))
            .chain(locale::Method::operation_signatures(class))
            .chain(currency::Method::operation_signatures(class))
            .chain(resource_bundle::Method::operation_signatures(class))
            .chain(set::Method::signatures(class))
            .chain(sorted_set::Method::signatures(class))
            .chain(tree_map::Method::operation_signatures(class))
            .chain(concurrent_sorted_map::Method::operation_signatures(class))
            .chain(concurrent_sorted_set::Method::operation_signatures(class))
            .chain(tree_set::Method::signatures(class))
            .chain(bit_set::Method::operation_signatures(class))
            .chain(enum_set::Method::operation_signatures(class))
            .chain(enum_map::Method::operation_signatures(class))
            .chain(empty::Method::operation_signatures(class))
            .chain(map::Method::signatures(class))
            .chain(singleton::Method::operation_signatures(class))
            .chain(singleton_set::Method::operation_signatures(class))
            .chain(spliterators::Method::signatures(class))
            .chain(unmodifiable::Method::operation_signatures(class))
            .chain(utility::Method::operation_signatures(class))
            .chain(random::Method::signatures(class))
    }

    // Vector's public filter methods delegate to a synchronized private method
    // since Java 9. Preserve their reflection flags while locking the receiver.
    pub fn locks_receiver(self) -> bool {
        matches!(self,Self::List(list::Method::Vector(list::vector::Method::Filter(_))))
    }

    pub fn backing_monitor(self) -> Option<u32> {
        match self {
            Self::List(list::Method::Vector(method)) if method.locks_backing() => Some(0),
            Self::CopyOnWrite(method) if method.locks() => Some(copy_on_write::LOCK),
            Self::Map(method) => method.backing_monitor(),
            Self::ConcurrentSortedMap(method) => method.backing_monitor(),
            _ => None,
        }
    }

    pub fn access(self, release: u16) -> u16 {
        if let Self::Scanner(method) = self {
            return method.flags();
        }
        if let Self::Uuid(method) = self {
            return method.flags();
        }
        if let Self::Random(method) = self {
            return method.access();
        }
        if let Self::List(method) = self {
            return method.access(release);
        }
        if let Self::Queue(method) = self {
            return method.access();
        }
        if let Self::PriorityQueue(method) = self {
            return method.access();
        }
        if let Self::Deque(method) = self {
            return method.access();
        }
        if let Self::Locale(method) = self {
            return method.access();
        }
        if let Self::Currency(method) = self {
            return method.access();
        }
        if let Self::ResourceBundle(method) = self {
            return method.access();
        }
        if let Self::Set(method) = self {
            return method.access();
        }
        if let Self::TreeMap(method) = self {
            return method.access();
        }
        if let Self::ConcurrentSortedMap(method) = self {
            return method.access();
        }
        if let Self::ConcurrentSortedSet(method) = self {
            return method.access();
        }
        if let Self::SortedSet(method) = self {
            return method.access();
        }
        if let Self::BitSet(method) = self {
            return method.access();
        }
        if let Self::EnumSet(method) = self {
            return method.access();
        }
        if let Self::EnumMap(method) = self {
            return method.access();
        }
        if let Self::Empty(method) = self {
            return method.access();
        }
        if let Self::Map(method) = self {
            return method.access();
        }
        if let Self::Unmodifiable(method) = self {
            return method.access();
        }
        if let Self::Utility(method) = self {
            return method.access();
        }
        if matches!(self, Self::Singleton(singleton::Method::FromArray(false))) {
            return PUBLIC | crate::java::classfile::STATIC | crate::java::classfile::VARARGS;
        }
        if matches!(
            self,
            Self::Singleton(singleton::Method::Factory { .. } | singleton::Method::FromArray(true))
        ) {
            return PUBLIC | crate::java::classfile::STATIC;
        }
        if let Self::SingletonSet(method) = self {
            return method.access();
        }
        if let Self::Spliterators(method) = self {
            return method.access();
        }
        if matches!(self, Self::AddAll) {
            return PUBLIC | crate::java::classfile::STATIC;
        }
        PUBLIC
            | if matches!(self, Self::Abstract) {
                ABSTRACT
            } else {
                0
            }
    }

    pub fn since(self) -> u16 {
        if let Self::Random(random::Method::EquiDoubles) = self {
            return 22;
        }
        if let Self::Random(random::Method::Modern(_)) = self {
            return 17;
        }
        if let Self::Random(random::Method::SplitBytes)
        | Self::Scanner(scanner::Method::Pipeline(_)) = self
        {
            return 9;
        }
        if let Self::Scanner(scanner::Method::Stream(_, scanner::Stream::Charset)) = self {
            return 10;
        }
        if matches!(
            self,
            Self::ResourceBundle(resource_bundle::Method::Load(
                resource_bundle::load::Request::Module
                    | resource_bundle::load::Request::LocaleModule
            ))
        ) {
            return 9;
        }
        if let Self::Utility(utility::Method::ShuffleGenerator)
        | Self::Random(random::Method::From) = self
        {
            return 21;
        }
        if let Self::Deque(method) = self {
            return method.since();
        }
        if let Self::Queue(method) = self {
            return method.since();
        }
        if let Self::PriorityQueue(method) = self {
            return method.since();
        }
        if let Self::Locale(method) = self {
            return method.since();
        }
        if let Self::Currency(method) = self {
            return method.since();
        }
        if let Self::List(method) = self {
            return method.since();
        }
        if let Self::Set(method) = self {
            return method.since();
        }
        if let Self::SortedSet(method) = self {
            return method.since();
        }
        if let Self::TreeSet(tree_set::Method::RejectEndpoint) = self {
            return 21;
        }
        if let Self::TreeMap(method) = self {
            return method.since();
        }
        if let Self::Map(method) = self {
            return method.since();
        }
        if let Self::Empty(method) = self {
            return method.since();
        }
        if let Self::Unmodifiable(method) = self {
            return method.since();
        }
        if let Self::Spliterators(method) = self {
            return method.since();
        }
        if matches!(self, Self::Singleton(singleton::Method::FromArray(true))) {
            return 10;
        }
        if matches!(
            self,
            Self::AsIterator
                | Self::ResourceSupplier
                | Self::Singleton(singleton::Method::Factory { legacy: false, .. })
                | Self::Singleton(singleton::Method::FromArray(false))
        ) {
            9
        } else {
            8
        }
    }

    pub fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        const ARRAY: u32 = 0;
        const POSITION: u32 = 1;
        const STEP: u32 = 2;
        let cast = W::RefCastNonNull(HeapType::Concrete(class));
        let get = |field_index| {
            [
                W::LocalGet(0),
                cast.clone(),
                W::StructGet {
                    struct_type_index: class,
                    field_index,
                },
            ]
        };
        match self {
            Self::StringTokenizer(method) => return method.emit(class, linker, code),
            Self::Scanner(method) => return method.emit(class, linker, code),
            Self::Uuid(method) => return method.emit(class, linker, code),
            Self::CompoundEnumeration(next) => {
                return super::resource::loader::enumeration(class, next, linker, code);
            }
            Self::ResourceSupplier => {
                return super::resource::loader::supply(class, linker, code);
            }
            Self::List(method) => return method.emit(class, linker, code),
            Self::CopyOnWrite(method) => return method.emit(class, linker, code),
            Self::CopyOnWriteSet(method) => return method.emit(class, linker, code),
            Self::Queue(method) => return method.emit(class, linker, code),
            Self::ConcurrentQueue(method) => return method.emit(class, linker, code),
            Self::PriorityQueue(method) => return method.emit(class, linker, code),
            Self::Deque(method) => return method.emit(class, linker, code),
            Self::Locale(method) => return method.emit(class, linker, code),
            Self::Currency(method) => return method.emit(class, linker, code),
            Self::ResourceBundle(method) => return method.emit(class, linker, code),
            Self::Set(method) => return method.emit(class, linker, code),
            Self::SortedSet(method) => return method.emit(class, linker, code),
            Self::TreeMap(method) => return method.emit(class, linker, code),
            Self::ConcurrentSortedMap(method) => return method.emit(class, linker, code),
            Self::ConcurrentSortedSet(method) => return method.emit(class, linker, code),
            Self::TreeSet(method) => return method.emit(class, linker, code),
            Self::BitSet(method) => return method.emit(linker, code),
            Self::EnumSet(method) => return method.emit(class, linker, code),
            Self::EnumMap(method) => return method.emit(class, linker, code),
            Self::Empty(method) => return method.emit(class, linker, code),
            Self::Map(method) => return method.emit(class, linker, code),
            Self::Singleton(method) => return method.emit(class, linker, code),
            Self::SingletonSet(method) => return method.emit(class, linker, code),
            Self::Spliterators(method) => return method.emit(class, linker, code),
            Self::Unmodifiable(method) => return method.emit(class, linker, code),
            Self::Utility(method) => return method.emit(class, linker, code),
            Self::Random(method) => return method.emit(class, linker, code),
            Self::Stream(parallel) => {
                return super::streams::collection_stream(parallel, linker, code);
            }
            Self::AddAll => return add_all(class, linker, code),
            Self::Abstract => code.push(W::Unreachable),
            Self::HasMore | Self::NextElement => {
                linker.classes.load("[Ljava/lang/Object;")?;
                let storage = linker.classes.reference_array().unwrap();
                let array = W::RefCastNonNull(HeapType::Concrete(storage));
                code.extend(get(POSITION));
                code.extend(get(ARRAY));
                code.extend([array.clone(), W::ArrayLen, W::I32LtU]);
                if matches!(self, Self::NextElement) {
                    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
                    code.extend(exceptions::throw_new(
                        linker.exception(Builtin::NoSuchElementException),
                    ));
                    code.push(W::End);
                    code.extend(get(ARRAY));
                    code.push(array);
                    code.extend(get(POSITION));
                    code.extend([W::ArrayGet(storage), W::LocalGet(0), cast.clone()]);
                    code.extend(get(POSITION));
                    code.extend(get(STEP));
                    code.extend([
                        W::I32Add,
                        W::StructSet {
                            struct_type_index: class,
                            field_index: POSITION,
                        },
                    ]);
                }
            }
            Self::AsIterator => {
                code.extend([W::LocalGet(0), enumeration_iterator(linker)]);
            }
            Self::DelegateHasMore | Self::DelegateNext => {
                let (name, descriptor) = if matches!(self, Self::DelegateHasMore) {
                    ("hasMoreElements", HAS_NEXT)
                } else {
                    ("nextElement", NEXT)
                };
                code.extend(get(0));
                code.push(W::Call(interface_call(
                    class,
                    Enumeration.name(),
                    name,
                    descriptor,
                    linker,
                )?));
            }
            Self::Remove => {
                let message = super::concat::word("remove", linker);
                exceptions::throw_new_with_message(
                    linker.exception(Builtin::UnsupportedOperationException),
                    W::Call(message),
                    &mut code,
                );
            }
            Self::ForEachRemaining => {
                let has_next = interface_call(class, Iterator.name(), "hasNext", HAS_NEXT, linker)?;
                let next = interface_call(class, Iterator.name(), "next", NEXT, linker)?;
                let accept =
                    interface_call(class, CONSUMER, "accept", "(Ljava/lang/Object;)V", linker)?;
                code.push(W::LocalGet(1));
                exceptions::check_nonnull(
                    &mut code,
                    1,
                    linker.exception(Builtin::NullPointerException),
                );
                code.extend([
                    W::Drop,
                    W::Block(BlockType::Empty),
                    W::Loop(BlockType::Empty),
                    W::LocalGet(0),
                    W::Call(has_next),
                    W::I32Eqz,
                    W::BrIf(1),
                    W::LocalGet(1),
                    W::LocalGet(0),
                    W::Call(next),
                    W::Call(accept),
                    W::Br(0),
                    W::End,
                    W::End,
                ]);
            }
        }
        code.push(W::End);
        Ok(Body::new([], code))
    }
}

fn add_all<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    mut code: Vec<W<'static>>,
) -> Result<Body> {
    linker.classes.load("[Ljava/lang/Object;")?;
    let array = linker
        .classes
        .reference_array()
        .expect("reference array storage");
    let cast = W::RefCastNonNull(HeapType::Concrete(array));
    let add = interface_call(
        class,
        Collection.name(),
        "add",
        "(Ljava/lang/Object;)Z",
        linker,
    )?;
    super::documents::nonnull(1, linker, &mut code);
    code.extend([
        W::LocalGet(1),
        cast.clone(),
        W::ArrayLen,
        W::LocalSet(2),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(3),
        W::LocalGet(2),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(0),
        W::LocalGet(1),
        cast,
        W::LocalGet(3),
        W::ArrayGet(array),
        W::Call(add),
        W::LocalGet(4),
        W::I32Or,
        W::LocalSet(4),
        W::LocalGet(3),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(3),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(4),
        W::End,
    ]);
    Ok(Body::new([ValType::I32; 3], code))
}

// Wrap the enumeration on the stack without consuming any elements.
pub(super) fn enumeration_iterator<R: Read + Seek>(linker: &mut Linker<R>) -> W<'static> {
    W::StructNew(linker.builtin_instance(Builtin::Collections(EnumerationIterator)))
}

pub(super) fn enumerate<R: Read + Seek>(
    step: i32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let class = linker.builtin_instance(Builtin::Collections(ArrayEnumeration));
    code.extend([W::I32Const(0), W::I32Const(step), W::StructNew(class)]);
}

fn interface_call<R: Read + Seek>(
    from: u32,
    class: &str,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    let method = MethodRef {
        class: class.into(),
        name: name.into(),
        descriptor: descriptor.into(),
    };
    Ok(linker.virtual_call(from, &method, true)?.0)
}
