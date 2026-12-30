//! Stock TreeMap and TreeSet serialization callbacks.

use super::*;
use crate::{java::classfile::MethodRef, wasm::bytecode::collections::trees_wire};

const ITERATOR: &str = "()Ljava/util/Iterator;";
const OBJECT: &str = "()Ljava/lang/Object;";

pub(super) fn write<R: Read + Seek>(
    stream: u32,
    class: u32,
    map: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (size, iterator, entry) = (2, 3, 4);
    let mut comparator = Vec::new();
    if map {
        trees_wire::map_field(class, 1, true, linker, &mut comparator);
    } else {
        comparator.extend([
            W::LocalGet(1),
            W::Call(set_method(
                class,
                "comparator",
                "()Ljava/util/Comparator;",
                linker,
            )?),
        ]);
    }
    write_member(comparator, linker, code);

    if map {
        trees_wire::map_field(class, 1, false, linker, code);
    } else {
        code.extend([
            W::LocalGet(1),
            W::Call(set_method(class, "size", "()I", linker)?),
        ]);
    }
    code.push(W::LocalSet(size));
    lists::block_size(stream, size, linker, code)?;

    code.push(W::LocalGet(1));
    if map {
        let entries = virtual_call(
            Builtin::Collections(Collection::TreeMap),
            "entrySet",
            "()Ljava/util/Set;",
            linker,
        )?;
        let iterator = virtual_call(
            Builtin::Collections(Collection::Set),
            "iterator",
            ITERATOR,
            linker,
        )?;
        code.extend([W::Call(entries), W::Call(iterator)]);
    } else {
        code.push(W::Call(set_method(class, "iterator", ITERATOR, linker)?));
    }

    entries(map, iterator, entry, linker, code)?;
    tag(stream, TC_ENDBLOCKDATA, linker, code)?;
    Ok(vec![ValType::I32, PAYLOAD, PAYLOAD])
}

fn entries<R: Read + Seek>(
    map: bool,
    iterator: u32,
    entry: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let iterator_type = Builtin::Collections(Collection::Iterator);
    let has_next = virtual_call(iterator_type, "hasNext", "()Z", linker)?;
    let next = virtual_call(iterator_type, "next", OBJECT, linker)?;
    code.extend([
        W::LocalSet(iterator),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(iterator),
        W::Call(has_next),
        W::I32Eqz,
        W::BrIf(1),
    ]);
    if map {
        code.extend([W::LocalGet(iterator), W::Call(next), W::LocalSet(entry)]);
        let entry_type = Builtin::Collections(Collection::MapEntry);
        for accessor in ["getKey", "getValue"] {
            let get = virtual_call(entry_type, accessor, OBJECT, linker)?;
            write_member([W::LocalGet(entry), W::Call(get)], linker, code);
        }
    } else {
        write_member([W::LocalGet(iterator), W::Call(next)], linker, code);
    }
    code.extend([W::Br(0), W::End, W::End]);
    Ok(())
}

fn set_method<R: Read + Seek>(
    class: u32,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    // The Java callback iterates the backing map. Calling the base TreeSet
    // methods preserves its view bounds and order without calling overrides.
    Ok(linker
        .special_call(
            class,
            &MethodRef {
                class: Collection::TreeSet.name().into(),
                name: name.into(),
                descriptor: descriptor.into(),
            },
            false,
        )?
        .0)
}

pub(super) fn skip_list<R: Read + Seek>(
    stream: u32,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use crate::wasm::bytecode::{collections::concurrent_sorted_map::TREE, link::NULL_REF};
    let tree = linker
        .classes
        .load_builtin(Builtin::Collections(Collection::TreeMap));
    field(class, TREE, 1, code);
    code.push(W::LocalSet(2));
    let mut comparator = Vec::new();
    trees_wire::map_field(tree, 2, true, linker, &mut comparator);
    write_member(comparator, linker, code);
    let map = Builtin::Collections(Collection::ConcurrentSkipListMap);
    let set = Builtin::Collections(Collection::Set);
    code.extend([
        W::LocalGet(1),
        W::Call(virtual_call(map, "entrySet", "()Ljava/util/Set;", linker)?),
        W::Call(virtual_call(set, "iterator", ITERATOR, linker)?),
    ]);
    entries(true, 2, 3, linker, code)?;
    write_member([W::RefNull(NULL_REF)], linker, code);
    tag(stream, TC_ENDBLOCKDATA, linker, code)?;
    Ok(vec![PAYLOAD; 2])
}

pub(super) fn skip_set<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let mut value = Vec::new();
    field(class, 1, 1, &mut value);
    value.push(W::If(BlockType::Result(PAYLOAD)));
    field(class, 0, 1, &mut value);
    value.extend([
        W::Call(virtual_call(
            Builtin::Collections(Collection::ConcurrentNavigableMap),
            "descendingMap",
            "()Ljava/util/concurrent/ConcurrentNavigableMap;",
            linker,
        )?),
        W::Else,
    ]);
    field(class, 0, 1, &mut value);
    value.push(W::End);
    write_member(value, linker, code);
    Ok(vec![])
}

pub(super) fn range<R: Read + Seek>(
    stream: u32,
    class: u32,
    skip_list: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use crate::wasm::bytecode::collections::concurrent_sorted_map::{ROOT_MAP, TREE};
    let range = linker
        .classes
        .load_builtin(Builtin::Collections(Collection::TreeMapRange));
    let bounds = linker
        .classes
        .load_builtin(Builtin::Collections(Collection::TreeSetBounds));
    let (view, limits, flags, low, high) = (2, 3, 4, 5, 6);
    if skip_list {
        field(class, TREE, 1, code);
    } else {
        code.push(W::LocalGet(1));
    }
    code.push(W::LocalSet(view));
    field(range, 3, view, code);
    code.extend([
        W::LocalTee(limits),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    for (slot, local) in [(0, low), (1, high), (2, flags)] {
        field(bounds, slot, limits, code);
        code.push(W::LocalSet(local));
    }
    code.push(W::End);
    // TreeSetBounds stores the two inclusivity bits in ascending order.
    let inclusive = |mask| {
        [
            W::LocalGet(flags),
            W::I32Const(mask),
            W::I32And,
            W::I32Eqz,
            W::I32Eqz,
        ]
    };
    if skip_list {
        primitive(stream, b'Z', inclusive(8), linker, code)?;
        let mut descending = Vec::new();
        field(range, 1, view, &mut descending);
        primitive(stream, b'Z', descending, linker, code)?;
        primitive(stream, b'Z', inclusive(2), linker, code)?;
    } else {
        // TreeMap distinguishes an absent bound from a comparator-supported
        // null key. An unbounded endpoint has its inclusive bit set on the wire.
        let absent = |mask| [W::LocalGet(flags), W::I32Const(mask), W::I32And, W::I32Eqz];
        primitive(stream, b'Z', absent(1), linker, code)?;
        for mask in [4, 1] {
            let closed = absent(mask)
                .into_iter()
                .chain(inclusive(mask * 2))
                .chain([W::I32Or]);
            primitive(stream, b'Z', closed, linker, code)?;
        }
        primitive(stream, b'Z', absent(4), linker, code)?;
    }
    write_member([W::LocalGet(high)], linker, code);
    write_member([W::LocalGet(low)], linker, code);
    let mut root = Vec::new();
    field(
        class,
        if skip_list {
            ROOT_MAP
        } else {
            trees_wire::RANGE_ROOT
        },
        1,
        &mut root,
    );
    write_member(root, linker, code);
    Ok(vec![PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD])
}
