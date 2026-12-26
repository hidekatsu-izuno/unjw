//! IdentityHashMap over the WasmGC hash table with reference equality and
//! Java identity hashes.

use super::*;
use crate::wasm::bytecode::collections::list::abstract_methods;
use crate::wasm::bytecode::{concat, documents::nonnull};

pub(super) mod spliterator;
pub(in crate::wasm::bytecode) mod wire;

const ENTRY_NODE: u32 = 0;
const TEXT: &str = "()Ljava/lang/String;";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Init,
    InitCapacity,
    InitCopy,
    Apply(Key),
    PutAll,
    Size(bool),
    Clear,
    ContainsValue,
    View(Projection),
    ViewSize,
    ViewClear,
    ViewContains(Projection),
    ViewRemove(Projection),
    KeyRemoveAll,
    ViewRemoveAll,
    ViewIterator(Projection),
    EntryArray(bool),
    KeyHash,
    Next,
    HasNext,
    Remove,
    EntryRead(bool),
    EntryWrite,
    EntryHash,
    EntryEquals,
    EntryText,
    Hash,
    Equals,
    Clone,
    Traverse(bool),
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (IdentityHashMap, "<init>", "()V") => Self::Init,
        (IdentityHashMap, "<init>", "(I)V") => Self::InitCapacity,
        (IdentityHashMap, "<init>", MAP) => Self::InitCopy,
        (IdentityHashMap, "get", GET) => Self::Apply(Key::Get),
        (IdentityHashMap, "containsKey", HAS) => Self::Apply(Key::Contains),
        (IdentityHashMap, "containsValue", HAS) => Self::ContainsValue,
        (IdentityHashMap, "put", PAIR) => Self::Apply(Key::Put),
        (IdentityHashMap, "remove", GET) => Self::Apply(Key::Remove),
        (IdentityHashMap, "remove", MATCH) => Self::Apply(Key::RemoveMatch),
        (IdentityHashMap, "replace", REPLACE) => Self::Apply(Key::ReplaceMatch),
        (IdentityHashMap, "putAll", MAP) => Self::PutAll,
        (IdentityHashMap, "size", "()I") => Self::Size(false),
        (IdentityHashMap, "isEmpty", "()Z") => Self::Size(true),
        (IdentityHashMap, "clear", "()V") => Self::Clear,
        (IdentityHashMap, "keySet", SET_VIEW) => Self::View(Projection::Key),
        (IdentityHashMap, "values", COLLECTION_VIEW) => Self::View(Projection::Value),
        (IdentityHashMap, "entrySet", SET_VIEW) => Self::View(Projection::Entry),
        (IdentityHashMap, "hashCode", "()I") => Self::Hash,
        (IdentityHashMap, "equals", HAS) => Self::Equals,
        (IdentityHashMap, "clone", NEXT) => Self::Clone,
        (IdentityHashMap, "forEach", FOR_EACH) => Self::Traverse(false),
        (IdentityHashMap, "replaceAll", REPLACE_ALL) => Self::Traverse(true),
        (IdentityKeys | IdentityValues | IdentityEntries, "size", "()I") => Self::ViewSize,
        (IdentityKeys | IdentityValues | IdentityEntries, "clear", "()V") => Self::ViewClear,
        (IdentityKeys | IdentityValues | IdentityEntries, "contains", HAS) => Self::ViewContains(Projection::from_view(class)),
        (IdentityKeys | IdentityValues | IdentityEntries, "remove", HAS) => Self::ViewRemove(Projection::from_view(class)),
        (IdentityKeys, "removeAll", "(Ljava/util/Collection;)Z") => Self::KeyRemoveAll,
        (IdentityEntries, "removeAll", "(Ljava/util/Collection;)Z") => Self::ViewRemoveAll,
        (IdentityKeys | IdentityValues | IdentityEntries, "iterator", ITERATOR) => Self::ViewIterator(Projection::from_view(class)),
        (IdentityEntries, "toArray", "()[Ljava/lang/Object;") => Self::EntryArray(false),
        (IdentityEntries, "toArray", "([Ljava/lang/Object;)[Ljava/lang/Object;") => Self::EntryArray(true),
        (IdentityKeys, "hashCode", "()I") => Self::KeyHash,
        (IdentityIterator, "hasNext", HAS_NEXT) => Self::HasNext,
        (IdentityKeyIterator | IdentityValueIterator | IdentityEntryIterator, "next", NEXT) => Self::Next,
        (IdentityIterator | IdentityEntryIterator, "remove", "()V") => Self::Remove,
        (IdentityEntry, "getKey" | "getValue", NEXT) => Self::EntryRead(name == "getKey"),
        (IdentityEntry, "setValue", GET) => Self::EntryWrite,
        (IdentityEntry, "equals", HAS) => Self::EntryEquals,
        (IdentityEntry, "hashCode", "()I") => Self::EntryHash,
        (IdentityEntry, "toString", TEXT) => Self::EntryText,
    }

    pub(super) fn access(self) -> u16 {
        PUBLIC
    }

    pub(super) fn since(self) -> u16 {
        match self {
            Self::Apply(Key::RemoveMatch | Key::ReplaceMatch) => 21,
            _ => 8,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let locals = match self {
            Self::Init | Self::InitCapacity | Self::InitCopy => {
                init(self, class, linker, &mut code)?
            }
            Self::Apply(Key::Put) => {
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::Call(linker.map_helper(Helper::Identity(TableOperation::Put))),
                ]);
                vec![]
            }
            Self::Apply(operation) => {
                apply(class, operation, Storage::Identity, linker, &mut code)?
            }
            Self::PutAll => {
                code.extend([
                    W::LocalGet(1),
                    W::Call(virtual_method(class, Map, "size", "()I", linker)?),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::Return,
                    W::End,
                ]);
                let put = virtual_method(class, IdentityHashMap, "put", PAIR, linker)?;
                put_mappings(class, put, linker, &mut code)?
            }
            Self::Size(empty) => {
                read(class, SIZE, 0, &mut code);
                if empty {
                    code.push(W::I32Eqz);
                }
                vec![]
            }
            Self::Clear => {
                clear(class, table::Shape::Identity, linker, &mut code)?;
                vec![]
            }
            Self::ContainsValue => {
                let walk = Walk::new(class, 0, 2, linker, &mut code)?;
                walk.read(NODE_VALUE, &mut code);
                code.extend([
                    W::LocalGet(1),
                    W::RefEq,
                    W::If(BlockType::Empty),
                    W::I32Const(1),
                    W::Return,
                    W::End,
                ]);
                walk.finish(&mut code);
                code.push(W::I32Const(0));
                Walk::LOCALS.to_vec()
            }
            Self::View(projection) => views::view(class, projection, true, linker, &mut code),
            Self::ViewSize => {
                let map = linker
                    .classes
                    .load_builtin(Builtin::Collections(IdentityHashMap));
                read(class, 0, 0, &mut code);
                code.extend([
                    cast(map),
                    W::StructGet {
                        struct_type_index: map,
                        field_index: SIZE,
                    },
                ]);
                vec![]
            }
            Self::ViewClear => {
                read(class, 0, 0, &mut code);
                code.push(W::Call(virtual_method(
                    class,
                    IdentityHashMap,
                    "clear",
                    "()V",
                    linker,
                )?));
                vec![]
            }
            Self::ViewContains(projection) => {
                views::contains(class, projection, Iteration::Identity, linker, &mut code)?
            }
            Self::ViewRemove(Projection::Key) => {
                let map = linker
                    .classes
                    .load_builtin(Builtin::Collections(IdentityHashMap));
                read(class, 0, 0, &mut code);
                code.push(W::LocalSet(2));
                read(map, SIZE, 2, &mut code);
                code.extend([
                    W::LocalGet(2),
                    W::LocalGet(1),
                    W::Call(virtual_method(
                        class,
                        IdentityHashMap,
                        "remove",
                        GET,
                        linker,
                    )?),
                    W::Drop,
                ]);
                read(map, SIZE, 2, &mut code);
                code.push(W::I32Ne);
                vec![PAYLOAD]
            }
            Self::ViewRemove(projection) => {
                views::remove(class, projection, Iteration::Identity, linker, &mut code)?
            }
            Self::KeyRemoveAll => {
                // Snapshot first: the argument may itself be backed by this map.
                // KeySet.remove compares references, unlike argument.contains.
                nonnull(1, linker, &mut code);
                // Arrays.asList can return a narrower reference array on Java 8.
                let array = super::super::list::arrays(linker)?;
                let snapshot =
                    virtual_method(class, Collection, "toArray", "()[Ljava/lang/Object;", linker)?;
                let remove = virtual_method(class, IdentityKeys, "remove", HAS, linker)?;
                code.extend([
                    W::LocalGet(1),
                    W::Call(snapshot),
                    W::LocalSet(2),
                    W::Block(BlockType::Empty),
                    W::Loop(BlockType::Empty),
                    W::LocalGet(3),
                    W::LocalGet(2),
                    cast(array),
                    W::ArrayLen,
                    W::I32GeU,
                    W::BrIf(1),
                    W::LocalGet(0),
                    W::LocalGet(2),
                    cast(array),
                    W::LocalGet(3),
                    W::ArrayGet(array),
                    W::Call(remove),
                    W::LocalGet(4),
                    W::I32Or,
                    W::LocalSet(4),
                    W::LocalGet(3),
                    W::I32Const(1),
                    W::I32Add,
                    W::LocalSet(3),
                    W::Br(0),
                    W::End,
                    W::End,
                    W::LocalGet(4),
                ]);
                vec![PAYLOAD, ValType::I32, ValType::I32]
            }
            Self::ViewRemoveAll => abstract_methods::Method::Bulk(abstract_methods::Bulk::Remove)
                .emit_instructions(class, linker, &mut code)?,
            Self::ViewIterator(projection) => {
                views::iterator(class, projection, Iteration::Identity, linker, &mut code)?
            }
            Self::EntryArray(typed) => entry_array(class, typed, linker, &mut code)?,
            Self::HasNext => views::has_next(class, &mut code),
            Self::Next => views::next(class, Iteration::Identity, linker, &mut code)?,
            Self::Remove => views::remove_next(class, Iteration::Identity, linker, &mut code)?,
            Self::EntryRead(_)
            | Self::EntryWrite
            | Self::EntryHash
            | Self::EntryEquals
            | Self::EntryText => entry(self, class, linker, &mut code)?,
            Self::KeyHash | Self::Hash => hash(self, class, linker, &mut code)?,
            Self::Equals => equals(class, linker, &mut code)?,
            Self::Clone => clone_map(class, linker, &mut code)?,
            Self::Traverse(replace) => traverse(class, replace, linker, &mut code)?,
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

fn init<R: Read + Seek>(
    method: Method,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if matches!(method, Method::InitCapacity) {
        code.extend([
            W::LocalGet(1),
            W::I32Const(0),
            W::I32LtS,
            W::If(BlockType::Empty),
        ]);
        code.extend(exceptions::throw_new(
            linker.exception(Builtin::IllegalArgumentException),
        ));
        code.push(W::End);
    }
    receiver(class, 0, code);
    code.extend([W::F32Const((2.0f32 / 3.0).into()), set(class, LOAD_FACTOR)]);
    receiver(class, 0, code);
    match method {
        Method::Init => code.push(W::I32Const(32)),
        Method::InitCapacity | Method::InitCopy => {
            code.push(W::LocalGet(1));
            let expected = if matches!(method, Method::InitCapacity) {
                1
            } else {
                code.push(W::Call(virtual_method(class, Map, "size", "()I", linker)?));
                2
            };
            code.extend([
                W::F64ConvertI32U,
                W::F64Const(1.5.into()),
                W::F64Mul,
                W::I32TruncSatF64S,
                W::LocalSet(expected),
            ]);
            code.extend([
                W::LocalGet(expected),
                W::I32Const(4),
                W::I32LtU,
                W::If(BlockType::Result(ValType::I32)),
                W::I32Const(4),
                W::Else,
            ]);
            table::capacity(expected, code);
            code.push(W::End);
        }
        _ => unreachable!("identity map constructor"),
    }
    code.push(set(class, THRESHOLD));
    if matches!(method, Method::InitCopy) {
        code.extend([
            W::LocalGet(0),
            W::LocalGet(1),
            W::Call(virtual_method(
                class,
                IdentityHashMap,
                "putAll",
                MAP,
                linker,
            )?),
        ]);
        return Ok(vec![ValType::I32]);
    }
    Ok(vec![])
}

fn clone_map<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let array = nodes(linker)?;
    code.extend([
        W::LocalGet(0),
        W::LocalTee(1),
        W::Call(linker.object_clone()),
        W::LocalSet(0),
    ]);
    receiver(class, 0, code);
    read(class, TABLE, 1, code);
    code.extend([
        W::LocalTee(2),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
    ]);
    read(class, THRESHOLD, 1, code);
    code.push(W::Else);
    receiver(array, 2, code);
    code.extend([W::ArrayLen, W::End, set(class, THRESHOLD)]);
    for field in [TABLE, KEYS, VALUES, ENTRIES] {
        receiver(class, 0, code);
        code.extend([W::RefNull(NULL_REF), set(class, field)]);
    }
    receiver(class, 0, code);
    code.extend([W::I32Const(0), set(class, SIZE)]);
    let walk = Walk::new(class, 1, 3, linker, code)?;
    code.push(W::LocalGet(0));
    for field in [NODE_KEY, NODE_VALUE, NODE_HASH] {
        walk.read(field, code);
    }
    code.push(W::Call(linker.map_helper(Storage::Identity.insert())));
    walk.finish(code);
    receiver(class, 0, code);
    read(class, MOD_COUNT, 1, code);
    code.extend([set(class, MOD_COUNT), W::LocalGet(0)]);
    Ok([PAYLOAD; 2].into_iter().chain(Walk::LOCALS).collect())
}

fn entry_array<R: Read + Seek>(
    class: u32,
    typed: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let map = linker
        .classes
        .load_builtin(Builtin::Collections(IdentityHashMap));
    let list = linker.builtin_instance(Builtin::Collections(ArrayList));
    let entry = linker.builtin_instance(Builtin::Collections(SimpleEntry));
    let array = linker.classes.load("[Ljava/lang/Object;")?;
    let (owner, snapshot, index) = if typed { (2, 3, 4) } else { (1, 2, 3) };
    if typed {
        nonnull(1, linker, code);
    }
    read(class, 0, 0, code);
    code.push(W::LocalSet(owner));
    read(map, SIZE, owner, code);
    code.extend([W::ArrayNewDefault(array), W::LocalSet(snapshot)]);
    let walk = Walk::new(map, owner, index + 1, linker, code)?;
    receiver(array, snapshot, code);
    code.push(W::LocalGet(index));
    walk.read(NODE_KEY, code);
    walk.read(NODE_VALUE, code);
    code.extend([
        W::StructNew(entry),
        W::ArraySet(array),
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(index),
    ]);
    walk.finish(code);
    if typed {
        code.extend([
            W::I32Const(0),
            W::LocalGet(snapshot),
            W::LocalGet(index),
            W::StructNew(list),
            W::LocalGet(1),
            W::Call(virtual_method(
                class,
                ArrayList,
                "toArray",
                "([Ljava/lang/Object;)[Ljava/lang/Object;",
                linker,
            )?),
        ]);
    } else {
        code.push(W::LocalGet(snapshot));
    }
    Ok([PAYLOAD, PAYLOAD, ValType::I32]
        .into_iter()
        .chain(Walk::LOCALS)
        .collect())
}

fn entry<R: Read + Seek>(
    method: Method,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let node_local = if matches!(method, Method::EntryWrite | Method::EntryEquals) {
        2
    } else {
        1
    };
    let node = linker.classes.load_builtin(Builtin::Collections(HashNode));
    read(class, ENTRY_NODE, 0, code);
    code.extend([
        W::LocalTee(node_local),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    match method {
        Method::EntryEquals => code.extend([W::LocalGet(0), W::LocalGet(1), W::RefEq, W::Return]),
        Method::EntryHash => code.extend([
            W::LocalGet(0),
            W::Call(table::identity_hash(linker)?),
            W::Return,
        ]),
        Method::EntryText => {
            let (text, _) = linker.special_call(
                class,
                &MethodRef {
                    class: Builtin::Object.name().into(),
                    name: "toString".into(),
                    descriptor: TEXT.into(),
                },
                false,
            )?;
            code.extend([W::LocalGet(0), W::Call(text), W::Return]);
        }
        _ => {
            let message = concat::word("Entry was removed", linker);
            exceptions::throw_new_with_message(
                linker.exception(Builtin::IllegalStateException),
                W::Call(message),
                code,
            );
        }
    }
    code.push(W::End);
    match method {
        Method::EntryRead(key) => read(
            node,
            if key { NODE_KEY } else { NODE_VALUE },
            node_local,
            code,
        ),
        Method::EntryWrite => exchange_value(node, NODE_VALUE, node_local, 1, code),
        Method::EntryHash => {
            let hash = table::identity_hash(linker)?;
            for field in [NODE_KEY, NODE_VALUE] {
                read(node, field, node_local, code);
                code.push(W::Call(hash));
            }
            code.push(W::I32Xor);
        }
        Method::EntryEquals => {
            let entry = linker.classes.load_builtin(Builtin::Collections(MapEntry));
            code.push(W::LocalGet(1));
            linker.type_test(entry, code);
            return_false_unless(code);
            for (field, name) in [(NODE_KEY, "getKey"), (NODE_VALUE, "getValue")] {
                code.extend([
                    W::LocalGet(1),
                    W::Call(virtual_method(class, MapEntry, name, NEXT, linker)?),
                ]);
                read(node, field, node_local, code);
                code.push(W::RefEq);
                if field == NODE_KEY {
                    return_false_unless(code);
                }
            }
        }
        Method::EntryText => {
            for (local, field) in [(2, NODE_KEY), (3, NODE_VALUE)] {
                read(node, field, node_local, code);
                code.push(W::LocalSet(local));
            }
            views::pair_text(2, 3, linker, code)?;
            return Ok(vec![PAYLOAD; 3]);
        }
        _ => unreachable!("identity map entry method"),
    }
    Ok(vec![PAYLOAD])
}

fn return_false_unless(code: &mut Vec<W<'static>>) {
    code.extend([
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
}

struct Walk {
    table: u32,
    bucket: u32,
    node: u32,
    array: u32,
    entry: u32,
}

impl Walk {
    const LOCALS: [ValType; 3] = [PAYLOAD, ValType::I32, PAYLOAD];

    fn new<R: Read + Seek>(
        map: u32,
        owner: u32,
        first: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Self> {
        let walk = Self {
            table: first,
            bucket: first + 1,
            node: first + 2,
            array: nodes(linker)?,
            entry: linker.classes.load_builtin(Builtin::Collections(HashNode)),
        };
        read(map, TABLE, owner, code);
        code.extend([
            W::LocalTee(walk.table),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(walk.bucket),
        ]);
        receiver(walk.array, walk.table, code);
        code.extend([W::ArrayLen, W::I32GeU, W::BrIf(1)]);
        receiver(walk.array, walk.table, code);
        code.extend([
            W::LocalGet(walk.bucket),
            W::ArrayGet(walk.array),
            W::LocalSet(walk.node),
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(walk.node),
            W::RefIsNull,
            W::BrIf(1),
        ]);
        Ok(walk)
    }

    fn read(&self, field: u32, code: &mut Vec<W<'static>>) {
        read(self.entry, field, self.node, code);
    }

    fn finish(self, code: &mut Vec<W<'static>>) {
        self.read(NODE_NEXT, code);
        code.extend([
            W::LocalSet(self.node),
            W::Br(0),
            W::End,
            W::End,
            W::LocalGet(self.bucket),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(self.bucket),
            W::Br(0),
            W::End,
            W::End,
            W::End,
        ]);
    }
}

fn hash<R: Read + Seek>(
    method: Method,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let map = linker
        .classes
        .load_builtin(Builtin::Collections(IdentityHashMap));
    let hash = table::identity_hash(linker)?;
    let key_set = matches!(method, Method::KeyHash);
    let owner = if key_set {
        read(class, 0, 0, code);
        code.push(W::LocalSet(2));
        2
    } else {
        0
    };
    let walk = Walk::new(map, owner, 3, linker, code)?;
    code.push(W::LocalGet(1));
    walk.read(NODE_KEY, code);
    code.push(W::Call(hash));
    if !key_set {
        walk.read(NODE_VALUE, code);
        code.extend([W::Call(hash), W::I32Xor]);
    }
    code.extend([W::I32Add, W::LocalSet(1)]);
    walk.finish(code);
    code.push(W::LocalGet(1));
    Ok([ValType::I32, PAYLOAD]
        .into_iter()
        .chain(Walk::LOCALS)
        .collect())
}

fn equals<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let map = linker.classes.load_builtin(Builtin::Collections(Map));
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
    linker.type_test(class, code);
    code.push(W::If(BlockType::Empty));
    read(class, SIZE, 0, code);
    read(class, SIZE, 1, code);
    code.push(W::I32Eq);
    return_false_unless(code);
    let walk = Walk::new(class, 1, 3, linker, code)?;
    code.push(W::LocalGet(0));
    walk.read(NODE_KEY, code);
    walk.read(NODE_HASH, code);
    code.extend([
        W::Call(linker.map_helper(Storage::Identity.lookup())),
        W::LocalTee(2),
        W::RefIsNull,
        W::I32Eqz,
    ]);
    return_false_unless(code);
    walk.read(NODE_VALUE, code);
    read(walk.entry, NODE_VALUE, 2, code);
    code.push(W::RefEq);
    return_false_unless(code);
    walk.finish(code);
    code.extend([W::I32Const(1), W::Return, W::End, W::LocalGet(1)]);
    linker.type_test(map, code);
    return_false_unless(code);
    let entries = virtual_method(class, Map, "entrySet", SET_VIEW, linker)?;
    let equals =
        crate::wasm::bytecode::documents::virtual_call(Builtin::Object, "equals", HAS, linker)?;
    code.extend([
        W::LocalGet(0),
        W::Call(entries),
        W::LocalGet(1),
        W::Call(entries),
        W::Call(equals),
    ]);
    Ok(std::iter::once(PAYLOAD).chain(Walk::LOCALS).collect())
}

fn traverse<R: Read + Seek>(
    class: u32,
    replace: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (owner, name, descriptor) = if replace {
        ("java/util/function/BiFunction", "apply", PAIR)
    } else {
        (
            "java/util/function/BiConsumer",
            "accept",
            "(Ljava/lang/Object;Ljava/lang/Object;)V",
        )
    };
    let callback = linker
        .virtual_call(
            class,
            &MethodRef {
                class: owner.into(),
                name: name.into(),
                descriptor: descriptor.into(),
            },
            true,
        )?
        .0;
    nonnull(1, linker, code);
    read(class, MOD_COUNT, 0, code);
    code.push(W::LocalSet(2));
    let walk = Walk::new(class, 0, 3, linker, code)?;
    code.push(W::LocalGet(1));
    walk.read(NODE_KEY, code);
    walk.read(NODE_VALUE, code);
    code.push(W::Call(callback));
    if replace {
        code.push(W::LocalSet(6));
    }
    read(class, MOD_COUNT, 0, code);
    code.extend([W::LocalGet(2), W::I32Ne, W::If(BlockType::Empty)]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::ConcurrentModificationException),
    ));
    code.push(W::End);
    if replace {
        receiver(walk.entry, walk.node, code);
        code.extend([W::LocalGet(6), set(walk.entry, NODE_VALUE)]);
    }
    walk.finish(code);
    Ok([ValType::I32]
        .into_iter()
        .chain(Walk::LOCALS)
        .chain(replace.then_some(PAYLOAD))
        .collect())
}
