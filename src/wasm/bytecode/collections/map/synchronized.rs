//! Collection views that share their owner's Java monitor.

use super::super::empty::GENERATED_ARRAY;
use super::super::sorted_set::COMPARATOR;
use super::*;
use crate::java::classfile::{BRIDGE, SYNTHETIC};
use crate::wasm::bytecode::documents::{nonnull, virtual_call};

const DELEGATE: u32 = 0;
pub(super) const MUTEX: u32 = 1;
const REVERSE: u32 = 2;
const LIST: Builtin = Builtin::Collections(List);
const REVERSED: &str = "()Ljava/util/List;";
const SUB_LIST: &str = "(II)Ljava/util/List;";
const BULK: &str = "(Ljava/util/Collection;)Z";
const ARRAY: &str = "()[Ljava/lang/Object;";
const TYPED_ARRAY: &str = "([Ljava/lang/Object;)[Ljava/lang/Object;";
const TEXT: &str = "()Ljava/lang/String;";
const EACH: &str = "(Ljava/util/function/Consumer;)V";
const FILTER: &str = "(Ljava/util/function/Predicate;)Z";
const SPLIT: &str = "()Ljava/util/Spliterator;";
const STREAM: &str = "()Ljava/util/stream/Stream;";

const MAP_OWNER: Builtin = Builtin::Collections(Map);
const ENTRY_QUERY: &str = "(Ljava/lang/Object;)Ljava/util/Map$Entry;";
const KEY_CACHE: u32 = 2;
const VALUE_CACHE: u32 = 3;
const ENTRY_CACHE: u32 = 4;
const SORTED_ONE_MAP: &str = "(Ljava/lang/Object;)Ljava/util/SortedMap;";
const SORTED_TWO_MAP: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/SortedMap;";
const NAV_MAP: &str = "()Ljava/util/NavigableMap;";
const INCLUSIVE_ONE_MAP: &str = "(Ljava/lang/Object;Z)Ljava/util/NavigableMap;";
const INCLUSIVE_TWO_MAP: &str = "(Ljava/lang/Object;ZLjava/lang/Object;Z)Ljava/util/NavigableMap;";
const SORTED_ONE_SET: &str = "(Ljava/lang/Object;)Ljava/util/SortedSet;";
const SORTED_TWO_SET: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/SortedSet;";
const NAV_SET: &str = "()Ljava/util/NavigableSet;";
const INCLUSIVE_ONE_SET: &str = "(Ljava/lang/Object;Z)Ljava/util/NavigableSet;";
const INCLUSIVE_TWO_SET: &str = "(Ljava/lang/Object;ZLjava/lang/Object;Z)Ljava/util/NavigableSet;";
const NAV_ONE_SET: &str = "(Ljava/lang/Object;)Ljava/util/NavigableSet;";
const NAV_TWO_SET: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/NavigableSet;";
const COLLECTION: Builtin = Builtin::Collections(Collection);
const ITERABLE: Builtin = Builtin::Collections(Iterable);

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Bounds {
    Explicit,
    Head,
    Tail,
    Range,
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Factory(Class),
    StreamList(bool),
    MapView(&'static str, &'static str, u32),
    Keys(&'static str),
    Range(Class, &'static str, &'static str, Bounds),
    Bridge(&'static str, &'static str),
    DescendingIterator,
    SubList,
    Reversed,
    Delegate(Builtin, &'static str, &'static str, bool),
    Reject,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Collections, "synchronizedCollection", "(Ljava/util/Collection;)Ljava/util/Collection;") => Self::Factory(SynchronizedCollection),
        (Collections, "synchronizedSet", "(Ljava/util/Set;)Ljava/util/Set;") => Self::Factory(SynchronizedSet),
        (Collections, "synchronizedMap", "(Ljava/util/Map;)Ljava/util/Map;") => Self::Factory(SynchronizedMap),
        (Collections, "synchronizedSortedMap", "(Ljava/util/SortedMap;)Ljava/util/SortedMap;") => Self::Factory(SynchronizedSortedMap),
        (Collections, "synchronizedNavigableMap", "(Ljava/util/NavigableMap;)Ljava/util/NavigableMap;") => Self::Factory(SynchronizedNavigableMap),
        (Collections, "synchronizedSortedSet", "(Ljava/util/SortedSet;)Ljava/util/SortedSet;") => Self::Factory(SynchronizedSortedSet),
        (Collections, "synchronizedNavigableSet", "(Ljava/util/NavigableSet;)Ljava/util/NavigableSet;") => Self::Factory(SynchronizedNavigableSet),
        (SynchronizedMap, "size", "()I") => Self::Delegate(MAP_OWNER, "size", "()I", true),
        (SynchronizedMap, "isEmpty", "()Z") => Self::Delegate(MAP_OWNER, "isEmpty", "()Z", true),
        (SynchronizedMap, "containsKey", HAS) => Self::Delegate(MAP_OWNER, "containsKey", HAS, true),
        (SynchronizedMap, "containsValue", HAS) => Self::Delegate(MAP_OWNER, "containsValue", HAS, true),
        (SynchronizedMap, "get", GET) => Self::Delegate(MAP_OWNER, "get", GET, true),
        (SynchronizedMap, "put", PAIR) => Self::Delegate(MAP_OWNER, "put", PAIR, true),
        (SynchronizedMap, "remove", GET) => Self::Delegate(MAP_OWNER, "remove", GET, true),
        (SynchronizedMap, "putAll", MAP) => Self::Delegate(MAP_OWNER, "putAll", MAP, true),
        (SynchronizedMap, "clear", "()V") => Self::Delegate(MAP_OWNER, "clear", "()V", true),
        (SynchronizedMap, "getOrDefault", PAIR) => Self::Delegate(MAP_OWNER, "getOrDefault", PAIR, true),
        (SynchronizedMap, "forEach", FOR_EACH) => Self::Delegate(MAP_OWNER, "forEach", FOR_EACH, true),
        (SynchronizedMap, "replaceAll", REPLACE_ALL) => Self::Delegate(MAP_OWNER, "replaceAll", REPLACE_ALL, true),
        (SynchronizedMap, "putIfAbsent", PAIR) => Self::Delegate(MAP_OWNER, "putIfAbsent", PAIR, true),
        (SynchronizedMap, "remove", MATCH) => Self::Delegate(MAP_OWNER, "remove", MATCH, true),
        (SynchronizedMap, "replace", REPLACE) => Self::Delegate(MAP_OWNER, "replace", REPLACE, true),
        (SynchronizedMap, "replace", PAIR) => Self::Delegate(MAP_OWNER, "replace", PAIR, true),
        (SynchronizedMap, "computeIfAbsent", COMPUTE_FUNCTION) => Self::Delegate(MAP_OWNER, "computeIfAbsent", COMPUTE_FUNCTION, true),
        (SynchronizedMap, "computeIfPresent", COMPUTE_BINARY) => Self::Delegate(MAP_OWNER, "computeIfPresent", COMPUTE_BINARY, true),
        (SynchronizedMap, "compute", COMPUTE_BINARY) => Self::Delegate(MAP_OWNER, "compute", COMPUTE_BINARY, true),
        (SynchronizedMap, "merge", MERGE) => Self::Delegate(MAP_OWNER, "merge", MERGE, true),
        (SynchronizedMap, "equals", HAS) => Self::Delegate(Builtin::Object, "equals", HAS, true),
        (SynchronizedMap, "hashCode", "()I") => Self::Delegate(Builtin::Object, "hashCode", "()I", true),
        (SynchronizedMap, "toString", TEXT) => Self::Delegate(Builtin::Object, "toString", TEXT, true),
        (SynchronizedMap, "keySet", SET_VIEW) => Self::MapView("keySet", SET_VIEW, KEY_CACHE),
        (SynchronizedMap, "entrySet", SET_VIEW) => Self::MapView("entrySet", SET_VIEW, ENTRY_CACHE),
        (SynchronizedMap, "values", COLLECTION_VIEW) => Self::MapView("values", COLLECTION_VIEW, VALUE_CACHE),
        (SynchronizedSortedMap, "comparator", COMPARATOR) => Self::Delegate(Builtin::Collections(SortedMap), "comparator", COMPARATOR, true),
        (SynchronizedSortedMap, "firstKey", NEXT) => Self::Delegate(Builtin::Collections(SortedMap), "firstKey", NEXT, true),
        (SynchronizedSortedMap, "lastKey", NEXT) => Self::Delegate(Builtin::Collections(SortedMap), "lastKey", NEXT, true),
        (SynchronizedNavigableMap, "lowerKey", GET) => Self::Delegate(Builtin::Collections(NavigableMap), "lowerKey", GET, true),
        (SynchronizedNavigableMap, "lowerEntry", ENTRY_QUERY) => Self::Delegate(Builtin::Collections(NavigableMap), "lowerEntry", ENTRY_QUERY, true),
        (SynchronizedNavigableMap, "higherKey", GET) => Self::Delegate(Builtin::Collections(NavigableMap), "higherKey", GET, true),
        (SynchronizedNavigableMap, "higherEntry", ENTRY_QUERY) => Self::Delegate(Builtin::Collections(NavigableMap), "higherEntry", ENTRY_QUERY, true),
        (SynchronizedNavigableMap, "ceilingKey", GET) => Self::Delegate(Builtin::Collections(NavigableMap), "ceilingKey", GET, true),
        (SynchronizedNavigableMap, "ceilingEntry", ENTRY_QUERY) => Self::Delegate(Builtin::Collections(NavigableMap), "ceilingEntry", ENTRY_QUERY, true),
        (SynchronizedNavigableMap, "floorKey", GET) => Self::Delegate(Builtin::Collections(NavigableMap), "floorKey", GET, true),
        (SynchronizedNavigableMap, "floorEntry", ENTRY_QUERY) => Self::Delegate(Builtin::Collections(NavigableMap), "floorEntry", ENTRY_QUERY, true),
        (SynchronizedSortedMap, "firstEntry", ENTRY) => Self::Delegate(Builtin::Collections(SequencedMap), "firstEntry", ENTRY, true),
        (SynchronizedSortedMap, "lastEntry", ENTRY) => Self::Delegate(Builtin::Collections(SequencedMap), "lastEntry", ENTRY, true),
        (SynchronizedSortedMap, "pollFirstEntry", ENTRY) => Self::Delegate(Builtin::Collections(SequencedMap), "pollFirstEntry", ENTRY, true),
        (SynchronizedSortedMap, "pollLastEntry", ENTRY) => Self::Delegate(Builtin::Collections(SequencedMap), "pollLastEntry", ENTRY, true),
        (SynchronizedNavigableMap, "firstEntry", ENTRY) => Self::Delegate(Builtin::Collections(NavigableMap), "firstEntry", ENTRY, true),
        (SynchronizedNavigableMap, "pollFirstEntry", ENTRY) => Self::Delegate(Builtin::Collections(NavigableMap), "pollFirstEntry", ENTRY, true),
        (SynchronizedNavigableMap, "lastEntry", ENTRY) => Self::Delegate(Builtin::Collections(NavigableMap), "lastEntry", ENTRY, true),
        (SynchronizedNavigableMap, "pollLastEntry", ENTRY) => Self::Delegate(Builtin::Collections(NavigableMap), "pollLastEntry", ENTRY, true),
        (SynchronizedSortedMap, "headMap", SORTED_ONE_MAP) => Self::Range(SortedMap, "headMap", SORTED_ONE_MAP, Bounds::Explicit),
        (SynchronizedNavigableMap, "headMap", SORTED_ONE_MAP) => Self::Range(NavigableMap, "headMap", INCLUSIVE_ONE_MAP, Bounds::Head),
        (SynchronizedNavigableMap, "headMap", INCLUSIVE_ONE_MAP) => Self::Range(NavigableMap, "headMap", INCLUSIVE_ONE_MAP, Bounds::Explicit),
        (SynchronizedSortedMap, "tailMap", SORTED_ONE_MAP) => Self::Range(SortedMap, "tailMap", SORTED_ONE_MAP, Bounds::Explicit),
        (SynchronizedNavigableMap, "tailMap", SORTED_ONE_MAP) => Self::Range(NavigableMap, "tailMap", INCLUSIVE_ONE_MAP, Bounds::Tail),
        (SynchronizedNavigableMap, "tailMap", INCLUSIVE_ONE_MAP) => Self::Range(NavigableMap, "tailMap", INCLUSIVE_ONE_MAP, Bounds::Explicit),
        (SynchronizedSortedMap, "subMap", SORTED_TWO_MAP) => Self::Range(SortedMap, "subMap", SORTED_TWO_MAP, Bounds::Explicit),
        (SynchronizedNavigableMap, "subMap", SORTED_TWO_MAP) => Self::Range(NavigableMap, "subMap", INCLUSIVE_TWO_MAP, Bounds::Range),
        (SynchronizedNavigableMap, "subMap", INCLUSIVE_TWO_MAP) => Self::Range(NavigableMap, "subMap", INCLUSIVE_TWO_MAP, Bounds::Explicit),
        (SynchronizedNavigableMap, "descendingMap", NAV_MAP) => Self::Range(NavigableMap, "descendingMap", NAV_MAP, Bounds::Explicit),
        (SynchronizedSortedSet, "comparator", COMPARATOR) => Self::Delegate(Builtin::Collections(SortedSet), "comparator", COMPARATOR, true),
        (SynchronizedSortedSet, "first", NEXT) => Self::Delegate(Builtin::Collections(SortedSet), "first", NEXT, true),
        (SynchronizedSortedSet, "last", NEXT) => Self::Delegate(Builtin::Collections(SortedSet), "last", NEXT, true),
        (SynchronizedNavigableSet, "lower", GET) => Self::Delegate(Builtin::Collections(NavigableSet), "lower", GET, true),
        (SynchronizedNavigableSet, "higher", GET) => Self::Delegate(Builtin::Collections(NavigableSet), "higher", GET, true),
        (SynchronizedNavigableSet, "ceiling", GET) => Self::Delegate(Builtin::Collections(NavigableSet), "ceiling", GET, true),
        (SynchronizedNavigableSet, "floor", GET) => Self::Delegate(Builtin::Collections(NavigableSet), "floor", GET, true),
        (SynchronizedNavigableSet, "pollFirst", NEXT) => Self::Delegate(Builtin::Collections(NavigableSet), "pollFirst", NEXT, true),
        (SynchronizedNavigableSet, "pollLast", NEXT) => Self::Delegate(Builtin::Collections(NavigableSet), "pollLast", NEXT, true),
        (SynchronizedSortedSet, "headSet", SORTED_ONE_SET) => Self::Range(SortedSet, "headSet", SORTED_ONE_SET, Bounds::Explicit),
        (SynchronizedNavigableSet, "headSet", SORTED_ONE_SET) => Self::Bridge("headSet", NAV_ONE_SET),
        (SynchronizedNavigableSet, "headSet", NAV_ONE_SET) => Self::Range(NavigableSet, "headSet", INCLUSIVE_ONE_SET, Bounds::Head),
        (SynchronizedNavigableSet, "headSet", INCLUSIVE_ONE_SET) => Self::Range(NavigableSet, "headSet", INCLUSIVE_ONE_SET, Bounds::Explicit),
        (SynchronizedSortedSet, "tailSet", SORTED_ONE_SET) => Self::Range(SortedSet, "tailSet", SORTED_ONE_SET, Bounds::Explicit),
        (SynchronizedNavigableSet, "tailSet", SORTED_ONE_SET) => Self::Bridge("tailSet", NAV_ONE_SET),
        (SynchronizedNavigableSet, "tailSet", NAV_ONE_SET) => Self::Range(NavigableSet, "tailSet", INCLUSIVE_ONE_SET, Bounds::Tail),
        (SynchronizedNavigableSet, "tailSet", INCLUSIVE_ONE_SET) => Self::Range(NavigableSet, "tailSet", INCLUSIVE_ONE_SET, Bounds::Explicit),
        (SynchronizedSortedSet, "subSet", SORTED_TWO_SET) => Self::Range(SortedSet, "subSet", SORTED_TWO_SET, Bounds::Explicit),
        (SynchronizedNavigableSet, "subSet", SORTED_TWO_SET) => Self::Bridge("subSet", NAV_TWO_SET),
        (SynchronizedNavigableSet, "subSet", NAV_TWO_SET) => Self::Range(NavigableSet, "subSet", INCLUSIVE_TWO_SET, Bounds::Range),
        (SynchronizedNavigableSet, "subSet", INCLUSIVE_TWO_SET) => Self::Range(NavigableSet, "subSet", INCLUSIVE_TWO_SET, Bounds::Explicit),
        (SynchronizedNavigableSet, "descendingSet", NAV_SET) => Self::Range(NavigableSet, "descendingSet", NAV_SET, Bounds::Explicit),
        (SynchronizedNavigableMap, "keySet", SET_VIEW) => Self::Bridge("keySet", NAV_SET),
        (SynchronizedNavigableMap, "keySet" | "navigableKeySet", NAV_SET) => Self::Keys("navigableKeySet"),
        (SynchronizedNavigableMap, "descendingKeySet", NAV_SET) => Self::Keys("descendingKeySet"),
        (SynchronizedNavigableSet, "descendingIterator", ITERATOR) => Self::DescendingIterator,
        (SynchronizedRandomAccessList, "writeReplace", NEXT) => Self::StreamList(false),
        (SynchronizedList, "readResolve", NEXT) => Self::StreamList(true),
        (Collections, "synchronizedList", "(Ljava/util/List;)Ljava/util/List;") => Self::Factory(SynchronizedList),
        (SynchronizedList, "get", "(I)Ljava/lang/Object;") => Self::Delegate(LIST, "get", "(I)Ljava/lang/Object;", true),
        (SynchronizedList, "set", "(ILjava/lang/Object;)Ljava/lang/Object;") => Self::Delegate(LIST, "set", "(ILjava/lang/Object;)Ljava/lang/Object;", true),
        (SynchronizedList, "add", "(ILjava/lang/Object;)V") => Self::Delegate(LIST, "add", "(ILjava/lang/Object;)V", true),
        (SynchronizedList, "remove", "(I)Ljava/lang/Object;") => Self::Delegate(LIST, "remove", "(I)Ljava/lang/Object;", true),
        (SynchronizedList, "indexOf", "(Ljava/lang/Object;)I") => Self::Delegate(LIST, "indexOf", "(Ljava/lang/Object;)I", true),
        (SynchronizedList, "lastIndexOf", "(Ljava/lang/Object;)I") => Self::Delegate(LIST, "lastIndexOf", "(Ljava/lang/Object;)I", true),
        (SynchronizedList, "addAll", "(ILjava/util/Collection;)Z") => Self::Delegate(LIST, "addAll", "(ILjava/util/Collection;)Z", true),
        (SynchronizedList, "listIterator", "()Ljava/util/ListIterator;") => Self::Delegate(LIST, "listIterator", "()Ljava/util/ListIterator;", false),
        (SynchronizedList, "listIterator", "(I)Ljava/util/ListIterator;") => Self::Delegate(LIST, "listIterator", "(I)Ljava/util/ListIterator;", false),
        (SynchronizedList, "sort", "(Ljava/util/Comparator;)V") => Self::Delegate(LIST, "sort", "(Ljava/util/Comparator;)V", true),
        (SynchronizedList, "replaceAll", "(Ljava/util/function/UnaryOperator;)V") => Self::Delegate(LIST, "replaceAll", "(Ljava/util/function/UnaryOperator;)V", true),
        (SynchronizedList | SynchronizedRandomAccessList, "subList", SUB_LIST) => Self::SubList,
        (SynchronizedList, "addFirst", "(Ljava/lang/Object;)V") => Self::Delegate(LIST, "addFirst", "(Ljava/lang/Object;)V", true),
        (SynchronizedList, "addLast", "(Ljava/lang/Object;)V") => Self::Delegate(LIST, "addLast", "(Ljava/lang/Object;)V", true),
        (SynchronizedList, "getFirst", NEXT) => Self::Delegate(LIST, "getFirst", NEXT, true),
        (SynchronizedList, "getLast", NEXT) => Self::Delegate(LIST, "getLast", NEXT, true),
        (SynchronizedList, "removeFirst", NEXT) => Self::Delegate(LIST, "removeFirst", NEXT, true),
        (SynchronizedList, "removeLast", NEXT) => Self::Delegate(LIST, "removeLast", NEXT, true),
        (SynchronizedList | SynchronizedRandomAccessList, "reversed", REVERSED | "()Ljava/util/SequencedCollection;") => Self::Reversed,
        (SynchronizedCollection | PropertiesEntries, "size", "()I") => Self::Delegate(COLLECTION, "size", "()I", class == SynchronizedCollection),
        (SynchronizedCollection | PropertiesEntries, "isEmpty", "()Z") => Self::Delegate(COLLECTION, "isEmpty", "()Z", class == SynchronizedCollection),
        (SynchronizedCollection | PropertiesEntries, "contains", HAS) => Self::Delegate(COLLECTION, "contains", HAS, class == SynchronizedCollection),
        (SynchronizedCollection | PropertiesEntries, "clear", "()V") => Self::Delegate(COLLECTION, "clear", "()V", class == SynchronizedCollection),
        (SynchronizedCollection | PropertiesEntries, "remove", HAS) => Self::Delegate(COLLECTION, "remove", HAS, class == SynchronizedCollection),
        (SynchronizedCollection, "add", HAS) => Self::Delegate(COLLECTION, "add", HAS, true),
        (SynchronizedCollection, "addAll", BULK) => Self::Delegate(COLLECTION, "addAll", BULK, true),
        (PropertiesEntries, "add", HAS | "(Ljava/util/Map$Entry;)Z") => Self::Reject,
        (PropertiesEntries, "addAll", BULK) => Self::Reject,
        (SynchronizedCollection | PropertiesEntries, "containsAll", BULK) => Self::Delegate(COLLECTION, "containsAll", BULK, class == SynchronizedCollection),
        (SynchronizedCollection | PropertiesEntries, "removeAll", BULK) => Self::Delegate(COLLECTION, "removeAll", BULK, class == SynchronizedCollection),
        (SynchronizedCollection | PropertiesEntries, "retainAll", BULK) => Self::Delegate(COLLECTION, "retainAll", BULK, class == SynchronizedCollection),
        (SynchronizedCollection | PropertiesEntries, "toArray", ARRAY) => Self::Delegate(COLLECTION, "toArray", ARRAY, class == SynchronizedCollection),
        (SynchronizedCollection | PropertiesEntries, "toArray", TYPED_ARRAY) => Self::Delegate(COLLECTION, "toArray", TYPED_ARRAY, class == SynchronizedCollection),
        (SynchronizedCollection, "toArray", GENERATED_ARRAY) => Self::Delegate(COLLECTION, "toArray", GENERATED_ARRAY, true),
        (SynchronizedCollection | PropertiesEntries, "toString", TEXT) => Self::Delegate(Builtin::Object, "toString", TEXT, class == SynchronizedCollection),
        (SynchronizedCollection, "forEach", EACH) => Self::Delegate(ITERABLE, "forEach", EACH, true),
        (SynchronizedCollection, "removeIf", FILTER) => Self::Delegate(COLLECTION, "removeIf", FILTER, true),
        (SynchronizedCollection | PropertiesEntries, "iterator", ITERATOR) => Self::Delegate(COLLECTION, "iterator", ITERATOR, false),
        (SynchronizedCollection, "spliterator", SPLIT) => Self::Delegate(COLLECTION, "spliterator", SPLIT, false),
        (SynchronizedCollection, "stream", STREAM) => Self::Delegate(COLLECTION, "stream", STREAM, false),
        (SynchronizedCollection, "parallelStream", STREAM) => Self::Delegate(COLLECTION, "parallelStream", STREAM, false),
        (SynchronizedSet | SynchronizedList | PropertiesEntries, "equals", HAS) => Self::Delegate(Builtin::Object, "equals", HAS, class != PropertiesEntries),
        (SynchronizedSet | SynchronizedList | PropertiesEntries, "hashCode", "()I") => Self::Delegate(Builtin::Object, "hashCode", "()I", class != PropertiesEntries),
    }

    pub(super) fn since(self) -> u16 {
        match self {
            Self::Delegate(_, _, GENERATED_ARRAY, _) => 11,
            Self::Delegate(Builtin::Collections(SequencedMap), _, _, _) => 21,
            // Java 21 inherits the default List implementations.
            Self::Reversed
            | Self::Delegate(
                _,
                "addFirst" | "addLast" | "getFirst" | "getLast" | "removeFirst" | "removeLast",
                _,
                _,
            ) => 25,
            _ => 8,
        }
    }

    pub(super) fn access(self) -> u16 {
        match self {
            Self::Factory(_) => PUBLIC | STATIC,
            Self::StreamList(_) => crate::java::classfile::PRIVATE,
            Self::Bridge(..) => PUBLIC | BRIDGE | SYNTHETIC,
            _ => PUBLIC,
        }
    }

    pub(super) fn backing_monitor(self) -> Option<u32> {
        matches!(
            self,
            Self::Delegate(_, _, _, true)
                | Self::SubList
                | Self::Reversed
                | Self::MapView(..)
                | Self::Range(..)
                | Self::Keys(_)
                | Self::DescendingIterator
        )
        .then_some(MUTEX)
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let locals = match self {
            Self::StreamList(restore) => {
                // The serialized form predates RandomAccess. Restore the marker
                // from the delegate and make the replacement its own mutex.
                if restore {
                    let marker = linker.classes.load_builtin(Builtin::Collections(RandomAccess));
                    read(class, DELEGATE, 0, &mut code);
                    linker.type_test(marker, &mut code);
                    code.extend([W::I32Eqz, W::If(BlockType::Empty), W::LocalGet(0), W::Return, W::End]);
                }
                let view = linker.builtin_instance(Builtin::Collections(if restore {
                    SynchronizedRandomAccessList
                } else {
                    SynchronizedList
                }));
                read(class, DELEGATE, 0, &mut code);
                code.extend([
                    W::RefNull(NULL_REF), W::RefNull(NULL_REF), W::StructNew(view),
                    W::LocalTee(1), W::RefCastNonNull(HeapType::Concrete(view)),
                    W::LocalGet(1), set(view, MUTEX), W::LocalGet(1),
                ]);
                vec![PAYLOAD]
            }
            Self::Factory(kind) => {
                nonnull(0, linker, &mut code);
                let view = linker.builtin_instance(Builtin::Collections(kind));
                if kind == SynchronizedList {
                    let marker = linker
                        .classes
                        .load_builtin(Builtin::Collections(RandomAccess));
                    let random =
                        linker.builtin_instance(Builtin::Collections(SynchronizedRandomAccessList));
                    code.push(W::LocalGet(0));
                    linker.type_test(marker, &mut code);
                    code.push(W::If(BlockType::Result(PAYLOAD)));
                    for ty in [random, view] {
                        if ty == view {
                            code.push(W::Else);
                        }
                        code.extend([
                            W::LocalGet(0),
                            W::RefNull(NULL_REF),
                            W::RefNull(NULL_REF),
                            W::StructNew(ty),
                        ]);
                    }
                    code.push(W::End);
                } else {
                    code.extend([W::LocalGet(0), W::RefNull(NULL_REF)]);
                    if matches!(
                        kind,
                        SynchronizedMap | SynchronizedSortedMap | SynchronizedNavigableMap
                    ) {
                        empty_caches(&mut code);
                    }
                    code.push(W::StructNew(view));
                }
                code.extend([
                    W::LocalTee(1),
                    W::RefCastNonNull(HeapType::Concrete(view)),
                    W::LocalGet(1),
                    set(view, MUTEX),
                    W::LocalGet(1),
                ]);
                vec![PAYLOAD]
            }
            Self::MapView(name, descriptor, cache) => {
                // Cache each live projection independently under the map's mutex.
                read(class, cache, 0, &mut code);
                code.extend([W::RefIsNull, W::If(BlockType::Empty)]);
                receiver(class, 0, &mut code);
                read(class, DELEGATE, 0, &mut code);
                code.push(W::Call(virtual_call(MAP_OWNER, name, descriptor, linker)?));
                read(class, MUTEX, 0, &mut code);
                code.extend([
                    W::StructNew(wrapper(cache != VALUE_CACHE, linker)),
                    set(class, cache),
                    W::End,
                ]);
                read(class, cache, 0, &mut code);
                vec![]
            }
            Self::Keys(name) => {
                read(class, DELEGATE, 0, &mut code);
                code.push(W::Call(virtual_call(
                    Builtin::Collections(NavigableMap),
                    name,
                    NAV_SET,
                    linker,
                )?));
                read(class, MUTEX, 0, &mut code);
                code.push(W::StructNew(
                    linker.builtin_instance(Builtin::Collections(SynchronizedNavigableSet)),
                ));
                vec![]
            }
            Self::Range(owner, name, descriptor, bounds) => {
                read(class, DELEGATE, 0, &mut code);
                match bounds {
                    Bounds::Explicit => {
                        let count = linker.signature(descriptor)?.params.len() as u32;
                        code.extend((1..=count).map(W::LocalGet));
                    }
                    Bounds::Head => code.extend([W::LocalGet(1), W::I32Const(0)]),
                    Bounds::Tail => code.extend([W::LocalGet(1), W::I32Const(1)]),
                    Bounds::Range => code.extend([
                        W::LocalGet(1),
                        W::I32Const(1),
                        W::LocalGet(2),
                        W::I32Const(0),
                    ]),
                }
                code.push(W::Call(virtual_call(
                    Builtin::Collections(owner),
                    name,
                    descriptor,
                    linker,
                )?));
                read(class, MUTEX, 0, &mut code);
                if matches!(owner, SortedMap | NavigableMap) {
                    empty_caches(&mut code);
                }
                code.push(W::StructNew(class));
                vec![]
            }
            Self::Bridge(name, descriptor) => {
                let count = linker.signature(descriptor)?.params.len() as u32;
                let owner = if name == "keySet" {
                    SynchronizedNavigableMap
                } else {
                    SynchronizedNavigableSet
                };
                code.extend((0..=count).map(W::LocalGet));
                // The bridge calls a public method on its own package-private class.
                code.push(W::Call(virtual_method(
                    class, owner, name, descriptor, linker,
                )?));
                vec![]
            }
            Self::DescendingIterator => {
                let owner = Builtin::Collections(NavigableSet);
                code.extend([
                    W::LocalGet(0),
                    W::Call(virtual_call(owner, "descendingSet", NAV_SET, linker)?),
                    W::Call(virtual_call(COLLECTION, "iterator", ITERATOR, linker)?),
                ]);
                vec![]
            }
            Self::SubList => {
                read(class, DELEGATE, 0, &mut code);
                code.extend([
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::Call(virtual_call(LIST, "subList", SUB_LIST, linker)?),
                ]);
                read(class, MUTEX, 0, &mut code);
                code.extend([W::RefNull(NULL_REF), W::StructNew(class)]);
                vec![]
            }
            Self::Reversed => {
                // Both views share the original mutex and cache one another.
                read(class, REVERSE, 0, &mut code);
                code.extend([W::RefIsNull, W::If(BlockType::Empty)]);
                receiver(class, 0, &mut code);
                read(class, DELEGATE, 0, &mut code);
                code.push(W::Call(virtual_call(LIST, "reversed", REVERSED, linker)?));
                read(class, MUTEX, 0, &mut code);
                code.extend([
                    W::LocalGet(0),
                    W::StructNew(class),
                    set(class, REVERSE),
                    W::End,
                ]);
                read(class, REVERSE, 0, &mut code);
                vec![]
            }
            Self::Delegate(owner, name, descriptor, _) => {
                if name == "equals" {
                    code.extend([
                        W::LocalGet(0),
                        W::LocalGet(1),
                        W::RefEq,
                        W::If(BlockType::Empty),
                        W::I32Const(1),
                        W::Return,
                        W::End,
                    ]);
                }
                read(class, DELEGATE, 0, &mut code);
                let count = linker.signature(descriptor)?.params.len() as u32;
                code.extend((1..=count).map(W::LocalGet));
                code.push(W::Call(virtual_call(owner, name, descriptor, linker)?));
                vec![]
            }
            Self::Reject => {
                code.extend(exceptions::throw_new(
                    linker.exception(Builtin::UnsupportedOperationException),
                ));
                vec![]
            }
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

pub(super) fn wrapper<R: Read + Seek>(set: bool, linker: &mut Linker<R>) -> u32 {
    let view = if set {
        SynchronizedSet
    } else {
        SynchronizedCollection
    };
    linker.builtin_instance(Builtin::Collections(view))
}

fn empty_caches(code: &mut Vec<W<'static>>) {
    code.extend([
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
    ]);
}
