//! Live reverse-order views built from the public SortedSet operations.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::{
    java::classfile::{BRIDGE, MethodRef, PUBLIC, SYNTHETIC},
    wasm::bytecode::{
        Body,
        arrays::Helper as ArrayHelper,
        documents::{nonnull, virtual_call},
        exceptions::{self, Builtin, PAYLOAD},
        link::{Linker, NULL_REF},
        sam::{COMPARATOR as COMPARATOR_NAME, CONSUMER},
    },
};

use super::{
    COMPARATOR, Class, Class::*, ITERATOR, NEXT, REMOVE, SEQUENCED_COLLECTION, SEQUENCED_SET,
    SORTED, SORTED_ONE, SORTED_TWO, invoke,
};
use crate::wasm::bytecode::collections::{
    HAS_NEXT,
    list::{self, abstract_methods, reverse::array::finish_typed_array},
    set,
};

const COLLECTION: &str = "(Ljava/util/Collection;)Z";
const TO_ARRAY: &str = "()[Ljava/lang/Object;";
const TYPED_ARRAY: &str = "([Ljava/lang/Object;)[Ljava/lang/Object;";
const GENERATED_ARRAY: &str = "(Ljava/util/function/IntFunction;)[Ljava/lang/Object;";
const SPLITERATOR: &str = "()Ljava/util/Spliterator;";
const EACH: &str = "(Ljava/util/function/Consumer;)V";

const BASE: u32 = 0;
const ORDER: u32 = 1;
const RANGE_ROOT: u32 = 0;
const FIRST: u32 = 1;
const LAST: u32 = 2;
const CURSOR_ROOT: u32 = 0;
const CURSOR_VIEW: u32 = 1;
const PREVIOUS: u32 = 2;
const FILTER_RANGE: u32 = 0;
const FILTER_ITERATOR: u32 = 1;
const FILTER_CACHE: u32 = 2;
const FILTER_FINISHED: u32 = 3;
const FILTER_PREVIOUS: u32 = 4;
const FILTER_REMOVABLE: u32 = 5;

pub(in crate::wasm::bytecode::collections) const VIEW_FIELDS: &[ValType] = &[PAYLOAD; 2];
pub(in crate::wasm::bytecode::collections) const RANGE_FIELDS: &[ValType] = &[PAYLOAD; 3];
pub(in crate::wasm::bytecode::collections) const CURSOR_FIELDS: &[ValType] = &[PAYLOAD; 3];
pub(in crate::wasm::bytecode::collections) const FILTER_FIELDS: &[ValType] =
    &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD, ValType::I32];

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Bounds {
    Head,
    Tail,
    Both,
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Create,
    Bridge,
    Comparator(bool),
    BaseCall(&'static str, &'static str, bool),
    Range(Bounds, bool),
    RangeChange(bool),
    RangeSize,
    RangeEnd(bool),
    Iterator(bool),
    CursorHasNext,
    CursorNext,
    CursorRemove,
    FilterHasNext,
    FilterNext,
    FilterRemove,
    Array(&'static str),
    Spliterator,
    Set(set::Method),
    Text,
    Each,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (SortedSet, "reversed", SORTED) => Self::Create,
        (SortedSet, "reversed", SEQUENCED_SET | SEQUENCED_COLLECTION) => Self::Bridge,
        (ReverseSortedSet | ReverseSortedRange, "comparator", COMPARATOR) => Self::Comparator(class == ReverseSortedRange),
        (ReverseSortedSet, "first", NEXT) => Self::BaseCall("last", NEXT, false),
        (ReverseSortedSet, "last", NEXT) => Self::BaseCall("first", NEXT, false),
        (ReverseSortedSet, "size", "()I") => Self::BaseCall("size", "()I", false),
        (ReverseSortedSet, "isEmpty", "()Z") => Self::BaseCall("isEmpty", "()Z", false),
        (ReverseSortedSet, "clear", "()V") => Self::BaseCall("clear", "()V", false),
        (ReverseSortedSet, "contains", REMOVE) => Self::BaseCall("contains", REMOVE, true),
        (ReverseSortedSet, "remove", REMOVE) => Self::BaseCall("remove", REMOVE, true),
        (ReverseSortedSet, "containsAll", COLLECTION) => Self::BaseCall("containsAll", COLLECTION, true),
        (ReverseSortedSet, "addAll", COLLECTION) => Self::BaseCall("addAll", COLLECTION, true),
        (ReverseSortedSet, "removeAll", COLLECTION) => Self::BaseCall("removeAll", COLLECTION, true),
        (ReverseSortedSet, "retainAll", COLLECTION) => Self::BaseCall("retainAll", COLLECTION, true),
        (ReverseSortedSet, "add", REMOVE) => Self::BaseCall("add", REMOVE, true),
        (ReverseSortedSet, "equals", REMOVE) => Self::Set(set::Method::AbstractEquals),
        (ReverseSortedSet, "hashCode", "()I") => Self::Set(set::Method::AbstractHash),
        (ReverseSortedSet, "toString", "()Ljava/lang/String;") => Self::Text,
        (ReverseSortedSet, "forEach", EACH) => Self::Each,
        (ReverseSortedSet, "toArray", TO_ARRAY) => Self::Array(TO_ARRAY),
        (ReverseSortedSet, "toArray", TYPED_ARRAY) => Self::Array(TYPED_ARRAY),
        (ReverseSortedSet, "toArray", GENERATED_ARRAY) => Self::Array(GENERATED_ARRAY),
        (ReverseSortedSet, "spliterator", SPLITERATOR) => Self::Spliterator,
        (ReverseSortedSet | ReverseSortedRange, "headSet", SORTED_ONE) => Self::Range(Bounds::Head, class == ReverseSortedRange),
        (ReverseSortedSet | ReverseSortedRange, "tailSet", SORTED_ONE) => Self::Range(Bounds::Tail, class == ReverseSortedRange),
        (ReverseSortedSet | ReverseSortedRange, "subSet", SORTED_TWO) => Self::Range(Bounds::Both, class == ReverseSortedRange),
        (ReverseSortedSet | ReverseSortedRange, "iterator", ITERATOR) => Self::Iterator(class == ReverseSortedRange),
        (ReverseSortedRange, "add" | "remove", REMOVE) => Self::RangeChange(name == "add"),
        (ReverseSortedRange, "size", "()I") => Self::RangeSize,
        (ReverseSortedRange, "first" | "last", NEXT) => Self::RangeEnd(name == "last"),
        (ReverseSortedIterator, "hasNext", HAS_NEXT) => Self::CursorHasNext,
        (ReverseSortedIterator, "next", NEXT) => Self::CursorNext,
        (ReverseSortedIterator, "remove", "()V") => Self::CursorRemove,
        (ReverseSortedRangeIterator, "hasNext", HAS_NEXT) => Self::FilterHasNext,
        (ReverseSortedRangeIterator, "next", NEXT) => Self::FilterNext,
        (ReverseSortedRangeIterator, "remove", "()V") => Self::FilterRemove,
    }

    pub(super) fn access(self) -> u16 {
        PUBLIC
            | if matches!(self, Self::Bridge) {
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
            Self::Set(method) => return method.emit(class, linker, code),
            Self::Text => {
                abstract_methods::Method::Text.emit_instructions(class, linker, &mut code)?
            }
            Self::Create => {
                let view = instance(ReverseSortedSet, linker);
                code.extend([
                    W::LocalGet(0),
                    W::RefTestNonNull(HeapType::Concrete(view)),
                    W::If(BlockType::Empty),
                ]);
                code.extend(list::get(view, BASE, 0));
                code.extend([
                    W::Return,
                    W::End,
                    W::LocalGet(0),
                    W::LocalGet(0),
                    W::Call(invoke(SortedSet, "comparator", COMPARATOR, linker)?),
                    W::Call(static_call(
                        class,
                        Collections,
                        "reverseOrder",
                        "(Ljava/util/Comparator;)Ljava/util/Comparator;",
                        linker,
                    )?),
                    W::StructNew(view),
                ]);
                Vec::new()
            }
            Self::Bridge => {
                code.extend([
                    W::LocalGet(0),
                    W::Call(invoke(SortedSet, "reversed", SORTED, linker)?),
                ]);
                Vec::new()
            }
            Self::Comparator(range) => {
                order(range, class, 0, linker, &mut code);
                Vec::new()
            }
            Self::BaseCall(name, descriptor, has_argument) => {
                code.extend(list::get(class, BASE, 0));
                if has_argument {
                    code.push(W::LocalGet(1));
                }
                code.push(W::Call(invoke(SortedSet, name, descriptor, linker)?));
                Vec::new()
            }
            Self::Range(bounds, parent) => {
                range(bounds, parent, class, linker, &mut code)?;
                Vec::new()
            }
            Self::RangeChange(add) => {
                require_in_range(class, 0, 1, add, linker, &mut code)?;
                root_base(class, 0, linker, &mut code);
                code.extend([
                    W::LocalGet(1),
                    W::Call(invoke(
                        Set,
                        if add { "add" } else { "remove" },
                        REMOVE,
                        linker,
                    )?),
                ]);
                Vec::new()
            }
            Self::RangeSize | Self::RangeEnd(_) | Self::Each => walk(self, linker, &mut code)?,
            Self::Iterator(range) => {
                if range {
                    code.push(W::LocalGet(0));
                    root_base(class, 0, linker, &mut code);
                } else {
                    code.extend(list::get(class, BASE, 0));
                }
                code.extend([W::LocalTee(1), W::LocalGet(1), W::RefNull(NULL_REF)]);
                code.push(W::StructNew(instance(ReverseSortedIterator, linker)));
                if range {
                    code.extend([
                        W::RefNull(NULL_REF),
                        W::I32Const(0),
                        W::RefNull(NULL_REF),
                        W::I32Const(0),
                        W::StructNew(instance(ReverseSortedRangeIterator, linker)),
                    ]);
                }
                vec![PAYLOAD]
            }
            Self::CursorHasNext | Self::CursorNext | Self::CursorRemove => {
                cursor(self, class, linker, &mut code)?
            }
            Self::FilterHasNext | Self::FilterNext | Self::FilterRemove => {
                filter(self, class, linker, &mut code)?
            }
            Self::Array(descriptor) => to_array(descriptor, class, linker, &mut code)?,
            Self::Spliterator => {
                code.extend([
                    W::LocalGet(0),
                    W::I32Const(0x10), // Spliterator.ORDERED
                    W::Call(static_call(
                        class,
                        Spliterators,
                        "spliterator",
                        "(Ljava/util/Collection;I)Ljava/util/Spliterator;",
                        linker,
                    )?),
                ]);
                Vec::new()
            }
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

fn instance<R: Read + Seek>(class: Class, linker: &mut Linker<R>) -> u32 {
    linker.builtin_instance(Builtin::Collections(class))
}

fn static_call<R: Read + Seek>(
    from: u32,
    owner: Class,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    linker.call(
        from,
        &MethodRef {
            class: owner.name().into(),
            name: name.into(),
            descriptor: descriptor.into(),
        },
        false,
    )
}

fn to_array<R: Read + Seek>(
    descriptor: &str,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    code.extend(list::get(class, BASE, 0));
    if descriptor == TYPED_ARRAY {
        nonnull(1, linker, code);
        code.extend([
            W::LocalGet(1),
            W::I32Const(0),
            W::Call(linker.array_helper(ArrayHelper::NewLike)),
        ]);
    } else if descriptor == GENERATED_ARRAY {
        code.push(W::LocalGet(1));
    }
    code.extend([
        W::Call(invoke(Collection, "toArray", descriptor, linker)?),
        W::Call(linker.list_helper(list::Helper::ReverseArray)),
    ]);
    if descriptor == TYPED_ARRAY {
        finish_typed_array(true, linker, code)
    } else {
        Ok(Vec::new())
    }
}

fn range<R: Read + Seek>(
    bounds: Bounds,
    bounded: bool,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if bounded {
        require_in_range(class, 0, 1, true, linker, code)?;
        if matches!(bounds, Bounds::Both) {
            require_in_range(class, 0, 2, true, linker, code)?;
            order(true, class, 0, linker, code);
            code.extend([
                W::LocalGet(1),
                W::LocalGet(2),
                W::Call(compare(linker)?),
                W::I32Const(0),
                W::I32GtS,
                W::If(BlockType::Empty),
            ]);
            code.extend(exceptions::throw_new(
                linker.exception(Builtin::IllegalArgumentException),
            ));
            code.push(W::End);
        }
        code.extend(list::get(class, RANGE_ROOT, 0));
    } else {
        code.push(W::LocalGet(0));
    }
    match bounds {
        Bounds::Head => {
            if bounded {
                code.extend(list::get(class, FIRST, 0));
            } else {
                code.push(W::RefNull(NULL_REF));
            }
            code.push(W::LocalGet(1));
        }
        Bounds::Both => code.extend([W::LocalGet(1), W::LocalGet(2)]),
        Bounds::Tail if bounded => {
            code.push(W::LocalGet(1));
            code.extend(list::get(class, LAST, 0));
        }
        Bounds::Tail => code.extend([W::LocalGet(1), W::RefNull(NULL_REF)]),
    }
    code.push(W::StructNew(instance(ReverseSortedRange, linker)));
    Ok(())
}

fn order<R: Read + Seek>(
    range: bool,
    class: u32,
    receiver: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    if range {
        root_field(class, receiver, ORDER, linker, code);
    } else {
        code.extend(list::get(class, ORDER, receiver));
    }
}

fn root_base<R: Read + Seek>(
    class: u32,
    receiver: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    root_field(class, receiver, BASE, linker, code);
}

fn root_field<R: Read + Seek>(
    class: u32,
    receiver: u32,
    field: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let view = instance(ReverseSortedSet, linker);
    code.extend(list::get(class, RANGE_ROOT, receiver));
    code.extend([
        list::cast(view),
        W::StructGet {
            struct_type_index: view,
            field_index: field,
        },
    ]);
}

fn compare<R: Read + Seek>(linker: &mut Linker<R>) -> Result<u32> {
    virtual_call(
        Builtin::Sam(COMPARATOR_NAME),
        "compare",
        "(Ljava/lang/Object;Ljava/lang/Object;)I",
        linker,
    )
}

fn admits_bound<R: Read + Seek>(
    class: u32,
    receiver: u32,
    element: u32,
    bound: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend(list::get(class, bound, receiver));
    code.extend([
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(1),
        W::Else,
    ]);
    order(true, class, receiver, linker, code);
    code.push(W::LocalGet(element));
    code.extend(list::get(class, bound, receiver));
    code.extend([
        W::Call(compare(linker)?),
        W::I32Const(0),
        if bound == FIRST { W::I32GeS } else { W::I32LtS },
        W::End,
    ]);
    Ok(())
}

fn require_in_range<R: Read + Seek>(
    class: u32,
    receiver: u32,
    element: u32,
    required: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    admits_bound(class, receiver, element, FIRST, linker, code)?;
    code.push(W::If(BlockType::Result(ValType::I32)));
    admits_bound(class, receiver, element, LAST, linker, code)?;
    code.extend([
        W::Else,
        W::I32Const(0),
        W::End,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    if required {
        code.extend(exceptions::throw_new(
            linker.exception(Builtin::IllegalArgumentException),
        ));
    } else {
        code.extend([W::I32Const(0), W::Return]);
    }
    code.push(W::End);
    Ok(())
}

fn walk<R: Read + Seek>(
    method: Method,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let each = matches!(method, Method::Each);
    let cursor = if each { 2 } else { 1 };
    let result = cursor + 1;
    let make = invoke(Collection, "iterator", ITERATOR, linker)?;
    let next = invoke(Iterator, "next", NEXT, linker)?;
    let more = invoke(Iterator, "hasNext", HAS_NEXT, linker)?;
    code.extend([W::LocalGet(0), W::Call(make)]);
    if matches!(method, Method::RangeEnd(false)) {
        code.push(W::Call(next));
        return Ok(Vec::new());
    }
    code.push(W::LocalSet(cursor));
    let last = matches!(method, Method::RangeEnd(true));
    if last {
        code.extend([W::LocalGet(cursor), W::Call(next), W::LocalSet(result)]);
    }
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(cursor),
        W::Call(more),
        W::I32Eqz,
        W::BrIf(1),
    ]);
    if each {
        code.push(W::LocalGet(1));
    }
    code.extend([W::LocalGet(cursor), W::Call(next)]);
    if each {
        code.push(W::Call(virtual_call(
            Builtin::Sam(CONSUMER),
            "accept",
            "(Ljava/lang/Object;)V",
            linker,
        )?));
    } else if last {
        code.push(W::LocalSet(result));
    } else {
        code.extend([
            W::Drop,
            W::LocalGet(result),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(result),
        ]);
    }
    code.extend([W::Br(0), W::End, W::End]);
    if each {
        Ok(vec![PAYLOAD])
    } else {
        code.push(W::LocalGet(result));
        Ok(vec![PAYLOAD, if last { PAYLOAD } else { ValType::I32 }])
    }
}

fn cursor<R: Read + Seek>(
    method: Method,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let empty = invoke(Collection, "isEmpty", HAS_NEXT, linker)?;
    match method {
        Method::CursorHasNext => {
            code.extend(list::get(class, CURSOR_VIEW, 0));
            code.extend([W::Call(empty), W::I32Eqz]);
            Ok(Vec::new())
        }
        Method::CursorNext => {
            code.extend(list::get(class, CURSOR_VIEW, 0));
            code.extend([W::Call(empty), W::If(BlockType::Empty)]);
            code.extend(exceptions::throw_new(
                linker.exception(Builtin::NoSuchElementException),
            ));
            code.extend([W::End, W::LocalGet(0), list::cast(class)]);
            code.extend(list::get(class, CURSOR_VIEW, 0));
            code.extend([
                W::Call(invoke(SortedSet, "last", NEXT, linker)?),
                W::LocalTee(1),
                list::set(class, PREVIOUS),
                W::LocalGet(0),
                list::cast(class),
            ]);
            code.extend(list::get(class, CURSOR_ROOT, 0));
            code.extend([
                W::LocalGet(1),
                W::Call(invoke(SortedSet, "headSet", SORTED_ONE, linker)?),
                list::set(class, CURSOR_VIEW),
                W::LocalGet(1),
            ]);
            Ok(vec![PAYLOAD])
        }
        Method::CursorRemove => {
            code.extend(list::get(class, PREVIOUS, 0));
            code.extend([W::LocalTee(1), W::RefIsNull, W::If(BlockType::Empty)]);
            code.extend(exceptions::throw_new(
                linker.exception(Builtin::IllegalStateException),
            ));
            code.push(W::End);
            code.extend(list::get(class, CURSOR_ROOT, 0));
            code.extend([
                W::LocalGet(1),
                W::Call(invoke(Set, "remove", REMOVE, linker)?),
                W::Drop,
                W::LocalGet(0),
                list::cast(class),
                W::RefNull(NULL_REF),
                list::set(class, PREVIOUS),
            ]);
            Ok(vec![PAYLOAD])
        }
        _ => unreachable!("reverse sorted set iterator operation"),
    }
}

fn filter<R: Read + Seek>(
    method: Method,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const VALUE: u32 = 1;
    if matches!(method, Method::FilterRemove) {
        // hasNext may already have advanced the underlying iterator. Remove
        // the element actually returned by next, preserving any lookahead.
        code.extend(list::get(class, FILTER_REMOVABLE, 0));
        code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
        code.extend(exceptions::throw_new(
            linker.exception(Builtin::IllegalStateException),
        ));
        code.push(W::End);
        code.extend(list::get(class, FILTER_RANGE, 0));
        code.extend(list::get(class, FILTER_PREVIOUS, 0));
        code.extend([
            W::Call(invoke(Set, "remove", REMOVE, linker)?),
            W::Drop,
            W::LocalGet(0),
            list::cast(class),
            W::RefNull(NULL_REF),
            list::set(class, FILTER_PREVIOUS),
            W::LocalGet(0),
            list::cast(class),
            W::I32Const(0),
            list::set(class, FILTER_REMOVABLE),
        ]);
        return Ok(Vec::new());
    }
    if matches!(method, Method::FilterNext) {
        code.extend([
            W::LocalGet(0),
            W::Call(invoke(Iterator, "hasNext", HAS_NEXT, linker)?),
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        code.extend(exceptions::throw_new(
            linker.exception(Builtin::NoSuchElementException),
        ));
        code.push(W::End);
        code.extend(list::get(class, FILTER_CACHE, 0));
        code.extend([
            W::LocalSet(VALUE),
            W::LocalGet(0),
            list::cast(class),
            W::RefNull(NULL_REF),
            list::set(class, FILTER_CACHE),
            W::LocalGet(0),
            list::cast(class),
            W::LocalGet(VALUE),
            list::set(class, FILTER_PREVIOUS),
            W::LocalGet(0),
            list::cast(class),
            W::I32Const(1),
            list::set(class, FILTER_REMOVABLE),
            W::LocalGet(VALUE),
        ]);
        return Ok(vec![PAYLOAD]);
    }
    const RANGE: u32 = 2;
    code.extend(list::get(class, FILTER_FINISHED, 0));
    code.extend([W::If(BlockType::Empty), W::I32Const(0), W::Return, W::End]);
    code.extend(list::get(class, FILTER_CACHE, 0));
    code.extend([
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(1),
        W::Return,
        W::End,
    ]);
    code.extend(list::get(class, FILTER_RANGE, 0));
    code.extend([
        W::LocalSet(RANGE),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
    ]);
    code.extend(list::get(class, FILTER_ITERATOR, 0));
    code.extend([
        W::Call(invoke(Iterator, "hasNext", HAS_NEXT, linker)?),
        W::I32Eqz,
        W::BrIf(1),
    ]);
    code.extend(list::get(class, FILTER_ITERATOR, 0));
    code.extend([
        W::Call(invoke(Iterator, "next", NEXT, linker)?),
        W::LocalSet(VALUE),
    ]);
    let range = instance(ReverseSortedRange, linker);
    admits_bound(range, RANGE, VALUE, FIRST, linker, code)?;
    code.extend([W::I32Eqz, W::BrIf(0)]);
    admits_bound(range, RANGE, VALUE, LAST, linker, code)?;
    code.extend([
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        list::cast(class),
        W::I32Const(1),
        list::set(class, FILTER_FINISHED),
        W::I32Const(0),
        W::Return,
        W::End,
        W::LocalGet(0),
        list::cast(class),
        W::LocalGet(VALUE),
        list::set(class, FILTER_CACHE),
        W::I32Const(1),
        W::Return,
        W::End,
        W::End,
        W::I32Const(0),
    ]);
    Ok(vec![PAYLOAD; 2])
}
