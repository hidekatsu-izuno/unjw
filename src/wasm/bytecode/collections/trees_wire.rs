//! Access to the AVL tree state from Java serialization callbacks.

use std::io::{Read, Seek};

use wasm_encoder::Instruction as W;

use crate::wasm::bytecode::{
    exceptions::Builtin,
    link::{Linker, NULL_REF},
};

use super::{
    Class::{TreeMap, TreeSet, TreeSetState},
    TreeSetHelper,
    list::{cast, get, set},
    tree_set::{self, ORDERING, ROOT, SIZE, STATE},
};

pub(in crate::wasm::bytecode) const RANGE_ROOT: u32 = 9;

pub(in crate::wasm::bytecode) fn map_field<R: Read + Seek>(
    class: u32,
    owner: u32,
    comparator: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let state = linker
        .classes
        .load_builtin(Builtin::Collections(TreeSetState));
    code.extend(get(class, STATE, owner));
    code.extend([
        cast(state),
        W::StructGet {
            struct_type_index: state,
            field_index: if comparator { ORDERING } else { SIZE },
        },
    ]);
}

pub(in crate::wasm::bytecode) fn initialize_map<R: Read + Seek>(
    owner: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let map = linker.classes.load_builtin(Builtin::Collections(TreeMap));
    let state = linker.builtin_instance(Builtin::Collections(TreeSetState));
    code.extend([
        W::LocalGet(owner),
        cast(map),
        W::RefNull(NULL_REF),
        W::I32Const(0),
        W::I32Const(0),
        W::RefNull(NULL_REF),
        W::StructNew(state),
        set(map, STATE),
    ]);
}

pub(in crate::wasm::bytecode) fn restore<R: Read + Seek>(
    map: bool,
    owner: u32,
    comparator: u32,
    size: u32,
    stream: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let collection =
        linker
            .classes
            .load_builtin(Builtin::Collections(if map { TreeMap } else { TreeSet }));
    let state = linker.builtin_instance(Builtin::Collections(TreeSetState));
    if map {
        code.extend(get(collection, STATE, owner));
        code.extend([cast(state), W::LocalGet(comparator), set(state, ORDERING)]);
    } else {
        tree_set::new_state(
            tree_set::Layout::for_nodes(false, linker),
            owner,
            comparator,
            code,
        );
    }

    // The size is visible when an element's readObject reaches the tree via a back-reference.
    code.extend(get(collection, STATE, owner));
    code.extend([cast(state), W::LocalGet(size), set(state, SIZE)]);
    let build = if map {
        linker.tree_map_helper(TreeSetHelper::Read)
    } else {
        linker.tree_set_helper(TreeSetHelper::Read)
    };
    code.extend(get(collection, STATE, owner));
    code.extend([
        cast(state),
        W::LocalGet(stream),
        W::LocalGet(size),
        W::Call(build),
        set(state, ROOT),
    ]);
}
