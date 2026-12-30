//! The shared empty collections and traversal objects from java.util.Collections.

use std::io::{Read, Seek};

use anyhow::{Context, Result};
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::java::classfile::{FINAL, MethodRef, PRIVATE, PUBLIC, STATIC};
use crate::wasm::bytecode::{
    Body, Value, concat,
    documents::{nonnull, virtual_call},
    exceptions::{self, Builtin, PAYLOAD},
    link::{Linker, NULL_REF},
};

use super::{Class, Class::*, ENUMERATION, HAS_NEXT, ITERATOR, NEXT, set::call};

const NAV_MAP: &str = "()Ljava/util/NavigableMap;";
const NAV_SET: &str = "()Ljava/util/NavigableSet;";
const MAP: &str = "()Ljava/util/Map;";
const SET: &str = "()Ljava/util/Set;";
const LIST: &str = "()Ljava/util/List;";
const LIST_ITERATOR: &str = "()Ljava/util/ListIterator;";
const STRING: &str = "()Ljava/lang/String;";
const ELEMENT: &str = "(Ljava/lang/Object;)Z";
const SEARCH: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const BULK: &str = "(Ljava/util/Collection;)Z";
const BULK_AT: &str = "(ILjava/util/Collection;)Z";
const PAIR: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
const EACH: &str = "(Ljava/util/function/Consumer;)V";
const MAP_EACH: &str = "(Ljava/util/function/BiConsumer;)V";
const MAP_REPLACE: &str = "(Ljava/util/function/BiFunction;)V";
pub(super) const REMOVE_IF: &str = "(Ljava/util/function/Predicate;)Z";
pub(super) const REPLACE_ALL: &str = "(Ljava/util/function/UnaryOperator;)V";
pub(super) const SORT: &str = "(Ljava/util/Comparator;)V";
pub(super) const TYPED_ARRAY: &str = "([Ljava/lang/Object;)[Ljava/lang/Object;";
pub(super) const GENERATED_ARRAY: &str = "(Ljava/util/function/IntFunction;)[Ljava/lang/Object;";

const MAP_FIELD: &str = "EMPTY_MAP";
pub(super) const IMMUTABLE_MAP_FIELD: &str = "EMPTY_MAP";
const SET_FIELD: &str = "EMPTY_SET";
const LIST_FIELD: &str = "EMPTY_LIST";
const ITER_FIELD: &str = "EMPTY_ITERATOR";
const ENUM_FIELD: &str = "EMPTY_ENUMERATION";
pub(super) const IMMUTABLE_LIST_FIELD: &str = "EMPTY_LIST";
pub(super) const NULL_TOLERANT_LIST_FIELD: &str = "EMPTY_LIST_NULLS";

pub(in crate::wasm::bytecode) fn constants(
    class: Class,
    release: u16,
) -> Option<&'static [&'static str]> {
    match class {
        Collections => Some(&[SET_FIELD, LIST_FIELD, MAP_FIELD]),
        ImmutableCollections if release >= 16 => {
            Some(&[IMMUTABLE_LIST_FIELD, NULL_TOLERANT_LIST_FIELD])
        }
        ImmutableCollections => Some(&[IMMUTABLE_LIST_FIELD]),
        ImmutableMapN => Some(&[IMMUTABLE_MAP_FIELD]),
        EmptyIterator | EmptyListIterator => Some(&[ITER_FIELD]),
        EmptyEnumeration => Some(&[ENUM_FIELD]),
        _ => None,
    }
}

pub(in crate::wasm::bytecode) fn constant_types(
    class: Class,
    name: &str,
) -> Option<(Class, Class)> {
    match (class, name) {
        (Collections, MAP_FIELD) => Some((Map, EmptyMap)),
        (ImmutableMapN, IMMUTABLE_MAP_FIELD) => Some((Map, ImmutableMapN)),
        (Collections, SET_FIELD) => Some((Set, EmptySet)),
        (Collections, LIST_FIELD) => Some((List, EmptyList)),
        (ImmutableCollections, IMMUTABLE_LIST_FIELD | NULL_TOLERANT_LIST_FIELD) => {
            Some((ListN, ListN))
        }
        (EmptyIterator | EmptyListIterator, ITER_FIELD) | (EmptyEnumeration, ENUM_FIELD) => {
            Some((class, class))
        }
        _ => None,
    }
}

pub(in crate::wasm::bytecode) fn empty_list<R: Read + Seek>(
    nullable: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let name = if nullable {
        NULL_TOLERANT_LIST_FIELD
    } else {
        IMMUTABLE_LIST_FIELD
    };
    let slot = linker.object_constant(Builtin::Collections(ImmutableCollections), name);
    code.extend([
        W::Call(linker.initialize(slot.owner)),
        W::GlobalGet(slot.index),
    ]);
}

pub(in crate::wasm::bytecode) fn emit_empty_list<R: Read + Seek>(
    name: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::I32Const(0),
        W::ArrayNewFixed {
            array_type_index: linker.classes.load("[Ljava/lang/Object;")?,
            array_size: 0,
        },
        W::I32Const(i32::from(name == NULL_TOLERANT_LIST_FIELD)),
        W::StructNew(linker.builtin_instance(Builtin::Collections(ListN))),
    ]);
    Ok(())
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Factory(Class, &'static str),
    Constant(Class, &'static str, u16),
    Navigable(Class),
    Sorted(Class),
    EmptyKeys,
    ResolveList,
    ResolveNavigable(Class),
    Int(i32),
    Null,
    Noop,
    ReturnDefault,
    Validate(Option<i32>),
    Throw(Builtin),
    Text(&'static str),
    EmptyEquals(Class),
    ContainsAll,
    SetRemoveAll,
    AddAll(bool),
    PutAll,
    Array,
    TypedArray,
    Get,
}

impl Method {
    runtime_methods! {
        class, name, descriptor => Self;
        (Collections, "emptyNavigableMap", NAV_MAP) => Self::Navigable(EmptyNavigableMap),
        (Collections, "emptyNavigableSet", NAV_SET) => Self::Navigable(EmptyNavigableSet),
        (Collections, "emptySortedMap", "()Ljava/util/SortedMap;") => Self::Sorted(EmptyNavigableMap),
        (Collections, "emptySortedSet", "()Ljava/util/SortedSet;") => Self::Sorted(EmptyNavigableSet),
        (EmptyNavigableMap, "navigableKeySet", NAV_SET) => Self::EmptyKeys,
        (Collections, "emptyMap", MAP) => Self::Factory(Collections, MAP_FIELD),
        (Collections, "emptySet", SET) => Self::Factory(Collections, SET_FIELD),
        (Collections, "emptyList", LIST) => Self::Factory(Collections, LIST_FIELD),
        (Collections, "emptyIterator", ITERATOR) => Self::Factory(EmptyIterator, ITER_FIELD),
        (Collections, "emptyListIterator", LIST_ITERATOR) => Self::Factory(EmptyListIterator, ITER_FIELD),
        (Collections, "emptyEnumeration", ENUMERATION) => Self::Factory(EmptyEnumeration, ENUM_FIELD),

        (EmptyMap | EmptySet | EmptyList, "size", "()I") => Self::Int(0),
        (EmptyMap | EmptySet | EmptyList, "isEmpty", "()Z") => Self::Int(1),
        (EmptyMap | EmptySet | EmptyList, "clear", "()V") => Self::Noop,
        (EmptyNavigableMap | EmptyNavigableSet, "readResolve", NEXT) => Self::ResolveNavigable(class),
        (EmptyList, "readResolve", NEXT) => Self::ResolveList,
        (EmptyMap | EmptySet, "hashCode", "()I") => Self::Int(0),
        (EmptyList, "hashCode", "()I") => Self::Int(1),
        (EmptyMap, "toString", STRING) => Self::Text("{}"),
        (EmptySet | EmptyList, "toString", STRING) => Self::Text("[]"),
        (EmptyMap, "equals", ELEMENT) => Self::EmptyEquals(Map),
        (EmptyList, "equals", ELEMENT) => Self::EmptyEquals(List),
        (EmptyMap, "containsKey" | "containsValue", ELEMENT) => Self::Int(0),
        (EmptyMap, "get" | "remove", SEARCH) => Self::Null,
        (EmptyMap, "entrySet" | "keySet", SET) => Self::Constant(Collections, SET_FIELD, 8),
        (EmptyMap, "values", "()Ljava/util/Collection;") => Self::Constant(Collections, SET_FIELD, 8),
        (EmptyMap, "getOrDefault", PAIR) => Self::ReturnDefault,
        (EmptyMap, "putAll", "(Ljava/util/Map;)V") => Self::PutAll,
        (EmptyMap, "forEach", MAP_EACH) => Self::Validate(None),
        (EmptyMap, "replaceAll", MAP_REPLACE) => Self::Validate(None),
        (EmptyMap, "put" | "putIfAbsent" | "replace", PAIR) => Self::Throw(Builtin::UnsupportedOperationException),
        (EmptyMap, "remove", "(Ljava/lang/Object;Ljava/lang/Object;)Z") => Self::Throw(Builtin::UnsupportedOperationException),
        (EmptyMap, "replace", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Z") => Self::Throw(Builtin::UnsupportedOperationException),
        (EmptyMap, "computeIfAbsent", "(Ljava/lang/Object;Ljava/util/function/Function;)Ljava/lang/Object;") => Self::Throw(Builtin::UnsupportedOperationException),
        (EmptyMap, "computeIfPresent" | "compute", "(Ljava/lang/Object;Ljava/util/function/BiFunction;)Ljava/lang/Object;") => Self::Throw(Builtin::UnsupportedOperationException),
        (EmptyMap, "merge", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/util/function/BiFunction;)Ljava/lang/Object;") => Self::Throw(Builtin::UnsupportedOperationException),

        (EmptySet | EmptyList, "iterator", ITERATOR) => Self::Constant(EmptyIterator, ITER_FIELD, 8),
        (EmptySet | EmptyList, "contains" | "remove", ELEMENT) => Self::Int(0),
        (EmptySet | EmptyList, "containsAll", BULK) => Self::ContainsAll,
        (EmptySet | EmptyList, "addAll", BULK) => Self::AddAll(false),
        (EmptySet, "removeAll", BULK) => Self::SetRemoveAll,
        (EmptyList, "removeAll", BULK) => Self::Validate(Some(0)),
        (EmptyList | EmptySet, "retainAll", BULK) => Self::Validate(Some(0)),
        (EmptyList | EmptySet, "forEach", EACH) => Self::Validate(None),
        (EmptyList | EmptySet, "removeIf", REMOVE_IF) => Self::Validate(Some(0)),
        (EmptyList | EmptySet, "toArray", "()[Ljava/lang/Object;") => Self::Array,
        (EmptyList | EmptySet, "toArray", TYPED_ARRAY) => Self::TypedArray,
        (EmptyList, "get", "(I)Ljava/lang/Object;") => Self::Get,
        (EmptyList, "indexOf" | "lastIndexOf", "(Ljava/lang/Object;)I") => Self::Int(-1),
        (EmptyList, "addAll", BULK_AT) => Self::AddAll(true),
        (EmptyList, "listIterator", LIST_ITERATOR) => Self::Constant(EmptyListIterator, ITER_FIELD, 8),
        (EmptyList, "replaceAll", REPLACE_ALL) => Self::Validate(None),
        (EmptyList, "sort", SORT) => Self::Noop,

        (EmptyIterator, "hasNext", HAS_NEXT) => Self::Int(0),
        (EmptyIterator, "next", NEXT) => Self::Throw(Builtin::NoSuchElementException),
        (EmptyIterator, "remove", "()V") => Self::Throw(Builtin::IllegalStateException),
        (EmptyIterator, "forEachRemaining", EACH) => Self::Validate(None),
        (EmptyListIterator, "hasPrevious", HAS_NEXT) => Self::Int(0),
        (EmptyListIterator, "previous", NEXT) => Self::Throw(Builtin::NoSuchElementException),
        (EmptyListIterator, "nextIndex", "()I") => Self::Int(0),
        (EmptyListIterator, "previousIndex", "()I") => Self::Int(-1),
        (EmptyListIterator, "set", "(Ljava/lang/Object;)V") => Self::Throw(Builtin::IllegalStateException),
        (EmptyListIterator, "add", "(Ljava/lang/Object;)V") => Self::Throw(Builtin::UnsupportedOperationException),
        (EmptyEnumeration, "hasMoreElements", HAS_NEXT) => Self::Int(0),
        (EmptyEnumeration, "nextElement", NEXT) => Self::Throw(Builtin::NoSuchElementException),
        (EmptyEnumeration, "asIterator", ITERATOR) => Self::Constant(EmptyIterator, ITER_FIELD, 9),
    }

    pub fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(class, name, descriptor)
    }

    pub fn access(self) -> u16 {
        match self {
            Self::Factory(Collections, _) | Self::Navigable(_) | Self::Sorted(_) => {
                PUBLIC | STATIC | FINAL
            }
            Self::Factory(..) => PUBLIC | STATIC,
            Self::ResolveList | Self::ResolveNavigable(_) => PRIVATE,
            _ => PUBLIC,
        }
    }

    pub fn since(self) -> u16 {
        match self {
            Self::Constant(_, _, release) => release,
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
            Self::Sorted(_) | Self::ResolveNavigable(_) | Self::EmptyKeys => {
                // Only the navigable factory owns the singleton. The sorted
                // alias and the empty map's key view share the same instance.
                let (name, descriptor) = if matches!(
                    self,
                    Self::Sorted(EmptyNavigableMap) | Self::ResolveNavigable(EmptyNavigableMap)
                ) {
                    ("emptyNavigableMap", NAV_MAP)
                } else {
                    ("emptyNavigableSet", NAV_SET)
                };
                code.push(W::Call(crate::wasm::bytecode::instant::static_call(
                    class,
                    Builtin::Collections(Collections),
                    name,
                    descriptor,
                    linker,
                )?));
                vec![]
            }
            Self::Navigable(kind) => {
                let wrapper = linker.builtin_instance(Builtin::Collections(kind));
                let (tree, name) = if kind == EmptyNavigableMap {
                    (TreeMap, "java/util/Collections/emptyNavigableMap")
                } else {
                    (TreeSet, "java/util/Collections/emptyNavigableSet")
                };
                let cache = linker.builtin_global(name, Value::Ref(wrapper));
                let (backing, init) =
                    super::constructor(class, Builtin::Collections(tree), "()V", linker)?;
                code.extend([
                    W::GlobalGet(cache),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::StructNewDefault(backing),
                    W::LocalTee(0),
                    W::Call(init),
                    W::LocalGet(0),
                ]);
                if kind == EmptyNavigableMap {
                    code.extend([
                        W::RefNull(NULL_REF),
                        W::RefNull(NULL_REF),
                        W::RefNull(NULL_REF),
                    ]);
                }
                code.extend([
                    W::StructNew(wrapper),
                    W::GlobalSet(cache),
                    W::End,
                    W::GlobalGet(cache),
                ]);
                vec![PAYLOAD]
            }
            Self::ResolveList => {
                push_constant(Collections, LIST_FIELD, linker, &mut code);
                Vec::new()
            }
            Self::Factory(owner, name) | Self::Constant(owner, name, _) => {
                push_constant(owner, name, linker, &mut code);
                Vec::new()
            }
            Self::Int(value) => {
                code.push(W::I32Const(value));
                Vec::new()
            }
            Self::Null => {
                code.push(W::RefNull(NULL_REF));
                Vec::new()
            }
            Self::Noop => Vec::new(),
            Self::ReturnDefault => {
                code.push(W::LocalGet(2));
                Vec::new()
            }
            Self::Validate(value) => {
                nonnull(1, linker, &mut code);
                code.extend(value.into_iter().map(W::I32Const));
                Vec::new()
            }
            Self::Throw(error) => {
                code.extend(exceptions::throw_new(linker.exception(error)));
                Vec::new()
            }
            Self::Text(text) => {
                code.push(W::Call(concat::word(text, linker)));
                Vec::new()
            }
            Self::EmptyEquals(owner) => {
                let expected = linker.classes.load_builtin(Builtin::Collections(owner));
                code.push(W::LocalGet(1));
                linker.type_test(expected, &mut code);
                code.extend([
                    W::If(BlockType::Result(ValType::I32)),
                    W::LocalGet(1),
                    W::Call(call(linker, owner, "isEmpty", HAS_NEXT)?),
                    W::Else,
                    W::I32Const(0),
                    W::End,
                ]);
                Vec::new()
            }
            Self::ContainsAll => {
                code.extend([
                    W::LocalGet(1),
                    W::Call(call(linker, Collection, "isEmpty", HAS_NEXT)?),
                ]);
                Vec::new()
            }
            Self::SetRemoveAll => {
                code.extend([
                    W::LocalGet(1),
                    W::Call(call(linker, Collection, "size", "()I")?),
                    W::Drop,
                    W::I32Const(0),
                ]);
                Vec::new()
            }
            Self::AddAll(indexed) => add_all(class, indexed, linker, &mut code)?,
            Self::PutAll => put_all(linker, &mut code)?,
            Self::Array => {
                let array = linker.classes.load("[Ljava/lang/Object;")?;
                code.extend([W::I32Const(0), W::ArrayNewDefault(array)]);
                Vec::new()
            }
            Self::TypedArray => {
                nonnull(1, linker, &mut code);
                linker.classes.load("[Ljava/lang/Object;")?;
                let array = linker
                    .classes
                    .reference_array()
                    .expect("reference array storage");
                let cast = W::RefCastNonNull(HeapType::Concrete(array));
                code.extend([
                    W::LocalGet(1),
                    cast.clone(),
                    W::ArrayLen,
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    cast,
                    W::I32Const(0),
                    W::RefNull(NULL_REF),
                    W::ArraySet(array),
                    W::End,
                    W::LocalGet(1),
                ]);
                Vec::new()
            }
            Self::Get => bounds(class, false, linker, &mut code)?,
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

pub(super) fn push_constant<R: Read + Seek>(
    class: Class,
    name: &'static str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let field = linker.object_constant(Builtin::Collections(class), name);
    code.extend([
        W::Call(linker.initialize(field.owner)),
        W::GlobalGet(field.index),
    ]);
}

fn check_index<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([W::LocalGet(1), W::If(BlockType::Empty)]);
    bounds(class, true, linker, code)?;
    code.push(W::End);
    Ok(())
}

fn bounds<R: Read + Seek>(
    class: u32,
    insertion: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let exception = linker.exception(Builtin::IndexOutOfBoundsException);
    let init = linker
        .construct(
            class,
            &MethodRef {
                class: Builtin::IndexOutOfBoundsException.name().into(),
                name: "<init>".into(),
                descriptor: "(Ljava/lang/String;)V".into(),
            },
            exception,
            exception,
        )?
        .context("missing list bounds exception constructor")?;
    let value = linker.call(
        class,
        &MethodRef {
            class: Builtin::String.name().into(),
            name: "valueOf".into(),
            descriptor: "(I)Ljava/lang/String;".into(),
        },
        false,
    )?;
    code.extend([
        W::StructNewDefault(exception),
        W::LocalTee(2),
        W::Call(concat::word("Index: ", linker)),
        W::LocalGet(1),
        W::Call(value),
    ]);
    if insertion {
        code.push(W::Call(concat::word(", Size: 0", linker)));
    }
    code.extend([
        W::Call(linker.concatenate_strings(if insertion { 3 } else { 2 })),
        W::Call(init),
        W::LocalGet(2),
        W::Throw(exceptions::TAG),
    ]);
    Ok(vec![PAYLOAD])
}

fn add_all<R: Read + Seek>(
    class: u32,
    indexed: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if indexed {
        check_index(class, linker, code)?;
    }
    let collection = if indexed { 2 } else { 1 };
    let iterator = collection + 1;
    code.extend([
        W::LocalGet(collection),
        W::Call(call(linker, Collection, "iterator", ITERATOR)?),
        W::LocalTee(iterator),
        W::Call(call(linker, Iterator, "hasNext", HAS_NEXT)?),
        W::If(BlockType::Empty),
        W::LocalGet(iterator),
        W::Call(call(linker, Iterator, "next", NEXT)?),
        W::Drop,
    ]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::UnsupportedOperationException),
    ));
    code.extend([W::End, W::I32Const(0)]);
    Ok(vec![PAYLOAD])
}

fn put_all<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    code.extend([
        W::LocalGet(1),
        W::Call(call(linker, Map, "entrySet", SET)?),
        W::Call(call(linker, Set, "iterator", ITERATOR)?),
        W::LocalTee(2),
        W::Call(call(linker, Iterator, "hasNext", HAS_NEXT)?),
        W::If(BlockType::Empty),
        W::LocalGet(2),
        W::Call(call(linker, Iterator, "next", NEXT)?),
        W::LocalTee(2),
        W::Call(virtual_call(
            Builtin::Collections(MapEntry),
            "getKey",
            NEXT,
            linker,
        )?),
        W::Drop,
        W::LocalGet(2),
        W::Call(virtual_call(
            Builtin::Collections(MapEntry),
            "getValue",
            NEXT,
            linker,
        )?),
        W::Drop,
    ]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::UnsupportedOperationException),
    ));
    code.push(W::End);
    Ok(vec![PAYLOAD])
}
