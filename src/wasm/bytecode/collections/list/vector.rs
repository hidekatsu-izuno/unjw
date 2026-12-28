//! Vector and Stack, including the live protected backing fields.

mod bulk;
mod stack;
mod traversal;

use super::*;
use crate::java::classfile::SYNCHRONIZED;
use crate::wasm::bytecode::arrays::Helper as ArrayHelper;

pub(in crate::wasm::bytecode) const ELEMENT_DATA: u32 = ELEMENTS;
pub(in crate::wasm::bytecode) const ELEMENT_COUNT: u32 = SIZE;
pub(in crate::wasm::bytecode) const CAPACITY_INCREMENT: u32 = 3;

const ELEMENT_INDEX: &str = "(Ljava/lang/Object;I)V";
const INDEXED_QUERY: &str = "(Ljava/lang/Object;I)I";
const SET_SIZE: &str = "(I)V";
const COPY_INTO: &str = "([Ljava/lang/Object;)V";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Constructor(u32),
    FromCollection,
    Capacity,
    Size,
    Empty,
    Ensure,
    Trim,
    SetSize,
    Index(bool, bool),
    Contains,
    Get(bool),
    End(bool),
    Set(bool),
    Append(bool),
    Insert,
    InsertAlias,
    RemoveAt(bool),
    RemoveElement,
    RemoveAlias,
    Clear(bool),
    ToArray,
    Clone,
    CopyInto,
    TypedArray,
    AddAll(bool),
    Inherited(abstract_methods::Method),
    SequencedEnd(bool, super::End),
    Range(super::bulk::Operation),
    Filter(Option<bool>),
    RemoveRange,
    SubList,
    Iterator(Option<bool>),
    Iter(iterator::Operation),
    Enumeration,
    HasMore,
    NextElement,
    Stack(stack::Operation),
}

impl Method {
    runtime_methods! {
        class, name, descriptor => Self;
        (Vector, "<init>", "()V") => Self::Constructor(0),
        (Vector, "<init>", "(I)V") => Self::Constructor(1),
        (Vector, "<init>", "(II)V") => Self::Constructor(2),
        (Vector, "<init>", CONSTRUCTOR_COLLECTION) => Self::FromCollection,
        (Vector, "capacity", "()I") => Self::Capacity,
        (Vector, "size", "()I") => Self::Size,
        (Vector, "isEmpty", "()Z") => Self::Empty,
        (Vector, "ensureCapacity", SET_SIZE) => Self::Ensure,
        (Vector, "trimToSize", "()V") => Self::Trim,
        (Vector, "setSize", SET_SIZE) => Self::SetSize,
        (Vector, "indexOf", QUERY) => Self::Index(false, false),
        (Vector, "lastIndexOf", QUERY) => Self::Index(true, false),
        (Vector, "indexOf", INDEXED_QUERY) => Self::Index(false, true),
        (Vector, "lastIndexOf", INDEXED_QUERY) => Self::Index(true, true),
        (Vector, "contains", ADD) => Self::Contains,
        (Vector, "getFirst", ELEMENT) => Self::SequencedEnd(false, super::End::Read),
        (Vector, "getLast", ELEMENT) => Self::SequencedEnd(true, super::End::Read),
        (Vector, "removeFirst", ELEMENT) => Self::SequencedEnd(false, super::End::Remove),
        (Vector, "removeLast", ELEMENT) => Self::SequencedEnd(true, super::End::Remove),
        (Vector, "get", GET) => Self::Get(false),
        (Vector, "elementAt", GET) => Self::Get(true),
        (Vector, "firstElement", ELEMENT) => Self::End(false),
        (Vector, "lastElement", ELEMENT) => Self::End(true),
        (Vector, "set", SET) => Self::Set(false),
        (Vector, "setElementAt", ELEMENT_INDEX) => Self::Set(true),
        (Vector, "add", ADD) => Self::Append(false),
        (Vector, "addElement", ELEMENT_VOID) => Self::Append(true),
        (Vector, "add", ADD_AT) => Self::InsertAlias,
        (Vector, "insertElementAt", ELEMENT_INDEX) => Self::Insert,
        (Vector, "remove", GET) => Self::RemoveAt(false),
        (Vector, "removeElementAt", SET_SIZE) => Self::RemoveAt(true),
        (Vector, "removeElement", ADD) => Self::RemoveElement,
        (Vector, "remove", ADD) => Self::RemoveAlias,
        (Vector, "clear", "()V") => Self::Clear(true),
        (Vector, "removeAllElements", "()V") => Self::Clear(false),
        (Vector, "toArray", TO_ARRAY) => Self::ToArray,
        (Vector, "clone", ELEMENT) => Self::Clone,
        (Vector, "copyInto", COPY_INTO) => Self::CopyInto,
        (Vector, "toArray", TYPED_ARRAY) => Self::TypedArray,
        (Vector, "addAll", ADD_ALL) => Self::AddAll(false),
        (Vector, "addAll", ADD_ALL_AT) => Self::AddAll(true),
        (Vector, "containsAll", ADD_ALL) => Self::Inherited(abstract_methods::Method::Bulk(abstract_methods::Bulk::Contains)),
        (Vector, "equals", ADD) => Self::Inherited(abstract_methods::Method::Equals),
        (Vector, "hashCode", "()I") => Self::Inherited(abstract_methods::Method::Hash),
        (Vector, "toString", "()Ljava/lang/String;") => Self::Inherited(abstract_methods::Method::Text),
        (Vector, "forEach", EACH) => Self::Range(super::bulk::Operation::ForEach),
        (Vector, "replaceAll", REPLACE_ALL) => Self::Range(super::bulk::Operation::ReplaceAll),
        (Vector, "sort", SORT) => Self::Range(super::bulk::Operation::Sort),
        (Vector, "removeAll" | "retainAll", ADD_ALL) => Self::Filter(Some(name=="retainAll")),
        (Vector, "removeIf", REMOVE_IF) => Self::Filter(None),
        (Vector, "removeRange", REMOVE_RANGE) => Self::RemoveRange,
        (Vector, "subList", SUB_LIST) => Self::SubList,
        (Vector, "iterator", ITERATOR) => Self::Iterator(None),
        (Vector, "listIterator", LIST_ITERATOR) => Self::Iterator(Some(false)),
        (Vector, "listIterator", LIST_ITERATOR_AT) => Self::Iterator(Some(true)),
        (Vector, "elements", "()Ljava/util/Enumeration;") => Self::Enumeration,
        (VectorEnumeration, "hasMoreElements", "()Z") => Self::HasMore,
        (VectorEnumeration, "nextElement", ELEMENT) => Self::NextElement,
        (VectorIterator, "hasNext", "()Z") => Self::Iter(iterator::Operation::HasNext),
        (VectorIterator, "next", ELEMENT) => Self::Iter(iterator::Operation::Next),
        (VectorIterator, "remove", "()V") => Self::Iter(iterator::Operation::Remove),
        (VectorIterator, "forEachRemaining", EACH) => Self::Iter(iterator::Operation::ForEach),
        (VectorListIterator, "hasPrevious", "()Z") => Self::Iter(iterator::Operation::HasPrevious),
        (VectorListIterator, "previous", ELEMENT) => Self::Iter(iterator::Operation::Previous),
        (VectorListIterator, "nextIndex", "()I") => Self::Iter(iterator::Operation::NextIndex),
        (VectorListIterator, "previousIndex", "()I") => Self::Iter(iterator::Operation::PreviousIndex),
        (VectorListIterator, "set", ELEMENT_VOID) => Self::Iter(iterator::Operation::Set),
        (VectorListIterator, "add", ELEMENT_VOID) => Self::Iter(iterator::Operation::Add),
        (Stack, "<init>", "()V") => Self::Stack(stack::Operation::Constructor),
        (Stack, "push", "(Ljava/lang/Object;)Ljava/lang/Object;") => Self::Stack(stack::Operation::Push),
        (Stack, "pop", ELEMENT) => Self::Stack(stack::Operation::Pop),
        (Stack, "peek", ELEMENT) => Self::Stack(stack::Operation::Peek),
        (Stack, "empty", "()Z") => Self::Stack(stack::Operation::Empty),
        (Stack, "search", QUERY) => Self::Stack(stack::Operation::Search),
    }

    pub(super) fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(class, name, descriptor)
    }

    pub fn access(self, release: u16) -> u16 {
        let synchronized = match self {
            Self::Constructor(_)
            | Self::FromCollection
            | Self::Contains
            | Self::Index(false, false)
            | Self::InsertAlias
            | Self::RemoveAlias
            | Self::Clear(true)
            | Self::Enumeration
            | Self::HasMore
            | Self::NextElement
            | Self::Iter(_) => false,
            Self::AddAll(false) | Self::Filter(_) => release == 8,
            Self::Stack(operation) => operation.synchronized(),
            _ => true,
        };
        let visibility = if matches!(self, Self::RemoveRange) {
            PROTECTED
        } else {
            PUBLIC
        };
        visibility | if synchronized { SYNCHRONIZED } else { 0 }
    }

    pub fn since(self) -> u16 {
        match self {
            Self::SequencedEnd(..) => 21,
            _ => 8,
        }
    }

    pub(in crate::wasm::bytecode) fn locks_backing(self) -> bool {
        matches!(
            self,
            Self::NextElement
                | Self::Iter(
                    iterator::Operation::Next
                        | iterator::Operation::Previous
                        | iterator::Operation::ForEach
                        | iterator::Operation::Remove
                        | iterator::Operation::Add
                        | iterator::Operation::Set
                )
        )
    }

    pub fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        if let Self::Stack(operation) = self {
            return operation.emit(class, linker, code);
        }
        if let Self::Iter(operation) = self {
            return operation.emit(class, Vector, linker, code);
        }
        let array = arrays(linker)?;
        let layout = Layout { class, array };
        let locals = match self {
            Self::Constructor(arity) => construct(arity, layout, linker, &mut code)?,
            Self::FromCollection => bulk::from_collection(layout, linker, &mut code)?,
            Self::Capacity => {
                layout.storage(0, &mut code);
                code.push(W::ArrayLen);
                Vec::new()
            }
            Self::Size | Self::Empty => {
                code.extend(get(class, SIZE, 0));
                if matches!(self, Self::Empty) {
                    code.push(W::I32Eqz);
                }
                Vec::new()
            }
            Self::Ensure => {
                code.extend([
                    W::LocalGet(1),
                    W::I32Const(0),
                    W::I32GtS,
                    W::If(BlockType::Empty),
                ]);
                increment(class, MOD_COUNT, 0, &mut code);
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(linker.list_helper(Helper::GrowVector)),
                    W::Drop,
                    W::End,
                ]);
                Vec::new()
            }
            Self::Trim => trim(layout, linker, &mut code),
            Self::SetSize => resize(layout, linker, &mut code)?,
            Self::Index(reverse, indexed) => search(layout, reverse, indexed, linker, &mut code)?,
            Self::Contains => {
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::I32Const(0),
                    W::Call(call(linker, Vector, "indexOf", INDEXED_QUERY)?),
                    W::I32Const(0),
                    W::I32GeS,
                ]);
                Vec::new()
            }
            Self::Get(legacy) => {
                check(layout, 1, legacy_access(legacy), 2, linker, &mut code)?;
                layout.element(0, 1, &mut code);
                vec![PAYLOAD]
            }
            Self::End(last) => {
                code.extend(get(class, SIZE, 0));
                code.extend([W::LocalTee(1), W::I32Eqz, W::If(BlockType::Empty)]);
                code.extend(exceptions::throw_new(
                    linker.exception(Builtin::NoSuchElementException),
                ));
                code.push(W::End);
                layout.storage(0, &mut code);
                if last {
                    code.extend([W::LocalGet(1), W::I32Const(1), W::I32Sub]);
                } else {
                    code.push(W::I32Const(0));
                }
                code.push(W::ArrayGet(array));
                vec![ValType::I32]
            }
            Self::Set(legacy) => {
                let (index, element) = if legacy { (2, 1) } else { (1, 2) };
                check(layout, index, legacy_access(legacy), 3, linker, &mut code)?;
                if !legacy {
                    layout.element(0, index, &mut code);
                }
                write_element(layout, index, element, 3, linker, &mut code)?;
                vec![PAYLOAD]
            }
            Self::Append(legacy) => insert(layout, false, !legacy, linker, &mut code)?,
            Self::Insert => insert(layout, true, false, linker, &mut code)?,
            Self::InsertAlias => {
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(2),
                    W::LocalGet(1),
                    W::Call(call(linker, Vector, "insertElementAt", ELEMENT_INDEX)?),
                ]);
                Vec::new()
            }
            Self::RemoveAt(false) => {
                increment(class, MOD_COUNT, 0, &mut code);
                check(layout, 1, Bounds::Element, 2, linker, &mut code)?;
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(linker.list_helper(Helper::RemoveVector(false))),
                ]);
                vec![PAYLOAD]
            }
            Self::RemoveAt(true) => {
                check(layout, 1, Bounds::RemoveElement, 2, linker, &mut code)?;
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(linker.list_helper(Helper::RemoveVector(true))),
                    W::Drop,
                ]);
                vec![PAYLOAD]
            }
            Self::RemoveElement => {
                increment(class, MOD_COUNT, 0, &mut code);
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(call(linker, Vector, "indexOf", QUERY)?),
                    W::LocalTee(2),
                    W::I32Const(0),
                    W::I32GeS,
                    W::If(BlockType::Result(ValType::I32)),
                    W::LocalGet(0),
                    W::LocalGet(2),
                    W::Call(call(linker, Vector, "removeElementAt", SET_SIZE)?),
                    W::I32Const(1),
                    W::Else,
                    W::I32Const(0),
                    W::End,
                ]);
                vec![ValType::I32]
            }
            Self::RemoveAlias => {
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(call(linker, Vector, "removeElement", ADD)?),
                ]);
                Vec::new()
            }
            Self::Clear(true) => {
                code.extend([
                    W::LocalGet(0),
                    W::Call(call(linker, Vector, "removeAllElements", "()V")?),
                ]);
                Vec::new()
            }
            Self::Clear(false) => clear(layout, &mut code),
            Self::Clone => clone_vector(layout, linker, &mut code)?,
            Self::CopyInto | Self::ToArray | Self::TypedArray => {
                bulk::copy(self, layout, linker, &mut code)?
            }
            Self::AddAll(indexed) => bulk::add_all(layout, indexed, linker, &mut code)?,
            Self::Inherited(method) => return method.emit(class, linker, code),
            // The synchronized Vector method holds the monitor across
            // both the size check and the indexed access.
            Self::SequencedEnd(last, operation) => return super::end(last, operation, linker, code),
            Self::Range(operation) => return operation.emit_root(class, linker, code),
            Self::Filter(kind) => {
                if linker.classes.target_release() == 8
                    && let Some(retain) = kind
                {
                    let op = if retain {
                        abstract_methods::Bulk::Retain
                    } else {
                        abstract_methods::Bulk::Remove
                    };
                    return abstract_methods::Method::Bulk(op).emit(class, linker, code);
                }
                return super::bulk::emit_removal_root(
                    class,
                    Helper::VectorFilter(kind),
                    linker,
                    code,
                );
            }
            Self::SubList => {
                let root = linker
                    .classes
                    .load_builtin(Builtin::Collections(AbstractList));
                let locals = abstract_sublist::create(class, root, false, linker, &mut code)?;
                let view =
                    linker.builtin_instance(Builtin::Collections(SynchronizedRandomAccessList));
                code.extend([W::LocalGet(0), W::RefNull(NULL_REF), W::StructNew(view)]);
                locals
            }
            Self::RemoveRange => return super::bulk::remove_range(class, true, linker, code),
            Self::Iterator(indexed) => traversal::iterator(layout, indexed, linker, &mut code)?,
            Self::Enumeration => {
                let enumeration = linker.builtin_instance(Builtin::Collections(VectorEnumeration));
                code.extend([W::LocalGet(0), W::I32Const(0), W::StructNew(enumeration)]);
                Vec::new()
            }
            Self::HasMore | Self::NextElement => {
                traversal::enumerate(class, matches!(self, Self::NextElement), linker, &mut code)?
            }
            Self::Stack(_) | Self::Iter(_) => unreachable!("handled before list layout"),
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

fn construct<R: Read + Seek>(
    arity: u32,
    layout: Layout,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let class = layout.class;
    let object_array = linker.classes.load("[Ljava/lang/Object;")?;
    if arity != 0 {
        code.extend([
            W::LocalGet(1),
            W::I32Const(0),
            W::I32LtS,
            W::If(BlockType::Empty),
        ]);
        code.push(W::Call(concat::word("Illegal Capacity: ", linker)));
        decimal(1, linker, code)?;
        code.push(W::Call(linker.concatenate_strings(2)));
        throw_message(Builtin::IllegalArgumentException, arity + 1, linker, code);
        code.push(W::End);
    }
    code.extend([
        W::LocalGet(0),
        cast(class),
        if arity == 0 {
            W::I32Const(10)
        } else {
            W::LocalGet(1)
        },
        W::ArrayNewDefault(object_array),
        set(class, ELEMENTS),
    ]);
    if arity == 2 {
        code.extend([
            W::LocalGet(0),
            cast(class),
            W::LocalGet(2),
            set(class, CAPACITY_INCREMENT),
        ]);
    }
    Ok(if arity == 0 { vec![] } else { vec![PAYLOAD] })
}

pub(super) fn grow<R: Read + Seek>(
    layout: Layout,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    const REQUIRED: u32 = 1;
    const OLD: u32 = 2;
    const LENGTH: u32 = 3;
    const PREFERRED: u32 = 4;
    const NEW: u32 = 5;
    const MAX_ARRAY: i64 = i32::MAX as i64 - 8;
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
    code.extend([
        W::LocalTee(OLD),
        cast(array),
        W::ArrayLen,
        W::LocalTee(LENGTH),
        W::LocalGet(REQUIRED),
        W::I32GeS,
        W::If(BlockType::Empty),
        W::LocalGet(OLD),
        W::Return,
        W::End,
        W::LocalGet(LENGTH),
        W::I64ExtendI32S,
    ]);
    code.extend(get(class, CAPACITY_INCREMENT, 0));
    code.extend([
        W::I32Const(0),
        W::I32GtS,
        W::If(BlockType::Result(ValType::I32)),
    ]);
    code.extend(get(class, CAPACITY_INCREMENT, 0));
    code.extend([
        W::Else,
        W::LocalGet(LENGTH),
        W::End,
        W::I64ExtendI32S,
        W::I64Add,
        W::LocalSet(PREFERRED),
        W::LocalGet(OLD),
        W::LocalGet(REQUIRED),
        W::I64ExtendI32S,
        W::LocalGet(PREFERRED),
        W::I64Const(MAX_ARRAY),
        W::LocalGet(PREFERRED),
        W::I64Const(MAX_ARRAY),
        W::I64LtS,
        W::Select,
        W::LocalTee(PREFERRED),
        W::LocalGet(REQUIRED),
        W::I64ExtendI32S,
        W::LocalGet(PREFERRED),
        W::I64GtS,
        W::Select,
        W::I32WrapI64,
        W::Call(linker.array_helper(ArrayHelper::NewLike)),
        W::LocalSet(NEW),
        W::LocalGet(NEW),
        cast(array),
        W::I32Const(0),
        W::LocalGet(OLD),
        cast(array),
        W::I32Const(0),
        W::LocalGet(LENGTH),
        array_copy(array),
        W::LocalGet(0),
        cast(class),
        W::LocalGet(NEW),
        set(class, ELEMENTS),
        W::LocalGet(NEW),
    ]);
}

fn trim<R: Read + Seek>(
    layout: Layout,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    let Layout { class, array } = layout;
    increment(class, MOD_COUNT, 0, code);
    code.extend(get(class, ELEMENTS, 0));
    code.extend([W::LocalSet(1)]);
    code.extend(get(class, SIZE, 0));
    code.extend([
        W::LocalTee(2),
        W::LocalGet(1),
        cast(array),
        W::ArrayLen,
        W::I32LtU,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(linker.array_helper(ArrayHelper::NewLike)),
        W::LocalSet(3),
        W::LocalGet(3),
        cast(array),
        W::I32Const(0),
        W::LocalGet(1),
        cast(array),
        W::I32Const(0),
        W::LocalGet(2),
        array_copy(array),
        W::LocalGet(0),
        cast(class),
        W::LocalGet(3),
        set(class, ELEMENTS),
        W::End,
    ]);
    vec![PAYLOAD, ValType::I32, PAYLOAD]
}

fn clone_vector<R: Read + Seek>(
    layout: Layout,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const COPY: u32 = 1;
    const LENGTH: u32 = 2;
    const DATA: u32 = 3;
    const NEW_DATA: u32 = 4;
    const OLD_LENGTH: u32 = 5;
    let Layout { class, array } = layout;
    code.extend([
        W::LocalGet(0),
        W::Call(linker.object_clone()),
        W::LocalSet(COPY),
    ]);
    code.extend(get(class, SIZE, 0));
    code.push(W::LocalSet(LENGTH));
    crate::wasm::bytecode::arrays::check_negative(
        LENGTH,
        linker.exception(Builtin::NegativeArraySizeException),
        code,
    );
    code.extend(get(class, ELEMENTS, 0));
    code.extend([
        W::LocalTee(DATA),
        W::LocalGet(LENGTH),
        W::Call(linker.array_helper(ArrayHelper::NewLike)),
        W::LocalSet(NEW_DATA),
        W::LocalGet(DATA),
        cast(array),
        W::ArrayLen,
        W::LocalSet(OLD_LENGTH),
        W::LocalGet(DATA),
        W::I32Const(0),
        W::LocalGet(NEW_DATA),
        W::I32Const(0),
        W::LocalGet(LENGTH),
        W::LocalGet(OLD_LENGTH),
        W::LocalGet(LENGTH),
        W::LocalGet(OLD_LENGTH),
        W::I32LtS,
        W::Select,
        W::Call(arraycopy(linker)?),
        W::LocalGet(COPY),
        cast(class),
        W::LocalGet(NEW_DATA),
        set(class, ELEMENTS),
        W::LocalGet(COPY),
        cast(class),
        W::I32Const(0),
        set(class, MOD_COUNT),
        W::LocalGet(COPY),
    ]);
    Ok(vec![PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD, ValType::I32])
}

fn resize<R: Read + Seek>(
    layout: Layout,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let Layout { class, array } = layout;
    increment(class, MOD_COUNT, 0, code);
    negative_index(layout, 1, 2, linker, code)?;
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(linker.list_helper(Helper::GrowVector)),
        W::Drop,
    ]);
    code.extend(get(class, SIZE, 0));
    code.extend([
        W::LocalTee(3),
        W::LocalGet(1),
        W::I32GtU,
        W::If(BlockType::Empty),
    ]);
    layout.storage(0, code);
    code.extend([
        W::LocalGet(1),
        W::RefNull(NULL_REF),
        W::LocalGet(3),
        W::LocalGet(1),
        W::I32Sub,
        W::ArrayFill(array),
        W::End,
        W::LocalGet(0),
        cast(class),
        W::LocalGet(1),
        set(class, SIZE),
    ]);
    Ok(vec![PAYLOAD, ValType::I32])
}

fn clear(layout: Layout, code: &mut Vec<W<'static>>) -> Vec<ValType> {
    let Layout { class, array } = layout;
    increment(class, MOD_COUNT, 0, code);
    code.extend(get(class, SIZE, 0));
    code.extend([W::LocalTee(1), W::If(BlockType::Empty)]);
    layout.storage(0, code);
    code.extend([
        W::I32Const(0),
        W::RefNull(NULL_REF),
        W::LocalGet(1),
        W::ArrayFill(array),
        W::End,
        W::LocalGet(0),
        cast(class),
        W::I32Const(0),
        set(class, SIZE),
    ]);
    vec![ValType::I32]
}

#[derive(Clone, Copy)]
enum Bounds {
    Element,
    Legacy,
    RemoveElement,
    Insert,
    Reverse,
    Iterator,
}

fn legacy_access(legacy: bool) -> Bounds {
    if legacy {
        Bounds::Legacy
    } else {
        Bounds::Element
    }
}

fn check<R: Read + Seek>(
    layout: Layout,
    index: u32,
    bounds: Bounds,
    detail: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if matches!(bounds, Bounds::Iterator) {
        code.push(W::LocalGet(index));
        code.extend(get(layout.class, SIZE, 0));
        code.extend([W::I32GtU, W::If(BlockType::Empty)]);
        code.push(W::Call(concat::word("Index: ", linker)));
        decimal(index, linker, code)?;
        code.push(W::Call(linker.concatenate_strings(2)));
        throw_message(Builtin::IndexOutOfBoundsException, detail, linker, code);
        code.push(W::End);
        return Ok(());
    }
    code.push(W::LocalGet(index));
    code.extend(get(layout.class, SIZE, 0));
    code.extend([
        if matches!(bounds, Bounds::Insert) {
            W::I32GtS
        } else {
            W::I32GeS
        },
        W::If(BlockType::Empty),
    ]);
    if matches!(bounds, Bounds::Element) {
        code.push(W::Call(concat::word("Array index out of range: ", linker)));
        decimal(index, linker, code)?;
        code.push(W::Call(linker.concatenate_strings(2)));
    } else {
        code.extend(get(layout.class, SIZE, 0));
        code.push(W::I64ExtendI32S);
        let integral = linker.integral_chars();
        let string = linker.runtime_string();
        let chars = linker.classes.load("[C")?;
        code.extend([
            W::Call(integral),
            cast(chars),
            W::StructNew(string),
            W::LocalSet(detail),
        ]);
        decimal(index, linker, code)?;
        code.extend([
            W::Call(concat::word(
                if matches!(bounds, Bounds::Insert) {
                    " > "
                } else {
                    " >= "
                },
                linker,
            )),
            W::LocalGet(detail),
            W::Call(linker.concatenate_strings(3)),
        ]);
    }
    let error = if matches!(bounds, Bounds::Reverse) {
        Builtin::IndexOutOfBoundsException
    } else {
        Builtin::ArrayIndexOutOfBoundsException
    };
    throw_message(error, detail, linker, code);
    code.push(W::End);
    match bounds {
        Bounds::Reverse | Bounds::Insert => {}
        Bounds::RemoveElement => {
            code.extend([
                W::LocalGet(index),
                W::I32Const(0),
                W::I32LtS,
                W::If(BlockType::Empty),
            ]);
            code.push(W::Call(concat::word("Array index out of range: ", linker)));
            decimal(index, linker, code)?;
            code.push(W::Call(linker.concatenate_strings(2)));
            throw_message(error, detail, linker, code);
            code.push(W::End);
        }
        _ => negative_index(layout, index, detail, linker, code)?,
    }
    Ok(())
}

fn negative_index<R: Read + Seek>(
    layout: Layout,
    index: u32,
    detail: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::LocalGet(index),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    let modern = linker.classes.target_release() > 8;
    if modern {
        code.push(W::Call(concat::word("Index ", linker)));
    }
    decimal(index, linker, code)?;
    if modern {
        code.push(W::Call(concat::word(" out of bounds for length ", linker)));
        layout.storage(0, code);
        append_length(linker, code)?;
        code.push(W::Call(linker.concatenate_strings(4)));
    }
    throw_message(
        Builtin::ArrayIndexOutOfBoundsException,
        detail,
        linker,
        code,
    );
    code.push(W::End);
    Ok(())
}

fn append_length<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) -> Result<()> {
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    code.extend([
        W::ArrayLen,
        W::I64ExtendI32S,
        W::Call(linker.integral_chars()),
        cast(chars),
        W::StructNew(string),
    ]);
    Ok(())
}

fn write_element<R: Read + Seek>(
    layout: Layout,
    index: u32,
    element: u32,
    detail: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let get_class = invoke(
        linker,
        "java/lang/Object",
        "getClass",
        "()Ljava/lang/Class;",
        false,
    )?;
    let name = invoke(
        linker,
        "java/lang/Class",
        "getName",
        "()Ljava/lang/String;",
        false,
    )?;
    code.extend(get(layout.class, ELEMENTS, 0));
    code.extend([
        W::LocalGet(element),
        W::Call(linker.array_helper(ArrayHelper::StoreFits)),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(element),
        W::Call(get_class),
        W::Call(name),
    ]);
    throw_message(Builtin::ArrayStoreException, detail, linker, code);
    code.push(W::End);
    layout.storage(0, code);
    code.extend([
        W::LocalGet(index),
        W::LocalGet(element),
        W::ArraySet(layout.array),
    ]);
    Ok(())
}

fn insert<R: Read + Seek>(
    layout: Layout,
    indexed: bool,
    returns: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const INDEX: u32 = 2;
    const BEFORE: u32 = 3;
    const STORAGE: u32 = 4;
    const DETAIL: u32 = 5;
    let class = layout.class;
    let java8 = linker.classes.target_release() == 8;
    if java8 {
        increment(class, MOD_COUNT, 0, code);
    }
    if indexed {
        check(layout, INDEX, Bounds::Insert, DETAIL, linker, code)?;
    }
    if !java8 {
        increment(class, MOD_COUNT, 0, code);
    }
    code.extend(get(class, SIZE, 0));
    code.push(W::LocalSet(BEFORE));
    if !indexed {
        code.extend([W::LocalGet(BEFORE), W::LocalSet(INDEX)]);
    }
    code.extend([
        W::LocalGet(0),
        W::LocalGet(BEFORE),
        W::I32Const(1),
        W::I32Add,
        W::Call(linker.list_helper(Helper::GrowVector)),
        W::LocalSet(STORAGE),
    ]);
    if indexed {
        code.extend([
            W::LocalGet(STORAGE),
            W::LocalGet(INDEX),
            W::LocalGet(STORAGE),
            W::LocalGet(INDEX),
            W::I32Const(1),
            W::I32Add,
            W::LocalGet(BEFORE),
            W::LocalGet(INDEX),
            W::I32Sub,
            W::Call(arraycopy(linker)?),
        ]);
    }
    // In Java 8, append increments elementCount as part of the array index expression.
    let early_increment = java8 && !indexed;
    if early_increment {
        increment(class, SIZE, 0, code);
    }
    write_element(layout, INDEX, 1, DETAIL, linker, code)?;
    if !early_increment {
        increment(class, SIZE, 0, code);
    }
    if returns {
        code.push(W::I32Const(1));
    }
    let mut locals = vec![ValType::I32, PAYLOAD, PAYLOAD];
    if !indexed {
        locals.insert(0, ValType::I32);
    }
    Ok(locals)
}

fn search<R: Read + Seek>(
    layout: Layout,
    reverse: bool,
    indexed: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const INDEX: u32 = 2;
    if !indexed {
        code.extend([W::LocalGet(0), W::LocalGet(1)]);
        if reverse {
            code.extend(get(layout.class, SIZE, 0));
            code.extend([W::I32Const(1), W::I32Sub]);
        } else {
            code.push(W::I32Const(0));
        }
        code.push(W::Call(call(
            linker,
            Vector,
            if reverse { "lastIndexOf" } else { "indexOf" },
            INDEXED_QUERY,
        )?));
        return Ok(Vec::new());
    }
    if reverse {
        check(layout, INDEX, Bounds::Reverse, 3, linker, code)?;
    } else {
        negative_index(layout, INDEX, 3, linker, code)?;
    }
    let equals = object_equals(linker)?;
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
    ]);
    if reverse {
        code.extend([W::I32Const(0), W::I32LtS]);
    } else {
        code.extend(get(layout.class, SIZE, 0));
        code.push(W::I32GeS);
    }
    code.extend([
        W::BrIf(1),
        W::LocalGet(1),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
    ]);
    layout.element(0, INDEX, code);
    code.extend([W::RefIsNull, W::Else, W::LocalGet(1)]);
    layout.element(0, INDEX, code);
    code.extend([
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
    Ok(vec![PAYLOAD])
}
