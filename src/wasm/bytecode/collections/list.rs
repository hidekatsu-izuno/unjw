//! Reference-valued List operations over WasmGC arrays.

mod abstract_iterator;
pub(super) mod abstract_methods;
pub(super) mod abstract_sublist;
mod bulk;
pub(super) mod checked;
mod copies;
mod defaults;
mod iterator;
pub use iterator::compile_array_list_step;
pub(super) mod linked;
pub(super) mod reverse;
mod spliterator;
mod sublist;
pub(in crate::wasm::bytecode) mod vector;

use abstract_methods::REMOVE_RANGE;
pub(super) use spliterator::{FIELDS as SPLITERATOR_FIELDS, VECTOR_SPLIT_FIELDS};
use sublist::SUB_LIST;

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::java::classfile::{ABSTRACT, MethodRef, PROTECTED, PUBLIC};

use super::{
    super::{
        Body, Signature, Value, concat,
        exceptions::{self, Builtin, PAYLOAD, TAG},
        link::{Linker, NULL_REF},
    },
    CONSUMER, Class,
    Class::*,
    empty::{GENERATED_ARRAY, REMOVE_IF, REPLACE_ALL, SORT, TYPED_ARRAY},
};

pub(crate) const MOD_COUNT: u32 = 0;
pub(in crate::wasm::bytecode) const ELEMENTS: u32 = 1;
pub(in crate::wasm::bytecode) const SIZE: u32 = 2;

const GET: &str = "(I)Ljava/lang/Object;";
const ELEMENT: &str = "()Ljava/lang/Object;";
const SET: &str = "(ILjava/lang/Object;)Ljava/lang/Object;";
const ADD: &str = "(Ljava/lang/Object;)Z";
const ADD_AT: &str = "(ILjava/lang/Object;)V";
const QUERY: &str = "(Ljava/lang/Object;)I";
const TO_ARRAY: &str = "()[Ljava/lang/Object;";
const ADD_ALL: &str = "(Ljava/util/Collection;)Z";
const ADD_ALL_AT: &str = "(ILjava/util/Collection;)Z";
const CONSTRUCTOR_COLLECTION: &str = "(Ljava/util/Collection;)V";
const ITERATOR: &str = "()Ljava/util/Iterator;";
const LIST_ITERATOR: &str = "()Ljava/util/ListIterator;";
const LIST_ITERATOR_AT: &str = "(I)Ljava/util/ListIterator;";
const EACH: &str = "(Ljava/util/function/Consumer;)V";
const ELEMENT_VOID: &str = "(Ljava/lang/Object;)V";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Abstract,
    Abstract21,
    ToArrayWithGenerator,
    RemoveIf,
    ReplaceAll,
    Sort,
    ArrayListRemoveIf,
    ArrayListMembership(bool),
    BaseConstructor,
    BaseAdd,
    BaseAddAllAt,
    BaseClear,
    BaseRemoveRange,
    ArrayRemoveRange,
    ArrayCompare(bool),
    BaseIndex(bool),
    BaseIterator,
    BaseListIterator(bool),
    AbstractMethod(abstract_methods::Method),
    Unsupported,
    DefaultEmpty,
    Constructor,
    WithCapacity,
    FromCollection,
    Clone,
    Size,
    Empty,
    Get,
    Set,
    Add(bool),
    AddAll(bool),
    RemoveAt,
    Remove,
    Contains,
    Index(bool),
    Clear,
    ToArray,
    TypedArray,
    Capacity,
    Trim,
    Iterator,
    ListIterator(bool),
    ForEach,
    ArrayListBulk(bulk::Operation),
    Iter(iterator::Operation),
    AbstractIter(abstract_iterator::Operation),
    End(bool, End),
    Vector(vector::Method),
    Linked(linked::Method),
    Reverse(reverse::Method),
    Spliterator(spliterator::Method),
    SubList(sublist::Method),
    AbstractSubList(abstract_sublist::Method),
    Copies(copies::Method),
    Checked(checked::Method),
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum End {
    Read,
    Add,
    Remove,
}

impl Method {
    runtime_methods! {
        class, name, descriptor => Self;
        (Iterable, "iterator", ITERATOR) => Self::Abstract,
        (Iterable | ConcurrentLinkedQueue | ConcurrentKeySet, "forEach", EACH) => Self::ForEach,
        (Collection | List | Set | Deque | AbstractCollection, "iterator", ITERATOR) => Self::Abstract,
        (Collection | List | Set | Deque | AbstractCollection, "size", "()I") => Self::Abstract,
        (Collection | List | Set, "isEmpty", "()Z") => Self::Abstract,
        (Collection | List | Set, "contains" | "add" | "remove", ADD) => Self::Abstract,
        (Collection | List | Set | Deque, "addAll", ADD_ALL) => Self::Abstract,
        (Collection | List | Set, "removeAll" | "retainAll", ADD_ALL) => Self::Abstract,
        (Collection | List | Set, "containsAll", ADD_ALL) => Self::Abstract,
        (Collection | List | Set, "clear", "()V") => Self::Abstract,
        (Collection | List | Set, "toArray", TO_ARRAY | TYPED_ARRAY) => Self::Abstract,
        (Collection, "toArray", GENERATED_ARRAY) => Self::ToArrayWithGenerator,
        (Collection | ConcurrentLinkedQueue, "removeIf", REMOVE_IF) => Self::RemoveIf,
        (Collection | Set | List, "equals", ADD) => Self::Abstract,
        (Collection | Set | List, "hashCode", "()I") => Self::Abstract,
        (List, "get" | "remove", GET) => Self::Abstract,
        (List, "set", SET) => Self::Abstract,
        (List, "add", ADD_AT) => Self::Abstract,
        (List, "indexOf" | "lastIndexOf", QUERY) => Self::Abstract,
        (List, "listIterator", LIST_ITERATOR | LIST_ITERATOR_AT) => Self::Abstract,
        (List, "subList", SUB_LIST) => Self::Abstract,
        (List, "addAll", ADD_ALL_AT) => Self::Abstract,
        (List, "replaceAll", REPLACE_ALL) => Self::ReplaceAll,
        (List, "sort", SORT) => Self::Sort,
        (Deque, "contains" | "remove", ADD) => Self::Abstract,
        (ListIterator, "hasNext", "()Z") => Self::Abstract,
        (ListIterator, "next", ELEMENT) => Self::Abstract,
        (ListIterator, "hasPrevious", "()Z") => Self::Abstract,
        (ListIterator, "previous", ELEMENT) => Self::Abstract,
        (ListIterator, "nextIndex" | "previousIndex", "()I") => Self::Abstract,
        (ListIterator, "add" | "set", ELEMENT_VOID) => Self::Abstract,
        (ListIterator, "remove", "()V") => Self::Abstract,
        (AbstractCollection | AbstractList | AbstractSet, "<init>", "()V") => Self::BaseConstructor,
        (AbstractCollection, "isEmpty", "()Z") => Self::DefaultEmpty,
        (AbstractCollection, "add", ADD) => Self::Unsupported,
        (AbstractCollection, "contains", ADD) => Self::AbstractMethod(abstract_methods::Method::Contains(false)),
        (AbstractCollection, "remove", ADD) => Self::AbstractMethod(abstract_methods::Method::Contains(true)),
        (AbstractCollection, "containsAll", ADD_ALL) => Self::AbstractMethod(abstract_methods::Method::Bulk(abstract_methods::Bulk::Contains)),
        (AbstractCollection, "addAll", ADD_ALL) => Self::AbstractMethod(abstract_methods::Method::Bulk(abstract_methods::Bulk::Add)),
        (AbstractCollection | ConcurrentLinkedQueue, "removeAll", ADD_ALL) => Self::AbstractMethod(abstract_methods::Method::Bulk(abstract_methods::Bulk::Remove)),
        (AbstractCollection | ConcurrentLinkedQueue, "retainAll", ADD_ALL) => Self::AbstractMethod(abstract_methods::Method::Bulk(abstract_methods::Bulk::Retain)),
        (AbstractCollection, "clear", "()V") => Self::AbstractMethod(abstract_methods::Method::Clear),
        (AbstractCollection | ConcurrentLinkedQueue | ConcurrentCollectionView, "toString", "()Ljava/lang/String;") => Self::AbstractMethod(abstract_methods::Method::Text),
        (AbstractCollection | ConcurrentLinkedQueue, "toArray", TO_ARRAY | TYPED_ARRAY) => Self::AbstractMethod(abstract_methods::Method::ToArray(descriptor == TYPED_ARRAY)),
        (AbstractList, "add", ADD) => Self::BaseAdd,
        (AbstractList, "addAll", ADD_ALL_AT) => Self::BaseAddAllAt,
        (AbstractList, "clear", "()V") => Self::BaseClear,
        (AbstractList, "removeRange", REMOVE_RANGE) => Self::BaseRemoveRange,
        (AbstractList, "indexOf" | "lastIndexOf", QUERY) => Self::BaseIndex(name == "lastIndexOf"),
        (AbstractList, "add", ADD_AT) => Self::Unsupported,
        (AbstractList, "remove", GET) => Self::Unsupported,
        (AbstractList, "set", SET) => Self::Unsupported,
        (AbstractList, "iterator", ITERATOR) => Self::BaseIterator,
        (AbstractList, "listIterator", LIST_ITERATOR) => Self::BaseListIterator(false),
        (AbstractList, "listIterator", LIST_ITERATOR_AT) => Self::BaseListIterator(true),
        (AbstractList, "equals", ADD) => Self::AbstractMethod(abstract_methods::Method::Equals),
        (AbstractList, "hashCode", "()I") => Self::AbstractMethod(abstract_methods::Method::Hash),
        (SequencedCollection, "getFirst" | "getLast" | "removeFirst" | "removeLast", ELEMENT) => Self::Abstract21,
        (SequencedCollection, "addFirst" | "addLast", ELEMENT_VOID) => Self::Abstract21,
        (List | ArrayList | CopyOnWriteArrayList, "getFirst", ELEMENT) => Self::End(false, End::Read),
        (List | ArrayList | CopyOnWriteArrayList, "getLast", ELEMENT) => Self::End(true, End::Read),
        (List | ArrayList | CopyOnWriteArrayList, "removeFirst", ELEMENT) => Self::End(false, End::Remove),
        (List | ArrayList | CopyOnWriteArrayList, "removeLast", ELEMENT) => Self::End(true, End::Remove),
        (List | ArrayList | CopyOnWriteArrayList, "addFirst", ELEMENT_VOID) => Self::End(false, End::Add),
        (List | ArrayList | CopyOnWriteArrayList, "addLast", ELEMENT_VOID) => Self::End(true, End::Add),
        (ArrayList, "<init>", "()V") => Self::Constructor,
        (ArrayList, "<init>", "(I)V") => Self::WithCapacity,
        (ArrayList, "<init>", CONSTRUCTOR_COLLECTION) => Self::FromCollection,
        (ArrayList, "clone", ELEMENT) => Self::Clone,
        (ArrayList, "size", "()I") => Self::Size,
        (ArrayList, "isEmpty", "()Z") => Self::Empty,
        (ArrayList, "get", GET) => Self::Get,
        (ArrayList, "set", SET) => Self::Set,
        (ArrayList, "add", ADD) => Self::Add(false),
        (ArrayList, "add", ADD_AT) => Self::Add(true),
        (ArrayList, "addAll", ADD_ALL) => Self::AddAll(false),
        (ArrayList, "addAll", ADD_ALL_AT) => Self::AddAll(true),
        (ArrayList, "remove", GET) => Self::RemoveAt,
        (ArrayList, "remove", ADD) => Self::Remove,
        (ArrayList, "contains", ADD) => Self::Contains,
        (ArrayList, "indexOf", QUERY) => Self::Index(false),
        (ArrayList, "lastIndexOf", QUERY) => Self::Index(true),
        (ArrayList, "removeRange", REMOVE_RANGE) => Self::ArrayRemoveRange,
        (ArrayList, "equals", ADD) => Self::ArrayCompare(true),
        (ArrayList, "hashCode", "()I") => Self::ArrayCompare(false),
        (ArrayList, "clear", "()V") => Self::Clear,
        (ArrayList, "forEach", EACH) => Self::ArrayListBulk(bulk::Operation::ForEach),
        (ArrayList, "replaceAll", REPLACE_ALL) => Self::ArrayListBulk(bulk::Operation::ReplaceAll),
        (ArrayList, "sort", SORT) => Self::ArrayListBulk(bulk::Operation::Sort),
        (ArrayList, "removeIf", REMOVE_IF) => Self::ArrayListRemoveIf,
        (ArrayList, "removeAll", ADD_ALL) => Self::ArrayListMembership(false),
        (ArrayList, "retainAll", ADD_ALL) => Self::ArrayListMembership(true),
        (ArrayList, "toArray", TO_ARRAY) => Self::ToArray,
        (ArrayList, "toArray", TYPED_ARRAY) => Self::TypedArray,
        (ArrayList, "ensureCapacity", "(I)V") => Self::Capacity,
        (ArrayList, "trimToSize", "()V") => Self::Trim,
        (ArrayList, "iterator", ITERATOR) => Self::Iterator,
        (ArrayList, "listIterator", LIST_ITERATOR) => Self::ListIterator(false),
        (ArrayList, "listIterator", LIST_ITERATOR_AT) => Self::ListIterator(true),
        (ArrayListIterator, "hasNext", "()Z") => Self::Iter(iterator::Operation::HasNext),
        (ArrayListIterator, "next", ELEMENT) => Self::Iter(iterator::Operation::Next),
        (ArrayListIterator, "remove", "()V") => Self::Iter(iterator::Operation::Remove),
        (ArrayListIterator, "forEachRemaining", EACH) => Self::Iter(iterator::Operation::ForEach),
        (ArrayListListIterator, "hasPrevious", "()Z") => Self::Iter(iterator::Operation::HasPrevious),
        (ArrayListListIterator, "previous", ELEMENT) => Self::Iter(iterator::Operation::Previous),
        (ArrayListListIterator, "nextIndex", "()I") => Self::Iter(iterator::Operation::NextIndex),
        (ArrayListListIterator, "previousIndex", "()I") => Self::Iter(iterator::Operation::PreviousIndex),
        (ArrayListListIterator, "set", ELEMENT_VOID) => Self::Iter(iterator::Operation::Set),
        (ArrayListListIterator, "add", ELEMENT_VOID) => Self::Iter(iterator::Operation::Add),
        (AbstractListIterator, "hasNext", "()Z") => Self::AbstractIter(abstract_iterator::Operation::HasNext),
        (AbstractListIterator, "next", ELEMENT) => Self::AbstractIter(abstract_iterator::Operation::Read(false)),
        (AbstractListIterator, "remove", "()V") => Self::AbstractIter(abstract_iterator::Operation::Remove),
        (AbstractListListIterator, "hasPrevious", "()Z") => Self::AbstractIter(abstract_iterator::Operation::HasPrevious),
        (AbstractListListIterator, "previous", ELEMENT) => Self::AbstractIter(abstract_iterator::Operation::Read(true)),
        (AbstractListListIterator, "nextIndex", "()I") => Self::AbstractIter(abstract_iterator::Operation::Index(false)),
        (AbstractListListIterator, "previousIndex", "()I") => Self::AbstractIter(abstract_iterator::Operation::Index(true)),
        (AbstractListListIterator, "set", ELEMENT_VOID) => Self::AbstractIter(abstract_iterator::Operation::Set),
        (AbstractListListIterator, "add", ELEMENT_VOID) => Self::AbstractIter(abstract_iterator::Operation::Add),
    }

    pub fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(class, name, descriptor)
            .or_else(|| vector::Method::find(class, name, descriptor).map(Self::Vector))
            .or_else(|| linked::Method::find(class, name, descriptor).map(Self::Linked))
            .or_else(|| reverse::Method::find(class, name, descriptor).map(Self::Reverse))
            .or_else(|| {
                spliterator::Method::operation(class, name, descriptor).map(Self::Spliterator)
            })
            .or_else(|| sublist::Method::operation(class, name, descriptor).map(Self::SubList))
            .or_else(|| {
                abstract_sublist::Method::find(class, name, descriptor).map(Self::AbstractSubList)
            })
            .or_else(|| copies::Method::operation(class, name, descriptor).map(Self::Copies))
            .or_else(|| checked::Method::find(class, name, descriptor).map(Self::Checked))
    }

    pub fn signatures(
        class: Class,
    ) -> impl std::iter::Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(class)
            .chain(vector::Method::operation_signatures(class))
            .chain(linked::Method::signatures(class))
            .chain(reverse::Method::signatures(class))
            .chain(spliterator::Method::operation_signatures(class))
            .chain(sublist::Method::operation_signatures(class))
            .chain(abstract_sublist::Method::signatures(class))
            .chain(copies::Method::operation_signatures(class))
            .chain(checked::Method::signatures(class))
    }

    pub fn access(self, release: u16) -> u16 {
        match self {
            Self::Abstract | Self::Abstract21 => PUBLIC | ABSTRACT,
            Self::BaseConstructor | Self::BaseRemoveRange | Self::ArrayRemoveRange => PROTECTED,
            Self::Vector(method) => method.access(release),
            Self::Linked(method) => method.access(),
            Self::Reverse(method) => method.access(),
            Self::AbstractSubList(method) => method.access(),
            Self::Copies(copies::Method::Factory) => PUBLIC | crate::java::classfile::STATIC,
            Self::Checked(method) => method.access(),
            Self::Spliterator(method) => method.access(),
            _ => PUBLIC,
        }
    }

    pub fn since(self) -> u16 {
        match self {
            Self::Abstract21 | Self::End(..) | Self::Reverse(_) => 21,
            Self::ToArrayWithGenerator | Self::ArrayCompare(_) => 11,
            Self::Vector(method) => method.since(),
            Self::Linked(method) => method.since(),
            Self::SubList(method) => method.since(),
            Self::Checked(method) => method.since(),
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
            Self::Abstract | Self::Abstract21 => {
                code.push(W::Unreachable);
                Vec::new()
            }
            Self::BaseConstructor | Self::Constructor => Vec::new(),
            Self::AbstractMethod(method) => return method.emit(class, linker, code),
            Self::Linked(method) => return method.emit(class, linker, code),
            Self::Reverse(method) => return method.emit(class, linker, code),
            Self::Copies(method) => return method.emit(class, linker, code),
            Self::Checked(method) => return method.emit(class, linker, code),
            Self::Spliterator(method) => return method.emit(class, linker, code),
            Self::BaseAdd => {
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(0),
                    W::Call(call(linker, List, "size", "()I")?),
                    W::LocalGet(1),
                    W::Call(call(linker, List, "add", ADD_AT)?),
                    W::I32Const(1),
                ]);
                Vec::new()
            }
            Self::BaseAddAllAt => return abstract_methods::add_all_at(linker, code),
            Self::BaseClear => return abstract_methods::clear(class, linker, code),
            Self::ArrayCompare(equals) => return bulk::compare(class, equals, linker, code),
            Self::ArrayRemoveRange => return bulk::remove_range(class, false, linker, code),
            Self::BaseRemoveRange => return abstract_methods::remove_range(linker, code),
            Self::BaseIndex(reverse) => return abstract_methods::index(reverse, linker, code),
            Self::BaseIterator | Self::BaseListIterator(true) => {
                return abstract_iterator::create(
                    class,
                    matches!(self, Self::BaseListIterator(true)),
                    linker,
                    code,
                );
            }
            Self::BaseListIterator(false) => {
                code.extend([
                    W::LocalGet(0),
                    W::I32Const(0),
                    W::Call(call(linker, List, "listIterator", LIST_ITERATOR_AT)?),
                ]);
                Vec::new()
            }
            Self::Unsupported => {
                code.extend(exceptions::throw_new(
                    linker.exception(Builtin::UnsupportedOperationException),
                ));
                Vec::new()
            }
            Self::DefaultEmpty => {
                code.extend([
                    W::LocalGet(0),
                    W::Call(call(linker, Collection, "size", "()I")?),
                    W::I32Eqz,
                ]);
                Vec::new()
            }
            Self::ForEach => return for_each(linker, code, true),
            Self::ToArrayWithGenerator => return defaults::generated_array(linker, code),
            Self::RemoveIf => return defaults::remove_if(linker, code),
            Self::ReplaceAll => return defaults::replace_all(linker, code),
            Self::Sort => return defaults::sort(linker, code),
            Self::ArrayListBulk(operation) => return operation.emit_root(class, linker, code),
            Self::ArrayListRemoveIf => {
                return bulk::emit_removal_root(class, Helper::RemoveIfRange, linker, code);
            }
            Self::ArrayListMembership(retain) => {
                return bulk::emit_removal_root(
                    class,
                    Helper::MembershipRange(retain),
                    linker,
                    code,
                );
            }
            Self::End(last, operation) => return end(last, operation, linker, code),
            Self::Iter(operation) => return operation.emit(class, ArrayList, linker, code),
            Self::AbstractIter(operation) => return operation.emit(class, false, linker, code),
            Self::Vector(method) => return method.emit(class, linker, code),
            Self::SubList(method) => return method.emit(class, linker, code),
            Self::AbstractSubList(method) => return method.emit(class, linker, code),
            _ => return self.array_list(class, linker, code),
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }

    fn array_list<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let array = arrays(linker)?;
        let layout = Layout { class, array };
        let locals = match self {
            Self::WithCapacity => {
                code.extend([
                    W::LocalGet(1),
                    W::I32Const(0),
                    W::I32LtS,
                    W::If(BlockType::Empty),
                ]);
                code.push(W::Call(concat::word("Illegal Capacity: ", linker)));
                decimal(1, linker, &mut code)?;
                code.push(W::Call(linker.concatenate_strings(2)));
                throw_message(Builtin::IllegalArgumentException, 2, linker, &mut code);
                code.extend([
                    W::End,
                    W::LocalGet(0),
                    cast(class),
                    W::LocalGet(1),
                    W::ArrayNewDefault(array),
                    set(class, ELEMENTS),
                ]);
                vec![PAYLOAD]
            }
            Self::FromCollection => {
                code.extend([
                    W::LocalGet(1),
                    W::Call(call(linker, Collection, "toArray", TO_ARRAY)?),
                    W::LocalSet(1),
                ]);
                code.extend([W::LocalGet(1), cast(array), W::ArrayLen, W::LocalSet(2)]);
                copy_array(array, array, 1, 2, 3, &mut code);
                code.extend([
                    W::LocalGet(0),
                    cast(class),
                    W::LocalGet(3),
                    set(class, ELEMENTS),
                ]);
                code.extend([
                    W::LocalGet(0),
                    cast(class),
                    W::LocalGet(2),
                    set(class, SIZE),
                ]);
                vec![ValType::I32, PAYLOAD]
            }
            Self::Size | Self::Empty => {
                code.extend(get(class, SIZE, 0));
                if matches!(self, Self::Empty) {
                    code.push(W::I32Eqz);
                }
                Vec::new()
            }
            Self::Get | Self::Set | Self::RemoveAt => {
                layout.check(1, false, linker, &mut code);
                match self {
                    Self::Get => layout.element(0, 1, &mut code),
                    Self::Set => {
                        layout.element(0, 1, &mut code);
                        layout.storage(0, &mut code);
                        code.extend([W::LocalGet(1), W::LocalGet(2), W::ArraySet(array)]);
                    }
                    Self::RemoveAt => code.extend([
                        W::LocalGet(0),
                        W::LocalGet(1),
                        W::Call(linker.list_helper(Helper::Remove)),
                    ]),
                    _ => unreachable!(),
                }
                Vec::new()
            }
            Self::Add(indexed) => {
                let element = if indexed { 2 } else { 1 };
                let position = element + 1;
                if indexed {
                    layout.check(1, true, linker, &mut code);
                    code.push(W::LocalGet(1));
                } else {
                    code.extend(get(class, SIZE, 0));
                }
                code.extend([
                    W::LocalSet(position),
                    W::LocalGet(0),
                    W::LocalGet(position),
                    W::I32Const(1),
                    W::Call(linker.list_helper(Helper::Shift)),
                    cast(array),
                    W::LocalGet(position),
                    W::LocalGet(element),
                    W::ArraySet(array),
                ]);
                if !indexed {
                    code.push(W::I32Const(1));
                }
                vec![ValType::I32]
            }
            Self::AddAll(indexed) => {
                let collection = if indexed { 2 } else { 1 };
                let position = collection + 1;
                let count = position + 1;
                if indexed {
                    layout.check(1, true, linker, &mut code);
                }
                code.extend([
                    W::LocalGet(collection),
                    W::Call(call(linker, Collection, "toArray", TO_ARRAY)?),
                    W::LocalSet(collection),
                ]);
                if indexed {
                    code.push(W::LocalGet(1));
                } else {
                    code.extend(get(class, SIZE, 0));
                }
                code.extend([
                    W::LocalSet(position),
                    W::LocalGet(collection),
                    cast(array),
                    W::ArrayLen,
                    W::LocalSet(count),
                ]);
                if linker.classes.target_release() > 8 {
                    code.extend([W::LocalGet(count), W::I32Eqz, W::If(BlockType::Empty)]);
                    increment(class, MOD_COUNT, 0, &mut code);
                    code.extend([W::I32Const(0), W::Return, W::End]);
                }
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(position),
                    W::LocalGet(count),
                    W::Call(linker.list_helper(Helper::Shift)),
                    cast(array),
                    W::LocalGet(position),
                    W::LocalGet(collection),
                    cast(array),
                    W::I32Const(0),
                    W::LocalGet(count),
                    array_copy(array),
                    W::LocalGet(count),
                    W::I32Eqz,
                    W::I32Eqz,
                ]);
                vec![ValType::I32; 2]
            }
            Self::Index(reverse) => {
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(linker.list_helper(Helper::Search(reverse))),
                ]);
                Vec::new()
            }
            Self::Contains => {
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(call(linker, ArrayList, "indexOf", QUERY)?),
                    W::I32Const(0),
                    W::I32GeS,
                ]);
                Vec::new()
            }
            Self::Remove => {
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(linker.list_helper(Helper::Search(false))),
                    W::LocalTee(2),
                    W::I32Const(0),
                    W::I32GeS,
                    W::If(BlockType::Result(ValType::I32)),
                    W::LocalGet(0),
                    W::LocalGet(2),
                    W::Call(linker.list_helper(Helper::Remove)),
                    W::Drop,
                    W::I32Const(1),
                    W::Else,
                    W::I32Const(0),
                    W::End,
                ]);
                vec![ValType::I32]
            }
            Self::Clear => {
                increment(class, MOD_COUNT, 0, &mut code);
                code.extend(get(class, SIZE, 0));
                code.extend([W::LocalTee(1), W::If(BlockType::Empty)]);
                layout.storage(0, &mut code);
                code.extend([
                    W::I32Const(0),
                    W::RefNull(NULL_REF),
                    W::LocalGet(1),
                    W::ArrayFill(array),
                    W::End,
                ]);
                code.extend([
                    W::LocalGet(0),
                    cast(class),
                    W::I32Const(0),
                    set(class, SIZE),
                ]);
                vec![ValType::I32]
            }
            Self::ToArray | Self::Clone => {
                let object_array = linker.classes.load("[Ljava/lang/Object;")?;
                code.extend(get(class, ELEMENTS, 0));
                code.push(W::LocalSet(1));
                code.extend(get(class, SIZE, 0));
                code.push(W::LocalSet(2));
                copy_array(array, object_array, 1, 2, 3, &mut code);
                if matches!(self, Self::Clone) {
                    // Only the active slots belong to the copy. Reuse the source
                    // array local for the new list after copying its elements.
                    code.extend([
                        W::LocalGet(0),
                        W::Call(linker.object_clone()),
                        W::LocalTee(1),
                        cast(class),
                        W::LocalGet(3),
                        set(class, ELEMENTS),
                        W::LocalGet(1),
                        cast(class),
                        W::I32Const(0),
                        set(class, MOD_COUNT),
                        W::LocalGet(1),
                    ]);
                } else {
                    code.push(W::LocalGet(3));
                }
                vec![PAYLOAD, ValType::I32, PAYLOAD]
            }
            Self::TypedArray => typed_array(class, array, linker, &mut code)?,
            Self::Capacity => {
                code.extend(get(class, ELEMENTS, 0));
                code.push(W::LocalSet(2));
                if linker.classes.target_release() <= 8 {
                    code.extend([
                        W::LocalGet(2),
                        W::RefIsNull,
                        W::If(BlockType::Result(ValType::I32)),
                        W::I32Const(10),
                        W::Else,
                        W::I32Const(0),
                        W::End,
                    ]);
                } else {
                    capacity(array, 2, 10, &mut code);
                }
                code.extend([W::LocalGet(1), W::I32LtS, W::If(BlockType::Empty)]);
                increment(class, MOD_COUNT, 0, &mut code);
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(linker.list_helper(Helper::Grow)),
                    W::Drop,
                    W::End,
                ]);
                vec![PAYLOAD]
            }
            Self::Trim => {
                increment(class, MOD_COUNT, 0, &mut code);
                code.extend(get(class, ELEMENTS, 0));
                code.push(W::LocalSet(1));
                code.extend(get(class, SIZE, 0));
                code.push(W::LocalTee(2));
                capacity(array, 1, 0, &mut code);
                code.extend([W::I32LtU, W::If(BlockType::Empty)]);
                copy_array(array, array, 1, 2, 3, &mut code);
                code.extend([
                    W::LocalGet(0),
                    cast(class),
                    W::LocalGet(3),
                    set(class, ELEMENTS),
                    W::End,
                ]);
                vec![PAYLOAD, ValType::I32, PAYLOAD]
            }
            Self::Iterator | Self::ListIterator(_) => {
                let list_iterator = matches!(self, Self::ListIterator(_));
                let indexed = matches!(self, Self::ListIterator(true));
                let kind = if list_iterator {
                    ArrayListListIterator
                } else {
                    ArrayListIterator
                };
                let iterator = linker.builtin_instance(Builtin::Collections(kind));
                if indexed {
                    layout.check(1, true, linker, &mut code);
                }
                code.extend([
                    W::LocalGet(0),
                    if indexed {
                        W::LocalGet(1)
                    } else {
                        W::I32Const(0)
                    },
                    W::I32Const(-1),
                ]);
                code.extend(get(class, MOD_COUNT, 0));
                code.push(W::StructNew(iterator));
                Vec::new()
            }
            _ => unreachable!("non-ArrayList operation"),
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

#[derive(Clone, Copy, Eq, PartialEq, Hash)]
pub(in crate::wasm::bytecode) enum Helper {
    Bounds(bool),
    Grow,
    Shift,
    Remove,
    Search(bool),
    VectorRange(bulk::Operation),
    VectorFilter(Option<bool>),
    VectorCloseGap,
    Range(bulk::Operation),
    RemoveIfRange,
    MembershipRange(bool),
    CloseGap,
    ReverseArray,
    GrowVector,
    RemoveVector(bool),
    Linked(linked::Operation),
}

impl Helper {
    pub fn emit<R: Read + Seek>(self, linker: &mut Linker<R>) -> Result<(Signature, Body)> {
        if let Self::Linked(operation) = self {
            return operation.emit(linker);
        }
        if self == Self::ReverseArray {
            return reverse::array::reverse(linker);
        }
        let backing = match self {
            Self::GrowVector
            | Self::RemoveVector(_)
            | Self::VectorRange(_)
            | Self::VectorFilter(_)
            | Self::VectorCloseGap => Vector,
            _ => ArrayList,
        };
        let class = linker.classes.load_builtin(Builtin::Collections(backing));
        let array = arrays(linker)?;
        let list = Value::Ref(class);
        let reference = Value::Ref(0);
        let layout = Layout { class, array };
        let mut code = Vec::new();
        let (params, result, locals) = match self {
            Self::Bounds(insertion) => {
                bounds(insertion, linker, &mut code)?;
                (vec![Value::Int, Value::Int], None, vec![PAYLOAD])
            }
            Self::Grow => {
                grow(layout, linker, &mut code);
                (
                    vec![list, Value::Int],
                    Some(Value::Ref(array)),
                    vec![PAYLOAD, ValType::I32, PAYLOAD],
                )
            }
            Self::Shift => {
                shift(layout, linker, &mut code);
                (
                    vec![list, Value::Int, Value::Int],
                    Some(Value::Ref(array)),
                    vec![ValType::I32, PAYLOAD],
                )
            }
            Self::Remove | Self::RemoveVector(_) => {
                remove(
                    layout,
                    !matches!(self, Self::RemoveVector(false)),
                    &mut code,
                );
                (
                    vec![list, Value::Int],
                    Some(reference),
                    vec![PAYLOAD, PAYLOAD, ValType::I32],
                )
            }
            Self::Search(reverse) => {
                search(layout, reverse, linker, &mut code)?;
                (
                    vec![list, reference],
                    Some(Value::Int),
                    vec![PAYLOAD, ValType::I32, ValType::I32],
                )
            }
            Self::Range(operation) | Self::VectorRange(operation) => {
                let locals = operation.emit_range(layout, linker, &mut code)?;
                (vec![list, reference, Value::Int, Value::Int], None, locals)
            }
            Self::RemoveIfRange | Self::VectorFilter(_) => {
                let membership = if let Self::VectorFilter(kind) = self {
                    kind
                } else {
                    None
                };
                let locals = bulk::remove_if::emit_range(layout, membership, linker, &mut code)?;
                (
                    vec![list, reference, Value::Int, Value::Int],
                    Some(Value::Int),
                    locals,
                )
            }
            Self::MembershipRange(retain) => (
                vec![list, reference, Value::Int, Value::Int],
                Some(Value::Int),
                bulk::membership::emit_range(layout, retain, linker, &mut code)?,
            ),
            Self::CloseGap | Self::VectorCloseGap => (
                vec![list, Value::Ref(array), Value::Int, Value::Int],
                None,
                bulk::close_gap(layout, linker, &mut code),
            ),
            Self::GrowVector => {
                vector::grow(layout, linker, &mut code);
                (
                    vec![list, Value::Int],
                    Some(Value::Ref(array)),
                    vec![PAYLOAD, ValType::I32, ValType::I64, PAYLOAD],
                )
            }
            Self::Linked(_) | Self::ReverseArray => unreachable!("helper is emitted separately"),
        };
        code.push(W::End);
        Ok((Signature { params, result }, Body::new(locals, code)))
    }
}

#[derive(Clone, Copy)]
pub(super) struct Layout {
    class: u32,
    array: u32,
}

impl Layout {
    fn storage(self, list: u32, code: &mut Vec<W<'static>>) {
        code.extend(get(self.class, ELEMENTS, list));
        code.push(cast(self.array));
    }

    fn element(self, list: u32, index: u32, code: &mut Vec<W<'static>>) {
        self.storage(list, code);
        code.extend([W::LocalGet(index), W::ArrayGet(self.array)]);
    }

    fn check<R: Read + Seek>(
        self,
        index: u32,
        insertion: bool,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) {
        code.push(W::LocalGet(index));
        code.extend(get(self.class, SIZE, 0));
        code.push(W::Call(linker.list_helper(Helper::Bounds(insertion))));
    }
}

fn array_copy(array: u32) -> W<'static> {
    W::ArrayCopy {
        array_type_index_dst: array,
        array_type_index_src: array,
    }
}

fn copy_array(
    array: u32,
    target_array: u32,
    source: u32,
    count: u32,
    destination: u32,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::LocalGet(count),
        W::ArrayNewDefault(target_array),
        W::LocalSet(destination),
        W::LocalGet(count),
        W::If(BlockType::Empty),
        W::LocalGet(destination),
        cast(array),
        W::I32Const(0),
        W::LocalGet(source),
        cast(array),
        W::I32Const(0),
        W::LocalGet(count),
        array_copy(array),
        W::End,
    ]);
}

fn capacity(array: u32, local: u32, empty: i32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(local),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(empty),
        W::Else,
        W::LocalGet(local),
        cast(array),
        W::ArrayLen,
        W::End,
    ]);
}

fn grow<R: Read + Seek>(layout: Layout, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    const REQUIRED: u32 = 1;
    const OLD: u32 = 2;
    const LENGTH: u32 = 3;
    const NEW: u32 = 4;
    let Layout { class, array } = layout;
    code.extend([
        W::LocalGet(REQUIRED),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::OutOfMemoryError),
    ));
    code.push(W::End);
    code.extend(get(class, ELEMENTS, 0));
    code.push(W::LocalSet(OLD));
    capacity(array, OLD, 0, code);
    code.extend([
        W::LocalTee(LENGTH),
        W::LocalGet(REQUIRED),
        W::I32GeU,
        W::LocalGet(OLD),
        W::RefIsNull,
        W::I32Eqz,
        W::I32And,
        W::If(BlockType::Empty),
        W::LocalGet(OLD),
        W::Return,
        W::End,
    ]);
    code.extend([
        W::LocalGet(OLD),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(10),
        W::Else,
        W::LocalGet(LENGTH),
        W::LocalGet(LENGTH),
        W::I32Const(1),
        W::I32ShrU,
        W::I32Add,
        W::End,
        W::LocalTee(LENGTH),
        W::LocalGet(REQUIRED),
        W::LocalGet(LENGTH),
        W::LocalGet(REQUIRED),
        W::I32GtS,
        W::Select,
        W::ArrayNewDefault(array),
        W::LocalSet(NEW),
    ]);
    code.extend(get(class, SIZE, 0));
    code.push(W::If(BlockType::Empty));
    code.extend([
        W::LocalGet(NEW),
        cast(array),
        W::I32Const(0),
        W::LocalGet(OLD),
        cast(array),
        W::I32Const(0),
    ]);
    code.extend(get(class, SIZE, 0));
    code.extend([
        array_copy(array),
        W::End,
        W::LocalGet(0),
        cast(class),
        W::LocalGet(NEW),
        set(class, ELEMENTS),
        W::LocalGet(NEW),
    ]);
}

fn shift<R: Read + Seek>(layout: Layout, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    const INDEX: u32 = 1;
    const DELTA: u32 = 2;
    const BEFORE: u32 = 3;
    const STORAGE: u32 = 4;
    let Layout { class, array } = layout;
    code.extend(get(class, SIZE, 0));
    code.push(W::LocalSet(BEFORE));
    increment(class, MOD_COUNT, 0, code);
    code.extend([
        W::LocalGet(0),
        W::LocalGet(BEFORE),
        W::LocalGet(DELTA),
        W::I32Add,
        W::Call(linker.list_helper(Helper::Grow)),
        W::LocalSet(STORAGE),
        W::LocalGet(DELTA),
        W::I32Eqz,
        W::I32Eqz,
        W::LocalGet(INDEX),
        W::LocalGet(BEFORE),
        W::I32LtU,
        W::I32And,
        W::If(BlockType::Empty),
        W::LocalGet(STORAGE),
        cast(array),
        W::LocalGet(INDEX),
        W::LocalGet(DELTA),
        W::I32Add,
        W::LocalGet(STORAGE),
        cast(array),
        W::LocalGet(INDEX),
        W::LocalGet(BEFORE),
        W::LocalGet(INDEX),
        W::I32Sub,
        array_copy(array),
        W::End,
        W::LocalGet(0),
        cast(class),
        W::LocalGet(BEFORE),
        W::LocalGet(DELTA),
        W::I32Add,
        set(class, SIZE),
        W::LocalGet(STORAGE),
    ]);
}

fn remove(layout: Layout, update: bool, code: &mut Vec<W<'static>>) {
    const INDEX: u32 = 1;
    const STORAGE: u32 = 2;
    const REMOVED: u32 = 3;
    const SIZE_AFTER: u32 = 4;
    let Layout { class, array } = layout;
    if update {
        increment(class, MOD_COUNT, 0, code);
    }
    code.extend(get(class, ELEMENTS, 0));
    code.extend([
        W::LocalTee(STORAGE),
        cast(array),
        W::LocalGet(INDEX),
        W::ArrayGet(array),
        W::LocalSet(REMOVED),
        W::LocalGet(0),
        cast(class),
    ]);
    code.extend(get(class, SIZE, 0));
    code.extend([
        W::I32Const(1),
        W::I32Sub,
        W::LocalTee(SIZE_AFTER),
        set(class, SIZE),
        W::LocalGet(STORAGE),
        cast(array),
        W::LocalGet(INDEX),
        W::LocalGet(STORAGE),
        cast(array),
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalGet(SIZE_AFTER),
        W::LocalGet(INDEX),
        W::I32Sub,
        array_copy(array),
        W::LocalGet(STORAGE),
        cast(array),
        W::LocalGet(SIZE_AFTER),
        W::RefNull(NULL_REF),
        W::ArraySet(array),
        W::LocalGet(REMOVED),
    ]);
}

fn search<R: Read + Seek>(
    layout: Layout,
    reverse: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    const KEY: u32 = 1;
    const STORAGE: u32 = 2;
    const COUNT: u32 = 3;
    const INDEX: u32 = 4;
    let Layout { class, array } = layout;
    let equals = object_equals(linker)?;
    code.extend(get(class, ELEMENTS, 0));
    code.push(W::LocalSet(STORAGE));
    code.extend(get(class, SIZE, 0));
    code.push(W::LocalSet(COUNT));
    if reverse {
        code.extend([
            W::LocalGet(COUNT),
            W::I32Const(1),
            W::I32Sub,
            W::LocalSet(INDEX),
        ]);
    }
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(COUNT),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(KEY),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::LocalGet(STORAGE),
        cast(array),
        W::LocalGet(INDEX),
        W::ArrayGet(array),
        W::RefIsNull,
        W::Else,
        W::LocalGet(KEY),
        W::LocalGet(STORAGE),
        cast(array),
        W::LocalGet(INDEX),
        W::ArrayGet(array),
        W::Call(equals),
        W::End,
        W::If(BlockType::Empty),
        W::LocalGet(INDEX),
        W::Return,
        W::End,
        W::LocalGet(INDEX),
        W::I32Const(if reverse { -1 } else { 1 }),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
        W::I32Const(-1),
    ]);
    Ok(())
}

fn bounds<R: Read + Seek>(
    insertion: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let old = linker.classes.target_release() <= 8;
    if old && !insertion {
        code.extend([
            W::LocalGet(0),
            W::I32Const(0),
            W::I32LtS,
            W::If(BlockType::Empty),
        ]);
        decimal(0, linker, code)?;
        throw_message(Builtin::ArrayIndexOutOfBoundsException, 2, linker, code);
        code.push(W::End);
    }
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        if insertion { W::I32GtU } else { W::I32GeU },
        W::If(BlockType::Empty),
    ]);
    if insertion || old {
        code.push(W::Call(concat::word("Index: ", linker)));
        decimal(0, linker, code)?;
        code.push(W::Call(concat::word(", Size: ", linker)));
        decimal(1, linker, code)?;
        code.push(W::Call(linker.concatenate_strings(4)));
    } else {
        code.push(W::Call(concat::word("Index ", linker)));
        decimal(0, linker, code)?;
        code.push(W::Call(concat::word(" out of bounds for length ", linker)));
        decimal(1, linker, code)?;
        code.push(W::Call(linker.concatenate_strings(4)));
    }
    throw_message(Builtin::IndexOutOfBoundsException, 2, linker, code);
    code.push(W::End);
    Ok(())
}

pub(super) fn decimal<R: Read + Seek>(
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    code.extend([
        W::LocalGet(local),
        W::I64ExtendI32S,
        W::Call(linker.integral_chars()),
        cast(chars),
        W::StructNew(string),
    ]);
    Ok(())
}

pub(super) fn throw_message<R: Read + Seek>(
    exception: Builtin,
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.push(W::LocalSet(local));
    code.extend(exceptions::new_throwable(
        linker.exception(exception),
        W::RefNull(NULL_REF),
        W::LocalGet(local),
        false,
    ));
    code.push(W::Throw(TAG));
}

fn for_each<R: Read + Seek>(
    linker: &mut Linker<R>,
    mut code: Vec<W<'static>>,
    check_null: bool,
) -> Result<Body> {
    if check_null {
        crate::wasm::bytecode::documents::nonnull(1, linker, &mut code);
    }
    let accept = consumer(linker)?;
    code.extend([
        W::LocalGet(0),
        W::Call(call(linker, Iterable, "iterator", ITERATOR)?),
        W::LocalSet(2),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(2),
        W::Call(call(linker, Iterator, "hasNext", "()Z")?),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(call(linker, Iterator, "next", ELEMENT)?),
        W::Call(accept),
        W::Br(0),
        W::End,
        W::End,
        W::End,
    ]);
    Ok(Body::new([PAYLOAD], code))
}

fn end<R: Read + Seek>(
    last: bool,
    operation: End,
    linker: &mut Linker<R>,
    mut code: Vec<W<'static>>,
) -> Result<Body> {
    if matches!(operation, End::Add) {
        code.push(W::LocalGet(0));
        if last {
            code.extend([
                W::LocalGet(1),
                W::Call(call(linker, List, "add", ADD)?),
                W::Drop,
            ]);
        } else {
            code.extend([
                W::I32Const(0),
                W::LocalGet(1),
                W::Call(call(linker, List, "add", ADD_AT)?),
            ]);
        }
        code.push(W::End);
        return Ok(Body::new([], code));
    }
    code.extend([
        W::LocalGet(0),
        W::Call(call(linker, List, "size", "()I")?),
        W::LocalTee(1),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::NoSuchElementException),
    ));
    code.extend([W::End, W::LocalGet(0)]);
    if last {
        code.extend([W::LocalGet(1), W::I32Const(1), W::I32Sub]);
    } else {
        code.push(W::I32Const(0));
    }
    let method = if matches!(operation, End::Remove) {
        "remove"
    } else {
        "get"
    };
    code.extend([W::Call(call(linker, List, method, GET)?), W::End]);
    Ok(Body::new([ValType::I32], code))
}

pub(super) fn cast(class: u32) -> W<'static> {
    W::RefCastNonNull(HeapType::Concrete(class))
}

pub(super) fn get(class: u32, field: u32, local: u32) -> [W<'static>; 3] {
    [
        W::LocalGet(local),
        cast(class),
        W::StructGet {
            struct_type_index: class,
            field_index: field,
        },
    ]
}

pub(super) fn set(class: u32, field: u32) -> W<'static> {
    W::StructSet {
        struct_type_index: class,
        field_index: field,
    }
}

fn increment(class: u32, field: u32, local: u32, code: &mut Vec<W<'static>>) {
    code.extend([W::LocalGet(local), cast(class)]);
    code.extend(get(class, field, local));
    code.extend([W::I32Const(1), W::I32Add, set(class, field)]);
}

pub(super) fn arrays<R: Read + Seek>(linker: &mut Linker<R>) -> Result<u32> {
    linker.classes.load("[Ljava/lang/Object;")?;
    Ok(linker.classes.reference_array().unwrap())
}

fn arraycopy<R: Read + Seek>(linker: &mut Linker<R>) -> Result<u32> {
    linker.call(
        0,
        &MethodRef {
            class: Builtin::System.name().into(),
            name: "arraycopy".into(),
            descriptor: "(Ljava/lang/Object;ILjava/lang/Object;II)V".into(),
        },
        false,
    )
}

fn typed_array<R: Read + Seek>(
    class: u32,
    array: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use super::super::{arrays::Helper, documents::nonnull};
    const TARGET: u32 = 1;
    const COUNT: u32 = 2;
    const LENGTH: u32 = 3;
    nonnull(TARGET, linker, code);
    code.extend(get(class, SIZE, 0));
    code.push(W::LocalSet(COUNT));
    code.extend([
        W::LocalGet(TARGET),
        cast(array),
        W::ArrayLen,
        W::LocalTee(LENGTH),
        W::LocalGet(COUNT),
        W::I32LtU,
        W::If(BlockType::Empty),
        W::LocalGet(TARGET),
        W::LocalGet(COUNT),
        W::Call(linker.array_helper(Helper::NewLike)),
        W::LocalSet(TARGET),
        W::End,
        W::LocalGet(COUNT),
        W::If(BlockType::Empty),
    ]);
    code.extend(get(class, ELEMENTS, 0));
    code.extend([
        W::I32Const(0),
        W::LocalGet(TARGET),
        W::I32Const(0),
        W::LocalGet(COUNT),
        W::Call(arraycopy(linker)?),
        W::End,
        W::LocalGet(LENGTH),
        W::LocalGet(COUNT),
        W::I32GtU,
        W::If(BlockType::Empty),
        W::LocalGet(TARGET),
        cast(array),
        W::LocalGet(COUNT),
        W::RefNull(NULL_REF),
        W::ArraySet(array),
        W::End,
        W::LocalGet(TARGET),
    ]);
    Ok(vec![ValType::I32; 2])
}

fn call<R: Read + Seek>(
    linker: &mut Linker<R>,
    class: Class,
    name: &str,
    descriptor: &str,
) -> Result<u32> {
    invoke(linker, class.name(), name, descriptor, class.is_interface())
}

fn object_equals<R: Read + Seek>(linker: &mut Linker<R>) -> Result<u32> {
    invoke(
        linker,
        "java/lang/Object",
        "equals",
        "(Ljava/lang/Object;)Z",
        false,
    )
}

fn consumer<R: Read + Seek>(linker: &mut Linker<R>) -> Result<u32> {
    invoke(linker, CONSUMER, "accept", ELEMENT_VOID, true)
}

fn invoke<R: Read + Seek>(
    linker: &mut Linker<R>,
    class: &str,
    name: &str,
    descriptor: &str,
    interface: bool,
) -> Result<u32> {
    let target = MethodRef {
        class: class.into(),
        name: name.into(),
        descriptor: descriptor.into(),
    };
    Ok(linker.virtual_call(0, &target, interface)?.0)
}
