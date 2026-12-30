//! A concurrent ordered map over the tree storage, with weakly consistent views.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::java::classfile::{ABSTRACT, BRIDGE, MethodRef, PUBLIC, SYNTHETIC};
use crate::wasm::bytecode::{
    Body,
    documents::nonnull,
    exceptions::{self, Builtin, PAYLOAD},
    link::{Linker, NULL_REF},
};

use super::{
    Class,
    Class::*,
    HAS_NEXT, ITERATOR, NEXT,
    list::{cast, get, set},
    map::{self, Projection},
    tree_set::write,
};

pub(in crate::wasm::bytecode) const TREE: u32 = 0;
// Range wrappers hold their bounded tree at TREE and use the original tree
// as their monitor, including from projections and cursors.
pub(in crate::wasm::bytecode) const MAP_LOCK: u32 = 5;
// Preserve the root map's identity when a range and its owner share a stream.
pub(in crate::wasm::bytecode) const ROOT_MAP: u32 = 6;
pub(super) const SUB_FIELDS: &[ValType] = &[PAYLOAD; 7];
const VIEW_LOCK: u32 = 3;
const CURSOR_LOCK: u32 = 5;
const CLONE: &str = "()Ljava/util/concurrent/ConcurrentSkipListMap;";
const CONCURRENT_MAP: &str = "()Ljava/util/concurrent/ConcurrentNavigableMap;";
const BOUND: &str = "(Ljava/lang/Object;)Ljava/util/concurrent/ConcurrentNavigableMap;";
const INCLUSIVE_BOUND: &str = "(Ljava/lang/Object;Z)Ljava/util/concurrent/ConcurrentNavigableMap;";
const RANGE: &str =
    "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/concurrent/ConcurrentNavigableMap;";
const INCLUSIVE_RANGE: &str =
    "(Ljava/lang/Object;ZLjava/lang/Object;Z)Ljava/util/concurrent/ConcurrentNavigableMap;";
const NAV_MAP: &str = "()Ljava/util/NavigableMap;";
const SORTED_BOUND: &str = "(Ljava/lang/Object;)Ljava/util/SortedMap;";
const NAV_BOUND: &str = "(Ljava/lang/Object;Z)Ljava/util/NavigableMap;";
const SORTED_RANGE: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/SortedMap;";
const NAV_RANGE: &str = "(Ljava/lang/Object;ZLjava/lang/Object;Z)Ljava/util/NavigableMap;";
const OWNER: u32 = 1;
const VIEW_REVERSE: u32 = 2;
const CURSOR_NEXT: u32 = 1;
const CURSOR_LAST: u32 = 2;
const CURSOR_PROJECTION: u32 = 3;
const CURSOR_REVERSE: u32 = 4;
const HAS: &str = "(Ljava/lang/Object;)Z";
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const PAIR: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
const MATCH: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Z";
const REPLACE: &str = "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Z";
const ENTRY: &str = "()Ljava/util/Map$Entry;";
const ENTRY_QUERY: &str = "(Ljava/lang/Object;)Ljava/util/Map$Entry;";
const SET: &str = "()Ljava/util/Set;";
const NAVIGABLE_SET: &str = "()Ljava/util/NavigableSet;";
const COLLECTION: &str = "()Ljava/util/Collection;";
const MAP_INIT: &str = "(Ljava/util/Map;)V";
const SORTED_INIT: &str = "(Ljava/util/SortedMap;)V";
const COMPARE_INIT: &str = "(Ljava/util/Comparator;)V";
const COMPARATOR: &str = "()Ljava/util/Comparator;";

pub(super) const FIELDS: &[ValType] = &[PAYLOAD; 6];
pub(super) const VIEW_FIELDS: &[ValType] = &[PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD];
pub(super) const ITERATOR_FIELDS: &[ValType] = &[
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    ValType::I32,
    PAYLOAD,
];

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Init {
    Default,
    Comparator,
    Map,
    Sorted,
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Conditional {
    Insert,
    Replace,
    ReplaceMatch,
    RemoveMatch,
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Abstract,
    KeySetBridge,
    Clone(bool),
    Range(&'static str, &'static str, u32, bool),
    Init(Init),
    PutAll,
    Delegate(&'static str, &'static str, u32),
    Conditional(Conditional),
    View(Projection, bool),
    ViewDelegate(&'static str, &'static str),
    ViewMatch(Projection, bool),
    KeyOperation(&'static str, &'static str, &'static str, bool),
    ReverseView,
    Iterate(Projection, bool),
    HasNext,
    Next,
    Remove,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (ConcurrentNavigableMap, "keySet" | "navigableKeySet" | "descendingKeySet", NAVIGABLE_SET) => Self::Abstract,
        (ConcurrentNavigableMap | ConcurrentSkipListMap | SkipListSubMap, "keySet", SET) => Self::KeySetBridge,
        (ConcurrentSkipListMap, "<init>", "()V") => Self::Init(Init::Default),
        (ConcurrentSkipListMap, "<init>", COMPARE_INIT) => Self::Init(Init::Comparator),
        (ConcurrentSkipListMap, "<init>", MAP_INIT) => Self::Init(Init::Map),
        (ConcurrentSkipListMap, "<init>", SORTED_INIT) => Self::Init(Init::Sorted),
        (ConcurrentSkipListMap, "clone", CLONE | NEXT) => Self::Clone(descriptor == NEXT),
        (ConcurrentNavigableMap, "headMap", BOUND) => Self::Abstract,
        (ConcurrentSkipListMap | SkipListSubMap, "headMap", BOUND | SORTED_BOUND) => Self::Range("headMap", SORTED_BOUND, 1, descriptor == SORTED_BOUND),
        (ConcurrentNavigableMap, "headMap", INCLUSIVE_BOUND) => Self::Abstract,
        (ConcurrentSkipListMap | SkipListSubMap, "headMap", INCLUSIVE_BOUND | NAV_BOUND) => Self::Range("headMap", NAV_BOUND, 2, descriptor == NAV_BOUND),
        (ConcurrentNavigableMap, "tailMap", BOUND) => Self::Abstract,
        (ConcurrentSkipListMap | SkipListSubMap, "tailMap", BOUND | SORTED_BOUND) => Self::Range("tailMap", SORTED_BOUND, 1, descriptor == SORTED_BOUND),
        (ConcurrentNavigableMap, "tailMap", INCLUSIVE_BOUND) => Self::Abstract,
        (ConcurrentSkipListMap | SkipListSubMap, "tailMap", INCLUSIVE_BOUND | NAV_BOUND) => Self::Range("tailMap", NAV_BOUND, 2, descriptor == NAV_BOUND),
        (ConcurrentNavigableMap, "subMap", RANGE) => Self::Abstract,
        (ConcurrentSkipListMap | SkipListSubMap, "subMap", RANGE | SORTED_RANGE) => Self::Range("subMap", SORTED_RANGE, 2, descriptor == SORTED_RANGE),
        (ConcurrentNavigableMap, "subMap", INCLUSIVE_RANGE) => Self::Abstract,
        (ConcurrentSkipListMap | SkipListSubMap, "subMap", INCLUSIVE_RANGE | NAV_RANGE) => Self::Range("subMap", NAV_RANGE, 4, descriptor == NAV_RANGE),
        (ConcurrentNavigableMap, "descendingMap", CONCURRENT_MAP) => Self::Abstract,
        (ConcurrentSkipListMap | SkipListSubMap, "descendingMap", CONCURRENT_MAP | NAV_MAP) => Self::Range("descendingMap", NAV_MAP, 0, descriptor == NAV_MAP),
        (ConcurrentSkipListMap | SkipListSubMap, "putAll", MAP_INIT) => Self::PutAll,
        (ConcurrentSkipListMap | SkipListSubMap, "put", PAIR) => Self::Delegate("put", PAIR, 2),
        (ConcurrentSkipListMap | SkipListSubMap, "get", GET) => Self::Delegate("get", GET, 1),
        (ConcurrentSkipListMap | SkipListSubMap, "remove", GET) => Self::Delegate("remove", GET, 1),
        (ConcurrentSkipListMap | SkipListSubMap, "containsKey", HAS) => Self::Delegate("containsKey", HAS, 1),
        (ConcurrentSkipListMap | SkipListSubMap, "containsValue", HAS) => Self::Delegate("containsValue", HAS, 1),
        (ConcurrentSkipListMap | SkipListSubMap, "size", "()I") => Self::Delegate("size", "()I", 0),
        (ConcurrentSkipListMap | SkipListSubMap, "clear", "()V") => Self::Delegate("clear", "()V", 0),
        (ConcurrentSkipListMap | SkipListSubMap, "comparator", COMPARATOR) => Self::Delegate("comparator", COMPARATOR, 0),
        (ConcurrentSkipListMap | SkipListSubMap, "firstKey", NEXT) => Self::Delegate("firstKey", NEXT, 0),
        (ConcurrentSkipListMap | SkipListSubMap, "lastKey", NEXT) => Self::Delegate("lastKey", NEXT, 0),
        (ConcurrentSkipListMap | SkipListSubMap, "firstEntry", ENTRY) => Self::Delegate("firstEntry", ENTRY, 0),
        (ConcurrentSkipListMap | SkipListSubMap, "lastEntry", ENTRY) => Self::Delegate("lastEntry", ENTRY, 0),
        (ConcurrentSkipListMap | SkipListSubMap, "pollFirstEntry", ENTRY) => Self::Delegate("pollFirstEntry", ENTRY, 0),
        (ConcurrentSkipListMap | SkipListSubMap, "pollLastEntry", ENTRY) => Self::Delegate("pollLastEntry", ENTRY, 0),
        (ConcurrentSkipListMap | SkipListSubMap, "lowerKey", GET) => Self::Delegate("lowerKey", GET, 1),
        (ConcurrentSkipListMap | SkipListSubMap, "floorKey", GET) => Self::Delegate("floorKey", GET, 1),
        (ConcurrentSkipListMap | SkipListSubMap, "ceilingKey", GET) => Self::Delegate("ceilingKey", GET, 1),
        (ConcurrentSkipListMap | SkipListSubMap, "higherKey", GET) => Self::Delegate("higherKey", GET, 1),
        (ConcurrentSkipListMap | SkipListSubMap, "lowerEntry", ENTRY_QUERY) => Self::Delegate("lowerEntry", ENTRY_QUERY, 1),
        (ConcurrentSkipListMap | SkipListSubMap, "floorEntry", ENTRY_QUERY) => Self::Delegate("floorEntry", ENTRY_QUERY, 1),
        (ConcurrentSkipListMap | SkipListSubMap, "ceilingEntry", ENTRY_QUERY) => Self::Delegate("ceilingEntry", ENTRY_QUERY, 1),
        (ConcurrentSkipListMap | SkipListSubMap, "higherEntry", ENTRY_QUERY) => Self::Delegate("higherEntry", ENTRY_QUERY, 1),
        (ConcurrentSkipListMap | SkipListSubMap, "putIfAbsent", PAIR) => Self::Conditional(Conditional::Insert),
        (ConcurrentSkipListMap | SkipListSubMap, "replace", PAIR) => Self::Conditional(Conditional::Replace),
        (ConcurrentSkipListMap | SkipListSubMap, "replace", REPLACE) => Self::Conditional(Conditional::ReplaceMatch),
        (ConcurrentSkipListMap | SkipListSubMap, "remove", MATCH) => Self::Conditional(Conditional::RemoveMatch),
        (ConcurrentSkipListMap | SkipListSubMap, "keySet" | "navigableKeySet" | "descendingKeySet", NAVIGABLE_SET) => Self::View(Projection::Key, name == "descendingKeySet"),
        (ConcurrentSkipListMap | SkipListSubMap, "values", COLLECTION) => Self::View(Projection::Value, false),
        (ConcurrentSkipListMap | SkipListSubMap, "entrySet", SET) => Self::View(Projection::Entry, false),
        (SkipListKeys | SkipListValues | SkipListEntries, "size", "()I") => Self::ViewDelegate("size", "()I"),
        (SkipListKeys | SkipListValues | SkipListEntries, "isEmpty", HAS_NEXT) => Self::ViewDelegate("isEmpty", HAS_NEXT),
        (SkipListKeys | SkipListValues | SkipListEntries, "clear", "()V") => Self::ViewDelegate("clear", "()V"),
        (SkipListKeys | SkipListValues | SkipListEntries, "contains" | "remove", HAS) => Self::ViewMatch(projection(class), name == "remove"),
        (SkipListKeys | SkipListValues | SkipListEntries, "iterator", ITERATOR) => Self::Iterate(projection(class), false),
        (SkipListKeys, "descendingIterator", ITERATOR) => Self::Iterate(Projection::Key, true),
        (SkipListKeys, "first", NEXT) => Self::KeyOperation("firstKey", "lastKey", NEXT, false),
        (SkipListKeys, "last", NEXT) => Self::KeyOperation("lastKey", "firstKey", NEXT, false),
        (SkipListKeys, "lower", GET) => Self::KeyOperation("lowerKey", "higherKey", GET, false),
        (SkipListKeys, "floor", GET) => Self::KeyOperation("floorKey", "ceilingKey", GET, false),
        (SkipListKeys, "ceiling", GET) => Self::KeyOperation("ceilingKey", "floorKey", GET, false),
        (SkipListKeys, "higher", GET) => Self::KeyOperation("higherKey", "lowerKey", GET, false),
        (SkipListKeys, "pollFirst", NEXT) => Self::KeyOperation("pollFirstEntry", "pollLastEntry", ENTRY, true),
        (SkipListKeys, "pollLast", NEXT) => Self::KeyOperation("pollLastEntry", "pollFirstEntry", ENTRY, true),
        (SkipListKeys, "comparator", COMPARATOR) => Self::KeyOperation("comparator", "comparator", COMPARATOR, false),
        (SkipListKeys, "descendingSet", NAVIGABLE_SET) => Self::ReverseView,
        (SkipListIterator, "hasNext", HAS_NEXT) => Self::HasNext,
        (SkipListIterator, "next", NEXT) => Self::Next,
        (SkipListIterator, "remove", "()V") => Self::Remove,
    }

    pub(super) fn access(self) -> u16 {
        PUBLIC
            | match self {
                Self::Abstract => ABSTRACT,
                Self::KeySetBridge | Self::Clone(true) | Self::Range(_, _, _, true) => {
                    BRIDGE | SYNTHETIC
                }
                _ => 0,
            }
    }

    pub(super) fn backing_monitor(self) -> Option<u32> {
        match self {
            Self::Delegate(..) | Self::Conditional(_) | Self::Range(..) | Self::Clone(_) => {
                Some(MAP_LOCK)
            }
            Self::Iterate(..) | Self::ViewMatch(Projection::Value, _) => Some(VIEW_LOCK),
            Self::Next | Self::Remove => Some(CURSOR_LOCK),
            _ => None,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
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
            Self::KeySetBridge => {
                let key_set = map::virtual_method(
                    class,
                    ConcurrentNavigableMap,
                    "keySet",
                    NAVIGABLE_SET,
                    linker,
                )?;
                code.extend([W::LocalGet(0), W::Call(key_set)]);
                Vec::new()
            }
            Self::Range(name, descriptor, n, _) => {
                if n != 0 {
                    nonnull(1, linker, &mut code);
                }
                if name == "subMap" {
                    nonnull(if n == 4 { 3 } else { 2 }, linker, &mut code);
                }
                invoke_tree(class, name, descriptor, 1..=n, linker, &mut code)?;
                code.extend(std::iter::repeat_n(W::RefNull(NULL_REF), 4));
                code.extend(get(class, MAP_LOCK, 0));
                if linker.classes.builtin(class) == Some(Builtin::Collections(SkipListSubMap)) {
                    code.extend(get(class, ROOT_MAP, 0));
                } else {
                    code.push(W::LocalGet(0));
                }
                code.push(W::StructNew(
                    linker.builtin_instance(Builtin::Collections(SkipListSubMap)),
                ));
                Vec::new()
            }
            Self::Clone(_) => {
                let target = linker.builtin_instance(Builtin::Collections(ConcurrentSkipListMap));
                let init = linker
                    .construct(
                        class,
                        &MethodRef {
                            class: ConcurrentSkipListMap.name().into(),
                            name: "<init>".into(),
                            descriptor: SORTED_INIT.into(),
                        },
                        target,
                        target,
                    )?
                    .expect("ConcurrentSkipListMap sorted constructor");
                code.extend([
                    W::StructNewDefault(target),
                    W::LocalTee(1),
                    W::LocalGet(0),
                    W::Call(init),
                    W::LocalGet(1),
                ]);
                vec![PAYLOAD]
            }
            Self::Init(init) => initialize(class, init, linker, &mut code)?,
            Self::PutAll => put_all(class, linker, &mut code)?,
            Self::Delegate(name, descriptor, parameters) => {
                for local in 1..=parameters {
                    nonnull(local, linker, &mut code);
                }
                invoke_tree(class, name, descriptor, 1..=parameters, linker, &mut code)?;
                Vec::new()
            }
            Self::Conditional(operation) => conditional(class, operation, linker, &mut code)?,
            Self::View(projection, reverse) => view(class, projection, reverse, linker, &mut code),
            Self::ViewDelegate(name, descriptor) => {
                code.extend(get(class, OWNER, 0));
                code.push(W::Call(map::virtual_method(
                    class,
                    ConcurrentNavigableMap,
                    name,
                    descriptor,
                    linker,
                )?));
                Vec::new()
            }
            Self::ViewMatch(projection, remove) => {
                view_match(class, projection, remove, linker, &mut code)?
            }
            Self::KeyOperation(forward, reverse, descriptor, entry_key) => key_operation(
                class, forward, reverse, descriptor, entry_key, linker, &mut code,
            )?,
            Self::ReverseView => {
                let map = map::virtual_method(
                    class,
                    ConcurrentNavigableMap,
                    "navigableKeySet",
                    NAVIGABLE_SET,
                    linker,
                )?;
                let reverse = map::virtual_method(
                    class,
                    ConcurrentNavigableMap,
                    "descendingKeySet",
                    NAVIGABLE_SET,
                    linker,
                )?;
                code.extend(get(class, VIEW_REVERSE, 0));
                code.push(W::If(BlockType::Result(PAYLOAD)));
                code.extend(get(class, OWNER, 0));
                code.extend([W::Call(map), W::Else]);
                code.extend(get(class, OWNER, 0));
                code.extend([W::Call(reverse), W::End]);
                Vec::new()
            }
            Self::Iterate(projection, opposite) => {
                make_iterator(class, projection, opposite, linker, &mut code)?
            }
            Self::HasNext => {
                code.extend(get(class, CURSOR_NEXT, 0));
                code.extend([W::RefIsNull, W::I32Eqz]);
                Vec::new()
            }
            Self::Next => next(class, linker, &mut code)?,
            Self::Remove => remove(class, linker, &mut code)?,
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

fn projection(class: Class) -> Projection {
    match class {
        SkipListKeys => Projection::Key,
        SkipListValues => Projection::Value,
        _ => Projection::Entry,
    }
}

fn invoke_tree<R: Read + Seek>(
    class: u32,
    name: &str,
    descriptor: &str,
    args: impl IntoIterator<Item = u32>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let contract = match name {
        "get" | "put" | "remove" | "containsKey" | "containsValue" | "size" | "clear"
        | "values" => Map,
        "comparator" | "firstKey" | "lastKey" => SortedMap,
        _ => NavigableMap,
    };
    let target = map::virtual_method(class, contract, name, descriptor, linker)?;
    code.extend(get(class, TREE, 0));
    code.extend(args.into_iter().map(W::LocalGet));
    code.push(W::Call(target));
    Ok(())
}

fn initialize<R: Read + Seek>(
    class: u32,
    init: Init,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let tree = linker.builtin_instance(Builtin::Collections(TreeMap));
    let has_comparator = matches!(init, Init::Comparator | Init::Sorted);
    let constructor = linker
        .construct(
            class,
            &MethodRef {
                class: TreeMap.name().into(),
                name: "<init>".into(),
                descriptor: if has_comparator { COMPARE_INIT } else { "()V" }.into(),
            },
            tree,
            tree,
        )?
        .expect("TreeMap constructor");
    let backing = if matches!(init, Init::Default) { 1 } else { 2 };
    code.extend([W::StructNewDefault(tree), W::LocalTee(backing)]);
    match init {
        Init::Comparator => code.push(W::LocalGet(1)),
        Init::Sorted => {
            nonnull(1, linker, code);
            let comparator =
                map::virtual_method(class, SortedMap, "comparator", COMPARATOR, linker)?;
            code.extend([W::LocalGet(1), W::Call(comparator)]);
        }
        _ => {}
    }
    code.push(W::Call(constructor));
    write(class, TREE, 0, W::LocalGet(backing), code);
    write(class, MAP_LOCK, 0, W::LocalGet(backing), code);
    if matches!(init, Init::Sorted | Init::Map) {
        // Copy through checked insertions rather than the TreeMap bulk fast path.
        return put_all(class, linker, code);
    }
    Ok(vec![PAYLOAD])
}

fn put_all<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let put = map::virtual_method(class, ConcurrentNavigableMap, "put", PAIR, linker)?;
    map::put_mappings(class, put, linker, code)
}

fn conditional<R: Read + Seek>(
    class: u32,
    operation: Conditional,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    nonnull(1, linker, code);
    let remove = matches!(operation, Conditional::RemoveMatch);
    let replace_match = matches!(operation, Conditional::ReplaceMatch);
    if remove {
        code.extend([
            W::LocalGet(2),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::I32Const(0),
            W::Return,
            W::End,
        ]);
    } else {
        nonnull(2, linker, code);
        if replace_match {
            nonnull(3, linker, code);
        }
    }
    let current = if replace_match { 4 } else { 3 };
    let matched = remove || replace_match;
    if matched {
        code.push(W::Loop(BlockType::Empty));
    }
    invoke_tree(class, "get", GET, [1], linker, code)?;
    code.extend([W::LocalTee(current), W::RefIsNull]);
    if matches!(operation, Conditional::Insert) {
        code.push(W::If(BlockType::Empty));
        invoke_tree(class, "put", PAIR, [1, 2], linker, code)?;
        code.extend([W::Return, W::End, W::LocalGet(current)]);
        return Ok(vec![PAYLOAD]);
    }
    code.push(W::If(BlockType::Empty));
    code.extend([
        if matched {
            W::I32Const(0)
        } else {
            W::RefNull(NULL_REF)
        },
        W::Return,
        W::End,
    ]);
    if !matched {
        invoke_tree(class, "put", PAIR, [1, 2], linker, code)?;
        return Ok(vec![PAYLOAD]);
    }
    let equals = map::objects_equal(class, linker)?;
    code.extend([
        W::LocalGet(2),
        W::LocalGet(current),
        W::Call(equals),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
    // An equals implementation can call back into the map on this thread.
    invoke_tree(class, "get", GET, [1], linker, code)?;
    code.extend([W::LocalGet(current), W::RefEq, W::I32Eqz, W::BrIf(0)]);
    if remove {
        invoke_tree(class, "remove", GET, [1], linker, code)?;
    } else {
        invoke_tree(class, "put", PAIR, [1, 3], linker, code)?;
    }
    code.extend([W::Drop, W::I32Const(1), W::Return, W::End, W::Unreachable]);
    Ok(vec![PAYLOAD])
}

fn view<R: Read + Seek>(
    class: u32,
    projection: Projection,
    reverse: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    let (slot, kind) = match projection {
        Projection::Key if reverse => (4, SkipListKeys),
        Projection::Key => (1, SkipListKeys),
        Projection::Value => (2, SkipListValues),
        Projection::Entry => (3, SkipListEntries),
    };
    let view = linker.builtin_instance(Builtin::Collections(kind));
    code.extend(get(class, slot, 0));
    code.extend([W::LocalTee(1), W::RefIsNull, W::If(BlockType::Empty)]);
    code.extend(get(class, TREE, 0));
    code.extend([W::LocalGet(0), W::I32Const(i32::from(reverse))]);
    code.extend(get(class, MAP_LOCK, 0));
    code.extend([W::StructNew(view), W::LocalSet(1)]);
    write(class, slot, 0, W::LocalGet(1), code);
    code.extend([W::End, W::LocalGet(1)]);
    vec![PAYLOAD]
}

fn view_match<R: Read + Seek>(
    class: u32,
    projection: Projection,
    remove: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    match projection {
        Projection::Key => {
            code.extend(get(class, OWNER, 0));
            code.push(W::LocalGet(1));
            if remove {
                let target =
                    map::virtual_method(class, ConcurrentNavigableMap, "remove", GET, linker)?;
                code.extend([W::Call(target), W::RefIsNull, W::I32Eqz]);
            } else {
                let target =
                    map::virtual_method(class, ConcurrentNavigableMap, "containsKey", HAS, linker)?;
                code.push(W::Call(target));
            }
        }
        Projection::Value => {
            code.extend([W::LocalGet(1), W::RefIsNull, W::If(BlockType::Empty)]);
            if remove {
                code.extend([W::I32Const(0), W::Return]);
            } else {
                code.extend(exceptions::throw_new(
                    linker.exception(Builtin::NullPointerException),
                ));
            }
            code.push(W::End);
            if remove {
                invoke_tree(class, "values", COLLECTION, [], linker, code)?;
                let target = map::virtual_method(class, Collection, "remove", HAS, linker)?;
                code.extend([W::LocalGet(1), W::Call(target)]);
            } else {
                invoke_tree(class, "containsValue", HAS, [1], linker, code)?;
            }
        }
        Projection::Entry => return entry_match(class, remove, linker, code),
    }
    Ok(Vec::new())
}

fn entry_match<R: Read + Seek>(
    class: u32,
    remove: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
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
    let value = map::virtual_method(class, MapEntry, "getValue", NEXT, linker)?;
    let key = map::virtual_method(class, MapEntry, "getKey", NEXT, linker)?;
    code.extend(get(class, OWNER, 0));
    code.extend([W::LocalGet(1), W::Call(key)]);
    if remove {
        let target = map::virtual_method(class, ConcurrentNavigableMap, "remove", MATCH, linker)?;
        code.extend([W::LocalGet(1), W::Call(value), W::Call(target)]);
    } else {
        let target = map::virtual_method(class, ConcurrentNavigableMap, "get", GET, linker)?;
        let equal = map::objects_equal(class, linker)?;
        code.extend([
            W::Call(target),
            W::LocalTee(2),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::I32Const(0),
            W::Return,
            W::End,
        ]);
        code.extend([
            W::LocalGet(2),
            W::LocalGet(1),
            W::Call(value),
            W::Call(equal),
        ]);
        return Ok(vec![PAYLOAD]);
    }
    Ok(Vec::new())
}

fn key_operation<R: Read + Seek>(
    class: u32,
    forward: &str,
    reverse: &str,
    descriptor: &str,
    entry_key: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let forward_call =
        map::virtual_method(class, ConcurrentNavigableMap, forward, descriptor, linker)?;
    let reverse_call =
        map::virtual_method(class, ConcurrentNavigableMap, reverse, descriptor, linker)?;
    code.extend(get(class, VIEW_REVERSE, 0));
    code.push(W::If(BlockType::Result(PAYLOAD)));
    code.extend(get(class, OWNER, 0));
    if descriptor == GET {
        code.push(W::LocalGet(1));
    }
    code.push(W::Call(reverse_call));
    if descriptor == COMPARATOR {
        let reverse_order = linker.call(
            class,
            &MethodRef {
                class: Collections.name().into(),
                name: "reverseOrder".into(),
                descriptor: "(Ljava/util/Comparator;)Ljava/util/Comparator;".into(),
            },
            false,
        )?;
        code.push(W::Call(reverse_order));
    }
    code.push(W::Else);
    code.extend(get(class, OWNER, 0));
    if descriptor == GET {
        code.push(W::LocalGet(1));
    }
    code.extend([W::Call(forward_call), W::End]);
    if entry_key {
        let key = map::virtual_method(class, MapEntry, "getKey", NEXT, linker)?;
        code.extend([
            W::LocalTee(1),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::RefNull(NULL_REF),
            W::Return,
            W::End,
            W::LocalGet(1),
            W::Call(key),
        ]);
        return Ok(vec![PAYLOAD]);
    }
    Ok(Vec::new())
}

fn make_iterator<R: Read + Seek>(
    class: u32,
    projection: Projection,
    opposite: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let iterator = linker.builtin_instance(Builtin::Collections(SkipListIterator));
    code.extend(get(class, TREE, 0));
    code.extend(get(class, VIEW_REVERSE, 0));
    if opposite {
        code.push(W::I32Eqz);
    }
    code.extend([W::LocalTee(1), W::If(BlockType::Result(PAYLOAD))]);
    invoke_tree(class, "lastEntry", ENTRY, [], linker, code)?;
    code.push(W::Else);
    invoke_tree(class, "firstEntry", ENTRY, [], linker, code)?;
    code.extend([
        W::End,
        W::RefNull(NULL_REF),
        W::I32Const(match projection {
            Projection::Key => 0,
            Projection::Value => 1,
            Projection::Entry => 2,
        }),
        W::LocalGet(1),
    ]);
    code.extend(get(class, VIEW_LOCK, 0));
    code.extend([W::StructNew(iterator)]);
    Ok(vec![ValType::I32])
}

fn next<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const ENTRY_LOCAL: u32 = 1;
    const KEY_LOCAL: u32 = 2;
    let key = map::virtual_method(class, MapEntry, "getKey", NEXT, linker)?;
    let value = map::virtual_method(class, MapEntry, "getValue", NEXT, linker)?;
    code.extend(get(class, CURSOR_NEXT, 0));
    code.extend([
        W::LocalTee(ENTRY_LOCAL),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::NoSuchElementException),
    ));
    code.extend([
        W::End,
        W::LocalGet(ENTRY_LOCAL),
        W::Call(key),
        W::LocalSet(KEY_LOCAL),
    ]);
    code.extend([W::LocalGet(0), cast(class)]);
    code.extend(get(class, CURSOR_REVERSE, 0));
    code.push(W::If(BlockType::Result(PAYLOAD)));
    invoke_tree(class, "lowerEntry", ENTRY_QUERY, [KEY_LOCAL], linker, code)?;
    code.push(W::Else);
    invoke_tree(class, "higherEntry", ENTRY_QUERY, [KEY_LOCAL], linker, code)?;
    code.extend([W::End, set(class, CURSOR_NEXT)]);
    write(class, CURSOR_LAST, 0, W::LocalGet(KEY_LOCAL), code);
    code.extend(get(class, CURSOR_PROJECTION, 0));
    code.extend([
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(KEY_LOCAL),
        W::Return,
        W::End,
    ]);
    code.extend(get(class, CURSOR_PROJECTION, 0));
    code.extend([
        W::I32Const(1),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::LocalGet(ENTRY_LOCAL),
        W::Call(value),
        W::Return,
        W::End,
        W::LocalGet(ENTRY_LOCAL),
    ]);
    Ok(vec![PAYLOAD; 2])
}

fn remove<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    code.extend(get(class, CURSOR_LAST, 0));
    code.extend([W::LocalTee(1), W::RefIsNull, W::If(BlockType::Empty)]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::IllegalStateException),
    ));
    code.push(W::End);
    invoke_tree(class, "remove", GET, [1], linker, code)?;
    code.push(W::Drop);
    write(class, CURSOR_LAST, 0, W::RefNull(NULL_REF), code);
    Ok(vec![PAYLOAD])
}
