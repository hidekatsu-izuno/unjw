//! Read-only collection views over existing Java objects.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W};

use crate::{
    java::classfile::{PUBLIC, STATIC},
    wasm::bytecode::{
        Body,
        documents::{nonnull, virtual_call},
        exceptions::{self, Builtin},
        link::Linker,
    },
};

use super::{Class, Class::*, HAS_NEXT, ITERATOR, NEXT, empty::GENERATED_ARRAY, list};

const ELEMENT: &str = "(Ljava/lang/Object;)Z";
const BULK: &str = "(Ljava/util/Collection;)Z";
const TYPED_ARRAY: &str = "([Ljava/lang/Object;)[Ljava/lang/Object;";
const GET: &str = "(I)Ljava/lang/Object;";
const TO_STRING: &str = "()Ljava/lang/String;";
const LIST_ITERATOR: &str = "()Ljava/util/ListIterator;";
const LIST_ITERATOR_AT: &str = "(I)Ljava/util/ListIterator;";
const EACH: &str = "(Ljava/util/function/Consumer;)V";
const SUB_LIST: &str = "(II)Ljava/util/List;";
const SPLIT: &str = "()Ljava/util/Spliterator;";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Factory(bool),
    WriteReplace,
    ReadResolve,
    SequencedFactory(Class),
    Reversed(Class, bool),
    Delegate(Builtin, &'static str, &'static str),
    Iterator(Option<bool>),
    SubList(Class),
    Reject,
}

impl Method {
    runtime_methods! {
        class, name, descriptor => Self;
        (Collections, "unmodifiableCollection", "(Ljava/util/Collection;)Ljava/util/Collection;") => Self::Factory(false),
        (Collections, "unmodifiableSequencedCollection", "(Ljava/util/SequencedCollection;)Ljava/util/SequencedCollection;") => Self::SequencedFactory(UnmodifiableSequencedCollection),
        (Collections, "unmodifiableSequencedSet", "(Ljava/util/SequencedSet;)Ljava/util/SequencedSet;") => Self::SequencedFactory(UnmodifiableSequencedSet),
        (UnmodifiableSequencedCollection, "getFirst", NEXT) => Self::Delegate(Builtin::Collections(SequencedCollection), "getFirst", NEXT),
        (UnmodifiableSequencedCollection, "getLast", NEXT) => Self::Delegate(Builtin::Collections(SequencedCollection), "getLast", NEXT),
        (UnmodifiableSequencedCollection, "addFirst" | "addLast", "(Ljava/lang/Object;)V") => Self::Reject,
        (UnmodifiableSequencedCollection, "removeFirst" | "removeLast", NEXT) => Self::Reject,
        (UnmodifiableSequencedCollection | UnmodifiableSequencedSet, "reversed", "()Ljava/util/SequencedCollection;") => Self::Reversed(class, class == UnmodifiableSequencedSet),
        (UnmodifiableSequencedSet, "reversed", "()Ljava/util/SequencedSet;") => Self::Reversed(class, false),
        (UnmodifiableRandomAccessList, "writeReplace", NEXT) => Self::WriteReplace,
        (UnmodifiableList, "readResolve", NEXT) => Self::ReadResolve,
        (Collections, "unmodifiableList", "(Ljava/util/List;)Ljava/util/List;") => Self::Factory(true),
        (UnmodifiableCollection, "size", "()I") => Self::Delegate(Builtin::Collections(Collection), "size", "()I"),
        (UnmodifiableCollection, "isEmpty", "()Z") => Self::Delegate(Builtin::Collections(Collection), "isEmpty", "()Z"),
        (UnmodifiableCollection, "contains", ELEMENT) => Self::Delegate(Builtin::Collections(Collection), "contains", ELEMENT),
        (UnmodifiableCollection, "containsAll", BULK) => Self::Delegate(Builtin::Collections(Collection), "containsAll", BULK),
        (UnmodifiableCollection, "toArray", "()[Ljava/lang/Object;") => Self::Delegate(Builtin::Collections(Collection), "toArray", "()[Ljava/lang/Object;"),
        (UnmodifiableCollection | UnmodifiableSet, "toArray", TYPED_ARRAY) => Self::Delegate(Builtin::Collections(Collection), "toArray", TYPED_ARRAY),
        (UnmodifiableCollection, "toArray", GENERATED_ARRAY) => Self::Delegate(Builtin::Collections(Collection), "toArray", GENERATED_ARRAY),
        (UnmodifiableCollection, "toString", TO_STRING) => Self::Delegate(Builtin::Object, "toString", TO_STRING),
        (UnmodifiableCollection, "forEach", EACH) => Self::Delegate(Builtin::Collections(Iterable), "forEach", EACH),
        (UnmodifiableCollection, "spliterator", SPLIT) => Self::Delegate(Builtin::Collections(Collection), "spliterator", SPLIT),
        (UnmodifiableIterator | UnmodifiableListIterator, "forEachRemaining", EACH) => Self::Delegate(Builtin::Collections(Iterator), "forEachRemaining", EACH),
        (UnmodifiableCollection, "iterator", ITERATOR) => Self::Iterator(None),
        (UnmodifiableCollection, "add" | "remove", ELEMENT) => Self::Reject,
        (UnmodifiableCollection, "addAll" | "removeAll" | "retainAll", BULK) => Self::Reject,
        (UnmodifiableCollection, "removeIf", "(Ljava/util/function/Predicate;)Z") => Self::Reject,
        (UnmodifiableCollection, "clear", "()V") => Self::Reject,
        (UnmodifiableList | UnmodifiableSet | UnmodifiableSequencedSet, "equals", ELEMENT) => Self::Delegate(Builtin::Object, "equals", ELEMENT),
        (UnmodifiableList | UnmodifiableSet | UnmodifiableSequencedSet, "hashCode", "()I") => Self::Delegate(Builtin::Object, "hashCode", "()I"),
        (UnmodifiableSet, "toString", TO_STRING) => Self::Delegate(Builtin::Object, "toString", TO_STRING),
        (UnmodifiableList | UnmodifiableRandomAccessList, "subList", SUB_LIST) => Self::SubList(class),
        (UnmodifiableList, "get", GET) => Self::Delegate(Builtin::Collections(List), "get", GET),
        (UnmodifiableList, "indexOf", "(Ljava/lang/Object;)I") => Self::Delegate(Builtin::Collections(List), "indexOf", "(Ljava/lang/Object;)I"),
        (UnmodifiableList, "lastIndexOf", "(Ljava/lang/Object;)I") => Self::Delegate(Builtin::Collections(List), "lastIndexOf", "(Ljava/lang/Object;)I"),
        (UnmodifiableList, "listIterator", LIST_ITERATOR) => Self::Iterator(Some(false)),
        (UnmodifiableList, "listIterator", LIST_ITERATOR_AT) => Self::Iterator(Some(true)),
        (UnmodifiableList, "set", "(ILjava/lang/Object;)Ljava/lang/Object;") => Self::Reject,
        (UnmodifiableList, "remove", GET) => Self::Reject,
        (UnmodifiableList, "add", "(ILjava/lang/Object;)V") => Self::Reject,
        (UnmodifiableList, "addAll", "(ILjava/util/Collection;)Z") => Self::Reject,
        (UnmodifiableList, "replaceAll", "(Ljava/util/function/UnaryOperator;)V") => Self::Reject,
        (UnmodifiableList, "sort", "(Ljava/util/Comparator;)V") => Self::Reject,
        (UnmodifiableListIterator, "next", NEXT) => Self::Delegate(Builtin::Collections(Iterator), "next", NEXT),
        (UnmodifiableListIterator, "hasNext", HAS_NEXT) => Self::Delegate(Builtin::Collections(Iterator), "hasNext", HAS_NEXT),
        (UnmodifiableListIterator, "hasPrevious", HAS_NEXT) => Self::Delegate(Builtin::Collections(ListIterator), "hasPrevious", HAS_NEXT),
        (UnmodifiableListIterator, "previous", NEXT) => Self::Delegate(Builtin::Collections(ListIterator), "previous", NEXT),
        (UnmodifiableListIterator, "nextIndex", "()I") => Self::Delegate(Builtin::Collections(ListIterator), "nextIndex", "()I"),
        (UnmodifiableListIterator, "previousIndex", "()I") => Self::Delegate(Builtin::Collections(ListIterator), "previousIndex", "()I"),
        (UnmodifiableListIterator, "remove", "()V") => Self::Reject,
        (UnmodifiableListIterator, "set" | "add", "(Ljava/lang/Object;)V") => Self::Reject,
    }

    pub(super) fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(class, name, descriptor)
    }

    pub(super) fn access(self) -> u16 {
        match self {
            Self::WriteReplace | Self::ReadResolve => crate::java::classfile::PRIVATE,
            Self::Factory(_) | Self::SequencedFactory(_) => PUBLIC | STATIC,
            Self::Reversed(_, true) => {
                PUBLIC | crate::java::classfile::BRIDGE | crate::java::classfile::SYNTHETIC
            }
            _ => PUBLIC,
        }
    }

    pub(super) fn since(self) -> u16 {
        if matches!(self, Self::SequencedFactory(_) | Self::Reversed(..)) {
            21
        } else if matches!(self, Self::Delegate(_, _, GENERATED_ARRAY)) {
            11
        } else {
            8
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        match self {
            // The stream uses UnmodifiableList even for RandomAccess backing lists.
            Self::WriteReplace => {
                code.extend(list::get(class, 0, 0));
                code.push(W::StructNew(
                    linker.builtin_instance(Builtin::Collections(UnmodifiableList)),
                ));
            }
            Self::ReadResolve => {
                let marker = linker
                    .classes
                    .load_builtin(Builtin::Collections(RandomAccess));
                code.extend(list::get(class, 0, 0));
                linker.type_test(marker, &mut code);
                code.push(W::If(BlockType::Empty));
                code.extend(list::get(class, 0, 0));
                code.extend([
                    W::StructNew(
                        linker.builtin_instance(Builtin::Collections(UnmodifiableRandomAccessList)),
                    ),
                    W::Return,
                    W::End,
                    W::LocalGet(0),
                ]);
            }
            Self::Factory(list) => factory(list, linker, &mut code)?,
            Self::SequencedFactory(view) => wrap_exact(view, linker, &mut code)?,
            Self::Reversed(view, _) => {
                let (owner, descriptor) = if view == UnmodifiableSequencedSet {
                    (SequencedSet, "()Ljava/util/SequencedSet;")
                } else {
                    (SequencedCollection, "()Ljava/util/SequencedCollection;")
                };
                code.extend(list::get(class, 0, 0));
                code.extend([
                    W::Call(virtual_call(
                        Builtin::Collections(owner),
                        "reversed",
                        descriptor,
                        linker,
                    )?),
                    W::StructNew(linker.builtin_instance(Builtin::Collections(view))),
                ]);
            }
            Self::SubList(view) => {
                // Preserve the backing view's range checks and fail-fast
                // behavior, and retain RandomAccess on nested views.
                code.extend(list::get(class, 0, 0));
                code.extend([
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::Call(virtual_call(Builtin::Collections(List), "subList", SUB_LIST, linker)?),
                    W::StructNew(linker.builtin_instance(Builtin::Collections(view))),
                ]);
            }
            Self::Delegate(owner, name, descriptor) => {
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
                code.extend(list::get(class, 0, 0));
                let count = linker.signature(descriptor)?.params.len() as u32;
                code.extend((1..=count).map(W::LocalGet));
                code.push(W::Call(virtual_call(owner, name, descriptor, linker)?));
            }
            Self::Iterator(index) => {
                code.extend(list::get(class, 0, 0));
                let (owner, name, sig, iterator) = match index {
                    Some(indexed) => {
                        if indexed {
                            code.push(W::LocalGet(1));
                        }
                        (
                            List,
                            "listIterator",
                            if indexed {
                                LIST_ITERATOR_AT
                            } else {
                                LIST_ITERATOR
                            },
                            UnmodifiableListIterator,
                        )
                    }
                    None => (Collection, "iterator", ITERATOR, UnmodifiableIterator),
                };
                code.push(W::Call(virtual_call(
                    Builtin::Collections(owner),
                    name,
                    sig,
                    linker,
                )?));
                if iterator == UnmodifiableIterator {
                    code.push(W::I32Const(0));
                }
                code.push(W::StructNew(
                    linker.builtin_instance(Builtin::Collections(iterator)),
                ));
            }
            Self::Reject => code.extend(exceptions::throw_new(
                linker.exception(Builtin::UnsupportedOperationException),
            )),
        }
        code.push(W::End);
        Ok(Body::new([], code))
    }
}

fn factory<R: Read + Seek>(
    list: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    nonnull(0, linker, code);
    let kind = if list {
        UnmodifiableList
    } else {
        UnmodifiableCollection
    };
    let class = linker.builtin_instance(Builtin::Collections(kind));
    if linker.classes.target_release() >= 17 {
        let get_class = virtual_call(Builtin::Object, "getClass", "()Ljava/lang/Class;", linker)?;
        let random = list.then(|| {
            linker
                .classes
                .load_builtin(Builtin::Collections(UnmodifiableRandomAccessList))
        });
        for candidate in std::iter::once(class).chain(random) {
            let mirror = linker.class_mirror(candidate).1;
            code.extend([
                W::LocalGet(0),
                W::Call(get_class),
                W::Call(mirror),
                W::RefEq,
                W::If(BlockType::Empty),
                W::LocalGet(0),
                W::Return,
                W::End,
            ]);
        }
    }
    if list {
        let marker = linker
            .classes
            .load_builtin(Builtin::Collections(RandomAccess));
        let view = linker.builtin_instance(Builtin::Collections(UnmodifiableRandomAccessList));
        code.push(W::LocalGet(0));
        linker.type_test(marker, code);
        code.extend([
            W::If(BlockType::Empty),
            W::LocalGet(0),
            W::StructNew(view),
            W::Return,
            W::End,
        ]);
    }
    code.extend([W::LocalGet(0), W::StructNew(class)]);
    Ok(())
}

pub(super) fn wrap_exact<R: Read + Seek>(
    wrapper: Class,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    nonnull(0, linker, code);
    let class = linker.builtin_instance(Builtin::Collections(wrapper));
    if linker.classes.target_release() >= 17 {
        let get_class = virtual_call(Builtin::Object, "getClass", "()Ljava/lang/Class;", linker)?;
        let mirror = linker.class_mirror(class).1;
        code.extend([
            W::LocalGet(0),
            W::Call(get_class),
            W::Call(mirror),
            W::RefEq,
            W::If(BlockType::Empty),
            W::LocalGet(0),
            W::Return,
            W::End,
        ]);
    }
    code.extend([W::LocalGet(0), W::StructNew(class)]);
    Ok(())
}
