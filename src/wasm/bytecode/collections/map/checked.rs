//! A live Map view that validates key/value insertions on the guest side.

mod entries;
mod sorted;

use super::*;
use crate::wasm::bytecode::{
    collections::{checked_type, sorted_set::COMPARATOR},
    documents::{nonnull, virtual_call},
    sam::{BI_FUNCTION, FUNCTION},
};

pub(in crate::wasm::bytecode) const BASE: u32 = 0;
const KEY_TYPE: u32 = 1;
const VALUE_TYPE: u32 = 2;
const ENTRY_SET: u32 = 3;
const CALLBACK_VIEW: u32 = 0;
const CALLBACK_DELEGATE: u32 = 1;
const CALLBACK_KEY: u32 = 2;

const TEXT: &str = "()Ljava/lang/String;";
const PLAIN_ARRAY: &str = "()[Ljava/lang/Object;";
const FACTORY: &str = "(Ljava/util/Map;Ljava/lang/Class;Ljava/lang/Class;)Ljava/util/Map;";
const SORTED_FACTORY: &str =
    "(Ljava/util/SortedMap;Ljava/lang/Class;Ljava/lang/Class;)Ljava/util/SortedMap;";
const NAVIGABLE_FACTORY: &str =
    "(Ljava/util/NavigableMap;Ljava/lang/Class;Ljava/lang/Class;)Ljava/util/NavigableMap;";

pub(in crate::wasm::bytecode::collections) const FIELDS: &[ValType] = &[PAYLOAD; 4];
pub(in crate::wasm::bytecode::collections) const ENTRY_FIELDS: &[ValType] = &[PAYLOAD; 2];
pub(in crate::wasm::bytecode::collections) const FUNCTION_FIELDS: &[ValType] = &[PAYLOAD; 2];
pub(in crate::wasm::bytecode::collections) const BI_FUNCTION_FIELDS: &[ValType] =
    &[PAYLOAD, PAYLOAD, ValType::I32];

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Callback {
    ReplaceAll,
    Compute,
    Present,
    Absent,
    Merge,
}

impl Callback {
    fn call(self) -> (&'static str, &'static str, u32) {
        match self {
            Self::ReplaceAll => ("replaceAll", REPLACE_ALL, 1),
            Self::Compute => ("compute", COMPUTE_BINARY, 2),
            Self::Present => ("computeIfPresent", COMPUTE_BINARY, 2),
            Self::Absent => ("computeIfAbsent", COMPUTE_FUNCTION, 2),
            Self::Merge => ("merge", MERGE, 3),
        }
    }
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Factory(Class),
    Delegate(Builtin, &'static str, &'static str),
    Write(&'static str, &'static str, u32),
    PutAll,
    EntrySet,
    Callback(Callback),
    Apply(bool),
    Entry(entries::Method),
    Sorted(sorted::Method),
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Collections, "checkedMap", FACTORY) => Self::Factory(CheckedMap),
        (Collections, "checkedSortedMap", SORTED_FACTORY) => Self::Factory(CheckedSortedMap),
        (Collections, "checkedNavigableMap", NAVIGABLE_FACTORY) => Self::Factory(CheckedNavigableMap),
        (CheckedMap, "size", "()I") => Self::Delegate(Builtin::Collections(Map), "size", "()I"),
        (CheckedMap, "isEmpty", "()Z") => Self::Delegate(Builtin::Collections(Map), "isEmpty", "()Z"),
        (CheckedMap, "containsKey", HAS) => Self::Delegate(Builtin::Collections(Map), "containsKey", HAS),
        (CheckedMap, "containsValue", HAS) => Self::Delegate(Builtin::Collections(Map), "containsValue", HAS),
        (CheckedMap, "get", GET) => Self::Delegate(Builtin::Collections(Map), "get", GET),
        (CheckedMap, "remove", GET) => Self::Delegate(Builtin::Collections(Map), "remove", GET),
        (CheckedMap, "remove", MATCH) => Self::Delegate(Builtin::Collections(Map), "remove", MATCH),
        (CheckedMap, "clear", "()V") => Self::Delegate(Builtin::Collections(Map), "clear", "()V"),
        (CheckedMap, "keySet", SET_VIEW) => Self::Delegate(Builtin::Collections(Map), "keySet", SET_VIEW),
        (CheckedMap, "values", COLLECTION_VIEW) => Self::Delegate(Builtin::Collections(Map), "values", COLLECTION_VIEW),
        (CheckedMap, "forEach", FOR_EACH) => Self::Delegate(Builtin::Collections(Map), "forEach", FOR_EACH),
        (CheckedMap, "equals", HAS) => Self::Delegate(Builtin::Object, "equals", HAS),
        (CheckedMap, "hashCode", "()I") => Self::Delegate(Builtin::Object, "hashCode", "()I"),
        (CheckedMap, "toString", TEXT) => Self::Delegate(Builtin::Object, "toString", TEXT),
        (CheckedMap, "put", PAIR) => Self::Write("put", PAIR, 2),
        (CheckedMap, "putIfAbsent", PAIR) => Self::Write("putIfAbsent", PAIR, 2),
        (CheckedMap, "replace", PAIR) => Self::Write("replace", PAIR, 2),
        (CheckedMap, "replace", REPLACE) => Self::Write("replace", REPLACE, 3),
        (CheckedMap, "putAll", MAP) => Self::PutAll,
        (CheckedMap, "entrySet", SET_VIEW) => Self::EntrySet,
        (CheckedMap, "replaceAll", REPLACE_ALL) => Self::Callback(Callback::ReplaceAll),
        (CheckedMap, "compute", COMPUTE_BINARY) => Self::Callback(Callback::Compute),
        (CheckedMap, "computeIfPresent", COMPUTE_BINARY) => Self::Callback(Callback::Present),
        (CheckedMap, "computeIfAbsent", COMPUTE_FUNCTION) => Self::Callback(Callback::Absent),
        (CheckedMap, "merge", MERGE) => Self::Callback(Callback::Merge),
        (CheckedSortedMap | CheckedNavigableMap, "comparator", COMPARATOR) => Self::Delegate(Builtin::Collections(SortedMap), "comparator", COMPARATOR),
        (CheckedSortedMap | CheckedNavigableMap, "firstKey", NEXT) => Self::Delegate(Builtin::Collections(SortedMap), "firstKey", NEXT),
        (CheckedSortedMap | CheckedNavigableMap, "lastKey", NEXT) => Self::Delegate(Builtin::Collections(SortedMap), "lastKey", NEXT),
        (CheckedNavigableMap, "lowerKey", GET) => Self::Delegate(Builtin::Collections(NavigableMap), "lowerKey", GET),
        (CheckedNavigableMap, "floorKey", GET) => Self::Delegate(Builtin::Collections(NavigableMap), "floorKey", GET),
        (CheckedNavigableMap, "ceilingKey", GET) => Self::Delegate(Builtin::Collections(NavigableMap), "ceilingKey", GET),
        (CheckedNavigableMap, "higherKey", GET) => Self::Delegate(Builtin::Collections(NavigableMap), "higherKey", GET),
        (CheckedMapFunction, "apply", GET) => Self::Apply(false),
        (CheckedMapBiFunction, "apply", PAIR) => Self::Apply(true),
    }

    pub(super) fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(class, name, descriptor)
            .or_else(|| entries::Method::operation(class, name, descriptor).map(Self::Entry))
            .or_else(|| sorted::Method::operation(class, name, descriptor).map(Self::Sorted))
    }

    pub(super) fn signatures(
        class: Class,
    ) -> impl std::iter::Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(class)
            .chain(entries::Method::operation_signatures(class))
            .chain(sorted::Method::operation_signatures(class))
    }

    pub(super) fn access(self) -> u16 {
        match self {
            Self::Factory(_) => PUBLIC | STATIC,
            Self::Entry(method) => method.access(),
            Self::Sorted(method) => method.access(),
            _ => PUBLIC,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let locals = match self {
            Self::Entry(method) => return method.emit(class, linker, code),
            Self::Sorted(method) => return method.emit(class, linker, code),
            Self::Factory(view) => {
                for local in 0..3 {
                    nonnull(local, linker, &mut code);
                }
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::RefNull(NULL_REF),
                    W::StructNew(instance(view, linker)),
                ]);
                vec![]
            }
            Self::Delegate(owner, name, descriptor) => {
                if name == "equals" {
                    return_if_same(&mut code);
                }
                read(class, BASE, 0, &mut code);
                let count = linker.signature(descriptor)?.params.len() as u32;
                code.extend((1..=count).map(W::LocalGet));
                code.push(W::Call(virtual_call(owner, name, descriptor, linker)?));
                vec![]
            }
            Self::Write(name, descriptor, value) => {
                check_pair(class, 0, Some(1), value, value + 1, linker, &mut code)?;
                read(class, BASE, 0, &mut code);
                code.extend((1..=value).map(W::LocalGet));
                code.push(W::Call(virtual_method(
                    class, Map, name, descriptor, linker,
                )?));
                vec![PAYLOAD; 2]
            }
            Self::PutAll => put_all(class, linker, &mut code)?,
            Self::EntrySet => {
                read(class, ENTRY_SET, 0, &mut code);
                code.extend([W::LocalTee(1), W::RefIsNull, W::If(BlockType::Empty)]);
                receiver(class, 0, &mut code);
                read(class, BASE, 0, &mut code);
                code.push(W::Call(virtual_method(
                    class, Map, "entrySet", SET_VIEW, linker,
                )?));
                read(class, VALUE_TYPE, 0, &mut code);
                code.extend([
                    W::StructNew(instance(CheckedEntrySet, linker)),
                    W::LocalTee(1),
                    set(class, ENTRY_SET),
                    W::End,
                    W::LocalGet(1),
                ]);
                vec![PAYLOAD]
            }
            Self::Callback(kind) => callback(kind, class, linker, &mut code)?,
            Self::Apply(binary) => apply(binary, class, linker, &mut code)?,
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

fn instance<R: Read + Seek>(class: Class, linker: &mut Linker<R>) -> u32 {
    linker.builtin_instance(Builtin::Collections(class))
}

fn callback<R: Read + Seek>(
    kind: Callback,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (name, descriptor, function) = kind.call();
    let merge = matches!(kind, Callback::Merge);
    let check_merge_arguments = merge && linker.classes.target_release() >= 25;
    nonnull(function, linker, code);
    if check_merge_arguments {
        check_pair(class, 0, Some(1), 2, function + 1, linker, code)?;
    }
    read(class, BASE, 0, code);
    code.extend((1..function).map(W::LocalGet));
    code.extend([W::LocalGet(0), W::LocalGet(function)]);
    let adapter = if matches!(kind, Callback::Absent) {
        CheckedMapFunction
    } else {
        code.push(W::I32Const(i32::from(!merge)));
        CheckedMapBiFunction
    };
    code.extend([
        W::StructNew(instance(adapter, linker)),
        W::Call(virtual_method(class, Map, name, descriptor, linker)?),
    ]);
    Ok(if check_merge_arguments {
        vec![PAYLOAD; 2]
    } else {
        vec![]
    })
}

fn apply<R: Read + Seek>(
    binary: bool,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let result = if binary { 3 } else { 2 };
    let view = result + 1;
    let scratch = view + 1;
    let checked = instance(CheckedMap, linker);
    read(class, CALLBACK_DELEGATE, 0, code);
    code.push(W::LocalGet(1));
    if binary {
        code.push(W::LocalGet(2));
    }
    let (sam, descriptor) = if binary {
        (BI_FUNCTION, PAIR)
    } else {
        (FUNCTION, GET)
    };
    code.extend([
        W::Call(virtual_call(
            Builtin::Sam(sam),
            "apply",
            descriptor,
            linker,
        )?),
        W::LocalSet(result),
    ]);
    read(class, CALLBACK_VIEW, 0, code);
    code.push(W::LocalSet(view));
    if binary {
        read(class, CALLBACK_KEY, 0, code);
        code.push(W::If(BlockType::Empty));
    }
    read(checked, KEY_TYPE, view, code);
    code.push(W::LocalSet(scratch));
    check_type(1, scratch, true, linker, code)?;
    if binary {
        code.push(W::End);
    }
    read(checked, VALUE_TYPE, view, code);
    code.push(W::LocalSet(scratch));
    check_type(result, scratch, false, linker, code)?;
    code.push(W::LocalGet(result));
    Ok(vec![PAYLOAD; 4])
}

fn check_pair<R: Read + Seek>(
    class: u32,
    receiver: u32,
    key: Option<u32>,
    value: u32,
    scratch: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if let Some(key) = key {
        read(class, KEY_TYPE, receiver, code);
        code.push(W::LocalSet(scratch));
        check_type(key, scratch, true, linker, code)?;
    }
    read(class, VALUE_TYPE, receiver, code);
    code.push(W::LocalSet(scratch));
    check_type(value, scratch, false, linker, code)
}

fn check_type<R: Read + Seek>(
    value: u32,
    expected: u32,
    key: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let location = if key {
        " key into map with key type "
    } else {
        " value into map with value type "
    };
    checked_type::insert(value, expected, location, linker, code)
}

fn put_all<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const SOURCE: u32 = 2;
    const KEYS: u32 = 3;
    const VALUES: u32 = 4;
    const ENTRY: u32 = 5;
    const KEY: u32 = 6;
    const VALUE: u32 = 7;
    const SCRATCH: u32 = 8;
    const SIZE: u32 = 10;
    const INDEX: u32 = 11;
    let array = linker.classes.load("[Ljava/lang/Object;")?;
    code.extend([
        W::LocalGet(1),
        W::Call(virtual_method(class, Map, "entrySet", SET_VIEW, linker)?),
        W::Call(virtual_method(
            class,
            Collection,
            "toArray",
            PLAIN_ARRAY,
            linker,
        )?),
        W::LocalTee(SOURCE),
        W::RefCastNonNull(HeapType::Concrete(array)),
        W::ArrayLen,
        W::LocalTee(SIZE),
        W::ArrayNewDefault(array),
        W::LocalSet(KEYS),
        W::LocalGet(SIZE),
        W::ArrayNewDefault(array),
        W::LocalSet(VALUES),
    ]);
    let loop_start = [
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(SIZE),
        W::I32GeU,
        W::BrIf(1),
    ];
    let loop_end = [
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
    ];
    code.extend(loop_start.clone());
    code.extend([
        W::LocalGet(SOURCE),
        W::RefCastNonNull(HeapType::Concrete(array)),
        W::LocalGet(INDEX),
        W::ArrayGet(array),
        W::LocalSet(ENTRY),
    ]);
    entries::require_entry(ENTRY, linker, code);
    for (name, local) in [("getKey", KEY), ("getValue", VALUE)] {
        code.extend([
            W::LocalGet(ENTRY),
            W::Call(virtual_method(class, MapEntry, name, NEXT, linker)?),
            W::LocalSet(local),
        ]);
    }
    check_pair(class, 0, Some(KEY), VALUE, SCRATCH, linker, code)?;
    for (target, value) in [(KEYS, KEY), (VALUES, VALUE)] {
        code.extend([
            W::LocalGet(target),
            W::RefCastNonNull(HeapType::Concrete(array)),
            W::LocalGet(INDEX),
            W::LocalGet(value),
            W::ArraySet(array),
        ]);
    }
    code.extend(loop_end.clone());

    // Snapshot both sides of every mapping before the first backing write.
    code.extend([W::I32Const(0), W::LocalSet(INDEX)]);
    code.extend(loop_start);
    read(class, BASE, 0, code);
    for source in [KEYS, VALUES] {
        code.extend([
            W::LocalGet(source),
            W::RefCastNonNull(HeapType::Concrete(array)),
            W::LocalGet(INDEX),
            W::ArrayGet(array),
        ]);
    }
    code.extend([
        W::Call(virtual_method(class, Map, "put", PAIR, linker)?),
        W::Drop,
    ]);
    code.extend(loop_end);
    let mut locals = vec![PAYLOAD; 8];
    locals.extend([ValType::I32; 2]);
    Ok(locals)
}

fn return_if_same(code: &mut Vec<W<'static>>) {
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
