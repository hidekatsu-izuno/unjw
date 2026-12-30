//! Restore the ordered contents of stock TreeMap and TreeSet streams.

use super::*;
use crate::wasm::bytecode::{collections::trees_wire, sam::COMPARATOR};

pub(in crate::wasm::bytecode::resource::object_input::graph) fn read<R: Read + Seek>(
    stream: u32,
    map: bool,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let collection = linker.builtin_instance(Builtin::Collections(if map {
        Collection::TreeMap
    } else {
        Collection::TreeSet
    }));
    let block = linker.classes.load_builtin(BLOCK);
    let comparator_type = linker.classes.load_builtin(Builtin::Sam(COMPARATOR));
    let (comparator, input, size) = (2, 3, 4);
    let mut code = Vec::new();

    if map {
        trees_wire::initialize_map(1, linker, &mut code);
    }
    // The comparator precedes the primitive block in both wire layouts.
    code.extend([
        W::LocalGet(0),
        W::I32Const(0),
        W::Call(linker.object_graph(Helper::Read)),
    ]);
    linker.checked_cast(comparator_type, comparator, &mut code);
    code.push(W::LocalSet(comparator));
    begin_custom(stream, block, input, linker, &mut code)?;
    code.push(W::LocalSet(size));
    trees_wire::restore(map, 1, comparator, size, 0, linker, &mut code);
    code.extend([
        W::LocalGet(0),
        W::Call(linker.object_graph(Helper::SkipCustom)),
        W::End,
    ]);
    Ok((
        Signature {
            params: vec![Value::Ref(stream), Value::Ref(collection)],
            result: None,
        },
        Body::new([PAYLOAD, PAYLOAD, ValType::I32], code),
    ))
}

pub(in crate::wasm::bytecode::resource::object_input::graph) fn read_skip_list<R: Read + Seek>(
    stream: u32,
    range: bool,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    use crate::wasm::bytecode::collections::{
        concurrent_sorted_map::{MAP_LOCK, ROOT_MAP, TREE},
        constructor,
    };
    let map = Builtin::Collections(Collection::ConcurrentSkipListMap);
    let class = linker.builtin_instance(if range {
        Builtin::Collections(Collection::SkipListSubMap)
    } else {
        map
    });
    let mut code = Vec::new();
    let read = linker.object_graph(Helper::Read);
    let locals = if range {
        // The stream stores bounds in the root's order even for descending ranges.
        let (hi_inc, desc, lo_inc, hi, lo, root, view) = (2, 3, 4, 5, 6, 7, 8);
        for local in [hi_inc, desc, lo_inc] {
            scalar(stream, 1, linker, &mut code)?;
            code.push(W::LocalSet(local));
        }
        for local in [hi, lo, root] {
            code.extend([
                W::LocalGet(0),
                W::I32Const(0),
                W::Call(read),
                W::LocalSet(local),
            ]);
        }
        let owner = linker.builtin_instance(map);
        let nav = Builtin::Collections(Collection::NavigableMap);
        let reverse = virtual_call(nav, "descendingMap", "()Ljava/util/NavigableMap;", linker)?;
        field(owner, TREE, root, &mut code);
        code.push(W::LocalSet(view));
        for (key, inclusive, name) in [(lo, lo_inc, "tailMap"), (hi, hi_inc, "headMap")] {
            let restrict = virtual_call(
                nav,
                name,
                "(Ljava/lang/Object;Z)Ljava/util/NavigableMap;",
                linker,
            )?;
            code.extend([
                W::LocalGet(key),
                W::RefIsNull,
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::LocalGet(view),
                W::LocalGet(key),
                W::LocalGet(inclusive),
                W::Call(restrict),
                W::LocalSet(view),
                W::End,
            ]);
        }
        code.extend([
            W::LocalGet(desc),
            W::If(BlockType::Empty),
            W::LocalGet(view),
            W::Call(reverse),
            W::LocalSet(view),
            W::Else,
            W::LocalGet(lo),
            W::RefIsNull,
            W::LocalGet(hi),
            W::RefIsNull,
            W::I32And,
            W::If(BlockType::Empty),
            W::LocalGet(view),
            W::Call(reverse),
            W::Call(reverse),
            W::LocalSet(view),
            W::End,
            W::End,
        ]);
        put(class, TREE, 1, [W::LocalGet(view)], &mut code);
        put(class, ROOT_MAP, 1, [W::LocalGet(root)], &mut code);
        let mut monitor = Vec::new();
        field(owner, MAP_LOCK, root, &mut monitor);
        put(class, MAP_LOCK, 1, monitor, &mut code);
        vec![
            ValType::I32,
            ValType::I32,
            ValType::I32,
            PAYLOAD,
            PAYLOAD,
            PAYLOAD,
            PAYLOAD,
        ]
    } else {
        let (key, input) = (2, 3);
        let (_, init) = constructor(class, map, "(Ljava/util/Comparator;)V", linker)?;
        let comparator = linker.classes.load_builtin(Builtin::Sam(COMPARATOR));
        code.extend([
            W::LocalGet(1),
            W::LocalGet(0),
            W::I32Const(0),
            W::Call(read),
        ]);
        linker.checked_cast(comparator, key, &mut code);
        code.push(W::Call(init));
        field(stream, FRAMING, 0, &mut code);
        code.push(W::LocalSet(input));
        let block = linker.classes.load_builtin(BLOCK);
        block::resume(block, input, &mut code);
        let next = virtual_call(STREAM, "readObject", "()Ljava/lang/Object;", linker)?;
        let insert = linker
            .special_call(
                class,
                &MethodRef {
                    class: map.name().into(),
                    name: "put".into(),
                    descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;".into(),
                },
                false,
            )?
            .0;
        code.extend([
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(0),
            W::Call(next),
            W::LocalTee(key),
            W::RefIsNull,
            W::BrIf(1),
            W::LocalGet(1),
            W::LocalGet(key),
            W::LocalGet(0),
            W::Call(next),
            W::Call(insert),
            W::Drop,
            W::Br(0),
            W::End,
            W::End,
            W::LocalGet(0),
            W::Call(linker.object_graph(Helper::SkipCustom)),
        ]);
        vec![PAYLOAD; 2]
    };
    code.push(W::End);
    Ok((
        Signature {
            params: vec![Value::Ref(stream), Value::Ref(class)],
            result: None,
        },
        Body::new(locals, code),
    ))
}

// NavigableSubMap carries the bounds and backing map. The concrete subclass
// supplies the direction and, for descending views, the reverse comparator.
pub(in crate::wasm::bytecode::resource::object_input::graph) fn read_tree_range<R: Read + Seek>(
    stream: u32,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let range = linker
        .classes
        .load_builtin(Builtin::Collections(Collection::TreeMapRange));
    let map = linker.builtin_instance(Builtin::Collections(Collection::TreeMap));
    let descending =
        linker.builtin_instance(Builtin::Collections(Collection::TreeMapDescendingRange));
    linker.builtin_instance(Builtin::Collections(Collection::TreeMapAscendingRange));
    let bounds = linker.builtin_instance(Builtin::Collections(Collection::TreeSetBounds));
    let (from_start, hi_inc, lo_inc, to_end, hi, lo, root, flags) = (2, 3, 4, 5, 6, 7, 8, 9);
    let mut code = Vec::new();
    for local in [from_start, hi_inc, lo_inc, to_end] {
        scalar(stream, 1, linker, &mut code)?;
        code.extend([W::I32Eqz, W::I32Eqz, W::LocalSet(local)]);
    }
    for local in [hi, lo, root] {
        code.extend([
            W::LocalGet(0),
            W::I32Const(0),
            W::Call(linker.object_graph(Helper::Read)),
            W::LocalSet(local),
        ]);
    }
    code.push(W::LocalGet(root));
    linker.checked_cast(map, root, &mut code);
    code.push(W::LocalSet(root));
    put(
        range,
        trees_wire::RANGE_ROOT,
        1,
        [W::LocalGet(root)],
        &mut code,
    );
    let mut state = Vec::new();
    field(map, 0, root, &mut state);
    put(range, 0, 1, state, &mut code);
    put(
        range,
        1,
        1,
        [
            W::LocalGet(1),
            W::RefTestNonNull(HeapType::Concrete(descending)),
        ],
        &mut code,
    );
    let mut comparator = Vec::new();
    trees_wire::map_field(map, root, true, linker, &mut comparator);
    put(range, 2, 1, comparator, &mut code);
    for (absent, inclusive, bit) in [(from_start, lo_inc, 1), (to_end, hi_inc, 4)] {
        code.extend([
            W::LocalGet(absent),
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(flags),
            W::I32Const(bit),
            W::I32Or,
            W::LocalGet(inclusive),
            W::I32Const(2 * bit),
            W::I32Mul,
            W::I32Or,
            W::LocalSet(flags),
            W::End,
        ]);
    }
    code.extend([W::LocalGet(flags), W::If(BlockType::Empty)]);
    put(
        range,
        3,
        1,
        [
            W::LocalGet(lo),
            W::LocalGet(hi),
            W::LocalGet(flags),
            W::I32Const(-1),
            W::I32Const(0),
            W::StructNew(bounds),
        ],
        &mut code,
    );
    code.extend([W::End, W::End]);
    Ok((
        Signature {
            params: vec![Value::Ref(stream), Value::Ref(range)],
            result: None,
        },
        Body::new(
            [
                ValType::I32,
                ValType::I32,
                ValType::I32,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
            ],
            code,
        ),
    ))
}
