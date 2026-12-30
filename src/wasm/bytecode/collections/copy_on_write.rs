//! Copy-on-write lists publish complete, immutable WasmGC array snapshots.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::{
    java::classfile::MethodRef,
    wasm::bytecode::{
        Body, concat,
        documents::{nonnull, virtual_call},
        exceptions::{self, Builtin, PAYLOAD, TAG},
        link::Linker,
        monitor,
    },
};

use super::{
    CONSUMER, Class,
    Class::*,
    HAS_NEXT, ITERATOR, NEXT,
    empty::{REMOVE_IF, REPLACE_ALL, SORT, TYPED_ARRAY},
    list::{self, abstract_methods, cast, decimal, get, set, throw_message},
    set::call,
    spliterators,
};

pub(in crate::wasm::bytecode) const SNAPSHOT: u32 = 0;
pub(in crate::wasm::bytecode) const LOCK: u32 = 1;
const CURSOR: u32 = 1;
const COLLECTION: &str = "(Ljava/util/Collection;)Z";
const COLLECTION_AT: &str = "(ILjava/util/Collection;)Z";
const QUERY: &str = "(Ljava/lang/Object;)Z";
const INDEX: &str = "(Ljava/lang/Object;)I";
const INDEX_START: &str = "(Ljava/lang/Object;I)I";
const GET: &str = "(I)Ljava/lang/Object;";
const SET: &str = "(ILjava/lang/Object;)Ljava/lang/Object;";
const ADD_AT: &str = "(ILjava/lang/Object;)V";
const ITERATE: &str = "()Ljava/util/ListIterator;";
const ITERATE_AT: &str = "(I)Ljava/util/ListIterator;";
const EACH: &str = "(Ljava/util/function/Consumer;)V";
const TO_ARRAY: &str = "()[Ljava/lang/Object;";
const SPLIT: &str = "()Ljava/util/Spliterator;";

pub(super) const FIELDS: &[ValType] = &[PAYLOAD, PAYLOAD];
pub(super) const ITERATOR_FIELDS: &[ValType] = &[PAYLOAD, ValType::I32];

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Input {
    Empty,
    Array,
    Collection,
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Initialize(Input),
    View(View),
    Size(bool),
    Get,
    Set,
    Add(bool),
    AddIfAbsent,
    Remove(bool),
    Clear,
    Find {
        reverse: bool,
        indexed: bool,
        contains: bool,
    },
    AddAll {
        indexed: bool,
        absent: bool,
    },
    Read(&'static str, &'static str),
    Bulk(&'static str, &'static str, bool),
    ListMethod(abstract_methods::Method),
    ToArray,
    Text,
    Clone,
    Iterator(bool),
    Spliterator,
    Traverse(Traversal),
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Traversal {
    HasNext,
    HasPrevious,
    Next(bool),
    Index(bool),
    ForEach,
    Unsupported,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (CopyOnWriteArrayList, "<init>", "()V") => Self::Initialize(Input::Empty),
        (CopyOnWriteArrayList, "<init>", "([Ljava/lang/Object;)V") => Self::Initialize(Input::Array),
        (CopyOnWriteArrayList, "<init>", "(Ljava/util/Collection;)V") => Self::Initialize(Input::Collection),
        (CopyOnWriteArrayList | CopyOnWriteSubList, "subList", "(II)Ljava/util/List;") => Self::View(View::Create(class == CopyOnWriteSubList)),
        (CopyOnWriteSubList, "size", "()I") => Self::View(View::Size),
        (CopyOnWriteSubList, "get", GET) => Self::View(View::Index("get", GET, 0)),
        (CopyOnWriteSubList, "set", SET) => Self::View(View::Index("set", SET, 0)),
        (CopyOnWriteSubList, "remove", GET) => Self::View(View::Index("remove", GET, -1)),
        (CopyOnWriteSubList, "add", ADD_AT) => Self::View(View::Index("add", ADD_AT, 1)),
        (CopyOnWriteSubList, "add", QUERY) => Self::View(View::Append),
        (CopyOnWriteSubList, "remove", QUERY) => Self::View(View::Filter("remove", QUERY)),
        (CopyOnWriteSubList, "removeIf", REMOVE_IF) => Self::View(View::Filter("removeIf", REMOVE_IF)),
        (CopyOnWriteSubList, "removeAll", COLLECTION) => Self::View(View::Filter("removeAll", COLLECTION)),
        (CopyOnWriteSubList, "retainAll", COLLECTION) => Self::View(View::Filter("retainAll", COLLECTION)),
        (CopyOnWriteSubList, "clear", "()V") => Self::View(View::Clear),
        (CopyOnWriteSubList, "iterator", ITERATOR) => Self::View(View::Iterator(false)),
        (CopyOnWriteSubList, "listIterator", ITERATE | ITERATE_AT) => Self::View(View::Iterator(descriptor == ITERATE_AT)),
        (CopyOnWriteArrayList, "size", "()I") => Self::Size(false),
        (CopyOnWriteArrayList, "isEmpty", "()Z") => Self::Size(true),
        (CopyOnWriteArrayList, "get", GET) => Self::Get,
        (CopyOnWriteArrayList, "set", SET) => Self::Set,
        (CopyOnWriteArrayList, "add", QUERY | ADD_AT) => Self::Add(descriptor == ADD_AT),
        (CopyOnWriteArrayList, "addIfAbsent", QUERY) => Self::AddIfAbsent,
        (CopyOnWriteArrayList, "remove", GET | QUERY) => Self::Remove(descriptor == GET),
        (CopyOnWriteArrayList, "clear", "()V") => Self::Clear,
        (CopyOnWriteArrayList, "contains", QUERY) => Self::Find { reverse: false, indexed: false, contains: true },
        (CopyOnWriteArrayList, "indexOf" | "lastIndexOf", INDEX | INDEX_START) =>
            Self::Find { reverse: name == "lastIndexOf", indexed: descriptor == INDEX_START, contains: false },
        (CopyOnWriteArrayList, "addAll", COLLECTION | COLLECTION_AT) =>
            Self::AddAll { indexed: descriptor == COLLECTION_AT, absent: false },
        (CopyOnWriteArrayList, "addAllAbsent", "(Ljava/util/Collection;)I") =>
            Self::AddAll { indexed: false, absent: true },
        (CopyOnWriteArrayList, "containsAll", COLLECTION) => Self::Read("containsAll", COLLECTION),
        (CopyOnWriteArrayList, "forEach", EACH) => Self::Read("forEach", EACH),
        (CopyOnWriteArrayList, "toArray", TYPED_ARRAY) => Self::Read("toArray", TYPED_ARRAY),
        (CopyOnWriteArrayList, "toArray", TO_ARRAY) => Self::ToArray,
        (CopyOnWriteArrayList, "toString", "()Ljava/lang/String;") => Self::Text,
        (CopyOnWriteArrayList, "equals", QUERY) => Self::ListMethod(abstract_methods::Method::Equals),
        (CopyOnWriteArrayList, "hashCode", "()I") => Self::ListMethod(abstract_methods::Method::Hash),
        (CopyOnWriteArrayList, "removeAll", COLLECTION) => Self::Bulk("removeAll", COLLECTION, true),
        (CopyOnWriteArrayList, "retainAll", COLLECTION) => Self::Bulk("retainAll", COLLECTION, true),
        (CopyOnWriteArrayList, "removeIf", REMOVE_IF) => Self::Bulk("removeIf", REMOVE_IF, true),
        (CopyOnWriteArrayList, "replaceAll", REPLACE_ALL) => Self::Bulk("replaceAll", REPLACE_ALL, false),
        (CopyOnWriteArrayList, "sort", SORT) => Self::Bulk("sort", SORT, false),
        (CopyOnWriteArrayList, "clone", NEXT) => Self::Clone,
        (CopyOnWriteArrayList, "iterator", ITERATOR) => Self::Iterator(false),
        (CopyOnWriteArrayList, "listIterator", ITERATE | ITERATE_AT) => Self::Iterator(descriptor == ITERATE_AT),
        (CopyOnWriteArrayList, "spliterator", SPLIT) => Self::Spliterator,
        (CopyOnWriteIterator, "hasNext", HAS_NEXT) => Self::Traverse(Traversal::HasNext),
        (CopyOnWriteIterator, "hasPrevious", HAS_NEXT) => Self::Traverse(Traversal::HasPrevious),
        (CopyOnWriteIterator, "next" | "previous", NEXT) => Self::Traverse(Traversal::Next(name == "previous")),
        (CopyOnWriteIterator, "nextIndex" | "previousIndex", "()I") => Self::Traverse(Traversal::Index(name == "previousIndex")),
        (CopyOnWriteIterator, "remove", "()V") => Self::Traverse(Traversal::Unsupported),
        (CopyOnWriteIterator, "add" | "set", "(Ljava/lang/Object;)V") => Self::Traverse(Traversal::Unsupported),
        (CopyOnWriteIterator, "forEachRemaining", EACH) => Self::Traverse(Traversal::ForEach),
    }

    pub(super) fn locks(self) -> bool {
        matches!(
            self,
            Self::View(_)
                | Self::Set
                | Self::Add(_)
                | Self::Remove(true)
                | Self::Clear
                | Self::Bulk(..)
        )
    }

    fn parameters(self) -> u32 {
        match self {
            Self::View(View::Create(_) | View::Index(_, ADD_AT | SET, _)) => 3,
            Self::View(View::Size | View::Clear | View::Iterator(false)) => 1,
            Self::Set
            | Self::Add(true)
            | Self::Find { indexed: true, .. }
            | Self::AddAll { indexed: true, .. } => 3,
            Self::Initialize(Input::Empty)
            | Self::Size(_)
            | Self::Clear
            | Self::Clone
            | Self::Iterator(false)
            | Self::ToArray
            | Self::Text
            | Self::Spliterator
            | Self::Traverse(
                Traversal::HasNext
                | Traversal::HasPrevious
                | Traversal::Index(_)
                | Traversal::Next(_),
            ) => 1,
            _ => 2,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let layout = Layout {
            class,
            array: list::arrays(linker)?,
            array_class: linker.classes.load("[Ljava/lang/Object;")?,
        };
        let mut locals = Locals::new(self.parameters());
        match self {
            Self::View(view) => view.emit(layout, &mut locals, linker, &mut code)?,
            Self::Initialize(input) => {
                let private_lock = linker.builtin_instance(Builtin::Object);
                code.extend([
                    W::LocalGet(0),
                    cast(class),
                    W::StructNewDefault(private_lock),
                    set(class, LOCK),
                ]);
                let elements = match input {
                    Input::Empty => {
                        code.extend([W::I32Const(0), W::ArrayNewDefault(layout.array_class)]);
                        None
                    }
                    Input::Array => {
                        nonnull(1, linker, &mut code);
                        Some(1)
                    }
                    Input::Collection => Some(collection_array(1, &mut locals, linker, &mut code)?),
                };
                if let Some(elements) = elements {
                    let count = layout.length_local(elements, &mut locals, &mut code);
                    let copy = layout.copy(elements, count, &mut locals, &mut code);
                    code.push(W::LocalGet(copy));
                }
                let value = locals.reference();
                code.push(W::LocalSet(value));
                layout.publish(value, &mut code);
            }
            Self::Size(empty) => {
                code.extend(get(class, SNAPSHOT, 0));
                code.extend([cast(layout.array), W::ArrayLen]);
                if empty {
                    code.push(W::I32Eqz);
                }
            }
            Self::Get | Self::Set | Self::Remove(true) => {
                let elements = layout.snapshot(&mut locals, &mut code);
                let count = layout.length_local(elements, &mut locals, &mut code);
                bounds(1, count, Bounds::Element, &mut locals, linker, &mut code)?;
                let old = locals.reference();
                layout.element(elements, 1, &mut code);
                code.push(W::LocalSet(old));
                if matches!(self, Self::Set) {
                    code.extend([
                        W::LocalGet(old),
                        W::LocalGet(2),
                        W::RefEq,
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                    ]);
                    let copy = layout.copy(elements, count, &mut locals, &mut code);
                    code.extend([
                        W::LocalGet(copy),
                        cast(layout.array),
                        W::LocalGet(1),
                        W::LocalGet(2),
                        W::ArraySet(layout.array),
                    ]);
                    layout.publish(copy, &mut code);
                    code.push(W::End);
                } else if matches!(self, Self::Remove(true)) {
                    layout.remove(elements, count, 1, &mut locals, &mut code);
                }
                code.push(W::LocalGet(old));
            }
            Self::Add(indexed) => {
                let elements = layout.snapshot(&mut locals, &mut code);
                let count = layout.length_local(elements, &mut locals, &mut code);
                let index = if indexed {
                    bounds(1, count, Bounds::Insert, &mut locals, linker, &mut code)?;
                    1
                } else {
                    count
                };
                append_one(
                    layout,
                    elements,
                    count,
                    index,
                    if indexed { 2 } else { 1 },
                    &mut locals,
                    &mut code,
                );
                if !indexed {
                    code.push(W::I32Const(1));
                }
            }
            Self::AddIfAbsent | Self::Remove(false) => {
                update_matching(self, layout, &mut locals, linker, &mut code)?;
            }
            Self::Find {
                reverse,
                indexed,
                contains,
            } => {
                let elements = layout.snapshot(&mut locals, &mut code);
                let count = layout.length_local(elements, &mut locals, &mut code);
                let index = locals.integer();
                let start = if indexed {
                    W::LocalGet(2)
                } else if reverse {
                    code.extend([
                        W::LocalGet(count),
                        W::I32Const(1),
                        W::I32Sub,
                        W::LocalSet(index),
                    ]);
                    W::LocalGet(index)
                } else {
                    W::I32Const(0)
                };
                code.extend([start, W::LocalSet(index)]);
                find(
                    layout,
                    elements,
                    count,
                    1,
                    index,
                    reverse,
                    indexed,
                    &mut locals,
                    linker,
                    &mut code,
                )?;
                code.push(W::LocalGet(index));
                if contains {
                    code.extend([W::I32Const(0), W::I32GeS]);
                }
            }
            Self::AddAll { indexed, absent } => {
                add_all(layout, indexed, absent, &mut locals, linker, &mut code)?;
            }
            Self::Clear => {
                let empty = locals.reference();
                code.extend([
                    W::I32Const(0),
                    W::ArrayNewDefault(layout.array_class),
                    W::LocalSet(empty),
                ]);
                layout.publish(empty, &mut code);
            }
            Self::ToArray | Self::Text => {
                let elements = layout.snapshot(&mut locals, &mut code);
                if matches!(self, Self::Text) {
                    code.extend([
                        W::LocalGet(elements),
                        W::Call(direct(
                            linker,
                            Builtin::Streams(crate::wasm::bytecode::streams::Class::Arrays),
                            "toString",
                            "([Ljava/lang/Object;)Ljava/lang/String;",
                        )?),
                    ]);
                } else {
                    let count = layout.length_local(elements, &mut locals, &mut code);
                    let copy = layout.copy(elements, count, &mut locals, &mut code);
                    code.push(W::LocalGet(copy));
                }
            }
            Self::Read(name, descriptor) => {
                let elements = layout.snapshot(&mut locals, &mut code);
                let count = layout.length_local(elements, &mut locals, &mut code);
                array_list_view(elements, count, linker, &mut code);
                code.extend([
                    W::LocalGet(1),
                    W::Call(call(linker, ArrayList, name, descriptor)?),
                ]);
            }
            Self::Bulk(name, descriptor, removes) => {
                bulk(
                    layout,
                    name,
                    descriptor,
                    removes,
                    &mut locals,
                    linker,
                    &mut code,
                )?;
            }
            Self::ListMethod(method) => {
                let locals = method.emit_instructions(class, linker, &mut code)?;
                code.push(W::End);
                return Ok(Body::new(locals, code));
            }
            Self::Clone => {
                let copy = locals.reference();
                code.extend([
                    W::LocalGet(0),
                    W::Call(linker.object_clone()),
                    W::LocalTee(copy),
                    cast(class),
                    W::StructNewDefault(linker.builtin_instance(Builtin::Object)),
                    set(class, LOCK),
                    W::LocalGet(copy),
                ]);
            }
            Self::Iterator(indexed) => {
                let elements = layout.snapshot(&mut locals, &mut code);
                if indexed {
                    let count = layout.length_local(elements, &mut locals, &mut code);
                    bounds(1, count, Bounds::Cursor, &mut locals, linker, &mut code)?;
                }
                code.extend([
                    W::LocalGet(elements),
                    if indexed {
                        W::LocalGet(1)
                    } else {
                        W::I32Const(0)
                    },
                    W::StructNew(
                        linker.builtin_instance(Builtin::Collections(CopyOnWriteIterator)),
                    ),
                ]);
            }
            Self::Spliterator => {
                code.extend(get(class, SNAPSHOT, 0));
                code.extend([
                    W::I32Const(spliterators::ORDERED | 0x400), // IMMUTABLE
                    W::Call(direct(
                        linker,
                        Builtin::Collections(Spliterators),
                        "spliterator",
                        "([Ljava/lang/Object;I)Ljava/util/Spliterator;",
                    )?),
                ]);
            }
            Self::Traverse(operation) => {
                traverse(operation, layout, &mut locals, linker, &mut code)?
            }
        }
        code.push(W::End);
        Ok(Body::new(locals.types, code))
    }
}

struct Locals {
    parameters: u32,
    types: Vec<ValType>,
}

impl Locals {
    fn new(parameters: u32) -> Self {
        Self {
            parameters,
            types: Vec::new(),
        }
    }

    fn add(&mut self, ty: ValType) -> u32 {
        let index = self.parameters + self.types.len() as u32;
        self.types.push(ty);
        index
    }

    fn integer(&mut self) -> u32 {
        self.add(ValType::I32)
    }

    fn reference(&mut self) -> u32 {
        self.add(PAYLOAD)
    }
}

struct WriteLock {
    lock: u32,
    caught: u32,
    result: u32,
    exit: u32,
}

impl WriteLock {
    fn enter<R: Read + Seek>(
        class: u32,
        locals: &mut Locals,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Self {
        let lock = locals.reference();
        code.extend(get(class, LOCK, 0));
        code.extend([
            W::LocalTee(lock),
            W::Call(linker.monitor(monitor::Operation::Enter)),
            W::Block(BlockType::Empty),
        ]);
        exceptions::open_catch(code);
        Self {
            lock,
            caught: locals.reference(),
            result: locals.integer(),
            exit: linker.monitor(monitor::Operation::Exit),
        }
    }

    fn finish(self, code: &mut Vec<W<'static>>) {
        code.extend([W::LocalSet(self.result), W::Br(2)]);
        exceptions::close_catch(code);
        code.extend([
            W::LocalSet(self.caught),
            W::LocalGet(self.lock),
            W::Call(self.exit),
            W::LocalGet(self.caught),
            W::Throw(TAG),
            W::End,
            W::LocalGet(self.lock),
            W::Call(self.exit),
            W::LocalGet(self.result),
        ]);
    }
}

#[derive(Clone, Copy)]
struct Layout {
    class: u32,
    array: u32,
    array_class: u32,
}

impl Layout {
    fn snapshot(self, locals: &mut Locals, code: &mut Vec<W<'static>>) -> u32 {
        let elements = locals.reference();
        code.extend(get(self.class, SNAPSHOT, 0));
        code.push(W::LocalSet(elements));
        elements
    }

    fn publish(self, elements: u32, code: &mut Vec<W<'static>>) {
        code.extend([
            W::LocalGet(0),
            cast(self.class),
            W::LocalGet(elements),
            set(self.class, SNAPSHOT),
        ]);
    }

    fn length_local(self, elements: u32, locals: &mut Locals, code: &mut Vec<W<'static>>) -> u32 {
        let length = locals.integer();
        code.extend([
            W::LocalGet(elements),
            cast(self.array),
            W::ArrayLen,
            W::LocalSet(length),
        ]);
        length
    }

    fn element(self, elements: u32, index: u32, code: &mut Vec<W<'static>>) {
        code.extend([
            W::LocalGet(elements),
            cast(self.array),
            W::LocalGet(index),
            W::ArrayGet(self.array),
        ]);
    }

    fn allocate(
        self,
        length: impl IntoIterator<Item = W<'static>>,
        locals: &mut Locals,
        code: &mut Vec<W<'static>>,
    ) -> u32 {
        let array = locals.reference();
        code.extend(length);
        code.extend([W::ArrayNewDefault(self.array_class), W::LocalSet(array)]);
        array
    }

    fn copy(self, array: u32, length: u32, locals: &mut Locals, code: &mut Vec<W<'static>>) -> u32 {
        let copy = self.allocate([W::LocalGet(length)], locals, code);
        self.segment(
            copy,
            W::I32Const(0),
            array,
            W::I32Const(0),
            [W::LocalGet(length)],
            code,
        );
        copy
    }

    fn segment(
        self,
        destination: u32,
        to: W<'static>,
        source: u32,
        from: W<'static>,
        count: impl IntoIterator<Item = W<'static>>,
        code: &mut Vec<W<'static>>,
    ) {
        code.extend([
            W::LocalGet(destination),
            cast(self.array),
            to,
            W::LocalGet(source),
            cast(self.array),
            from,
        ]);
        code.extend(count);
        code.push(W::ArrayCopy {
            array_type_index_dst: self.array,
            array_type_index_src: self.array,
        });
    }

    fn remove(
        self,
        elements: u32,
        count: u32,
        index: u32,
        locals: &mut Locals,
        code: &mut Vec<W<'static>>,
    ) {
        let after = locals.integer();
        code.extend([
            W::LocalGet(index),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(after),
        ]);
        let copy = self.allocate(
            [W::LocalGet(count), W::I32Const(1), W::I32Sub],
            locals,
            code,
        );
        self.segment(
            copy,
            W::I32Const(0),
            elements,
            W::I32Const(0),
            [W::LocalGet(index)],
            code,
        );
        self.segment(
            copy,
            W::LocalGet(index),
            elements,
            W::LocalGet(after),
            [W::LocalGet(count), W::LocalGet(after), W::I32Sub],
            code,
        );
        self.publish(copy, code);
    }
}

fn direct<R: Read + Seek>(
    linker: &mut Linker<R>,
    owner: Builtin,
    name: &str,
    descriptor: &str,
) -> Result<u32> {
    linker.call(
        0,
        &MethodRef {
            class: owner.name().into(),
            name: name.into(),
            descriptor: descriptor.into(),
        },
        false,
    )
}

fn collection_array<R: Read + Seek>(
    collection: u32,
    locals: &mut Locals,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<u32> {
    let array = locals.reference();
    code.extend([
        W::LocalGet(collection),
        W::Call(call(linker, Collection, "toArray", TO_ARRAY)?),
        W::LocalSet(array),
    ]);
    Ok(array)
}

fn array_list_view<R: Read + Seek>(
    elements: u32,
    count: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::I32Const(0), // AbstractList.modCount
        W::LocalGet(elements),
        W::LocalGet(count),
        W::StructNew(linker.builtin_instance(Builtin::Collections(ArrayList))),
    ]);
}

#[derive(Clone, Copy)]
enum Bounds {
    Element,
    Insert,
    Cursor,
}

fn bounds<R: Read + Seek>(
    index: u32,
    count: u32,
    kind: Bounds,
    locals: &mut Locals,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let old = linker.classes.target_release() <= 8;
    let (exception, comparison) = match kind {
        Bounds::Element => (Builtin::ArrayIndexOutOfBoundsException, W::I32GeU),
        _ => (Builtin::IndexOutOfBoundsException, W::I32GtU),
    };
    code.extend([
        W::LocalGet(index),
        W::LocalGet(count),
        comparison,
        W::If(BlockType::Empty),
    ]);
    match kind {
        Bounds::Element if old => decimal(index, linker, code)?,
        Bounds::Element => {
            code.push(W::Call(concat::word("Index ", linker)));
            decimal(index, linker, code)?;
            code.push(W::Call(concat::word(" out of bounds for length ", linker)));
            decimal(count, linker, code)?;
            code.push(W::Call(linker.concatenate_strings(4)));
        }
        _ => {
            code.push(W::Call(concat::word("Index: ", linker)));
            decimal(index, linker, code)?;
            let parts = if old && matches!(kind, Bounds::Cursor) {
                2
            } else {
                code.push(W::Call(concat::word(", Size: ", linker)));
                decimal(count, linker, code)?;
                4
            };
            code.push(W::Call(linker.concatenate_strings(parts)));
        }
    }
    throw_message(exception, locals.reference(), linker, code);
    code.push(W::End);
    Ok(())
}

fn find<R: Read + Seek>(
    layout: Layout,
    elements: u32,
    count: u32,
    query: u32,
    index: u32,
    reverse: bool,
    indexed: bool,
    locals: &mut Locals,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let equals = virtual_call(Builtin::Object, "equals", QUERY, linker)?;
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(index),
    ]);
    if reverse {
        code.extend([W::I32Const(0), W::I32LtS]);
    } else {
        code.extend([W::LocalGet(count), W::I32GeS]);
    }
    code.push(W::If(BlockType::Empty));
    code.extend([W::I32Const(-1), W::LocalSet(index), W::Br(2), W::End]);
    if indexed {
        bounds(index, count, Bounds::Element, locals, linker, code)?;
    }
    code.extend([
        W::LocalGet(query),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
    ]);
    layout.element(elements, index, code);
    code.extend([W::RefIsNull, W::Else, W::LocalGet(query)]);
    layout.element(elements, index, code);
    code.extend([
        W::Call(equals),
        W::End,
        W::BrIf(1),
        W::LocalGet(index),
        W::I32Const(if reverse { -1 } else { 1 }),
        W::I32Add,
        W::LocalSet(index),
        W::Br(0),
        W::End,
        W::End,
    ]);
    Ok(())
}

fn append_one(
    layout: Layout,
    array: u32,
    count: u32,
    index: u32,
    element: u32,
    locals: &mut Locals,
    code: &mut Vec<W<'static>>,
) {
    let copy = layout.allocate(
        [W::LocalGet(count), W::I32Const(1), W::I32Add],
        locals,
        code,
    );
    layout.segment(
        copy,
        W::I32Const(0),
        array,
        W::I32Const(0),
        [W::LocalGet(index)],
        code,
    );
    if index != count {
        let after = locals.integer();
        code.extend([
            W::LocalGet(index),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(after),
        ]);
        layout.segment(
            copy,
            W::LocalGet(after),
            array,
            W::LocalGet(index),
            [W::LocalGet(count), W::LocalGet(index), W::I32Sub],
            code,
        );
    }
    code.extend([
        W::LocalGet(copy),
        cast(layout.array),
        W::LocalGet(index),
        W::LocalGet(element),
        W::ArraySet(layout.array),
    ]);
    layout.publish(copy, code);
}

fn update_matching<R: Read + Seek>(
    method: Method,
    layout: Layout,
    locals: &mut Locals,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let before = layout.snapshot(locals, code);
    let before_length = layout.length_local(before, locals, code);
    let index = locals.integer();
    find(
        layout,
        before,
        before_length,
        1,
        index,
        false,
        false,
        locals,
        linker,
        code,
    )?;
    let adding = matches!(method, Method::AddIfAbsent);
    let matches_update = if adding { W::I32LtS } else { W::I32GeS };
    code.extend([
        W::LocalGet(index),
        W::I32Const(0),
        matches_update.clone(),
        W::If(BlockType::Result(ValType::I32)),
    ]);
    let lock = WriteLock::enter(layout.class, locals, linker, code);
    let elements = layout.snapshot(locals, code);
    let length = layout.length_local(elements, locals, code);
    code.extend([
        W::LocalGet(before),
        W::LocalGet(elements),
        W::RefEq,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    recheck_hint(
        layout,
        before,
        before_length,
        elements,
        length,
        index,
        adding,
        locals,
        linker,
        code,
    )?;
    code.push(W::End);
    code.extend([
        W::LocalGet(index),
        W::I32Const(0),
        matches_update,
        W::If(BlockType::Result(ValType::I32)),
    ]);
    if adding {
        append_one(layout, elements, length, length, 1, locals, code);
    } else {
        layout.remove(elements, length, index, locals, code);
    }
    code.extend([W::I32Const(1), W::Else, W::I32Const(0), W::End]);
    lock.finish(code);
    code.extend([W::Else, W::I32Const(0), W::End]);
    Ok(())
}

fn recheck_hint<R: Read + Seek>(
    layout: Layout,
    before: u32,
    before_length: u32,
    elements: u32,
    length: u32,
    index: u32,
    adding: bool,
    locals: &mut Locals,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let previous_end = if adding { before_length } else { index };
    let shared_count = locals.integer();
    let position = locals.integer();
    let current = locals.reference();
    let equals = virtual_call(Builtin::Object, "equals", QUERY, linker)?;
    code.extend([
        W::LocalGet(previous_end),
        W::LocalGet(length),
        W::LocalGet(previous_end),
        W::LocalGet(length),
        W::I32LtU,
        W::Select,
        W::LocalSet(shared_count),
        W::Block(BlockType::Empty),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(position),
        W::LocalGet(shared_count),
        W::I32GeU,
        W::BrIf(1),
    ]);
    // Entries still at the same position were already compared on the first snapshot.
    layout.element(elements, position, code);
    code.push(W::LocalTee(current));
    layout.element(before, position, code);
    code.extend([
        W::RefEq,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::LocalGet(current),
        W::RefEq,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(1),
        W::Else,
        W::LocalGet(1),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(0),
        W::Else,
        W::LocalGet(1),
        W::LocalGet(current),
        W::Call(equals),
        W::End,
        W::End,
        W::If(BlockType::Empty),
        W::LocalGet(position),
        W::LocalSet(index),
        W::Br(4),
        W::End,
        W::End,
        W::LocalGet(position),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(position),
        W::Br(0),
        W::End,
        W::End,
    ]);
    if adding {
        code.extend([W::LocalGet(shared_count), W::LocalSet(index)]);
    } else {
        code.extend([
            W::LocalGet(index),
            W::LocalGet(length),
            W::I32GeU,
            W::If(BlockType::Empty),
            W::I32Const(-1),
            W::LocalSet(index),
            W::Br(1),
            W::End,
            W::LocalGet(1),
        ]);
        layout.element(elements, index, code);
        code.extend([W::RefEq, W::BrIf(0)]);
    }
    find(
        layout, elements, length, 1, index, false, false, locals, linker, code,
    )?;
    code.push(W::End);
    Ok(())
}

fn add_all<R: Read + Seek>(
    layout: Layout,
    indexed: bool,
    absent: bool,
    locals: &mut Locals,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let input = collection_array(if indexed { 2 } else { 1 }, locals, linker, code)?;
    let input_length = layout.length_local(input, locals, code);
    if !indexed {
        code.extend([
            W::LocalGet(input_length),
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::I32Const(0),
            W::Return,
            W::End,
        ]);
    }
    let lock = WriteLock::enter(layout.class, locals, linker, code);
    let elements = layout.snapshot(locals, code);
    let count = layout.length_local(elements, locals, code);
    let index = if indexed {
        bounds(1, count, Bounds::Insert, locals, linker, code)?;
        1
    } else {
        count
    };
    let (values, added) = if absent {
        distinct_input(
            layout,
            elements,
            count,
            input,
            input_length,
            locals,
            linker,
            code,
        )?
    } else {
        (input, input_length)
    };
    code.extend([W::LocalGet(added), W::If(BlockType::Empty)]);
    let copy = layout.allocate(
        [W::LocalGet(count), W::LocalGet(added), W::I32Add],
        locals,
        code,
    );
    layout.segment(
        copy,
        W::I32Const(0),
        elements,
        W::I32Const(0),
        [W::LocalGet(index)],
        code,
    );
    layout.segment(
        copy,
        W::LocalGet(index),
        values,
        W::I32Const(0),
        [W::LocalGet(added)],
        code,
    );
    if indexed {
        let after = locals.integer();
        code.extend([
            W::LocalGet(index),
            W::LocalGet(added),
            W::I32Add,
            W::LocalSet(after),
        ]);
        layout.segment(
            copy,
            W::LocalGet(after),
            elements,
            W::LocalGet(index),
            [W::LocalGet(count), W::LocalGet(index), W::I32Sub],
            code,
        );
    }
    layout.publish(copy, code);
    code.extend([W::End, W::LocalGet(added)]);
    if !absent {
        code.extend([W::I32Const(0), W::I32Ne]);
    }
    lock.finish(code);
    Ok(())
}

fn distinct_input<R: Read + Seek>(
    layout: Layout,
    elements: u32,
    count: u32,
    input: u32,
    input_length: u32,
    locals: &mut Locals,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<(u32, u32)> {
    let values = layout.allocate([W::LocalGet(input_length)], locals, code);
    let added = locals.integer();
    let index = locals.integer();
    let element = locals.reference();
    let candidate = locals.integer();
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(index),
        W::LocalGet(input_length),
        W::I32GeU,
        W::BrIf(1),
    ]);
    layout.element(input, index, code);
    code.extend([W::LocalSet(element), W::I32Const(0), W::LocalSet(candidate)]);
    find(
        layout, elements, count, element, candidate, false, false, locals, linker, code,
    )?;
    code.extend([
        W::LocalGet(candidate),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::LocalSet(candidate),
    ]);
    find(
        layout, values, added, element, candidate, false, false, locals, linker, code,
    )?;
    code.extend([
        W::LocalGet(candidate),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
        W::LocalGet(values),
        cast(layout.array),
        W::LocalGet(added),
        W::LocalGet(element),
        W::ArraySet(layout.array),
        W::LocalGet(added),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(added),
        W::End,
        W::End,
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(index),
        W::Br(0),
        W::End,
        W::End,
    ]);
    Ok((values, added))
}

fn bulk<R: Read + Seek>(
    layout: Layout,
    name: &str,
    descriptor: &str,
    removes: bool,
    locals: &mut Locals,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if name != "sort" {
        nonnull(1, linker, code);
    }
    let elements = layout.snapshot(locals, code);
    let count = layout.length_local(elements, locals, code);
    let scratch_elements = layout.copy(elements, count, locals, code);
    let scratch = locals.reference();
    let changed = locals.integer();
    array_list_view(scratch_elements, count, linker, code);
    code.extend([
        W::LocalTee(scratch),
        W::LocalGet(1),
        W::Call(call(linker, ArrayList, name, descriptor)?),
    ]);
    if removes {
        code.push(W::LocalSet(changed));
        if linker.classes.target_release() >= 11 {
            code.extend(get(layout.class, SNAPSHOT, 0));
            code.extend([
                W::LocalGet(elements),
                W::RefEq,
                W::I32Eqz,
                W::If(BlockType::Empty),
            ]);
            code.extend(exceptions::throw_new(
                linker.exception(Builtin::ConcurrentModificationException),
            ));
            code.push(W::End);
        }
        code.extend([W::LocalGet(changed), W::If(BlockType::Empty)]);
        let result = locals.reference();
        code.extend([
            W::LocalGet(scratch),
            W::Call(call(linker, ArrayList, "toArray", TO_ARRAY)?),
            W::LocalSet(result),
        ]);
        layout.publish(result, code);
        code.extend([W::End, W::LocalGet(changed)]);
    } else {
        layout.publish(scratch_elements, code);
    }
    Ok(())
}

fn traverse<R: Read + Seek>(
    method: Traversal,
    layout: Layout,
    locals: &mut Locals,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let class = layout.class;
    match method {
        Traversal::HasNext => {
            code.extend(get(class, CURSOR, 0));
            code.extend(get(class, SNAPSHOT, 0));
            code.extend([cast(layout.array), W::ArrayLen, W::I32LtU]);
        }
        Traversal::HasPrevious | Traversal::Index(_) => {
            code.extend(get(class, CURSOR, 0));
            match method {
                Traversal::HasPrevious => code.extend([W::I32Const(0), W::I32GtS]),
                Traversal::Index(true) => code.extend([W::I32Const(1), W::I32Sub]),
                _ => {}
            }
        }
        Traversal::Next(previous) => {
            let elements = layout.snapshot(locals, code);
            let position = locals.integer();
            code.extend(get(class, CURSOR, 0));
            if previous {
                code.extend([W::I32Const(1), W::I32Sub]);
            }
            code.extend([
                W::LocalTee(position),
                W::LocalGet(elements),
                cast(layout.array),
                W::ArrayLen,
                W::I32GeU,
                W::If(BlockType::Empty),
            ]);
            code.extend(exceptions::throw_new(
                linker.exception(Builtin::NoSuchElementException),
            ));
            code.extend([W::End, W::LocalGet(0), cast(class), W::LocalGet(position)]);
            if !previous {
                code.extend([W::I32Const(1), W::I32Add]);
            }
            code.push(set(class, CURSOR));
            layout.element(elements, position, code);
        }
        Traversal::Unsupported => {
            code.extend(exceptions::throw_new(
                linker.exception(Builtin::UnsupportedOperationException),
            ));
        }
        Traversal::ForEach => {
            nonnull(1, linker, code);
            let target = MethodRef {
                class: CONSUMER.into(),
                name: "accept".into(),
                descriptor: "(Ljava/lang/Object;)V".into(),
            };
            let accept = linker.virtual_call(0, &target, true)?.0;
            let elements = layout.snapshot(locals, code);
            let size = layout.length_local(elements, locals, code);
            let index = locals.integer();
            code.extend(get(class, CURSOR, 0));
            code.push(W::LocalSet(index));
            if linker.classes.target_release() >= 11 {
                code.extend([
                    W::LocalGet(0),
                    cast(class),
                    W::LocalGet(size),
                    set(class, CURSOR),
                ]);
            }
            code.extend([
                W::Block(BlockType::Empty),
                W::Loop(BlockType::Empty),
                W::LocalGet(index),
                W::LocalGet(size),
                W::I32GeU,
                W::BrIf(1),
                W::LocalGet(1),
            ]);
            layout.element(elements, index, code);
            code.extend([
                W::Call(accept),
                W::LocalGet(index),
                W::I32Const(1),
                W::I32Add,
                W::LocalSet(index),
                W::Br(0),
                W::End,
                W::End,
            ]);
            if linker.classes.target_release() <= 8 {
                code.extend([
                    W::LocalGet(0),
                    cast(class),
                    W::LocalGet(size),
                    set(class, CURSOR),
                ]);
            }
        }
    }
    Ok(())
}

// The inherited AbstractList modCount occupies slot zero. The monitor is shared
// with the root, and the expected snapshot detects even non-structural writes.
pub(super) const VIEW_FIELDS: &[ValType] = &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, ValType::I32];
#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum View {
    Create(bool),
    Append,
    Filter(&'static str, &'static str),
    Index(&'static str, &'static str, i32),
    Size,
    Clear,
    Iterator(bool),
}

impl View {
    fn emit<R: Read + Seek>(
        self,
        layout: Layout,
        locals: &mut Locals,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<()> {
        const ROOT: u32 = 2;
        const EXPECTED: u32 = 3;
        const OFFSET: u32 = 4;
        const SIZE: u32 = 5;
        let class = layout.class;
        let base = linker
            .classes
            .load_builtin(Builtin::Collections(CopyOnWriteArrayList));
        let root = locals.reference();
        let array = locals.reference();
        let offset = locals.integer();
        let size = locals.integer();
        let initial = matches!(self, Self::Create(false));
        if initial {
            code.push(W::LocalGet(0));
        } else {
            code.extend(get(class, ROOT, 0));
        }
        code.push(W::LocalSet(root));
        code.extend(get(base, SNAPSHOT, root));
        code.push(W::LocalSet(array));
        if initial {
            code.extend([W::LocalGet(array), cast(layout.array), W::ArrayLen]);
        } else {
            code.extend(get(class, EXPECTED, 0));
            code.extend([
                W::LocalGet(array),
                W::RefEq,
                W::I32Eqz,
                W::If(BlockType::Empty),
            ]);
            code.extend(exceptions::throw_new(
                linker.exception(Builtin::ConcurrentModificationException),
            ));
            code.push(W::End);
            code.extend(get(class, OFFSET, 0));
            code.push(W::LocalSet(offset));
            code.extend(get(class, SIZE, 0));
        }
        code.push(W::LocalSet(size));
        match self {
            Self::Size => code.push(W::LocalGet(size)),
            Self::Create(_) => {
                code.extend([
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::I32GtU,
                    W::LocalGet(2),
                    W::LocalGet(size),
                    W::I32GtU,
                    W::I32Or,
                    W::If(BlockType::Empty),
                ]);
                code.extend(exceptions::throw_new(
                    linker.exception(Builtin::IndexOutOfBoundsException),
                ));
                code.extend([W::End, W::I32Const(0)]);
                code.extend(get(base, LOCK, root));
                code.extend([
                    W::LocalGet(root),
                    W::LocalGet(array),
                    W::LocalGet(offset),
                    W::LocalGet(1),
                    W::I32Add,
                    W::LocalGet(2),
                    W::LocalGet(1),
                    W::I32Sub,
                    W::StructNew(linker.builtin_instance(Builtin::Collections(CopyOnWriteSubList))),
                ]);
            }
            Self::Iterator(indexed) => {
                if indexed {
                    bounds(1, size, Bounds::Cursor, locals, linker, code)?;
                }
                let snapshot = layout.allocate([W::LocalGet(size)], locals, code);
                layout.segment(
                    snapshot,
                    W::I32Const(0),
                    array,
                    W::LocalGet(offset),
                    [W::LocalGet(size)],
                    code,
                );
                code.extend([
                    W::LocalGet(snapshot),
                    if indexed {
                        W::LocalGet(1)
                    } else {
                        W::I32Const(0)
                    },
                    W::StructNew(
                        linker.builtin_instance(Builtin::Collections(CopyOnWriteIterator)),
                    ),
                ]);
            }
            Self::Index(name, desc, delta) => {
                code.extend([
                    W::LocalGet(1),
                    W::LocalGet(size),
                    if delta > 0 { W::I32GtU } else { W::I32GeU },
                    W::If(BlockType::Empty),
                ]);
                code.extend(exceptions::throw_new(
                    linker.exception(Builtin::IndexOutOfBoundsException),
                ));
                code.extend([
                    W::End,
                    W::LocalGet(root),
                    W::LocalGet(offset),
                    W::LocalGet(1),
                    W::I32Add,
                ]);
                if matches!(desc, SET | ADD_AT) {
                    code.push(W::LocalGet(2));
                }
                code.push(W::Call(call(linker, CopyOnWriteArrayList, name, desc)?));
                if delta != 0 {
                    super::tree_set::bump(class, SIZE, 0, delta, code);
                }
            }
            Self::Append => {
                code.extend([
                    W::LocalGet(root),
                    W::LocalGet(offset),
                    W::LocalGet(size),
                    W::I32Add,
                    W::LocalGet(1),
                    W::Call(call(linker, CopyOnWriteArrayList, "add", ADD_AT)?),
                    W::I32Const(1),
                ]);
                super::tree_set::bump(class, SIZE, 0, 1, code);
            }
            Self::Filter(name, descriptor) => {
                // Evaluate callbacks against a private copy of just this range.
                // The published array and all outstanding iterators stay intact.
                let range = layout.allocate([W::LocalGet(size)], locals, code);
                layout.segment(range, W::I32Const(0), array, W::LocalGet(offset), [W::LocalGet(size)], code);
                let scratch = locals.reference();
                let changed = locals.integer();
                array_list_view(range, size, linker, code);
                code.extend([
                    W::LocalTee(scratch),
                    W::LocalGet(1),
                    W::Call(call(linker, ArrayList, name, descriptor)?),
                    W::LocalSet(changed),
                ]);
                code.extend(get(base, SNAPSHOT, root));
                code.extend([W::LocalGet(array), W::RefEq, W::I32Eqz, W::If(BlockType::Empty)]);
                code.extend(exceptions::throw_new(
                    linker.exception(Builtin::ConcurrentModificationException),
                ));
                code.extend([W::End, W::LocalGet(changed), W::If(BlockType::Empty)]);
                let kept = locals.integer();
                let end = locals.integer();
                let tail = locals.integer();
                let count = layout.length_local(array, locals, code);
                code.extend([
                    W::LocalGet(scratch),
                    W::Call(call(linker, ArrayList, "toArray", TO_ARRAY)?),
                    W::LocalTee(range),
                    cast(layout.array),
                    W::ArrayLen,
                    W::LocalSet(kept),
                    W::LocalGet(offset),
                    W::LocalGet(size),
                    W::I32Add,
                    W::LocalSet(end),
                    W::LocalGet(offset),
                    W::LocalGet(kept),
                    W::I32Add,
                    W::LocalSet(tail),
                ]);
                let copy = layout.allocate(
                    [W::LocalGet(count), W::LocalGet(size), W::I32Sub, W::LocalGet(kept), W::I32Add],
                    locals,
                    code,
                );
                layout.segment(copy, W::I32Const(0), array, W::I32Const(0), [W::LocalGet(offset)], code);
                layout.segment(copy, W::LocalGet(offset), range, W::I32Const(0), [W::LocalGet(kept)], code);
                layout.segment(copy, W::LocalGet(tail), array, W::LocalGet(end),
                    [W::LocalGet(count), W::LocalGet(end), W::I32Sub], code);
                super::tree_set::write(base, SNAPSHOT, root, W::LocalGet(copy), code);
                super::tree_set::write(class, SIZE, 0, W::LocalGet(kept), code);
                code.extend([W::End, W::LocalGet(changed)]);
            }
            Self::Clear => {
                let count = layout.length_local(array, locals, code);
                let copy = layout.allocate(
                    [W::LocalGet(count), W::LocalGet(size), W::I32Sub],
                    locals,
                    code,
                );
                layout.segment(
                    copy,
                    W::I32Const(0),
                    array,
                    W::I32Const(0),
                    [W::LocalGet(offset)],
                    code,
                );
                let end = locals.integer();
                code.extend([
                    W::LocalGet(offset),
                    W::LocalGet(size),
                    W::I32Add,
                    W::LocalSet(end),
                ]);
                layout.segment(
                    copy,
                    W::LocalGet(offset),
                    array,
                    W::LocalGet(end),
                    [W::LocalGet(count), W::LocalGet(end), W::I32Sub],
                    code,
                );
                super::tree_set::write(base, SNAPSHOT, root, W::LocalGet(copy), code);
                super::tree_set::write(class, SIZE, 0, W::I32Const(0), code);
            }
        }
        if matches!(self, Self::Index(..) | Self::Clear | Self::Append | Self::Filter(..)) {
            code.extend([W::LocalGet(0), cast(class)]);
            code.extend(get(base, SNAPSHOT, root));
            code.push(set(class, EXPECTED));
        }
        Ok(())
    }
}
