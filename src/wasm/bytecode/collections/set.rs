//! Set implementations, collection views, and immutable set factory methods.

pub(in crate::wasm::bytecode) mod hashed;

use std::io::{Read, Seek};

use anyhow::{Context, Result};
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::java::classfile::{MethodRef, PUBLIC, STATIC};

use super::{Class, HAS_NEXT, ITERATOR, NEXT, empty::TYPED_ARRAY, list};
use crate::wasm::bytecode::{
    Body,
    concat::{object_string, word},
    exceptions::{self, Builtin, PAYLOAD},
    link::Linker,
};

const ELEMENT: &str = "(Ljava/lang/Object;)Z";
const COLLECTION: &str = "(Ljava/util/Collection;)Z";
const ARRAY: &str = "()[Ljava/lang/Object;";
const FACTORIES: &[&str] = &[
    "()Ljava/util/Set;",
    "(Ljava/lang/Object;)Ljava/util/Set;",
    "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/Set;",
    "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/Set;",
    "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/Set;",
    "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/Set;",
    "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/Set;",
    "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/Set;",
    "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/Set;",
    "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/Set;",
    "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/Set;",
    "([Ljava/lang/Object;)Ljava/util/Set;",
];

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Delegate(Class, &'static str, &'static str, bool),
    Hashed(hashed::Method),
    Unmodifiable,
    UnmodifiableIterator,
    IteratorRemove,
    Unsupported,
    Add,
    AddAll,
    ContainsAll,
    Factory(Option<u32>),
    CopyOf,
    Disjoint,
    ImmutableIterator,
    ImmutableContains,
    AbstractHash,
    AbstractEquals,
    AbstractRemoveAll,
}

impl Method {
    runtime_methods! {
        class, name, descriptor => Self;
        (Class::ArraySet, "iterator", ITERATOR) => Self::Delegate(Class::ArrayList, "iterator", ITERATOR, false),
        (Class::ArraySet, "contains", ELEMENT) => Self::Delegate(Class::ArrayList, "contains", ELEMENT, true),
        (Class::ArraySet, "remove", ELEMENT) => Self::Delegate(Class::ArrayList, "remove", ELEMENT, true),
        (Class::ArraySet, "isEmpty", "()Z") => Self::Delegate(Class::ArrayList, "isEmpty", "()Z", false),
        (Class::ArraySet, "size", "()I") => Self::Delegate(Class::ArrayList, "size", "()I", false),
        (Class::ArraySet, "clear", "()V") => Self::Delegate(Class::ArrayList, "clear", "()V", false),
        (Class::ArraySet, "toArray", ARRAY) => Self::Delegate(Class::ArrayList, "toArray", ARRAY, false),
        (Class::ArraySet, "add", ELEMENT) => Self::Add,
        (Class::ArraySet | Class::HashSet | Class::EnumSet, "addAll", COLLECTION) => Self::AddAll,
        (Class::ArraySet | Class::HashSet, "containsAll", COLLECTION) => Self::ContainsAll,
        (Class::Collections, "unmodifiableSet", "(Ljava/util/Set;)Ljava/util/Set;") => Self::Unmodifiable,
        (Class::Collections, "disjoint", "(Ljava/util/Collection;Ljava/util/Collection;)Z") => Self::Disjoint,
        (Class::UnmodifiableSet, "iterator", ITERATOR) => Self::UnmodifiableIterator,
        (Class::UnmodifiableSet, "contains", ELEMENT) => Self::Delegate(Class::Set, "contains", ELEMENT, true),
        (Class::UnmodifiableSet, "containsAll", COLLECTION) => Self::Delegate(Class::Set, "containsAll", COLLECTION, true),
        (Class::UnmodifiableSet, "size", "()I") => Self::Delegate(Class::Set, "size", "()I", false),
        (Class::UnmodifiableSet, "isEmpty", "()Z") => Self::Delegate(Class::Set, "isEmpty", "()Z", false),
        (Class::UnmodifiableSet, "toArray", "()[Ljava/lang/Object;") => Self::Delegate(Class::Set, "toArray", "()[Ljava/lang/Object;", false),
        (Class::UnmodifiableSet, "add" | "remove", ELEMENT) => Self::Unsupported,
        (Class::UnmodifiableSet, "addAll", COLLECTION) => Self::Unsupported,
        (Class::UnmodifiableSet, "clear", "()V") => Self::Unsupported,
        (Class::UnmodifiableIterator, "hasNext", HAS_NEXT) => Self::Delegate(Class::Iterator, "hasNext", HAS_NEXT, false),
        (Class::UnmodifiableIterator, "next", NEXT) => Self::Delegate(Class::Iterator, "next", NEXT, false),
        (Class::UnmodifiableIterator, "remove", "()V") => Self::IteratorRemove,
        (Class::Set, "copyOf", "(Ljava/util/Collection;)Ljava/util/Set;") => Self::CopyOf,
        (Class::ImmutableSet, "iterator", ITERATOR) => Self::ImmutableIterator,
        (Class::ImmutableSet, "size", "()I") => Self::Delegate(Class::HashMap, "size", "()I", false),
        (Class::ImmutableSet, "isEmpty", "()Z") => Self::Delegate(Class::HashMap, "isEmpty", "()Z", false),
        (Class::ImmutableSet, "contains", ELEMENT) => Self::ImmutableContains,
        (Class::ImmutableSet, "add" | "remove", ELEMENT) => Self::Unsupported,
        (Class::ImmutableSet, "clear", "()V") => Self::Unsupported,
        (Class::ImmutableSet | Class::UnmodifiableSet, "addAll" | "removeAll" | "retainAll", COLLECTION) => Self::Unsupported,
        (Class::ImmutableSet | Class::UnmodifiableSet, "removeIf", "(Ljava/util/function/Predicate;)Z") => Self::Unsupported,
        (Class::AbstractSet, "hashCode", "()I") => Self::AbstractHash,
        (Class::AbstractSet, "equals", ELEMENT) => Self::AbstractEquals,
        (Class::AbstractSet, "containsAll", COLLECTION) => Self::ContainsAll,
        (Class::AbstractSet, "removeAll", COLLECTION) => Self::AbstractRemoveAll,
    }

    pub(super) fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        if class == Class::Set && name == "of" {
            let arity = FACTORIES
                .iter()
                .position(|&signature| signature == descriptor)?;
            return Some(Self::Factory(
                (arity < FACTORIES.len() - 1).then_some(arity as u32),
            ));
        }
        Self::operation(class, name, descriptor)
            .or_else(|| hashed::Method::operation(class, name, descriptor).map(Self::Hashed))
    }

    pub(super) fn signatures(class: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(class)
            .chain(hashed::Method::operation_signatures(class))
            .chain(
                (class == Class::Set)
                    .then_some(FACTORIES)
                    .into_iter()
                    .flatten()
                    .map(|&descriptor| ("of", descriptor)),
            )
    }

    pub(super) fn access(self) -> u16 {
        if let Self::Hashed(method) = self {
            return method.access();
        }
        PUBLIC
            | if matches!(
                self,
                Self::Unmodifiable | Self::Factory(_) | Self::CopyOf | Self::Disjoint
            ) {
                STATIC
            } else {
                0
            }
    }

    pub(super) fn since(self) -> u16 {
        match self {
            Self::Factory(_) => 9,
            Self::CopyOf => 10,
            Self::Hashed(method) => method.since(),
            _ => 8,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        use Class::{ArrayList, Collection, Iterator};
        let mut locals = Vec::new();
        match self {
            Self::Delegate(owner, name, descriptor, argument) => {
                code.extend(list::get(class, 0, 0));
                if argument {
                    code.push(W::LocalGet(1));
                }
                code.push(W::Call(call(linker, owner, name, descriptor)?));
            }
            Self::Hashed(method) => return method.emit(class, linker, code),
            Self::Unmodifiable => {
                let view = linker.builtin_instance(Builtin::Collections(Class::UnmodifiableSet));
                code.push(W::LocalGet(0));
                exceptions::check_nonnull(
                    &mut code,
                    0,
                    linker.exception(Builtin::NullPointerException),
                );
                code.push(W::StructNew(view));
            }
            Self::UnmodifiableIterator => {
                let iterator =
                    linker.builtin_instance(Builtin::Collections(Class::UnmodifiableIterator));
                code.extend(list::get(class, 0, 0));
                code.extend([
                    W::Call(call(linker, Class::Set, "iterator", ITERATOR)?),
                    W::I32Const(0),
                    W::StructNew(iterator),
                ]);
            }
            Self::IteratorRemove => {
                let unsupported = linker.exception(Builtin::UnsupportedOperationException);
                let message = word("remove", linker);
                code.extend(list::get(class, 1, 0));
                code.push(W::If(BlockType::Empty));
                exceptions::throw_new_with_message(unsupported, W::Call(message), &mut code);
                code.push(W::End);
                code.extend(exceptions::throw_new(unsupported));
            }
            Self::Unsupported => code.extend(exceptions::throw_new(
                linker.exception(Builtin::UnsupportedOperationException),
            )),
            Self::Add => {
                code.extend(list::get(class, 0, 0));
                code.extend([
                    W::LocalGet(1),
                    W::Call(call(linker, ArrayList, "contains", ELEMENT)?),
                    W::If(BlockType::Empty),
                    W::I32Const(0),
                    W::Return,
                    W::End,
                ]);
                code.extend(list::get(class, 0, 0));
                code.extend([
                    W::LocalGet(1),
                    W::Call(call(linker, ArrayList, "add", ELEMENT)?),
                ]);
            }
            Self::AddAll | Self::ContainsAll => {
                let adding = matches!(self, Self::AddAll);
                let operation = if adding { "add" } else { "contains" };
                code.extend([
                    W::LocalGet(1),
                    W::Call(call(linker, Collection, "iterator", ITERATOR)?),
                    W::LocalSet(2),
                    W::Block(BlockType::Empty),
                    W::Loop(BlockType::Empty),
                    W::LocalGet(2),
                    W::Call(call(linker, Iterator, "hasNext", "()Z")?),
                    W::I32Eqz,
                    W::BrIf(1),
                    W::LocalGet(0),
                    W::LocalGet(2),
                    W::Call(call(linker, Iterator, "next", NEXT)?),
                    W::Call(call(linker, Class::Set, operation, ELEMENT)?),
                ]);
                if adding {
                    code.extend([W::LocalGet(3), W::I32Or, W::LocalSet(3)]);
                } else {
                    code.extend([
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                        W::I32Const(0),
                        W::Return,
                        W::End,
                    ]);
                }
                code.extend([
                    W::Br(0),
                    W::End,
                    W::End,
                    if adding {
                        W::LocalGet(3)
                    } else {
                        W::I32Const(1)
                    },
                ]);
                locals.extend([PAYLOAD, ValType::I32]);
            }
            Self::Factory(arity) => locals = immutable(arity, false, linker, &mut code)?,
            Self::CopyOf => locals = immutable(None, true, linker, &mut code)?,
            Self::Disjoint => locals = disjoint(linker, &mut code)?,
            Self::ImmutableIterator => {
                let wrapper =
                    linker.builtin_instance(Builtin::Collections(Class::UnmodifiableIterator));
                code.extend(list::get(class, 0, 0));
                code.extend([
                    W::Call(call(linker, Class::HashMap, "keySet", "()Ljava/util/Set;")?),
                    W::Call(call(linker, Class::Set, "iterator", ITERATOR)?),
                    W::I32Const(1),
                    W::StructNew(wrapper),
                ]);
            }
            Self::ImmutableContains => {
                crate::wasm::bytecode::documents::nonnull(1, linker, &mut code);
                code.extend(list::get(class, 0, 0));
                code.extend([
                    W::LocalGet(1),
                    W::Call(call(linker, Class::HashMap, "containsKey", ELEMENT)?),
                ]);
            }
            Self::AbstractHash => locals = abstract_hash(linker, &mut code)?,
            Self::AbstractEquals => locals = abstract_equals(linker, &mut code)?,
            Self::AbstractRemoveAll => locals = abstract_remove_all(class, linker, &mut code)?,
        }
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

fn abstract_remove_all<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use Class::{AbstractCollection, Collection, Iterator, Set};
    const CURSOR: u32 = 2;
    const CHANGED: u32 = 3;
    crate::wasm::bytecode::documents::nonnull(1, linker, code);
    let size = call(linker, Collection, "size", "()I")?;
    let source_iterator = call(linker, Collection, "iterator", ITERATOR)?;
    let has_next = call(linker, Iterator, "hasNext", HAS_NEXT)?;
    let next = call(linker, Iterator, "next", NEXT)?;
    let remove = call(linker, Set, "remove", ELEMENT)?;
    let base = MethodRef {
        class: AbstractCollection.name().into(),
        name: "removeAll".into(),
        descriptor: COLLECTION.into(),
    };
    let (remove_from_iterator, _) = linker.special_call(class, &base, false)?;
    // Removing the argument's elements directly would apply a sorted set's
    // comparator (and its null restrictions) instead of argument.contains.
    let sorted = linker.classes.load_builtin(Builtin::Collections(Class::SortedSet));
    code.push(W::LocalGet(0));
    linker.type_test(sorted, code);
    code.extend([
        W::LocalGet(0),
        W::Call(size),
        W::LocalGet(1),
        W::Call(size),
        W::I32LeS,
        W::I32Or,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(remove_from_iterator),
        W::Return,
        W::End,
        W::LocalGet(1),
        W::Call(source_iterator),
        W::LocalSet(CURSOR),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(CURSOR),
        W::Call(has_next),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(0),
        W::LocalGet(CURSOR),
        W::Call(next),
        W::Call(remove),
        W::LocalGet(CHANGED),
        W::I32Or,
        W::LocalSet(CHANGED),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(CHANGED),
    ]);
    Ok(vec![PAYLOAD, ValType::I32])
}

fn disjoint<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use Class::{Collection, Iterator, Set};
    const CURSOR: u32 = 2;
    const FIRST_SIZE: u32 = 3;
    const SECOND_SIZE: u32 = 4;
    let set = linker.classes.load_builtin(Builtin::Collections(Set));
    code.push(W::LocalGet(0));
    linker.type_test(set, code);
    code.extend([
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(1),
        W::Else,
        W::LocalGet(1),
    ]);
    linker.type_test(set, code);
    code.extend([
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(0),
        W::Else,
    ]);
    let size = call(linker, Collection, "size", "()I")?;
    code.extend([
        W::LocalGet(0),
        W::Call(size),
        W::LocalTee(FIRST_SIZE),
        W::I32Eqz,
        W::LocalGet(1),
        W::Call(size),
        W::LocalTee(SECOND_SIZE),
        W::I32Eqz,
        W::I32Or,
        W::If(BlockType::Empty),
        W::I32Const(1),
        W::Return,
        W::End,
        W::LocalGet(FIRST_SIZE),
        W::LocalGet(SECOND_SIZE),
        W::I32GtS,
        W::End,
        W::End,
    ]);
    // The second collection supplies contains() after the optional swap. This
    // preserves a Set's own equality rule, including reference equality.
    code.extend([
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::LocalSet(CURSOR),
        W::LocalGet(1),
        W::LocalSet(0),
        W::LocalGet(CURSOR),
        W::LocalSet(1),
        W::End,
        W::LocalGet(0),
        W::Call(call(linker, Collection, "iterator", ITERATOR)?),
        W::LocalSet(CURSOR),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(CURSOR),
        W::Call(call(linker, Iterator, "hasNext", HAS_NEXT)?),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(1),
        W::LocalGet(CURSOR),
        W::Call(call(linker, Iterator, "next", NEXT)?),
        W::Call(call(linker, Collection, "contains", ELEMENT)?),
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
        W::Br(0),
        W::End,
        W::End,
        W::I32Const(1),
    ]);
    Ok(vec![PAYLOAD, ValType::I32, ValType::I32])
}

pub(in crate::wasm::bytecode) fn from_array<R: Read + Seek>(
    local: u32,
    array: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let list = linker.builtin_instance(Builtin::Collections(Class::ArrayList));
    let set = linker.builtin_instance(Builtin::Collections(Class::ArraySet));
    code.extend([
        W::I32Const(0),
        W::LocalGet(local),
        W::LocalGet(local),
        W::RefCastNonNull(HeapType::Concrete(array)),
        W::ArrayLen,
        W::StructNew(list),
        W::StructNew(set),
    ]);
}

pub(super) fn call<R: Read + Seek>(
    linker: &mut Linker<R>,
    class: Class,
    name: &str,
    descriptor: &str,
) -> Result<u32> {
    let method = MethodRef {
        class: class.name().into(),
        name: name.into(),
        descriptor: descriptor.into(),
    };
    Ok(linker.virtual_call(0, &method, class.is_interface())?.0)
}

fn allocate<R: Read + Seek>(
    class: Class,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<(u32, u32)> {
    let object = linker.builtin_instance(Builtin::Collections(class));
    let target = MethodRef {
        class: class.name().into(),
        name: "<init>".into(),
        descriptor: descriptor.into(),
    };
    let constructor = linker
        .construct(object, &target, object, object)?
        .context("missing collection constructor")?;
    Ok((object, constructor))
}

fn immutable<R: Read + Seek>(
    arity: Option<u32>,
    copy: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use Class::{Collection, HashMap, ImmutableSet, Iterator};
    let (map_class, init) = allocate(HashMap, "()V", linker)?;
    let put = call(
        linker,
        HashMap,
        "put",
        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
    )?;
    let set = linker.builtin_instance(Builtin::Collections(ImmutableSet));
    let map = arity.unwrap_or(1);
    let (source, index, element) = (map + 1, map + 2, map + 3);
    code.extend([
        W::StructNewDefault(map_class),
        W::LocalTee(map),
        W::Call(init),
    ]);
    let array = linker.classes.load("[Ljava/lang/Object;")?;
    let storage = linker
        .classes
        .reference_array()
        .expect("reference array storage");
    if copy {
        code.extend([
            W::LocalGet(0),
            W::Call(call(linker, Collection, "iterator", ITERATOR)?),
            W::LocalSet(source),
        ]);
    } else if let Some(count) = arity {
        code.extend((0..count).map(W::LocalGet));
        code.extend([
            W::ArrayNewFixed {
                array_type_index: array,
                array_size: count,
            },
            W::LocalSet(source),
        ]);
    } else {
        crate::wasm::bytecode::documents::nonnull(0, linker, code);
        code.extend([W::LocalGet(0), W::LocalSet(source)]);
    }
    code.extend([W::Block(BlockType::Empty), W::Loop(BlockType::Empty)]);
    if copy {
        code.extend([
            W::LocalGet(source),
            W::Call(call(linker, Iterator, "hasNext", HAS_NEXT)?),
            W::I32Eqz,
            W::BrIf(1),
            W::LocalGet(source),
            W::Call(call(linker, Iterator, "next", NEXT)?),
        ]);
    } else {
        let heap = HeapType::Concrete(storage);
        code.extend([
            W::LocalGet(index),
            W::LocalGet(source),
            W::RefCastNonNull(heap),
            W::ArrayLen,
            W::I32GeU,
            W::BrIf(1),
            W::LocalGet(source),
            W::RefCastNonNull(heap),
            W::LocalGet(index),
            W::ArrayGet(storage),
            W::LocalGet(index),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(index),
        ]);
    }
    code.push(W::LocalSet(element));
    crate::wasm::bytecode::documents::nonnull(element, linker, code);
    code.extend([
        W::LocalGet(map),
        W::LocalGet(element),
        W::LocalGet(element),
        W::Call(put),
    ]);
    if copy {
        code.push(W::Drop);
    } else {
        code.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
        code.push(W::Call(word("duplicate element: ", linker)));
        object_string(element, linker, code)?;
        code.extend([W::Call(linker.concatenate_strings(2)), W::LocalSet(element)]);
        exceptions::throw_new_with_message(
            linker.exception(Builtin::IllegalArgumentException),
            W::LocalGet(element),
            code,
        );
        code.push(W::End);
    }
    code.extend([
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(map),
        W::StructNew(set),
    ]);
    Ok(vec![PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD])
}

fn abstract_hash<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let iter = call(linker, Class::Set, "iterator", ITERATOR)?;
    let has_next = call(linker, Class::Iterator, "hasNext", HAS_NEXT)?;
    let next = call(linker, Class::Iterator, "next", NEXT)?;
    code.extend([
        W::LocalGet(0),
        W::Call(iter),
        W::LocalSet(1),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(1),
        W::Call(has_next),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(2),
        W::LocalGet(1),
        W::Call(next),
        W::LocalSet(3),
    ]);
    super::map::raw_hash(3, linker, code)?;
    code.extend([
        W::I32Add,
        W::LocalSet(2),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(2),
    ]);
    Ok(vec![PAYLOAD, ValType::I32, PAYLOAD])
}

fn abstract_equals<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let set = linker
        .classes
        .load_builtin(Builtin::Collections(Class::Set));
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
    let size = call(linker, Class::Set, "size", "()I")?;
    let contains_all = call(linker, Class::Set, "containsAll", COLLECTION)?;
    code.extend([
        W::LocalGet(0),
        W::Call(size),
        W::LocalTee(3),
        W::LocalGet(1),
        W::Call(size),
        W::I32Ne,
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
        // Collection.size() saturates, so equal reported sizes need not
        // mean equal cardinalities. Check the reverse inclusion only then.
        W::LocalGet(3),
        W::I32Const(i32::MAX),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::LocalGet(0),
        W::Call(contains_all),
        W::Return,
        W::End,
        W::I32Const(1),
        W::Return,
    ]);
    exceptions::close_catch(code);
    code.push(W::LocalSet(2));
    for error in [Builtin::ClassCastException, Builtin::NullPointerException] {
        code.extend([
            W::LocalGet(2),
            W::RefTestNonNull(HeapType::Concrete(linker.exception(error))),
            W::If(BlockType::Empty),
            W::I32Const(0),
            W::Return,
            W::End,
        ]);
    }
    code.extend([W::LocalGet(2), W::Throw(exceptions::TAG)]);
    Ok(vec![PAYLOAD, ValType::I32])
}
