//! Ordered Map methods backed by the same AVL operations as TreeSet.

mod descending;
mod iteration;
mod update;
use update::Update;

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::{
    java::classfile::{ABSTRACT, BRIDGE, MethodRef, PUBLIC, SYNTHETIC},
    wasm::bytecode::{
        Body,
        exceptions::{self, Builtin, PAYLOAD},
        link::{Linker, NULL_REF},
    },
};

use super::{
    Class,
    Class::*,
    HAS_NEXT, ITERATOR, NEXT,
    list::{cast, get, set},
    map::{self, Projection},
    sorted_set::COMPARATOR,
    tree_set::{
        self, Helper, KEY, ORDER, ORDERING, ROOT, SIZE, Search, VERSION, bump, range, write,
    },
};

const STATE: u32 = 0;
const OWNER: u32 = 0;
pub(super) const VALUE: u32 = 5;
const QUERY: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const HAS: &str = "(Ljava/lang/Object;)Z";
const PAIR: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
const ENTRY: &str = "()Ljava/util/Map$Entry;";
const ENTRY_QUERY: &str = "(Ljava/lang/Object;)Ljava/util/Map$Entry;";
const SET: &str = "()Ljava/util/Set;";
const NAV_SET: &str = "()Ljava/util/NavigableSet;";
const COLLECTION: &str = "()Ljava/util/Collection;";
const COPY: &str = "(Ljava/util/Map;)V";
const SORTED: &str = "(Ljava/util/SortedMap;)V";
const COMPARATOR_INIT: &str = "(Ljava/util/Comparator;)V";
const SORTED_BOUND: &str = "(Ljava/lang/Object;)Ljava/util/SortedMap;";
const SORTED_RANGE: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/SortedMap;";
const NAV_BOUND: &str = "(Ljava/lang/Object;Z)Ljava/util/NavigableMap;";
const NAV_RANGE: &str = "(Ljava/lang/Object;ZLjava/lang/Object;Z)Ljava/util/NavigableMap;";
const NAV_MAP: &str = descending::NAVIGABLE;
const SORTED_MAP: &str = "()Ljava/util/SortedMap;";
const SEQUENCED_MAP: &str = "()Ljava/util/SequencedMap;";
const SORTED_SET_BOUND: &str = "(Ljava/lang/Object;)Ljava/util/SortedSet;";
const SORTED_SET_RANGE: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/SortedSet;";
const NAV_SET_BOUND: &str = "(Ljava/lang/Object;Z)Ljava/util/NavigableSet;";
const NAV_SET_RANGE: &str = "(Ljava/lang/Object;ZLjava/lang/Object;Z)Ljava/util/NavigableSet;";

pub(super) const FIELDS: &[ValType] = &[PAYLOAD; 5];
const RANGE_VIEWS: u32 = 5;

/// The first five fields use TreeSet's range layout, followed by cached projections.
pub(super) const RANGE_FIELDS: &[ValType] = &[
    PAYLOAD,
    ValType::I32,
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD, // original TreeMap shared by all ranges
];
pub(super) const ENTRY_FIELDS: &[ValType] =
    &[PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD];
pub(super) const VIEW_FIELDS: &[ValType] = &[PAYLOAD];
pub(super) const ITERATOR_FIELDS: &[ValType] = iteration::FIELDS;

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Init {
    Natural,
    Comparator,
    Copy,
    Sorted,
    Clone,
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Lookup {
    Get,
    Contains,
    Remove,
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Abstract,
    Init(Init),
    RejectEndpoint,
    Replace(bool),
    Visit(bool),
    Update(Update),
    Put,
    PutAll,
    Lookup(Lookup),
    ContainsValue,
    Size,
    Clear,
    Comparator,
    Navigate(Search, bool, bool),
    Edge {
        last: bool,
        remove: bool,
        key: bool,
        view: bool,
    },
    View(Projection),
    Iterator(Projection, bool),
    ViewSize(&'static str, &'static str),
    ViewContains(Projection, bool),
    ViewComparator,
    Range(range::Kind, bool),
    KeyRange(range::Kind, bool),
    DescendingMap,
    DescendingKeys(bool),
    Reversed(bool),
    EmptyRange,
    Traverse(iteration::Method),
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (SortedMap, "comparator", COMPARATOR) => Self::Abstract,
        (SortedMap, "firstKey" | "lastKey", NEXT) => Self::Abstract,
        (SortedMap | NavigableMap, "headMap" | "tailMap", SORTED_BOUND) => Self::Abstract,
        (SortedMap | NavigableMap, "subMap", SORTED_RANGE) => Self::Abstract,
        (NavigableMap, "headMap" | "tailMap", NAV_BOUND) => Self::Abstract,
        (NavigableMap, "subMap", NAV_RANGE) => Self::Abstract,
        (NavigableMap, "lowerKey" | "floorKey" | "ceilingKey" | "higherKey", QUERY) => Self::Abstract,
        (NavigableMap, "lowerEntry" | "floorEntry" | "ceilingEntry" | "higherEntry", ENTRY_QUERY) => Self::Abstract,
        (NavigableMap, "firstEntry" | "lastEntry" | "pollFirstEntry" | "pollLastEntry", ENTRY) => Self::Abstract,
        (NavigableMap, "navigableKeySet" | "descendingKeySet", NAV_SET) => Self::Abstract,
        (NavigableMap, "descendingMap", NAV_MAP) => Self::Abstract,
        (NavigableMap, "reversed", NAV_MAP | SORTED_MAP | SEQUENCED_MAP) => Self::Reversed(descriptor != NAV_MAP),
        (TreeMap, "<init>", "()V") => Self::Init(Init::Natural),
        (TreeMap, "<init>", COMPARATOR_INIT) => Self::Init(Init::Comparator),
        (TreeMap, "<init>", COPY) => Self::Init(Init::Copy),
        (TreeMap, "<init>", SORTED) => Self::Init(Init::Sorted),
        (TreeMap, "clone", NEXT) => Self::Init(Init::Clone),
        (TreeMap | TreeMapRange, "headMap", SORTED_BOUND | NAV_BOUND) =>
            Self::Range(range::Kind::Head, descriptor == NAV_BOUND),
        (TreeMap | TreeMapRange, "tailMap", SORTED_BOUND | NAV_BOUND) =>
            Self::Range(range::Kind::Tail, descriptor == NAV_BOUND),
        (TreeMap | TreeMapRange, "subMap", SORTED_RANGE | NAV_RANGE) =>
            Self::Range(range::Kind::Both, descriptor == NAV_RANGE),
        (TreeMapRange, "isEmpty", "()Z") => Self::EmptyRange,
        (TreeMap, "putFirst" | "putLast", PAIR) => Self::RejectEndpoint,
        (TreeMap, "replace", PAIR) => Self::Replace(false),
        (TreeMap, "replace", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Z") => Self::Replace(true),
        (TreeMap, "forEach", "(Ljava/util/function/BiConsumer;)V") => Self::Visit(false),
        (TreeMap, "replaceAll", "(Ljava/util/function/BiFunction;)V") => Self::Visit(true),
        (TreeMap, "putIfAbsent", PAIR) => Self::Update(Update::PutIfAbsent),
        (TreeMap, "computeIfAbsent", "(Ljava/lang/Object;Ljava/util/function/Function;)Ljava/lang/Object;") => Self::Update(Update::Absent),
        (TreeMap, "computeIfPresent", "(Ljava/lang/Object;Ljava/util/function/BiFunction;)Ljava/lang/Object;") => Self::Update(Update::Present),
        (TreeMap, "compute", "(Ljava/lang/Object;Ljava/util/function/BiFunction;)Ljava/lang/Object;") => Self::Update(Update::Compute),
        (TreeMap, "merge", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/util/function/BiFunction;)Ljava/lang/Object;") => Self::Update(Update::Merge),
        (TreeMap | TreeMapRange, "put", PAIR) => Self::Put,
        (TreeMap | TreeMapRange, "putAll", COPY) => Self::PutAll,
        (TreeMap | TreeMapRange, "get", QUERY) => Self::Lookup(Lookup::Get),
        (TreeMap | TreeMapRange, "containsKey", HAS) => Self::Lookup(Lookup::Contains),
        (TreeMap | TreeMapRange, "remove", QUERY) => Self::Lookup(Lookup::Remove),
        (TreeMap | TreeMapRange, "containsValue", HAS) => Self::ContainsValue,
        (TreeMap | TreeMapRange, "size", "()I") => Self::Size,
        (TreeMap | TreeMapRange, "clear", "()V") => Self::Clear,
        (TreeMap | TreeMapRange, "comparator", COMPARATOR) => Self::Comparator,
        (TreeMap | TreeMapRange, "lowerEntry" | "floorEntry" | "ceilingEntry" | "higherEntry", ENTRY_QUERY) =>
            Self::Navigate(search(name), false, false),
        (TreeMap | TreeMapRange, "lowerKey" | "floorKey" | "ceilingKey" | "higherKey", QUERY) =>
            Self::Navigate(search(name), true, false),
        (TreeMap | TreeMapRange, "firstKey" | "lastKey", NEXT) =>
            Self::Edge { last: name == "lastKey", remove: false, key: true, view: false },
        (TreeMap | TreeMapRange, "firstEntry" | "lastEntry" | "pollFirstEntry" | "pollLastEntry", ENTRY) =>
            Self::Edge {
                last: matches!(name, "lastEntry" | "pollLastEntry"),
                remove: matches!(name, "pollFirstEntry" | "pollLastEntry"),
                key: false, view: false,
            },
        (TreeMap | TreeMapRange, "keySet", SET) => Self::View(Projection::Key),
        (TreeMap | TreeMapRange, "navigableKeySet", NAV_SET) => Self::View(Projection::Key),
        (TreeMap | TreeMapRange, "descendingMap", NAV_MAP) => Self::DescendingMap,
        (TreeMap | TreeMapRange, "descendingKeySet", NAV_SET) => Self::DescendingKeys(false),
        (TreeMap | TreeMapRange, "values", COLLECTION) => Self::View(Projection::Value),
        (TreeMap | TreeMapRange, "entrySet", SET) => Self::View(Projection::Entry),
        (TreeMapKeys | TreeMapValues | TreeMapEntries, "iterator", ITERATOR) =>
            Self::Iterator(projection(class), false),
        (TreeMapKeys, "descendingIterator", ITERATOR) => Self::Iterator(Projection::Key, true),
        (TreeMapKeys | TreeMapValues | TreeMapEntries, "size", "()I") => Self::ViewSize("size", "()I"),
        (TreeMapKeys | TreeMapValues | TreeMapEntries, "isEmpty", "()Z") => Self::ViewSize("isEmpty", "()Z"),
        (TreeMapKeys | TreeMapValues | TreeMapEntries, "clear", "()V") => Self::ViewSize("clear", "()V"),
        (TreeMapKeys | TreeMapValues | TreeMapEntries, "contains" | "remove", HAS) =>
            Self::ViewContains(projection(class), name == "remove"),
        (TreeMapKeys, "comparator", COMPARATOR) => Self::ViewComparator,
        (TreeMapKeys, "descendingSet", NAV_SET) => Self::DescendingKeys(true),
        (TreeMapKeys, "headSet", SORTED_SET_BOUND | NAV_SET_BOUND) => Self::KeyRange(range::Kind::Head, descriptor == NAV_SET_BOUND),
        (TreeMapKeys, "tailSet", SORTED_SET_BOUND | NAV_SET_BOUND) => Self::KeyRange(range::Kind::Tail, descriptor == NAV_SET_BOUND),
        (TreeMapKeys, "subSet", SORTED_SET_RANGE | NAV_SET_RANGE) => Self::KeyRange(range::Kind::Both, descriptor == NAV_SET_RANGE),
        (TreeMapKeys, "lower" | "floor" | "ceiling" | "higher", QUERY) =>
            Self::Navigate(search(name), true, true),
        (TreeMapKeys, "first" | "last" | "pollFirst" | "pollLast", NEXT) =>
            Self::Edge {
                last: matches!(name, "last" | "pollLast"),
                remove: matches!(name, "pollFirst" | "pollLast"), key: true, view: true,
            },
        (TreeMapKeyIterator | TreeMapDescendingIterator | TreeMapValueIterator | TreeMapEntryIterator, "hasNext", HAS_NEXT) =>
            Self::Traverse(iteration::Method::HasNext),
        (TreeMapKeyIterator | TreeMapDescendingIterator | TreeMapValueIterator | TreeMapEntryIterator, "next", NEXT) =>
            Self::Traverse(iteration::Method::Next(iterator_projection(class))),
        (TreeMapKeyIterator | TreeMapDescendingIterator | TreeMapValueIterator | TreeMapEntryIterator, "remove", "()V") =>
            Self::Traverse(iteration::Method::Remove),
    }

    pub(super) fn access(self) -> u16 {
        PUBLIC
            | match self {
                Self::Abstract => ABSTRACT,
                Self::Reversed(true) => BRIDGE | SYNTHETIC,
                _ => 0,
            }
    }

    pub(super) fn since(self) -> u16 {
        match self {
            Self::Reversed(_) | Self::RejectEndpoint => 21,
            Self::Update(_) => 17,
            _ => 8,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let layout = Layout::new(linker);
        let bounded = class == layout.range;
        let locals = match self {
            Self::Abstract => {
                code.push(W::Unreachable);
                Vec::new()
            }
            Self::Init(init) => initialize(layout, init, linker, &mut code)?,
            Self::RejectEndpoint => {
                code.extend(exceptions::throw_new(
                    linker.exception(Builtin::UnsupportedOperationException),
                ));
                Vec::new()
            }
            Self::Replace(conditional) => update::replace(layout, conditional, linker, &mut code)?,
            Self::Visit(replace) => update::visit(layout, replace, linker, &mut code)?,
            Self::Update(op) => op.emit(layout, linker, &mut code)?,
            Self::Put => {
                if bounded {
                    range::miss(
                        tree_set::Layout::for_nodes(true, linker),
                        1,
                        W::I32Const(1),
                        linker,
                        &mut code,
                    );
                    range::reject("key out of range", linker, &mut code);
                }
                layout.owner_state(class, 0, &mut code);
                code.extend([
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::Call(linker.tree_map_helper(Helper::Insert)),
                ]);
                Vec::new()
            }
            Self::PutAll if bounded => {
                let put = map::virtual_method(class, Map, "put", PAIR, linker)?;
                map::put_mappings(class, put, linker, &mut code)?
            }
            Self::PutAll => put_all(layout, linker, &mut code)?,
            Self::Lookup(operation) => lookup(layout, operation, class, linker, &mut code),
            Self::ContainsValue => {
                let range = bounded.then_some(0);
                layout.owner_state(class, 0, &mut code);
                search_values(layout, range, false, linker, &mut code)?
            }
            Self::EmptyRange => {
                code.extend([
                    W::LocalGet(0),
                    W::I32Const(0),
                    W::Call(linker.tree_map_helper(Helper::ViewExtreme)),
                    W::RefIsNull,
                ]);
                Vec::new()
            }
            Self::Size if bounded => {
                code.extend([
                    W::LocalGet(0),
                    W::Call(linker.tree_map_helper(Helper::ViewSize)),
                ]);
                Vec::new()
            }
            Self::Comparator if bounded => {
                code.extend(get(class, ORDER, 0));
                Vec::new()
            }
            Self::Size | Self::Comparator => {
                layout.owner_state(class, 0, &mut code);
                layout.state_field(
                    if matches!(self, Self::Size) {
                        SIZE
                    } else {
                        ORDERING
                    },
                    &mut code,
                );
                Vec::new()
            }
            Self::Clear if bounded => {
                range::clear(tree_set::Layout::for_nodes(true, linker), linker, &mut code)
            }
            Self::Clear => {
                layout.state_from(0, &mut code);
                code.push(W::LocalSet(1));
                bump(layout.state, VERSION, 1, 1, &mut code);
                write(layout.state, SIZE, 1, W::I32Const(0), &mut code);
                write(layout.state, ROOT, 1, W::RefNull(NULL_REF), &mut code);
                vec![PAYLOAD]
            }
            Self::Navigate(search, key, view) => {
                navigate(layout, search, key, view, class, linker, &mut code)
            }
            Self::Edge {
                last,
                remove,
                key,
                view,
            } => edge(layout, class, last, remove, key, view, linker, &mut code),
            Self::View(projection) => map_view(layout, class, projection, linker, &mut code),
            Self::Iterator(projection, reverse) => {
                iteration::create(layout, class, projection, reverse, linker, &mut code)
            }
            Self::ViewSize(name, descriptor) => {
                code.extend(get(class, OWNER, 0));
                code.push(W::Call(map::virtual_method(
                    class, Map, name, descriptor, linker,
                )?));
                Vec::new()
            }
            Self::ViewContains(projection, remove) => {
                view_contains(layout, class, projection, remove, linker, &mut code)?
            }
            Self::ViewComparator => {
                code.extend(get(class, OWNER, 0));
                code.push(W::Call(map::virtual_method(
                    class,
                    SortedMap,
                    "comparator",
                    COMPARATOR,
                    linker,
                )?));
                Vec::new()
            }
            Self::Range(kind, explicit) => kind.create(
                tree_set::Layout::for_nodes(true, linker),
                explicit,
                (!bounded).then_some(class),
                linker,
                &mut code,
            ),
            Self::KeyRange(kind, explicit) => {
                descending::key_range(class, kind, explicit, linker, &mut code)?;
                Vec::new()
            }
            Self::DescendingMap => descending::map(layout, class, linker, &mut code)?,
            Self::DescendingKeys(key_view) => {
                if key_view {
                    code.extend(get(class, OWNER, 0));
                    code.push(W::Call(map::virtual_method(
                        class,
                        NavigableMap,
                        "descendingKeySet",
                        NAV_SET,
                        linker,
                    )?));
                } else {
                    code.extend([
                        W::LocalGet(0),
                        W::Call(map::virtual_method(
                            class,
                            NavigableMap,
                            "descendingMap",
                            NAV_MAP,
                            linker,
                        )?),
                        W::Call(map::virtual_method(
                            class,
                            NavigableMap,
                            "navigableKeySet",
                            NAV_SET,
                            linker,
                        )?),
                    ]);
                }
                Vec::new()
            }
            Self::Reversed(bridge) => {
                let name = if bridge { "reversed" } else { "descendingMap" };
                code.extend([
                    W::LocalGet(0),
                    W::Call(map::virtual_method(
                        class,
                        NavigableMap,
                        name,
                        NAV_MAP,
                        linker,
                    )?),
                ]);
                Vec::new()
            }
            Self::Traverse(method) => method.emit(layout, class, linker, &mut code),
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

fn search(name: &str) -> Search {
    if name.starts_with("lower") {
        Search::Lower
    } else if name.starts_with("floor") {
        Search::Floor
    } else if name.starts_with("ceiling") {
        Search::Ceiling
    } else {
        Search::Higher
    }
}

fn projection(class: Class) -> Projection {
    match class {
        TreeMapKeys => Projection::Key,
        TreeMapValues => Projection::Value,
        _ => Projection::Entry,
    }
}

fn iterator_projection(class: Class) -> Projection {
    match class {
        TreeMapKeyIterator | TreeMapDescendingIterator => Projection::Key,
        TreeMapValueIterator => Projection::Value,
        _ => Projection::Entry,
    }
}

#[derive(Clone, Copy)]
struct Layout {
    map: u32,
    range: u32,
    state: u32,
    entry: u32,
}

impl Layout {
    fn new<R: Read + Seek>(linker: &mut Linker<R>) -> Self {
        let mut class = |kind| linker.classes.load_builtin(Builtin::Collections(kind));
        Self {
            map: class(TreeMap),
            range: class(TreeMapRange),
            state: class(TreeSetState),
            entry: class(TreeMapEntry),
        }
    }

    fn state_from(self, owner: u32, code: &mut Vec<W<'static>>) {
        code.extend(get(self.map, STATE, owner));
    }

    fn owner_state(self, class: u32, owner: u32, code: &mut Vec<W<'static>>) {
        code.extend(get(class, STATE, owner));
    }

    fn view_range(self, view: u32, code: &mut Vec<W<'static>>) {
        code.extend(get(view, OWNER, 0));
        code.extend([
            W::RefTestNonNull(HeapType::Concrete(self.range)),
            W::If(BlockType::Result(PAYLOAD)),
        ]);
        code.extend(get(view, OWNER, 0));
        code.extend([W::Else, W::RefNull(NULL_REF), W::End]);
    }

    fn view_state(self, view: u32, code: &mut Vec<W<'static>>) {
        code.extend(get(view, OWNER, 0));
        code.extend([
            W::RefTestNonNull(HeapType::Concrete(self.range)),
            W::If(BlockType::Result(PAYLOAD)),
        ]);
        for owner in [self.range, self.map] {
            code.extend(get(view, OWNER, 0));
            code.extend([
                cast(owner),
                W::StructGet {
                    struct_type_index: owner,
                    field_index: STATE,
                },
                if owner == self.range { W::Else } else { W::End },
            ]);
        }
    }

    fn state_field(self, field: u32, code: &mut Vec<W<'static>>) {
        code.extend([
            cast(self.state),
            W::StructGet {
                struct_type_index: self.state,
                field_index: field,
            },
        ]);
    }

    fn find<R: Read + Seek>(
        self,
        search: Search,
        key: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) {
        code.extend([
            W::LocalGet(key),
            W::Call(linker.tree_map_helper(Helper::Find(search))),
        ]);
    }

    fn extreme<R: Read + Seek>(
        self,
        last: bool,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) {
        self.state_field(ROOT, code);
        code.extend([
            W::I32Const(i32::from(last)),
            W::Call(linker.tree_map_helper(Helper::Extreme)),
        ]);
    }

    fn snapshot<R: Read + Seek>(
        self,
        node: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) {
        code.extend(get(self.entry, KEY, node));
        code.extend(get(self.entry, VALUE, node));
        code.push(W::StructNew(
            linker.builtin_instance(Builtin::Collections(SimpleImmutableEntry)),
        ));
    }
}

fn initialize<R: Read + Seek>(
    layout: Layout,
    init: Init,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    linker.builtin_instance(Builtin::Collections(TreeSetState));
    let comparator = match init {
        Init::Natural | Init::Copy => vec![W::RefNull(NULL_REF)],
        Init::Comparator => vec![W::LocalGet(1)],
        Init::Clone => {
            // Keep subclass fields, but detach every cached view. Local 1 is
            // the sorted source and local 0 is the new map, as in Init::Sorted.
            code.extend([
                W::LocalGet(0),
                W::LocalTee(1),
                W::Call(linker.object_clone()),
                W::LocalSet(0),
            ]);
            for field in 1..FIELDS.len() as u32 {
                write(layout.map, field, 0, W::RefNull(NULL_REF), code);
            }
            let mut comparator = Vec::new();
            layout.state_from(1, &mut comparator);
            layout.state_field(ORDERING, &mut comparator);
            comparator
        }
        Init::Sorted => vec![
            W::LocalGet(1),
            W::Call(map::virtual_method(
                layout.map,
                SortedMap,
                "comparator",
                COMPARATOR,
                linker,
            )?),
        ],
    };
    code.extend([
        W::LocalGet(0),
        cast(layout.map),
        W::RefNull(NULL_REF),
        W::I32Const(0),
        W::I32Const(0),
    ]);
    code.extend(comparator);
    code.extend([W::StructNew(layout.state), set(layout.map, STATE)]);
    let locals = match init {
        Init::Copy => {
            let put = map::virtual_method(layout.map, Map, "putAll", COPY, linker)?;
            code.extend([W::LocalGet(0), W::LocalGet(1), W::Call(put)]);
            Vec::new()
        }
        Init::Clone => {
            layout.state_from(1, code);
            layout.state_field(SIZE, code);
            code.push(W::LocalSet(2));
            build_sorted(layout, 2, linker, code)?;
            code.push(W::LocalGet(0));
            vec![PAYLOAD, ValType::I32, PAYLOAD]
        }
        Init::Sorted => {
            let size = map::virtual_method(layout.map, Map, "size", "()I", linker)?;
            code.extend([W::LocalGet(1), W::Call(size), W::LocalSet(2)]);
            build_sorted(layout, 2, linker, code)?;
            vec![ValType::I32, PAYLOAD]
        }
        _ => Vec::new(),
    };
    Ok(locals)
}

fn build_sorted<R: Read + Seek>(
    layout: Layout,
    size: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let state = size + 1;
    layout.state_from(0, code);
    code.extend([W::LocalTee(state), cast(layout.state), W::LocalGet(1)]);
    code.extend([
        W::Call(map::virtual_method(
            layout.map, Map, "entrySet", SET, linker,
        )?),
        W::Call(map::virtual_method(
            layout.map, Set, "iterator", ITERATOR, linker,
        )?),
        W::LocalGet(size),
        W::Call(linker.tree_map_helper(Helper::Build)),
        set(layout.state, ROOT),
    ]);
    write(layout.state, SIZE, state, W::LocalGet(size), code);
    Ok(())
}

fn put_all<R: Read + Seek>(
    layout: Layout,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const SIZE_LOCAL: u32 = 4;
    const STATE_LOCAL: u32 = 5;
    let size = map::virtual_method(layout.map, Map, "size", "()I", linker)?;
    code.extend([W::LocalGet(1), W::Call(size), W::LocalSet(SIZE_LOCAL)]);
    layout.state_from(0, code);
    layout.state_field(SIZE, code);
    let sorted = linker.classes.load_builtin(Builtin::Collections(SortedMap));
    code.extend([W::I32Eqz, W::LocalGet(1)]);
    linker.type_test(sorted, code);
    code.extend([
        W::I32And,
        W::LocalGet(SIZE_LOCAL),
        W::I32Const(0),
        W::I32GtS,
        W::I32And,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::Call(map::virtual_method(
            layout.map,
            SortedMap,
            "comparator",
            COMPARATOR,
            linker,
        )?),
    ]);
    layout.state_from(0, code);
    layout.state_field(ORDERING, code);
    code.extend([
        W::Call(map::objects_equal(layout.map, linker)?),
        W::If(BlockType::Empty),
    ]);
    build_sorted(layout, SIZE_LOCAL, linker, code)?;
    bump(layout.state, VERSION, STATE_LOCAL, 1, code);
    code.extend([W::Return, W::End, W::End]);
    // The fallback traverses the public Map view and respects overriding put methods.
    let put = map::virtual_method(layout.map, Map, "put", PAIR, linker)?;
    let mut locals = map::put_mappings(layout.map, put, linker, code)?;
    locals.extend([ValType::I32, PAYLOAD]);
    Ok(locals)
}

fn lookup<R: Read + Seek>(
    layout: Layout,
    operation: Lookup,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    if class == layout.range {
        range::miss(
            tree_set::Layout::for_nodes(true, linker),
            1,
            W::I32Const(1),
            linker,
            code,
        );
        code.extend([
            W::If(BlockType::Empty),
            if matches!(operation, Lookup::Contains) {
                W::I32Const(0)
            } else {
                W::RefNull(NULL_REF)
            },
            W::Return,
            W::End,
        ]);
    }
    layout.owner_state(class, 0, code);
    layout.find(Search::Exact, 1, linker, code);
    if matches!(operation, Lookup::Contains) {
        code.extend([W::RefIsNull, W::I32Eqz]);
        return Vec::new();
    }
    code.extend([
        W::LocalTee(2),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
    ]);
    code.extend(get(layout.entry, VALUE, 2));
    if matches!(operation, Lookup::Remove) {
        layout.owner_state(class, 0, code);
        code.extend([
            W::LocalGet(2),
            W::Call(linker.tree_map_helper(Helper::Erase)),
        ]);
    }
    vec![PAYLOAD]
}

fn navigate<R: Read + Seek>(
    layout: Layout,
    search: Search,
    key: bool,
    view: bool,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    if view {
        lookup_view(layout, class, search, 3, linker, code);
    } else if class == layout.range {
        descending::find(layout, 0, search, linker, code);
    } else {
        layout.state_from(0, code);
        layout.find(search, 1, linker, code);
    }
    code.extend([
        W::LocalTee(2),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
    ]);
    if key {
        code.extend(get(layout.entry, KEY, 2));
    } else {
        layout.snapshot(2, linker, code);
    }
    vec![PAYLOAD; if view { 2 } else { 1 }]
}

fn lookup_view<R: Read + Seek>(
    layout: Layout,
    class: u32,
    search: Search,
    range: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    layout.view_range(class, code);
    code.extend([
        W::LocalTee(range),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    layout.view_state(class, code);
    layout.find(search, 1, linker, code);
    code.push(W::Else);
    descending::find(layout, range, search, linker, code);
    code.push(W::End);
}

fn edge<R: Read + Seek>(
    layout: Layout,
    class: u32,
    last: bool,
    remove: bool,
    key: bool,
    view: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    if view {
        layout.view_state(class, code);
    } else {
        layout.owner_state(class, 0, code);
    }
    code.push(W::LocalSet(1));
    if view {
        layout.view_range(class, code);
        code.push(W::LocalSet(3));
        iteration::start(layout, 1, Some(3), last, linker, code);
    } else {
        iteration::start(
            layout,
            1,
            (class == layout.range).then_some(0),
            last,
            linker,
            code,
        );
    }
    code.extend([W::LocalTee(2), W::RefIsNull, W::If(BlockType::Empty)]);
    if key && !remove {
        code.extend(exceptions::throw_new(
            linker.exception(Builtin::NoSuchElementException),
        ));
    } else {
        code.extend([W::RefNull(NULL_REF), W::Return]);
    }
    code.push(W::End);
    if key {
        code.extend(get(layout.entry, KEY, 2));
    } else {
        layout.snapshot(2, linker, code);
    }
    if remove {
        code.extend([
            W::LocalGet(1),
            W::LocalGet(2),
            W::Call(linker.tree_map_helper(Helper::Erase)),
        ]);
    }
    vec![PAYLOAD; if view { 3 } else { 2 }]
}

fn map_view<R: Read + Seek>(
    layout: Layout,
    owner: u32,
    projection: Projection,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    let (slot, class) = match projection {
        Projection::Key => (1, TreeMapKeys),
        Projection::Value => (2, TreeMapValues),
        Projection::Entry => (3, TreeMapEntries),
    };
    let slot = if owner == layout.range {
        RANGE_VIEWS + slot - 1
    } else {
        slot
    };
    code.extend(get(owner, slot, 0));
    code.extend([
        W::LocalTee(1),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::StructNew(linker.builtin_instance(Builtin::Collections(class))),
        W::LocalSet(1),
    ]);
    write(owner, slot, 0, W::LocalGet(1), code);
    code.extend([W::End, W::LocalGet(1)]);
    vec![PAYLOAD]
}

fn view_contains<R: Read + Seek>(
    layout: Layout,
    view: u32,
    projection: Projection,
    remove: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const STATE_LOCAL: u32 = 2;
    const NODE: u32 = 3;
    const VALUE_LOCAL: u32 = 4;
    const BOUNDS_LOCAL: u32 = 5;
    if projection == Projection::Value {
        layout.view_range(view, code);
        code.push(W::LocalSet(BOUNDS_LOCAL));
        layout.view_state(view, code);
        let mut locals = search_values(layout, Some(BOUNDS_LOCAL), remove, linker, code)?;
        locals.push(PAYLOAD);
        return Ok(locals);
    }
    if projection == Projection::Entry {
        let entry = linker.classes.load_builtin(Builtin::Collections(MapEntry));
        code.push(W::LocalGet(1));
        linker.type_test(entry, code);
        code.extend([
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::I32Const(0),
            W::Return,
            W::End,
        ]);
        code.extend([
            W::LocalGet(1),
            W::Call(map::virtual_method(
                view, MapEntry, "getValue", NEXT, linker,
            )?),
            W::LocalSet(VALUE_LOCAL),
            W::LocalGet(1),
            W::Call(map::virtual_method(view, MapEntry, "getKey", NEXT, linker)?),
            W::LocalSet(1),
        ]);
    }
    layout.view_state(view, code);
    code.push(W::LocalSet(STATE_LOCAL));
    lookup_view(layout, view, Search::Exact, BOUNDS_LOCAL, linker, code);
    code.extend([
        W::LocalTee(NODE),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
    if projection == Projection::Entry {
        code.extend(get(layout.entry, VALUE, NODE));
        code.extend([
            W::LocalGet(VALUE_LOCAL),
            W::Call(map::objects_equal(view, linker)?),
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::I32Const(0),
            W::Return,
            W::End,
        ]);
    }
    if remove {
        code.extend([
            W::LocalGet(STATE_LOCAL),
            W::LocalGet(NODE),
            W::Call(linker.tree_map_helper(Helper::Erase)),
        ]);
    }
    code.push(W::I32Const(1));
    Ok(vec![PAYLOAD; 4])
}

fn search_values<R: Read + Seek>(
    layout: Layout,
    range: Option<u32>,
    remove: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const STATE_LOCAL: u32 = 2;
    const NODE: u32 = 3;
    const FENCE: u32 = 4;
    code.push(W::LocalSet(STATE_LOCAL));
    iteration::fence(layout, range, false, linker, code);
    code.push(W::LocalSet(FENCE));
    iteration::start(layout, STATE_LOCAL, range, false, linker, code);
    code.push(W::LocalSet(NODE));
    range::open_scan(NODE, FENCE, code);
    code.push(W::LocalGet(1));
    code.extend(get(layout.entry, VALUE, NODE));
    code.extend([
        W::Call(map::objects_equal(layout.map, linker)?),
        W::If(BlockType::Empty),
    ]);
    if remove {
        code.extend([
            W::LocalGet(STATE_LOCAL),
            W::LocalGet(NODE),
            W::Call(linker.tree_map_helper(Helper::Erase)),
        ]);
    }
    code.extend([W::I32Const(1), W::Return, W::End]);
    descending::direction(layout, range, false, code);
    descending::step(NODE, linker, code);
    code.extend([W::LocalSet(NODE), W::Br(0), W::End, W::End, W::I32Const(0)]);
    Ok(vec![PAYLOAD; 3])
}
