//! Concurrent map APIs and ConcurrentHashMap storage.

mod bulk;
mod defaults;
mod reservation;
pub(in crate::wasm::bytecode) use reservation::{Reservation, ReservationBody};
mod traverser;
mod view;

use super::*;
use crate::java::classfile::{BRIDGE, SYNTHETIC};
use crate::wasm::bytecode::{concat, documents::nonnull, exceptions::TAG};

pub(in crate::wasm::bytecode) use traverser::FIELDS as TRAVERSER_FIELDS;
pub(in crate::wasm::bytecode) use traverser::Operation as Traversal;
pub(in crate::wasm::bytecode) use view::Operation as ViewOperation;

const REMAPPING: u32 = 8;
const KEY_SET: &str = "()Ljava/util/concurrent/ConcurrentHashMap$KeySetView;";
const MAPPED_KEY_SET: &str =
    "(Ljava/lang/Object;)Ljava/util/concurrent/ConcurrentHashMap$KeySetView;";
const CAPACITY_KEY_SET: &str = "(I)Ljava/util/concurrent/ConcurrentHashMap$KeySetView;";
const MAP_TYPE: &str = "()Ljava/util/concurrent/ConcurrentHashMap;";
const COUNT: &str = "()J";
const ENUMERATION: &str = "()Ljava/util/Enumeration;";
const COLLECTION_ARG: &str = "(Ljava/util/Collection;)Z";
const ENTRY_ACTION: &str = crate::wasm::bytecode::sam::BI_CONSUMER.descriptor;

pub(in crate::wasm::bytecode) const FIELDS: &[ValType] = &[
    PAYLOAD,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::F32,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
];

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Constructor {
    Default,
    Capacity,
    Map,
    Factor,
    Concurrency,
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Abstract,
    Bulk(bulk::Operation),
    DefaultGet,
    DefaultForEach,
    DefaultReplaceAll,
    DefaultCompute(Compute),
    ReplaceEntry,
    Init(Constructor),
    Key(Key),
    Compute(Compute),
    Size(bool),
    MappingCount,
    Clear,
    PutAll,
    ContainsValue,
    ForEach,
    ReplaceAll,
    View(Projection),
    KeySetBridge,
    MappedKeySet,
    NewKeySet(bool),
    Enumeration(Projection),
    Traversal(Traversal),
    ViewOperation(ViewOperation),
    Entry(EntryOperation),
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum EntryOperation {
    Key,
    Value,
    Set,
    Equals,
    Hash,
    Text,
}

impl Method {
    runtime_methods! {
        class, name, descriptor => Self;
        (ConcurrentMap, "putIfAbsent" | "replace", PAIR) => Self::Abstract,
        (ConcurrentMap, "remove", MATCH) => Self::Abstract,
        (ConcurrentMap, "replace", REPLACE) => Self::Abstract,
        (ConcurrentMap | ConcurrentSkipListMap, "getOrDefault", PAIR) => Self::DefaultGet,
        (ConcurrentMap | ConcurrentSkipListMap, "forEach", FOR_EACH) => Self::DefaultForEach,
        (ConcurrentMap | ConcurrentSkipListMap, "replaceAll", REPLACE_ALL) => Self::DefaultReplaceAll,
        (ConcurrentMap | ConcurrentSkipListMap, "computeIfAbsent", COMPUTE_FUNCTION) => Self::DefaultCompute(Compute::Absent),
        (ConcurrentMap | ConcurrentSkipListMap, "computeIfPresent", COMPUTE_BINARY) => Self::DefaultCompute(Compute::Present),
        (ConcurrentMap | ConcurrentSkipListMap, "compute", COMPUTE_BINARY) => Self::DefaultCompute(Compute::Always),
        (ConcurrentMap | ConcurrentSkipListMap, "merge", MERGE) => Self::DefaultCompute(Compute::Merge),
        (ConcurrentReplaceAllAction, "accept", ENTRY_ACTION) => Self::ReplaceEntry,
        (ConcurrentHashMap, "<init>", "()V") => Self::Init(Constructor::Default),
        (ConcurrentHashMap, "<init>", "(I)V") => Self::Init(Constructor::Capacity),
        (ConcurrentHashMap, "<init>", MAP) => Self::Init(Constructor::Map),
        (ConcurrentHashMap, "<init>", "(IF)V") => Self::Init(Constructor::Factor),
        (ConcurrentHashMap, "<init>", "(IFI)V") => Self::Init(Constructor::Concurrency),
        (ConcurrentHashMap, "get", GET) => Self::Key(Key::Get),
        (ConcurrentHashMap, "containsKey", HAS) => Self::Key(Key::Contains),
        (ConcurrentHashMap, "getOrDefault", PAIR) => Self::Key(Key::Default),
        (ConcurrentHashMap, "put", PAIR) => Self::Key(Key::Put),
        (ConcurrentHashMap, "putIfAbsent", PAIR) => Self::Key(Key::PutIfAbsent),
        (ConcurrentHashMap, "remove", GET) => Self::Key(Key::Remove),
        (ConcurrentHashMap, "remove", MATCH) => Self::Key(Key::RemoveMatch),
        (ConcurrentHashMap, "replace", PAIR) => Self::Key(Key::Replace),
        (ConcurrentHashMap, "replace", REPLACE) => Self::Key(Key::ReplaceMatch),
        (ConcurrentHashMap, "computeIfAbsent", COMPUTE_FUNCTION) => Self::Compute(Compute::Absent),
        (ConcurrentHashMap, "computeIfPresent", COMPUTE_BINARY) => Self::Compute(Compute::Present),
        (ConcurrentHashMap, "compute", COMPUTE_BINARY) => Self::Compute(Compute::Always),
        (ConcurrentHashMap, "merge", MERGE) => Self::Compute(Compute::Merge),
        (ConcurrentHashMap, "size", "()I") => Self::Size(false),
        (ConcurrentHashMap, "isEmpty", "()Z") => Self::Size(true),
        (ConcurrentHashMap, "mappingCount", COUNT) => Self::MappingCount,
        (ConcurrentHashMap, "clear", "()V") => Self::Clear,
        (ConcurrentHashMap, "putAll", MAP) => Self::PutAll,
        (ConcurrentHashMap, "contains" | "containsValue", HAS) => Self::ContainsValue,
        (ConcurrentHashMap, "forEach", FOR_EACH) => Self::ForEach,
        (ConcurrentHashMap, "replaceAll", REPLACE_ALL) => Self::ReplaceAll,
        (ConcurrentHashMap, "keySet", KEY_SET) => Self::View(Projection::Key),
        (ConcurrentHashMap, "keySet", SET_VIEW) => Self::KeySetBridge,
        (ConcurrentHashMap, "keySet", MAPPED_KEY_SET) => Self::MappedKeySet,
        (ConcurrentHashMap, "newKeySet", KEY_SET | CAPACITY_KEY_SET) => Self::NewKeySet(descriptor == CAPACITY_KEY_SET),
        (ConcurrentHashMap, "values", COLLECTION_VIEW) => Self::View(Projection::Value),
        (ConcurrentHashMap, "entrySet", SET_VIEW) => Self::View(Projection::Entry),
        (ConcurrentHashMap, "keys" | "elements", ENUMERATION) => Self::Enumeration(if name == "keys" { Projection::Key } else { Projection::Value }),
        (ConcurrentCollectionView, "size", "()I") => Self::ViewOperation(ViewOperation::Size),
        (ConcurrentCollectionView, "isEmpty", "()Z") => Self::ViewOperation(ViewOperation::Empty),
        (ConcurrentCollectionView, "clear", "()V") => Self::ViewOperation(ViewOperation::Clear),
        (ConcurrentCollectionView, "toArray", "()[Ljava/lang/Object;") => Self::ViewOperation(ViewOperation::ToArray(false)),
        (ConcurrentCollectionView, "toArray", "([Ljava/lang/Object;)[Ljava/lang/Object;") => Self::ViewOperation(ViewOperation::ToArray(true)),
        (ConcurrentCollectionView | ConcurrentKeySet, "getMap", MAP_TYPE) => Self::ViewOperation(ViewOperation::Map),
        (ConcurrentKeySet, "getMappedValue", NEXT) => Self::ViewOperation(ViewOperation::MappedValue),
        (ConcurrentKeySet | ConcurrentValues | ConcurrentEntries, "iterator", ITERATOR) => Self::ViewOperation(ViewOperation::Iterator(projection(class))),
        (ConcurrentKeySet | ConcurrentValues | ConcurrentEntries, "contains", HAS) => Self::ViewOperation(ViewOperation::Contains(projection(class))),
        (ConcurrentKeySet | ConcurrentValues | ConcurrentEntries, "remove", HAS) => Self::ViewOperation(ViewOperation::Remove(projection(class))),
        (ConcurrentKeySet | ConcurrentValues | ConcurrentEntries, "add", HAS) => Self::ViewOperation(ViewOperation::Add(projection(class))),
        (ConcurrentKeySet | ConcurrentValues | ConcurrentEntries, "addAll", COLLECTION_ARG) => Self::ViewOperation(ViewOperation::Bulk(view::Bulk::Add(projection(class)))),
        (ConcurrentCollectionView, "containsAll", COLLECTION_ARG) => Self::ViewOperation(ViewOperation::Bulk(view::Bulk::Contains)),
        (ConcurrentCollectionView, "removeAll", COLLECTION_ARG) => Self::ViewOperation(ViewOperation::Bulk(view::Bulk::Remove)),
        (ConcurrentCollectionView, "retainAll", COLLECTION_ARG) => Self::ViewOperation(ViewOperation::Bulk(view::Bulk::Retain)),
        (ConcurrentKeySet | ConcurrentEntries, "equals", HAS) => Self::ViewOperation(ViewOperation::Equals),
        (ConcurrentKeySet | ConcurrentEntries, "hashCode", "()I") => Self::ViewOperation(ViewOperation::Hash),
        (ConcurrentIterator, "hasNext" | "hasMoreElements", HAS_NEXT) => Self::Traversal(Traversal::HasNext),
        (ConcurrentIterator, "remove", "()V") => Self::Traversal(Traversal::Remove),
        (ConcurrentKeyIterator | ConcurrentValueIterator, "next" | "nextElement", NEXT) => Self::Traversal(Traversal::Next(if class == ConcurrentKeyIterator { Projection::Key } else { Projection::Value })),
        (ConcurrentEntryIterator, "next", NEXT | ENTRY) => Self::Traversal(Traversal::Next(Projection::Entry)),
        (ConcurrentEntry, "getKey", NEXT) => Self::Entry(EntryOperation::Key),
        (ConcurrentEntry, "getValue", NEXT) => Self::Entry(EntryOperation::Value),
        (ConcurrentEntry, "setValue", GET) => Self::Entry(EntryOperation::Set),
        (ConcurrentEntry, "equals", HAS) => Self::Entry(EntryOperation::Equals),
        (ConcurrentEntry, "hashCode", "()I") => Self::Entry(EntryOperation::Hash),
        (ConcurrentEntry, "toString", "()Ljava/lang/String;") => Self::Entry(EntryOperation::Text),
    }

    pub(super) fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(class, name, descriptor)
            .or_else(|| bulk::Operation::operation(class, name, descriptor).map(Self::Bulk))
    }

    pub(super) fn signatures(
        class: Class,
    ) -> impl std::iter::Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(class).chain(bulk::Operation::operation_signatures(class))
    }

    pub(super) fn access(self) -> u16 {
        PUBLIC
            | match self {
                Self::Abstract => ABSTRACT,
                Self::NewKeySet(_) => STATIC,
                Self::KeySetBridge => BRIDGE | SYNTHETIC,
                Self::Traversal(Traversal::HasNext | Traversal::Remove) => FINAL,
                _ => 0,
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
            Self::Bulk(op) => op.emit(linker, &mut code)?,
            Self::DefaultGet => defaults::get_or_default(class, linker, &mut code)?,
            Self::DefaultForEach => defaults::for_each(class, linker, &mut code)?,
            Self::DefaultReplaceAll => defaults::replace_all(class, linker, &mut code)?,
            Self::DefaultCompute(operation) => {
                defaults::compute(class, operation, linker, &mut code)?
            }
            Self::ReplaceEntry => defaults::replace_entry(class, linker, &mut code)?,
            Self::Init(constructor) => initialize(class, constructor, linker, &mut code)?,
            Self::Key(operation) => {
                apply(class, operation, Storage::Concurrent, linker, &mut code)?
            }
            Self::Compute(operation) => compute(class, operation, linker, &mut code)?,
            Self::Size(empty) => {
                read(class, SIZE, 0, &mut code);
                if empty {
                    code.push(W::I32Eqz);
                }
                Vec::new()
            }
            Self::MappingCount => {
                read(class, SIZE, 0, &mut code);
                code.push(W::I64ExtendI32U);
                Vec::new()
            }
            Self::Clear => {
                wait_for_update(class, None, linker, &mut code);
                reject_recursive(linker, &mut code);
                clear(class, table::Shape::Concurrent, linker, &mut code)?;
                Vec::new()
            }
            Self::PutAll => put_all(
                class,
                Helper::Concurrent(ConcurrentOperation::Put),
                linker,
                &mut code,
            )?,
            Self::ContainsValue => {
                nonnull(1, linker, &mut code);
                view::value_search(class, 0, 2, false, linker, &mut code)?;
                vec![PAYLOAD; 2]
            }
            Self::ForEach => traverse(class, false, linker, &mut code)?,
            Self::ReplaceAll => traverse(class, true, linker, &mut code)?,
            Self::View(project) => view::cached(class, project, linker, &mut code),
            Self::KeySetBridge => {
                code.extend([
                    W::LocalGet(0),
                    W::Call(virtual_method(
                        class,
                        ConcurrentHashMap,
                        "keySet",
                        KEY_SET,
                        linker,
                    )?),
                ]);
                Vec::new()
            }
            Self::MappedKeySet => {
                nonnull(1, linker, &mut code);
                view::new_key_set(0, W::LocalGet(1), linker, &mut code);
                Vec::new()
            }
            Self::NewKeySet(capacity) => view::factory(class, capacity, linker, &mut code)?,
            Self::Enumeration(project) => {
                traverser::new(0, project, 1, linker, &mut code)?;
                code.push(W::LocalGet(1));
                vec![PAYLOAD; 2]
            }
            Self::Traversal(operation) => operation.emit(class, linker, &mut code)?,
            Self::ViewOperation(operation) => operation.emit(class, linker, &mut code)?,
            Self::Entry(operation) => view::entry(class, operation, linker, &mut code)?,
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

fn projection(class: Class) -> Projection {
    match class {
        ConcurrentKeySet => Projection::Key,
        ConcurrentValues => Projection::Value,
        ConcurrentEntries => Projection::Entry,
        _ => unreachable!("ConcurrentHashMap view class"),
    }
}

fn initialize<R: Read + Seek>(
    class: u32,
    constructor: Constructor,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    receiver(class, 0, code);
    code.extend([W::F32Const(DEFAULT_LOAD.into()), set(class, LOAD_FACTOR)]);
    let factor = matches!(constructor, Constructor::Factor | Constructor::Concurrency);
    let concurrency = matches!(constructor, Constructor::Concurrency);
    if matches!(
        constructor,
        Constructor::Capacity | Constructor::Factor | Constructor::Concurrency
    ) {
        code.extend([W::LocalGet(1), W::I32Const(0), W::I32LtS]);
        if factor {
            code.extend([
                W::LocalGet(2),
                W::F32Const(0.0.into()),
                W::F32Gt,
                W::I32Eqz,
                W::I32Or,
            ]);
        }
        if concurrency {
            code.extend([W::LocalGet(3), W::I32Const(0), W::I32LeS, W::I32Or]);
        }
        code.push(W::If(BlockType::Empty));
        code.extend(exceptions::throw_new(
            linker.exception(Builtin::IllegalArgumentException),
        ));
        code.push(W::End);
        if concurrency {
            code.extend([
                W::LocalGet(1),
                W::LocalGet(3),
                W::LocalGet(1),
                W::LocalGet(3),
                W::I32GtS,
                W::Select,
                W::LocalSet(1),
            ]);
        }
        code.extend([W::LocalGet(1), W::F64ConvertI32U]);
        if factor {
            code.extend([W::LocalGet(2), W::F64PromoteF32]);
        } else {
            code.push(W::F64Const(f64::from(DEFAULT_LOAD).into()));
        }
        code.extend([
            W::F64Div,
            W::F64Const(1.0.into()),
            W::F64Add,
            W::I32TruncSatF64S,
            W::LocalSet(1),
        ]);
        receiver(class, 0, code);
        table::capacity(1, code);
        code.push(set(class, THRESHOLD));
    }
    if matches!(constructor, Constructor::Map) {
        return put_all(
            class,
            Helper::Concurrent(ConcurrentOperation::Put),
            linker,
            code,
        );
    }
    Ok(Vec::new())
}

pub(super) fn check_arguments<R: Read + Seek>(
    op: Key,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    nonnull(1, linker, code);
    if matches!(
        op,
        Key::Put | Key::PutIfAbsent | Key::Replace | Key::ReplaceMatch
    ) {
        nonnull(2, linker, code);
    }
    if op == Key::ReplaceMatch {
        nonnull(3, linker, code);
    }
    if op == Key::RemoveMatch {
        code.extend([
            W::LocalGet(2),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::I32Const(0),
            W::Return,
            W::End,
        ]);
    }
}

// Wait before looking up a node. Return whether the current thread
// owns a reservation, so a no-op conditional update can still return.
pub(super) fn wait_for_update<R: Read + Seek>(
    class: u32,
    hash: Option<u32>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    read(class, REMAPPING, 0, code);
    code.extend([
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(0),
        W::Else,
        W::LocalGet(0),
        hash.map_or(W::I32Const(0), W::LocalGet),
        W::I32Const(i32::from(hash.is_none())),
        W::Call(linker.map_reservation(Reservation::Wait)),
        W::End,
    ]);
}

pub(super) fn reject_recursive<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.push(W::If(BlockType::Empty));
    code.extend(exceptions::new_throwable(
        linker.exception(Builtin::IllegalStateException),
        W::RefNull(NULL_REF),
        W::Call(concat::word("Recursive update", linker)),
        true,
    ));
    code.extend([W::Throw(TAG), W::End]);
}

fn compute<R: Read + Seek>(
    class: u32,
    op: Compute,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let merge = op == Compute::Merge;
    let callback = if merge { 3 } else { 2 };
    let (hash, node, old, result) = (callback + 1, callback + 2, callback + 3, callback + 4);
    let node_type = linker
        .classes
        .load_builtin(Builtin::Collections(ConcurrentNode));
    nonnull(1, linker, code);
    nonnull(callback, linker, code);
    if merge {
        nonnull(2, linker, code);
    }
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(1),
        W::Call(linker.map_helper(Helper::Hash)),
        W::LocalTee(hash),
    ]);
    let recursive = result + 2;
    wait_for_update(class, Some(hash), linker, code);
    code.push(W::LocalSet(recursive));
    code.extend([
        W::Call(linker.map_helper(Storage::Concurrent.lookup())),
        W::LocalTee(node),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::RefNull(NULL_REF),
        W::Else,
    ]);
    read(node_type, NODE_VALUE, node, code);
    code.extend([W::End, W::LocalSet(old)]);
    if matches!(op, Compute::Absent | Compute::Present) {
        code.extend([W::LocalGet(old), W::RefIsNull]);
        if op == Compute::Absent {
            code.push(W::I32Eqz);
        }
        code.extend([W::If(BlockType::Empty), W::LocalGet(old), W::Return, W::End]);
    }
    code.push(W::LocalGet(recursive));
    reject_recursive(linker, code);
    if merge {
        code.extend([
            W::LocalGet(old),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::LocalGet(2),
            W::LocalSet(result),
            W::Else,
        ]);
    }
    let original_table = result + 1;
    read(class, TABLE, 0, code);
    code.extend([
        W::LocalSet(original_table),
        W::LocalGet(0),
        W::LocalGet(hash),
        W::Call(linker.map_reservation(Reservation::Enter)),
        W::Block(BlockType::Empty),
    ]);
    exceptions::open_catch(code);
    code.push(W::LocalGet(callback));
    let function = match op {
        Compute::Absent => {
            code.push(W::LocalGet(1));
            "java/util/function/Function"
        }
        Compute::Merge => {
            code.extend([W::LocalGet(old), W::LocalGet(2)]);
            "java/util/function/BiFunction"
        }
        _ => {
            code.extend([W::LocalGet(1), W::LocalGet(old)]);
            "java/util/function/BiFunction"
        }
    };
    let descriptor = if op == Compute::Absent { GET } else { PAIR };
    let apply = MethodRef {
        class: function.into(),
        name: "apply".into(),
        descriptor: descriptor.into(),
    };
    code.extend([
        W::Call(linker.virtual_call(class, &apply, true)?.0),
        W::LocalSet(result),
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    code.push(W::LocalSet(result));
    let leave = linker.map_reservation(Reservation::Leave);
    code.extend([
        W::LocalGet(0),
        W::LocalGet(hash),
        W::Call(leave),
        W::LocalGet(result),
        W::Throw(TAG),
        W::End,
        W::LocalGet(0),
        W::LocalGet(hash),
        W::Call(leave),
    ]);
    // Concurrent resize copies nodes for weak iterators. The old node
    // may no longer be part of the live table after a callback yields.
    if op != Compute::Absent {
        read(class, TABLE, 0, code);
        code.extend([
            W::LocalGet(original_table),
            W::RefEq,
            W::I32Eqz,
            W::LocalGet(node),
            W::RefIsNull,
            W::I32Eqz,
            W::I32And,
            W::If(BlockType::Empty),
            W::LocalGet(0),
        ]);
        read(node_type, NODE_KEY, node, code);
        code.extend([
            W::LocalGet(hash),
            W::Call(linker.map_helper(Storage::Concurrent.lookup())),
            W::LocalSet(node),
            W::End,
        ]);
    }
    if merge {
        code.push(W::End);
    }
    code.extend([W::LocalGet(result), W::RefIsNull, W::If(BlockType::Empty)]);
    code.extend([
        W::LocalGet(node),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::LocalGet(node),
        W::Call(linker.map_helper(Storage::Concurrent.unlink())),
        W::End,
    ]);
    code.extend([
        W::Else,
        W::LocalGet(node),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(result),
        W::LocalGet(hash),
        W::Call(linker.map_helper(Storage::Concurrent.insert())),
        W::Else,
    ]);
    receiver(node_type, node, code);
    code.extend([
        W::LocalGet(result),
        set(node_type, NODE_VALUE),
        W::End,
        W::End,
        W::LocalGet(result),
    ]);
    Ok(vec![ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32])
}

fn traverse<R: Read + Seek>(
    class: u32,
    replace: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const ITERATOR: u32 = 2;
    const NODE: u32 = 3;
    const KEY: u32 = 4;
    const VALUE: u32 = 5;
    const RESULT: u32 = 6;
    nonnull(1, linker, code);
    let iterator = traverser::new(0, Projection::Entry, ITERATOR, linker, code)?;
    let node = linker
        .classes
        .load_builtin(Builtin::Collections(ConcurrentNode));
    let callback = MethodRef {
        class: if replace {
            "java/util/function/BiFunction"
        } else {
            "java/util/function/BiConsumer"
        }
        .into(),
        name: if replace { "apply" } else { "accept" }.into(),
        descriptor: if replace {
            PAIR
        } else {
            "(Ljava/lang/Object;Ljava/lang/Object;)V"
        }
        .into(),
    };
    let callback = linker.virtual_call(class, &callback, true)?.0;
    code.extend([W::Block(BlockType::Empty), W::Loop(BlockType::Empty)]);
    traverser::next_node(iterator, ITERATOR, NODE, NODE + 1, linker, code)?;
    code.extend([W::LocalGet(NODE), W::RefIsNull, W::BrIf(1)]);
    read(node, NODE_KEY, NODE, code);
    code.push(W::LocalSet(KEY));
    read(node, NODE_VALUE, NODE, code);
    code.push(W::LocalSet(VALUE));
    if replace {
        code.extend([W::Block(BlockType::Empty), W::Loop(BlockType::Empty)]);
    }
    code.extend([
        W::LocalGet(1),
        W::LocalGet(KEY),
        W::LocalGet(VALUE),
        W::Call(callback),
    ]);
    if replace {
        code.push(W::LocalSet(RESULT));
        nonnull(RESULT, linker, code);
        let replace = virtual_method(class, ConcurrentHashMap, "replace", REPLACE, linker)?;
        let get = virtual_method(class, ConcurrentHashMap, "get", GET, linker)?;
        code.extend([
            W::LocalGet(0),
            W::LocalGet(KEY),
            W::LocalGet(VALUE),
            W::LocalGet(RESULT),
            W::Call(replace),
            W::BrIf(1),
            W::LocalGet(0),
            W::LocalGet(KEY),
            W::Call(get),
            W::LocalTee(VALUE),
            W::RefIsNull,
            W::BrIf(1),
            W::Br(0),
            W::End,
            W::End,
        ]);
    }
    code.extend([W::Br(0), W::End, W::End]);
    Ok(vec![PAYLOAD; 5])
}
