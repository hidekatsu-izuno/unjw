//! Live map views and iterators that keep only the next and current keys alive.

use super::*;

pub(super) const OWNER: u32 = 0;
const NEXT_NODE: u32 = 1;
const RETURNED: u32 = 2;
const NEXT_KEY: u32 = 3;
const CURRENT_KEY: u32 = 4;
const BUCKET: u32 = 5;
const EXPECTED: u32 = 6;
const PROJECT: u32 = 7;
const READY: u32 = 8;

pub(in crate::wasm::bytecode::collections) const ITERATOR_FIELDS: &[ValType] = &[
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I32,
];

pub(super) fn create<R: Read + Seek>(
    class: u32,
    project: Projection,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    let view = linker.builtin_instance(Builtin::Collections(match project {
        Projection::Key => WeakKeys,
        Projection::Value => WeakValues,
        Projection::Entry => WeakEntries,
    }));
    let field = project.field();
    read(class, field, 0, code);
    code.extend([W::LocalTee(1), W::RefIsNull, W::If(BlockType::Empty)]);
    receiver(class, 0, code);
    code.extend([
        W::LocalGet(0),
        W::StructNew(view),
        W::LocalTee(1),
        set(class, field),
        W::End,
        W::LocalGet(1),
    ]);
    vec![PAYLOAD]
}

pub(super) fn create_iterator<R: Read + Seek>(
    owner: u32,
    projection: Projection,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let map = linker
        .classes
        .load_builtin(Builtin::Collections(WeakHashMap));
    let iterator = linker.builtin_instance(Builtin::Collections(WeakIterator));
    let array = nodes(linker)?;
    expunge(owner, linker, code);
    code.push(W::LocalGet(owner));
    code.extend([const { W::RefNull(NULL_REF) }; 4]);
    read(map, SIZE, owner, code);
    code.extend([W::If(BlockType::Result(ValType::I32))]);
    read(map, TABLE, owner, code);
    code.extend([cast(array), W::ArrayLen, W::Else, W::I32Const(0), W::End]);
    read(map, MOD_COUNT, owner, code);
    code.extend([
        W::I32Const(projection.field() as i32),
        W::I32Const(0),
        W::StructNew(iterator),
    ]);
    Ok(())
}

pub(super) fn has_next<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const ENTRY: u32 = 1;
    const KEY: u32 = 2;
    const INDEX: u32 = 3;
    const MAP_LOCAL: u32 = 4;
    let map = linker
        .classes
        .load_builtin(Builtin::Collections(WeakHashMap));
    let entry = linker.classes.load_builtin(Builtin::Collections(WeakEntry));
    let array = nodes(linker)?;
    read(class, READY, 0, code);
    code.extend([W::If(BlockType::Empty), W::I32Const(1), W::Return, W::End]);
    read(class, OWNER, 0, code);
    code.extend([W::LocalSet(MAP_LOCAL), W::Loop(BlockType::Empty)]);
    read(class, NEXT_NODE, 0, code);
    code.extend([W::LocalTee(ENTRY), W::RefIsNull, W::If(BlockType::Empty)]);
    read(class, BUCKET, 0, code);
    code.extend([W::LocalTee(INDEX), W::I32Eqz, W::If(BlockType::Empty)]);
    // Exhaustion leaves the last successful next() eligible for remove().
    code.extend([W::I32Const(0), W::Return, W::End]);
    receiver(class, 0, code);
    code.extend([
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Sub,
        W::LocalTee(INDEX),
        set(class, BUCKET),
    ]);
    read(map, TABLE, MAP_LOCAL, code);
    code.extend([
        cast(array),
        W::LocalGet(INDEX),
        W::ArrayGet(array),
        W::LocalSet(ENTRY),
    ]);
    put_local(class, NEXT_NODE, W::LocalGet(ENTRY), code);
    code.extend([W::LocalGet(ENTRY), W::RefIsNull, W::BrIf(1), W::End]);
    references::referent(entry, ENTRY, linker, code);
    code.extend([W::LocalTee(KEY), W::RefIsNull, W::I32Eqz]);
    read(entry, NULL_KEY, ENTRY, code);
    code.extend([W::I32Or, W::If(BlockType::Empty)]);
    put_local(class, NEXT_KEY, W::LocalGet(KEY), code);
    put_local(class, READY, W::I32Const(1), code);
    code.extend([W::I32Const(1), W::Return, W::End]);
    receiver(class, 0, code);
    read(entry, NEXT_ENTRY, ENTRY, code);
    code.extend([set(class, NEXT_NODE), W::Br(0), W::End, W::Unreachable]);
    Ok(vec![PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD])
}

fn put_local(class: u32, field: u32, value: W<'static>, code: &mut Vec<W<'static>>) {
    receiver(class, 0, code);
    code.extend([value, set(class, field)]);
}

pub(super) fn next<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const ENTRY: u32 = 1;
    let map = linker
        .classes
        .load_builtin(Builtin::Collections(WeakHashMap));
    let entry = linker.classes.load_builtin(Builtin::Collections(WeakEntry));
    check_version(class, map, 0, linker, code);
    code.extend([
        W::LocalGet(0),
        W::Call(virtual_method(
            class, Iterator, "hasNext", HAS_NEXT, linker,
        )?),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::NoSuchElementException),
    ));
    code.push(W::End);
    read(class, NEXT_NODE, 0, code);
    code.push(W::LocalSet(ENTRY));
    put_local(class, RETURNED, W::LocalGet(ENTRY), code);
    receiver(class, 0, code);
    read(entry, NEXT_ENTRY, ENTRY, code);
    code.push(set(class, NEXT_NODE));
    receiver(class, 0, code);
    read(class, NEXT_KEY, 0, code);
    code.push(set(class, CURRENT_KEY));
    put_local(class, NEXT_KEY, W::RefNull(NULL_REF), code);
    put_local(class, READY, W::I32Const(0), code);
    read(class, PROJECT, 0, code);
    code.extend([W::I32Const(KEYS as i32), W::I32Eq, W::If(BlockType::Empty)]);
    read(class, CURRENT_KEY, 0, code);
    code.extend([W::Return, W::End]);
    read(class, PROJECT, 0, code);
    code.extend([
        W::I32Const(VALUES as i32),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    read(entry, VALUE, ENTRY, code);
    code.extend([W::Return, W::End, W::LocalGet(ENTRY)]);
    Ok(vec![PAYLOAD])
}

pub(super) fn remove<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let map = linker
        .classes
        .load_builtin(Builtin::Collections(WeakHashMap));
    read(class, RETURNED, 0, code);
    code.extend([W::LocalTee(1), W::RefIsNull, W::If(BlockType::Empty)]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::IllegalStateException),
    ));
    code.push(W::End);
    check_version(class, map, 0, linker, code);
    read(class, OWNER, 0, code);
    code.push(W::LocalTee(2));
    read(class, CURRENT_KEY, 0, code);
    code.extend([
        W::Call(virtual_method(class, Map, "remove", GET, linker)?),
        W::Drop,
    ]);
    receiver(class, 0, code);
    read(map, MOD_COUNT, 2, code);
    code.push(set(class, EXPECTED));
    put_local(class, RETURNED, W::RefNull(NULL_REF), code);
    put_local(class, CURRENT_KEY, W::RefNull(NULL_REF), code);
    Ok(vec![PAYLOAD; 2])
}

fn check_version<R: Read + Seek>(
    iterator: u32,
    map: u32,
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    read(iterator, EXPECTED, local, code);
    read(iterator, OWNER, local, code);
    code.extend([
        cast(map),
        W::StructGet {
            struct_type_index: map,
            field_index: MOD_COUNT,
        },
        W::I32Ne,
        W::If(BlockType::Empty),
    ]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::ConcurrentModificationException),
    ));
    code.push(W::End);
}

pub(super) fn member<R: Read + Seek>(
    class: u32,
    project: Projection,
    remove: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if project == Projection::Key {
        read(class, OWNER, 0, code);
        code.extend([
            W::LocalGet(1),
            W::Call(virtual_method(class, Map, "containsKey", HAS, linker)?),
        ]);
        if remove {
            return_if_false(code);
            read(class, OWNER, 0, code);
            code.extend([
                W::LocalGet(1),
                W::Call(virtual_method(class, Map, "remove", GET, linker)?),
                W::Drop,
                W::I32Const(1),
            ]);
        }
        return Ok(Vec::new());
    }
    if project == Projection::Value {
        read(class, OWNER, 0, code);
        if !remove {
            code.extend([
                W::LocalGet(1),
                W::Call(virtual_method(class, Map, "containsValue", HAS, linker)?),
            ]);
            return Ok(Vec::new());
        }
        code.push(W::LocalSet(2));
        create_iterator(2, project, linker, code)?;
        code.push(W::LocalSet(3));
        search_value(class, 3, remove, linker, code)?;
        return Ok(vec![PAYLOAD; 2]);
    }

    const MAP_LOCAL: u32 = 2;
    const KEY_LOCAL: u32 = 3;
    const NODE: u32 = 4;
    let entry = linker.classes.load_builtin(Builtin::Collections(WeakEntry));
    require_entry(code, linker);
    code.extend([
        W::LocalGet(1),
        W::Call(virtual_method(class, MapEntry, "getKey", NEXT, linker)?),
    ]);
    code.push(W::LocalSet(KEY_LOCAL));
    read(class, OWNER, 0, code);
    code.extend([
        W::LocalTee(MAP_LOCAL),
        W::LocalGet(KEY_LOCAL),
        W::LocalGet(KEY_LOCAL),
        W::Call(linker.map_helper(helper(Operation::Hash))),
        W::Call(linker.map_helper(helper(Operation::Lookup))),
        W::LocalTee(NODE),
        W::RefIsNull,
    ]);
    code.push(W::I32Eqz);
    return_if_false(code);
    read(entry, VALUE, NODE, code);
    code.extend([
        W::LocalGet(1),
        W::Call(virtual_method(class, MapEntry, "getValue", NEXT, linker)?),
        W::Call(objects_equal(class, linker)?),
    ]);
    return_if_false(code);
    if remove {
        code.extend([
            W::LocalGet(MAP_LOCAL),
            W::LocalGet(NODE),
            W::Call(linker.map_helper(helper(Operation::Unlink(false)))),
        ]);
    }
    code.push(W::I32Const(1));
    Ok(vec![PAYLOAD; 3])
}

fn require_entry<R: Read + Seek>(code: &mut Vec<W<'static>>, linker: &mut Linker<R>) {
    let entry = linker.classes.load_builtin(Builtin::Collections(MapEntry));
    code.push(W::LocalGet(1));
    linker.type_test(entry, code);
    return_if_false(code);
}

fn return_if_false(code: &mut Vec<W<'static>>) {
    code.extend([
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
}

pub(super) fn search_value<R: Read + Seek>(
    class: u32,
    iterator: u32,
    remove: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let has_next = virtual_method(class, Iterator, "hasNext", HAS_NEXT, linker)?;
    let next = virtual_method(class, Iterator, "next", NEXT, linker)?;
    let equal = objects_equal(class, linker)?;
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(iterator),
        W::Call(has_next),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(1),
        W::LocalGet(iterator),
        W::Call(next),
        W::Call(equal),
        W::If(BlockType::Empty),
    ]);
    if remove {
        code.extend([
            W::LocalGet(iterator),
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
    Ok(())
}

pub(super) fn entry_equals<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    require_entry(code, linker);
    let equal = objects_equal(class, linker)?;
    references::referent(class, 0, linker, code);
    code.extend([
        W::LocalGet(1),
        W::Call(virtual_method(class, MapEntry, "getKey", NEXT, linker)?),
        W::Call(equal),
    ]);
    return_if_false(code);
    read(class, VALUE, 0, code);
    code.extend([
        W::LocalGet(1),
        W::Call(virtual_method(class, MapEntry, "getValue", NEXT, linker)?),
        W::Call(equal),
    ]);
    Ok(Vec::new())
}

pub(super) fn entry_hash<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    references::referent(class, 0, linker, code);
    code.push(W::LocalSet(1));
    table::raw_hash(1, linker, code)?;
    read(class, VALUE, 0, code);
    code.push(W::LocalSet(1));
    table::raw_hash(1, linker, code)?;
    code.push(W::I32Xor);
    Ok(vec![PAYLOAD])
}

pub(super) fn entry_text<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    references::referent(class, 0, linker, code);
    code.push(W::LocalSet(1));
    read(class, VALUE, 0, code);
    code.push(W::LocalSet(2));
    views::pair_text(1, 2, linker, code)?;
    Ok(vec![PAYLOAD; 2])
}

pub(super) fn to_array<R: Read + Seek>(
    class: u32,
    project: Projection,
    typed: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let owner = if typed { 2 } else { 1 };
    let iterator = owner + 1;
    let buffer = owner + 2;
    let entry = owner + 3;
    let vector = linker.builtin_instance(Builtin::Collections(Vector));
    let new_vector = linker
        .construct(
            class,
            &MethodRef {
                class: Vector.name().into(),
                name: "<init>".into(),
                descriptor: "()V".into(),
            },
            vector,
            vector,
        )?
        .expect("Vector constructor");
    let append = virtual_method(class, Vector, "addElement", "(Ljava/lang/Object;)V", linker)?;
    let to_array = virtual_method(
        class,
        Vector,
        "toArray",
        if typed { TYPED_ARRAY } else { ARRAY },
        linker,
    )?;
    let has_next = virtual_method(class, Iterator, "hasNext", HAS_NEXT, linker)?;
    let next = virtual_method(class, Iterator, "next", NEXT, linker)?;
    read(class, OWNER, 0, code);
    code.push(W::LocalSet(owner));
    create_iterator(owner, project, linker, code)?;
    code.extend([
        W::LocalSet(iterator),
        W::StructNewDefault(vector),
        W::LocalTee(buffer),
        W::Call(new_vector),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(iterator),
        W::Call(has_next),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(buffer),
        W::LocalGet(iterator),
        W::Call(next),
    ]);
    if project == Projection::Entry {
        let weak = linker.classes.load_builtin(Builtin::Collections(WeakEntry));
        let snapshot = linker.builtin_instance(Builtin::Collections(SimpleEntry));
        code.push(W::LocalSet(entry));
        references::referent(weak, entry, linker, code);
        read(weak, VALUE, entry, code);
        code.push(W::StructNew(snapshot));
    }
    code.extend([
        W::Call(append),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(buffer),
    ]);
    if typed {
        code.push(W::LocalGet(1));
    }
    code.push(W::Call(to_array));
    Ok(vec![
        PAYLOAD;
        if project == Projection::Entry { 4 } else { 3 }
    ])
}

pub(super) fn traverse<R: Read + Seek>(
    class: u32,
    replace: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const ITERATOR: u32 = 2;
    const ENTRY: u32 = 3;
    nonnull(1, linker, code);
    let map = linker
        .classes
        .load_builtin(Builtin::Collections(WeakHashMap));
    let iterator = linker
        .classes
        .load_builtin(Builtin::Collections(WeakIterator));
    let entry = linker.classes.load_builtin(Builtin::Collections(WeakEntry));
    let has_next = virtual_method(class, Iterator, "hasNext", HAS_NEXT, linker)?;
    let next = virtual_method(class, Iterator, "next", NEXT, linker)?;
    let (function, name, descriptor) = if replace {
        ("java/util/function/BiFunction", "apply", PAIR)
    } else {
        (
            "java/util/function/BiConsumer",
            "accept",
            "(Ljava/lang/Object;Ljava/lang/Object;)V",
        )
    };
    let (callback, _) = linker.virtual_call(
        class,
        &MethodRef {
            class: function.into(),
            name: name.into(),
            descriptor: descriptor.into(),
        },
        true,
    )?;
    create_iterator(0, Projection::Entry, linker, code)?;
    code.extend([
        W::LocalSet(ITERATOR),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(ITERATOR),
        W::Call(has_next),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(ITERATOR),
        W::Call(next),
        W::LocalSet(ENTRY),
    ]);
    if replace {
        receiver(entry, ENTRY, code);
    }
    code.push(W::LocalGet(1));
    read(iterator, CURRENT_KEY, ITERATOR, code);
    read(entry, VALUE, ENTRY, code);
    code.push(W::Call(callback));
    if replace {
        code.push(set(entry, VALUE));
    }
    check_version(iterator, map, ITERATOR, linker, code);
    code.extend([W::Br(0), W::End, W::End]);
    Ok(vec![PAYLOAD; 2])
}
