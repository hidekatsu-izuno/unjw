//! A sorted set sharing the concurrent map's conditional updates and ordered key views.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::java::classfile::{BRIDGE, MethodRef, PUBLIC, SYNTHETIC};
use crate::wasm::bytecode::{
    Body,
    exceptions::{self, Builtin, PAYLOAD, TAG},
    link::Linker,
};

use super::{
    Class, Class::*, HAS_NEXT, ITERATOR, NEXT, list::get, map, sorted_set::COMPARATOR,
    tree_set::write,
};

const MAP: u32 = 0;
const REVERSE: u32 = 1;
const QUERY: &str = "(Ljava/lang/Object;)Z";
const KEY: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const COLLECTION: &str = "(Ljava/util/Collection;)Z";
const COPY: &str = "(Ljava/util/Collection;)V";
const COPY_SORTED: &str = "(Ljava/util/SortedSet;)V";
const MAP_SORTED: &str = "(Ljava/util/SortedMap;)V";
const ORDERED: &str = "(Ljava/util/Comparator;)V";
const NAVIGABLE: &str = "()Ljava/util/NavigableSet;";
const CLONE: &str = "()Ljava/util/concurrent/ConcurrentSkipListSet;";

pub(super) const FIELDS: &[ValType] = &[PAYLOAD, ValType::I32];

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Init {
    Natural,
    Comparator,
    Copy,
    Sorted,
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Init(Init),
    Map(&'static str, &'static str, bool),
    Keys(Class, &'static str, &'static str, bool),
    Change(bool),
    Equals,
    RemoveAll,
    Descending,
    Range(&'static str, &'static str, u32, bool),
    Clone(bool),
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (ConcurrentSkipListSet, "<init>", "()V") => Self::Init(Init::Natural),
        (ConcurrentSkipListSet, "<init>", ORDERED) => Self::Init(Init::Comparator),
        (ConcurrentSkipListSet, "<init>", COPY) => Self::Init(Init::Copy),
        (ConcurrentSkipListSet, "<init>", COPY_SORTED) => Self::Init(Init::Sorted),
        (ConcurrentSkipListSet, "size", "()I") => Self::Map("size", "()I", false),
        (ConcurrentSkipListSet, "isEmpty", HAS_NEXT) => Self::Map("isEmpty", HAS_NEXT, false),
        (ConcurrentSkipListSet, "clear", "()V") => Self::Map("clear", "()V", false),
        (ConcurrentSkipListSet, "contains", QUERY) => Self::Map("containsKey", QUERY, true),
        (ConcurrentSkipListSet, "add" | "remove", QUERY) => Self::Change(name == "add"),
        (ConcurrentSkipListSet, "equals", QUERY) => Self::Equals,
        (ConcurrentSkipListSet, "removeAll", COLLECTION) => Self::RemoveAll,
        (ConcurrentSkipListSet, "iterator", ITERATOR) => Self::Keys(Set, "iterator", ITERATOR, false),
        (ConcurrentSkipListSet, "descendingIterator", ITERATOR) => Self::Keys(NavigableSet, "descendingIterator", ITERATOR, false),
        (ConcurrentSkipListSet, "comparator", COMPARATOR) => Self::Keys(SortedSet, "comparator", COMPARATOR, false),
        (ConcurrentSkipListSet, "first", NEXT) => Self::Keys(SortedSet, "first", NEXT, false),
        (ConcurrentSkipListSet, "last", NEXT) => Self::Keys(SortedSet, "last", NEXT, false),
        (ConcurrentSkipListSet, "lower", KEY) => Self::Keys(NavigableSet, "lower", KEY, true),
        (ConcurrentSkipListSet, "floor", KEY) => Self::Keys(NavigableSet, "floor", KEY, true),
        (ConcurrentSkipListSet, "ceiling", KEY) => Self::Keys(NavigableSet, "ceiling", KEY, true),
        (ConcurrentSkipListSet, "higher", KEY) => Self::Keys(NavigableSet, "higher", KEY, true),
        (ConcurrentSkipListSet, "pollFirst", NEXT) => Self::Keys(NavigableSet, "pollFirst", NEXT, false),
        (ConcurrentSkipListSet, "pollLast", NEXT) => Self::Keys(NavigableSet, "pollLast", NEXT, false),
        (ConcurrentSkipListSet, "headSet", "(Ljava/lang/Object;)Ljava/util/NavigableSet;" | "(Ljava/lang/Object;)Ljava/util/SortedSet;") => Self::Range("headMap", "(Ljava/lang/Object;)Ljava/util/concurrent/ConcurrentNavigableMap;", 1, descriptor.ends_with("/SortedSet;")),
        (ConcurrentSkipListSet, "headSet", "(Ljava/lang/Object;Z)Ljava/util/NavigableSet;") => Self::Range("headMap", "(Ljava/lang/Object;Z)Ljava/util/concurrent/ConcurrentNavigableMap;", 2, descriptor.ends_with("/SortedSet;")),
        (ConcurrentSkipListSet, "tailSet", "(Ljava/lang/Object;)Ljava/util/NavigableSet;" | "(Ljava/lang/Object;)Ljava/util/SortedSet;") => Self::Range("tailMap", "(Ljava/lang/Object;)Ljava/util/concurrent/ConcurrentNavigableMap;", 1, descriptor.ends_with("/SortedSet;")),
        (ConcurrentSkipListSet, "tailSet", "(Ljava/lang/Object;Z)Ljava/util/NavigableSet;") => Self::Range("tailMap", "(Ljava/lang/Object;Z)Ljava/util/concurrent/ConcurrentNavigableMap;", 2, descriptor.ends_with("/SortedSet;")),
        (ConcurrentSkipListSet, "subSet", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/NavigableSet;" | "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/SortedSet;") => Self::Range("subMap", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/concurrent/ConcurrentNavigableMap;", 2, descriptor.ends_with("/SortedSet;")),
        (ConcurrentSkipListSet, "subSet", "(Ljava/lang/Object;ZLjava/lang/Object;Z)Ljava/util/NavigableSet;") => Self::Range("subMap", "(Ljava/lang/Object;ZLjava/lang/Object;Z)Ljava/util/concurrent/ConcurrentNavigableMap;", 4, descriptor.ends_with("/SortedSet;")),
        (ConcurrentSkipListSet, "descendingSet", NAVIGABLE) => Self::Descending,
        (ConcurrentSkipListSet, "clone", CLONE | NEXT) => Self::Clone(descriptor == NEXT),
    }

    pub(super) fn access(self) -> u16 {
        PUBLIC
            | if matches!(self, Self::Clone(true) | Self::Range(_, _, _, true)) {
                BRIDGE | SYNTHETIC
            } else {
                0
            }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let locals = match self {
            Self::Init(init) => initialize(class, init, linker, &mut code)?,
            Self::Map(name, descriptor, argument) => {
                code.extend(get(class, MAP, 0));
                if argument {
                    code.push(W::LocalGet(1));
                }
                code.push(W::Call(map::virtual_method(
                    class,
                    ConcurrentNavigableMap,
                    name,
                    descriptor,
                    linker,
                )?));
                Vec::new()
            }
            Self::Keys(owner, name, descriptor, argument) => {
                keys(class, linker, &mut code)?;
                if argument {
                    code.push(W::LocalGet(1));
                }
                code.push(W::Call(map::virtual_method(
                    class, owner, name, descriptor, linker,
                )?));
                Vec::new()
            }
            Self::Change(add) => {
                change(class, add, linker, &mut code)?;
                Vec::new()
            }
            Self::Equals => equals(class, linker, &mut code)?,
            Self::RemoveAll => {
                // AbstractSet iterates sorted receivers and tests membership
                // using the argument collection's comparison rules.
                let base = MethodRef {
                    class: AbstractSet.name().into(),
                    name: "removeAll".into(),
                    descriptor: COLLECTION.into(),
                };
                let (remove, _) = linker.special_call(class, &base, false)?;
                code.extend([W::LocalGet(0), W::LocalGet(1), W::Call(remove)]);
                Vec::new()
            }
            Self::Range(name, descriptor, count, _) => {
                let reverse = map::virtual_method(
                    class,
                    ConcurrentNavigableMap,
                    "descendingMap",
                    "()Ljava/util/concurrent/ConcurrentNavigableMap;",
                    linker,
                )?;
                let range =
                    map::virtual_method(class, ConcurrentNavigableMap, name, descriptor, linker)?;
                code.extend(get(class, REVERSE, 0));
                code.push(W::If(BlockType::Result(PAYLOAD)));
                code.extend(get(class, MAP, 0));
                code.extend([W::Call(reverse), W::Else]);
                code.extend(get(class, MAP, 0));
                code.push(W::End);
                code.extend((1..=count).map(W::LocalGet));
                code.extend([
                    W::Call(range),
                    W::I32Const(0),
                    W::StructNew(
                        linker.builtin_instance(Builtin::Collections(ConcurrentSkipListSet)),
                    ),
                ]);
                Vec::new()
            }
            Self::Descending => {
                code.extend(get(class, MAP, 0));
                code.extend(get(class, REVERSE, 0));
                code.extend([
                    W::I32Eqz,
                    W::StructNew(
                        linker.builtin_instance(Builtin::Collections(ConcurrentSkipListSet)),
                    ),
                ]);
                Vec::new()
            }
            Self::Clone(_) => clone_set(class, linker, &mut code)?,
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

fn constructor<R: Read + Seek>(
    class: u32,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<(u32, u32)> {
    let map = linker.builtin_instance(Builtin::Collections(ConcurrentSkipListMap));
    let construct = linker
        .construct(
            class,
            &MethodRef {
                class: ConcurrentSkipListMap.name().into(),
                name: "<init>".into(),
                descriptor: descriptor.into(),
            },
            map,
            map,
        )?
        .expect("ConcurrentSkipListMap constructor");
    Ok((map, construct))
}

fn initialize<R: Read + Seek>(
    class: u32,
    init: Init,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let backing = if matches!(init, Init::Natural) { 1 } else { 2 };
    let descriptor = if matches!(init, Init::Comparator | Init::Sorted) {
        ORDERED
    } else {
        "()V"
    };
    let (map, constructor) = constructor(class, descriptor, linker)?;
    code.extend([W::StructNewDefault(map), W::LocalTee(backing)]);
    match init {
        Init::Comparator => code.push(W::LocalGet(1)),
        Init::Sorted => {
            let comparator =
                map::virtual_method(class, SortedSet, "comparator", COMPARATOR, linker)?;
            code.extend([W::LocalGet(1), W::Call(comparator)]);
        }
        _ => {}
    }
    code.push(W::Call(constructor));
    write(class, MAP, 0, W::LocalGet(backing), code);
    if matches!(init, Init::Copy | Init::Sorted) {
        let add = map::virtual_method(class, ConcurrentSkipListSet, "addAll", COLLECTION, linker)?;
        code.extend([W::LocalGet(0), W::LocalGet(1), W::Call(add), W::Drop]);
    }
    Ok(vec![PAYLOAD])
}

fn keys<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let ascending = map::virtual_method(
        class,
        ConcurrentNavigableMap,
        "navigableKeySet",
        NAVIGABLE,
        linker,
    )?;
    let descending = map::virtual_method(
        class,
        ConcurrentNavigableMap,
        "descendingKeySet",
        NAVIGABLE,
        linker,
    )?;
    code.extend(get(class, REVERSE, 0));
    code.push(W::If(BlockType::Result(PAYLOAD)));
    code.extend(get(class, MAP, 0));
    code.extend([W::Call(descending), W::Else]);
    code.extend(get(class, MAP, 0));
    code.extend([W::Call(ascending), W::End]);
    Ok(())
}

fn change<R: Read + Seek>(
    class: u32,
    add: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let true_value = linker.call(
        class,
        &MethodRef {
            class: "java/lang/Boolean".into(),
            name: "valueOf".into(),
            descriptor: "(Z)Ljava/lang/Boolean;".into(),
        },
        false,
    )?;
    let (name, descriptor) = if add {
        (
            "putIfAbsent",
            "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
        )
    } else {
        ("remove", "(Ljava/lang/Object;Ljava/lang/Object;)Z")
    };
    let target = map::virtual_method(class, ConcurrentNavigableMap, name, descriptor, linker)?;
    code.extend(get(class, MAP, 0));
    code.extend([
        W::LocalGet(1),
        W::I32Const(1),
        W::Call(true_value),
        W::Call(target),
    ]);
    if add {
        code.push(W::RefIsNull);
    }
    Ok(())
}

fn equals<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let set = linker.classes.load_builtin(Builtin::Collections(Set));
    let contains_all = map::virtual_method(class, Collection, "containsAll", COLLECTION, linker)?;
    let npe = linker.catch_type(Some(Builtin::NullPointerException.name()))?;
    let bad_type = linker.catch_type(Some(Builtin::ClassCastException.name()))?;
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::RefEq,
        W::If(BlockType::Empty),
        W::I32Const(1),
        W::Return,
        W::End,
        W::LocalGet(1),
    ]);
    linker.type_test(set, code);
    code.extend([
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
    exceptions::open_catch(code);
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(contains_all),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
        W::LocalGet(1),
        W::LocalGet(0),
        W::Call(contains_all),
        W::Return,
    ]);
    exceptions::close_catch(code);
    code.extend([
        W::LocalTee(2),
        W::RefTestNonNull(HeapType::Concrete(npe)),
        W::LocalGet(2),
        W::RefTestNonNull(HeapType::Concrete(bad_type)),
        W::I32Or,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
        W::LocalGet(2),
        W::Throw(TAG),
    ]);
    Ok(vec![PAYLOAD])
}

fn clone_set<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (map, constructor) = constructor(class, MAP_SORTED, linker)?;
    code.extend([
        W::LocalGet(0),
        W::Call(linker.object_clone()),
        W::LocalSet(1),
    ]);
    code.extend([W::StructNewDefault(map), W::LocalTee(2)]);
    code.extend(get(class, MAP, 0));
    code.push(W::Call(constructor));
    write(class, MAP, 1, W::LocalGet(2), code);
    code.push(W::LocalGet(1));
    Ok(vec![PAYLOAD; 2])
}
