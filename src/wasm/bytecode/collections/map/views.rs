use super::*;
mod sequenced;
pub(super) use sequenced::{default_edge, default_operation, default_reverse, default_view};

const MAP_REF: u32 = 0;
const CURRENT: u32 = 1;
const NEXT_NODE: u32 = 2;
const BUCKET: u32 = 3;
const EXPECTED: u32 = 4;
const PROJECTION: u32 = 5;
const DIRECTION: u32 = 6;
const VIEW_REVERSED: u32 = 1;
const LAST_ENTRY: u32 = 7;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Iteration {
    Hash,
    Linked(u32),
    Identity,
    Hashtable(bool),
}

impl Iteration {
    fn map(self) -> Class {
        match self {
            Self::Identity => IdentityHashMap,
            Self::Hashtable(_) => Hashtable,
            _ => HashMap,
        }
    }

    fn storage(self) -> Storage {
        match self {
            Self::Identity => Storage::Identity,
            Self::Hashtable(_) => Storage::Hashtable,
            _ => Storage::Hash { evict: false },
        }
    }

    fn shape(self) -> table::Shape {
        match self {
            Self::Identity => table::Shape::Identity,
            Self::Hashtable(_) => table::Shape::Hashtable,
            _ => table::Shape::Hash,
        }
    }

    fn descending(self) -> bool {
        matches!(self, Self::Hashtable(_))
    }

    fn checks_links(self) -> bool {
        matches!(self, Self::Hash | Self::Linked(_))
    }
}

pub(super) fn view<R: Read + Seek>(
    class: u32,
    projection: Projection,
    identity: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    let view = linker.builtin_instance(Builtin::Collections(if identity {
        projection.identity_class()
    } else {
        projection.class()
    }));
    let field = projection.field();
    read(class, field, 0, code);
    code.extend([W::LocalTee(1), W::RefIsNull, W::If(BlockType::Empty)]);
    receiver(class, 0, code);
    if !identity {
        let ordered_view = linker.builtin_instance(Builtin::Collections(projection.linked_class()));
        linked::test(linked::map_type(linker), 0, code);
        code.extend([
            W::If(BlockType::Result(PAYLOAD)),
            W::LocalGet(0),
            W::I32Const(0),
            W::StructNew(ordered_view),
            W::Else,
        ]);
    }
    code.extend([W::LocalGet(0), W::StructNew(view)]);
    if !identity {
        code.push(W::End);
    }
    code.extend([W::LocalTee(1), set(class, field), W::End, W::LocalGet(1)]);
    vec![PAYLOAD]
}

pub(super) fn reverse_collection<R: Read + Seek>(
    class: u32,
    projection: Projection,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (name, signature) = projection.sequenced_view();
    read(class, VIEW_REVERSED, 0, code);
    code.push(W::If(BlockType::Result(PAYLOAD)));
    read(class, MAP_REF, 0, code);
    code.extend([
        W::Call(virtual_method(
            class,
            LinkedHashMap,
            name,
            signature,
            linker,
        )?),
        W::Else,
    ]);
    read(class, MAP_REF, 0, code);
    code.extend([W::I32Const(1), W::StructNew(class), W::End]);
    Ok(Vec::new())
}

pub(super) fn collection_edge<R: Read + Seek>(
    class: u32,
    projection: Projection,
    last: bool,
    remove: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let map = linked::map_type(linker);
    let entry = linked::entry_type(linker);
    read(class, MAP_REF, 0, code);
    code.push(W::LocalSet(1));
    read(class, VIEW_REVERSED, 0, code);
    if last {
        code.push(W::I32Eqz);
    }
    code.push(W::If(BlockType::Result(PAYLOAD)));
    linked::edge(map, 1, true, code);
    code.push(W::Else);
    linked::edge(map, 1, false, code);
    code.extend([
        W::End,
        W::LocalTee(2),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::NoSuchElementException),
    ));
    code.push(W::End);
    match projection {
        Projection::Key => read(entry, NODE_KEY, 2, code),
        Projection::Value => read(entry, NODE_VALUE, 2, code),
        Projection::Entry => code.push(W::LocalGet(2)),
    }
    if remove {
        code.extend([
            W::LocalGet(1),
            W::LocalGet(2),
            W::Call(linker.map_helper(Helper::Unlink)),
        ]);
    }
    Ok(vec![PAYLOAD; 2])
}

pub(super) fn iterator<R: Read + Seek>(
    class: u32,
    projection: Projection,
    iteration: Iteration,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    read(class, MAP_REF, 0, code);
    code.push(W::LocalSet(1));
    new_iterator(1, 2, 3, projection, iteration, linker, code)?;
    code.push(W::LocalGet(2));
    Ok(vec![PAYLOAD; 3])
}

pub(super) fn new_iterator<R: Read + Seek>(
    map_local: u32,
    iterator_local: u32,
    table: u32,
    projection: Projection,
    iteration: Iteration,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let identity = iteration == Iteration::Identity;
    let iterator = linker.builtin_instance(Builtin::Collections(if iteration.descending() {
        HashtableEnumerator
    } else if identity {
        match projection {
            Projection::Key => IdentityKeyIterator,
            Projection::Value => IdentityValueIterator,
            Projection::Entry => IdentityEntryIterator,
        }
    } else {
        HashIterator
    }));
    let map = linker
        .classes
        .load_builtin(Builtin::Collections(iteration.map()));
    let array = iteration.shape().array(linker)?;
    code.extend([
        W::LocalGet(map_local),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
    ]);
    if iteration.descending() {
        read(map, TABLE, map_local, code);
        code.extend([
            W::LocalTee(table),
            W::RefIsNull,
            W::If(BlockType::Result(ValType::I32)),
            W::I32Const(0),
            W::Else,
        ]);
        receiver(array, table, code);
        code.extend([W::ArrayLen, W::End]);
    } else {
        code.push(W::I32Const(0));
    }
    read(map, MOD_COUNT, map_local, code);
    code.push(W::I32Const(projection.field() as i32));
    if !iteration.checks_links() {
        code.push(W::I32Const(i32::from(
            iteration == Iteration::Hashtable(true),
        )));
        if identity && projection == Projection::Entry {
            code.push(W::RefNull(NULL_REF));
        }
        code.extend([W::StructNew(iterator), W::LocalSet(iterator_local)]);
        scan_buckets(iterator, map, array, iterator_local, table, iteration, code);
        return Ok(());
    }
    let linked = linked::map_type(linker);
    if let Iteration::Linked(view) = iteration {
        read(view, VIEW_REVERSED, 0, code);
        code.extend([
            W::If(BlockType::Result(ValType::I32)),
            W::I32Const(-1),
            W::Else,
            W::I32Const(1),
            W::End,
        ]);
    } else {
        linked::test(linked, map_local, code);
    }
    code.extend([W::StructNew(iterator), W::LocalSet(iterator_local)]);
    read(iterator, DIRECTION, iterator_local, code);
    code.push(W::If(BlockType::Empty));
    receiver(iterator, iterator_local, code);
    read(iterator, DIRECTION, iterator_local, code);
    code.extend([W::I32Const(0), W::I32LtS, W::If(BlockType::Result(PAYLOAD))]);
    linked::edge(linked, map_local, true, code);
    code.push(W::Else);
    linked::edge(linked, map_local, false, code);
    code.extend([W::End, set(iterator, NEXT_NODE), W::Else]);
    scan_buckets(iterator, map, array, iterator_local, table, iteration, code);
    code.push(W::End);
    Ok(())
}

pub(super) fn enumeration<R: Read + Seek>(
    projection: Projection,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    new_iterator(
        0,
        1,
        2,
        projection,
        Iteration::Hashtable(true),
        linker,
        code,
    )?;
    code.push(W::LocalGet(1));
    Ok(vec![PAYLOAD; 2])
}

fn scan_buckets(
    iterator: u32,
    map: u32,
    array: u32,
    local: u32,
    table: u32,
    iteration: Iteration,
    code: &mut Vec<W<'static>>,
) {
    read(iterator, MAP_REF, local, code);
    code.extend([
        cast(map),
        W::StructGet {
            struct_type_index: map,
            field_index: TABLE,
        },
        W::LocalTee(table),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    code.extend([W::Block(BlockType::Empty), W::Loop(BlockType::Empty)]);
    read(iterator, BUCKET, local, code);
    if iteration.descending() {
        code.extend([W::I32Eqz, W::BrIf(1)]);
        receiver(iterator, local, code);
        read(iterator, BUCKET, local, code);
        code.extend([W::I32Const(1), W::I32Sub, set(iterator, BUCKET)]);
    } else {
        receiver(array, table, code);
        code.extend([W::ArrayLen, W::I32GeU, W::BrIf(1)]);
    }
    receiver(iterator, local, code);
    receiver(array, table, code);
    read(iterator, BUCKET, local, code);
    code.extend([W::ArrayGet(array), set(iterator, NEXT_NODE)]);
    if !iteration.descending() {
        increment(iterator, BUCKET, local, code);
    }
    read(iterator, NEXT_NODE, local, code);
    code.extend([W::RefIsNull, W::BrIf(0), W::End, W::End, W::End]);
}

pub(super) fn has_next(class: u32, code: &mut Vec<W<'static>>) -> Vec<ValType> {
    read(class, NEXT_NODE, 0, code);
    code.extend([W::RefIsNull, W::I32Eqz]);
    Vec::new()
}

pub(super) fn next<R: Read + Seek>(
    class: u32,
    iteration: Iteration,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let map = linker
        .classes
        .load_builtin(Builtin::Collections(iteration.map()));
    let node = linker
        .classes
        .load_builtin(Builtin::Collections(iteration.shape().node()));
    let array = iteration.shape().array(linker)?;
    if iteration != Iteration::Hashtable(true) {
        check_version(class, map, linker, code);
    }
    read(class, NEXT_NODE, 0, code);
    code.extend([W::LocalTee(1), W::RefIsNull, W::If(BlockType::Empty)]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::NoSuchElementException),
    ));
    code.push(W::End);
    receiver(class, 0, code);
    code.extend([W::LocalGet(1), set(class, CURRENT)]);
    receiver(class, 0, code);
    if !iteration.checks_links() {
        read(node, NODE_NEXT, 1, code);
    } else {
        let linked_entry = linked::entry_type(linker);
        read(class, DIRECTION, 0, code);
        code.push(W::If(BlockType::Result(PAYLOAD)));
        read(class, DIRECTION, 0, code);
        code.extend([W::I32Const(0), W::I32LtS, W::If(BlockType::Result(PAYLOAD))]);
        read(linked_entry, linked::BEFORE, 1, code);
        code.push(W::Else);
        read(linked_entry, linked::AFTER, 1, code);
        code.extend([W::End, W::Else]);
        read(node, NODE_NEXT, 1, code);
        code.push(W::End);
    }
    code.push(set(class, NEXT_NODE));
    read(class, NEXT_NODE, 0, code);
    code.push(W::RefIsNull);
    if iteration.checks_links() {
        read(class, DIRECTION, 0, code);
        code.extend([W::I32Eqz, W::I32And]);
    }
    code.push(W::If(BlockType::Empty));
    scan_buckets(class, map, array, 0, 2, iteration, code);
    code.push(W::End);
    for (projection, field) in [(Projection::Key, NODE_KEY), (Projection::Value, NODE_VALUE)] {
        read(class, PROJECTION, 0, code);
        code.extend([
            W::I32Const(projection.field() as i32),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        read(node, field, 1, code);
        code.extend([W::Return, W::End]);
    }
    if iteration == Iteration::Identity {
        let entry = linker.builtin_instance(Builtin::Collections(IdentityEntry));
        let cursor = linker
            .classes
            .load_builtin(Builtin::Collections(IdentityEntryIterator));
        receiver(cursor, 0, code);
        code.extend([
            W::LocalGet(1),
            W::StructNew(entry),
            W::LocalTee(2),
            set(cursor, LAST_ENTRY),
            W::LocalGet(2),
        ]);
    } else {
        code.push(W::LocalGet(1));
    }
    Ok(vec![PAYLOAD; 2])
}

pub(super) fn remove_next<R: Read + Seek>(
    class: u32,
    iteration: Iteration,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let map = linker
        .classes
        .load_builtin(Builtin::Collections(iteration.map()));
    if iteration.descending() {
        read(class, DIRECTION, 0, code);
        code.push(W::If(BlockType::Empty));
        code.extend(exceptions::throw_new(
            linker.exception(Builtin::UnsupportedOperationException),
        ));
        code.push(W::End);
    }
    read(class, CURRENT, 0, code);
    code.extend([W::LocalTee(1), W::RefIsNull, W::If(BlockType::Empty)]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::IllegalStateException),
    ));
    code.push(W::End);
    check_version(class, map, linker, code);
    read(class, MAP_REF, 0, code);
    let unlink = iteration.storage().unlink();
    code.extend([W::LocalGet(1), W::Call(linker.map_helper(unlink))]);
    if iteration == Iteration::Identity {
        let cursor = linker
            .classes
            .load_builtin(Builtin::Collections(IdentityEntryIterator));
        let entry = linker
            .classes
            .load_builtin(Builtin::Collections(IdentityEntry));
        read(class, PROJECTION, 0, code);
        code.extend([
            W::I32Const(ENTRIES as i32),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        read(cursor, LAST_ENTRY, 0, code);
        code.extend([cast(entry), W::RefNull(NULL_REF), set(entry, 0)]);
        receiver(cursor, 0, code);
        code.extend([W::RefNull(NULL_REF), set(cursor, LAST_ENTRY), W::End]);
    }
    receiver(class, 0, code);
    code.extend([W::RefNull(NULL_REF), set(class, CURRENT)]);
    receiver(class, 0, code);
    read(class, MAP_REF, 0, code);
    code.extend([
        cast(map),
        W::StructGet {
            struct_type_index: map,
            field_index: MOD_COUNT,
        },
        set(class, EXPECTED),
    ]);
    Ok(vec![PAYLOAD])
}

fn check_version<R: Read + Seek>(
    iterator: u32,
    map: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    read(iterator, MAP_REF, 0, code);
    code.extend([
        cast(map),
        W::StructGet {
            struct_type_index: map,
            field_index: MOD_COUNT,
        },
    ]);
    read(iterator, EXPECTED, 0, code);
    code.extend([W::I32Ne, W::If(BlockType::Empty)]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::ConcurrentModificationException),
    ));
    code.push(W::End);
}

pub(super) fn contains<R: Read + Seek>(
    class: u32,
    projection: Projection,
    iteration: Iteration,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if projection == Projection::Entry {
        return find_mapping(class, projection, false, iteration, linker, code);
    }
    let name = if projection == Projection::Key {
        "containsKey"
    } else {
        "containsValue"
    };
    read(class, MAP_REF, 0, code);
    code.extend([
        W::LocalGet(1),
        W::Call(virtual_method(class, iteration.map(), name, HAS, linker)?),
    ]);
    Ok(Vec::new())
}

pub(super) fn remove<R: Read + Seek>(
    class: u32,
    projection: Projection,
    iteration: Iteration,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if projection == Projection::Value {
        read(class, MAP_REF, 0, code);
        code.push(W::LocalSet(2));
        return search_value(class, 2, true, iteration, linker, code);
    }
    find_mapping(class, projection, true, iteration, linker, code)
}

fn search_value<R: Read + Seek>(
    class: u32,
    map_local: u32,
    remove: bool,
    iteration: Iteration,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let local = if remove { 3 } else { 2 };
    new_iterator(
        map_local,
        local,
        local + 1,
        Projection::Value,
        iteration,
        linker,
        code,
    )?;
    let has_next = virtual_method(class, Iterator, "hasNext", HAS_NEXT, linker)?;
    let next = virtual_method(class, Iterator, "next", NEXT, linker)?;
    let equal = value_equality(class, iteration, linker)?;
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(local),
        W::Call(has_next),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(1),
        W::LocalGet(local),
        W::Call(next),
        equal,
        W::If(BlockType::Empty),
    ]);
    if remove {
        code.extend([
            W::LocalGet(local),
            W::Call(virtual_method(class, Iterator, "remove", "()V", linker)?),
        ]);
    }
    code.extend([
        W::I32Const(1),
        W::Return,
        W::End,
        W::Br(0),
        W::End,
        W::End,
        W::I32Const(0),
    ]);
    Ok(vec![PAYLOAD; if remove { 3 } else { 2 }])
}

fn find_mapping<R: Read + Seek>(
    class: u32,
    projection: Projection,
    remove: bool,
    iteration: Iteration,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let is_entry = projection == Projection::Entry;
    let capture_value = is_entry && iteration == Iteration::Identity;
    let expected = 4;
    let (key, found) = (2, 3);
    let storage = iteration.storage();
    let node = linker
        .classes
        .load_builtin(Builtin::Collections(iteration.shape().node()));
    if is_entry {
        let entry = linker.classes.load_builtin(Builtin::Collections(MapEntry));
        code.push(W::LocalGet(1));
        linker.type_test(entry, code);
        code.extend([
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::I32Const(0),
            W::Return,
            W::End,
        ]);
        code.extend([
            W::LocalGet(1),
            W::Call(virtual_method(class, MapEntry, "getKey", NEXT, linker)?),
        ]);
    } else {
        code.push(W::LocalGet(1));
    }
    code.push(W::LocalSet(key));
    if iteration.descending() {
        crate::wasm::bytecode::documents::nonnull(key, linker, code);
    }
    if capture_value {
        code.extend([
            W::LocalGet(1),
            W::Call(virtual_method(class, MapEntry, "getValue", NEXT, linker)?),
            W::LocalSet(expected),
        ]);
    }
    read(class, MAP_REF, 0, code);
    code.extend([
        W::LocalGet(key),
        W::LocalGet(key),
        W::Call(linker.map_helper(storage.hash())),
        W::Call(linker.map_helper(storage.lookup())),
        W::LocalTee(found),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
    if is_entry {
        if capture_value {
            code.push(W::LocalGet(expected));
        } else {
            code.extend([
                W::LocalGet(1),
                W::Call(virtual_method(class, MapEntry, "getValue", NEXT, linker)?),
            ]);
        }
        read(node, NODE_VALUE, found, code);
        code.extend([
            value_equality(class, iteration, linker)?,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::I32Const(0),
            W::Return,
            W::End,
        ]);
    }
    if remove {
        read(class, MAP_REF, 0, code);
        code.extend([
            W::LocalGet(found),
            W::Call(linker.map_helper(storage.unlink())),
        ]);
    }
    code.push(W::I32Const(1));
    Ok(vec![PAYLOAD; if capture_value { 3 } else { 2 }])
}

fn value_equality<R: Read + Seek>(
    class: u32,
    iteration: Iteration,
    linker: &mut Linker<R>,
) -> Result<W<'static>> {
    Ok(if iteration == Iteration::Identity {
        W::RefEq
    } else {
        W::Call(objects_equal(class, linker)?)
    })
}

pub(super) fn entry_equals<R: Read + Seek>(
    class: u32,
    key: u32,
    value: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let entry = linker.classes.load_builtin(Builtin::Collections(MapEntry));
    code.push(W::LocalGet(1));
    linker.type_test(entry, code);
    code.extend([
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
    let equal = objects_equal(class, linker)?;
    read(class, key, 0, code);
    code.extend([
        W::LocalGet(1),
        W::Call(virtual_method(class, MapEntry, "getKey", NEXT, linker)?),
        W::Call(equal),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
    read(class, value, 0, code);
    code.extend([
        W::LocalGet(1),
        W::Call(virtual_method(class, MapEntry, "getValue", NEXT, linker)?),
        W::Call(equal),
    ]);
    Ok(Vec::new())
}

pub(super) fn entry_hash<R: Read + Seek>(
    class: u32,
    [key, value]: [u32; 2],
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    for (field, local) in [(key, 1), (value, 2)] {
        read(class, field, 0, code);
        code.push(W::LocalSet(local));
        table::raw_hash(local, linker, code)?;
    }
    code.push(W::I32Xor);
    Ok(vec![PAYLOAD; 2])
}

pub(super) fn initialize_entry<R: Read + Seek>(
    class: u32,
    copy: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    for (field, reader) in ["getKey", "getValue"].into_iter().enumerate() {
        receiver(class, 0, code);
        if copy {
            code.extend([
                W::LocalGet(1),
                W::Call(virtual_method(class, MapEntry, reader, NEXT, linker)?),
            ]);
        } else {
            code.push(W::LocalGet(field as u32 + 1));
        }
        code.push(set(class, field as u32));
    }
    Ok(Vec::new())
}

pub(super) fn pair_text<R: Read + Seek>(
    key: u32,
    value: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    use crate::wasm::bytecode::concat;
    concat::object_string(key, linker, code)?;
    code.push(W::Call(concat::word("=", linker)));
    concat::object_string(value, linker, code)?;
    code.push(W::Call(linker.concatenate_strings(3)));
    Ok(())
}

pub(super) fn iter_entries<R: Read + Seek>(
    class: u32,
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<(u32, u32)> {
    let entry_set = virtual_method(class, Map, "entrySet", SET_VIEW, linker)?;
    let iter = virtual_method(class, Set, "iterator", ITERATOR, linker)?;
    let has_next = virtual_method(class, Iterator, "hasNext", HAS_NEXT, linker)?;
    let next = virtual_method(class, Iterator, "next", NEXT, linker)?;
    code.extend([
        W::LocalGet(0),
        W::Call(entry_set),
        W::Call(iter),
        W::LocalSet(local),
    ]);
    Ok((has_next, next))
}

pub(super) fn map_hash<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (has_next, next) = iter_entries(class, 1, linker, code)?;
    let hash = virtual_method(class, MapEntry, "hashCode", "()I", linker)?;
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(1),
        W::Call(has_next),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(2),
        W::LocalGet(1),
        W::Call(next),
        W::Call(hash),
        W::I32Add,
        W::LocalSet(2),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(2),
    ]);
    Ok(vec![PAYLOAD, ValType::I32])
}

pub(super) fn map_equals<R: Read + Seek>(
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
    linker.type_test(map, code);
    code.extend([
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
    // Map.equals uses the receiver's entry set for membership tests. In
    // particular, the other map may have a different key comparator.
    let entries = virtual_method(class, Map, "entrySet", SET_VIEW, linker)?;
    code.extend([
        W::LocalGet(0),
        W::Call(entries),
        W::LocalGet(1),
        W::Call(entries),
        W::Call(objects_equal(class, linker)?),
    ]);
    Ok(vec![])
}
