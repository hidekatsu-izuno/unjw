//! Adapted VarHandles produced by MethodHandles VarHandle combinators:
//! filterValue, filterCoordinates, insertCoordinates, permuteCoordinates,
//! collectCoordinates, and dropCoordinates.
use super::*;
use crate::wasm::bytecode::{
    documents::{cast, virtual_call},
    instant::static_call,
};

pub(in crate::wasm::bytecode) const ADAPTED: Builtin = Builtin::Language(Class::AdaptedVarHandle);

// Inherited from VarHandle: 0 = KIND, 1 = LITTLE, 2 = EXACT.
pub(super) const VAR_TYPE: u32 = 3;
pub(super) const COORDINATES: u32 = 4;
const ADAPTER_KIND: u32 = 5;
pub(super) const TARGET: u32 = 6;
const POS: u32 = 7;
const ARG1: u32 = 8;
const ARG2: u32 = 9;
pub(super) const CACHE: u32 = 10;

pub(in crate::wasm::bytecode) const FIELDS: &[ValType] = &[
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    PAYLOAD,
    ValType::I32,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
];

const FILTER_VALUE: i32 = 0;
const FILTER_COORDINATES: i32 = 1;
const INSERT_COORDINATES: i32 = 2;
const PERMUTE_COORDINATES: i32 = 3;
const COLLECT_COORDINATES: i32 = 4;
const DROP_COORDINATES: i32 = 5;

pub(super) const CHECK_FILTER: (&str, &str) = (
    "checkFilter",
    "(Ljava/lang/invoke/MethodHandle;)Ljava/lang/invoke/MethodHandle;",
);

fn check_filter<R: Read + Seek>(linker: &mut Linker<R>) -> Result<u32> {
    let caller = linker.classes.load_builtin(ADAPTED);
    static_call(caller, ADAPTED, CHECK_FILTER.0, CHECK_FILTER.1, linker)
}

const MH: Builtin = super::super::method_handle::HANDLE;
const MT: Builtin = super::super::method_type::BUILTIN;
const LIST: Builtin = Builtin::Collections(collections::Class::List);

pub(super) const FILTER_VALUE_DESC: &str = "(Ljava/lang/invoke/VarHandle;Ljava/lang/invoke/MethodHandle;Ljava/lang/invoke/MethodHandle;)Ljava/lang/invoke/VarHandle;";
pub(super) const FILTER_COORDS_DESC: &str =
    "(Ljava/lang/invoke/VarHandle;I[Ljava/lang/invoke/MethodHandle;)Ljava/lang/invoke/VarHandle;";
pub(super) const INSERT_COORDS_DESC: &str =
    "(Ljava/lang/invoke/VarHandle;I[Ljava/lang/Object;)Ljava/lang/invoke/VarHandle;";
pub(super) const PERMUTE_COORDS_DESC: &str =
    "(Ljava/lang/invoke/VarHandle;Ljava/util/List;[I)Ljava/lang/invoke/VarHandle;";
pub(super) const COLLECT_COORDS_DESC: &str =
    "(Ljava/lang/invoke/VarHandle;ILjava/lang/invoke/MethodHandle;)Ljava/lang/invoke/VarHandle;";
pub(super) const DROP_COORDS_DESC: &str =
    "(Ljava/lang/invoke/VarHandle;I[Ljava/lang/Class;)Ljava/lang/invoke/VarHandle;";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Combinator {
    FilterValue,
    FilterCoordinates,
    InsertCoordinates,
    PermuteCoordinates,
    CollectCoordinates,
    DropCoordinates,
}

impl Combinator {
    pub(super) const METHODS: &[(&str, &str, Self)] = &[
        ("filterValue", FILTER_VALUE_DESC, Self::FilterValue),
        (
            "filterCoordinates",
            FILTER_COORDS_DESC,
            Self::FilterCoordinates,
        ),
        (
            "insertCoordinates",
            INSERT_COORDS_DESC,
            Self::InsertCoordinates,
        ),
        (
            "permuteCoordinates",
            PERMUTE_COORDS_DESC,
            Self::PermuteCoordinates,
        ),
        (
            "collectCoordinates",
            COLLECT_COORDS_DESC,
            Self::CollectCoordinates,
        ),
        ("dropCoordinates", DROP_COORDS_DESC, Self::DropCoordinates),
    ];

    pub(super) fn flags(self) -> u16 {
        PUBLIC
            | STATIC
            | match self {
                Self::FilterCoordinates
                | Self::InsertCoordinates
                | Self::PermuteCoordinates
                | Self::DropCoordinates => VARARGS,
                Self::FilterValue | Self::CollectCoordinates => 0,
            }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::FilterValue => emit_filter_value(linker, code),
            Self::FilterCoordinates => emit_filter_coordinates(linker, code),
            Self::InsertCoordinates => emit_insert_coordinates(class, linker, code),
            Self::PermuteCoordinates => emit_permute_coordinates(linker, code),
            Self::CollectCoordinates => emit_collect_coordinates(linker, code),
            Self::DropCoordinates => emit_drop_coordinates(linker, code),
        }
    }
}

/// Extract `target.coordinateTypes()` into a freshly allocated `Class<?>[]`.
fn read_coords<R: Read + Seek>(
    target: u32,
    list_local: u32,
    arr_local: u32,
    len_local: u32,
    idx_local: u32,
    classes: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let coords = virtual_call(HANDLE, "coordinateTypes", "()Ljava/util/List;", linker)?;
    let size = virtual_call(LIST, "size", "()I", linker)?;
    let get = virtual_call(LIST, "get", "(I)Ljava/lang/Object;", linker)?;
    code.extend([
        W::LocalGet(target),
        W::Call(coords),
        W::LocalTee(list_local),
        W::Call(size),
        W::LocalTee(len_local),
        W::ArrayNewDefault(classes),
        W::LocalSet(arr_local),
        W::I32Const(0),
        W::LocalSet(idx_local),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(idx_local),
        W::LocalGet(len_local),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(arr_local),
        cast(classes),
        W::LocalGet(idx_local),
        W::LocalGet(list_local),
        W::LocalGet(idx_local),
        W::Call(get),
        W::ArraySet(classes),
        W::LocalGet(idx_local),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(idx_local),
        W::Br(0),
        W::End,
        W::End,
    ]);
    Ok(())
}

/// Each new adapter, including exact/inexact views, owns its mode cache.
pub(super) fn finish_adapter<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::I32Const(modes::NAMES.len() as i32),
        W::ArrayNewDefault(linker.classes.load("[Ljava/lang/Object;")?),
        W::StructNew(linker.builtin_instance(ADAPTED)),
    ]);
    Ok(())
}

fn emit_filter_value<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    // Params: 0 = target, 1 = filterToTarget, 2 = filterFromTarget
    const TO_TYPE: u32 = 3;
    const FROM_TYPE: u32 = 4;
    const TARGET_VAR: u32 = 5;
    const NEW_VAR: u32 = 6;
    const PCOUNT: u32 = 7;
    const IDX: u32 = 8;
    const OLD_COORDS: u32 = 9;
    const NEW_COORDS: u32 = 10;
    const K: u32 = 11;
    const TEMP: u32 = 12;

    let classes = linker.classes.load("[Ljava/lang/Class;")?;
    let mh_type = virtual_call(MH, "type", "()Ljava/lang/invoke/MethodType;", linker)?;
    let check = check_filter(linker)?;
    let pcount = virtual_call(MT, "parameterCount", "()I", linker)?;
    let ptype = virtual_call(MT, "parameterType", "(I)Ljava/lang/Class;", linker)?;
    let rtype = virtual_call(MT, "returnType", "()Ljava/lang/Class;", linker)?;
    let vh_var = virtual_call(HANDLE, "varType", "()Ljava/lang/Class;", linker)?;

    nonnull(0, linker, code);
    nonnull(1, linker, code);
    nonnull(2, linker, code);
    code.extend([W::LocalGet(1), W::Call(check), W::LocalSet(1)]);
    code.extend([W::LocalGet(2), W::Call(check), W::LocalSet(2)]);

    code.extend([
        W::LocalGet(1),
        W::Call(mh_type),
        W::LocalSet(TO_TYPE),
        W::LocalGet(2),
        W::Call(mh_type),
        W::LocalSet(FROM_TYPE),
        W::LocalGet(0),
        W::Call(vh_var),
        W::LocalSet(TARGET_VAR),
        // Require parameterCount >= 1 and equal parameterCount
        W::LocalGet(TO_TYPE),
        W::Call(pcount),
        W::LocalTee(PCOUNT),
        W::I32Const(1),
        W::I32LtS,
        W::LocalGet(FROM_TYPE),
        W::Call(pcount),
        W::LocalGet(PCOUNT),
        W::I32Ne,
        W::I32Or,
        // toType.returnType() == targetVar
        W::LocalGet(TO_TYPE),
        W::Call(rtype),
        W::LocalGet(TARGET_VAR),
        W::RefEq,
        W::I32Eqz,
        W::I32Or,
    ]);
    reject(Builtin::IllegalArgumentException, linker, code);

    code.extend([
        // fromType.lastParameterType() == targetVar
        W::LocalGet(FROM_TYPE),
        W::LocalGet(PCOUNT),
        W::I32Const(1),
        W::I32Sub,
        W::Call(ptype),
        W::LocalGet(TARGET_VAR),
        W::RefEq,
        W::I32Eqz,
        // newVar = fromType.returnType() == toType.lastParameterType() && != void
        W::LocalGet(FROM_TYPE),
        W::Call(rtype),
        W::LocalTee(NEW_VAR),
        W::LocalGet(TO_TYPE),
        W::LocalGet(PCOUNT),
        W::I32Const(1),
        W::I32Sub,
        W::Call(ptype),
        W::RefEq,
        W::I32Eqz,
        W::I32Or,
        W::LocalGet(NEW_VAR),
        W::Call(VOID.mirror(linker)),
        W::RefEq,
        W::I32Or,
    ]);
    reject(Builtin::IllegalArgumentException, linker, code);

    // Check leading parameter types match
    code.extend([
        W::I32Const(0),
        W::LocalSet(IDX),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(IDX),
        W::LocalGet(PCOUNT),
        W::I32Const(1),
        W::I32Sub,
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(TO_TYPE),
        W::LocalGet(IDX),
        W::Call(ptype),
        W::LocalGet(FROM_TYPE),
        W::LocalGet(IDX),
        W::Call(ptype),
        W::RefEq,
        W::I32Eqz,
    ]);
    reject(Builtin::IllegalArgumentException, linker, code);
    code.extend([
        W::LocalGet(IDX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(IDX),
        W::Br(0),
        W::End,
        W::End,
    ]);

    // Read target coordinates and append extra filter parameter types before the value.
    read_coords(0, TEMP, OLD_COORDS, K, IDX, classes, linker, code)?;
    code.extend([
        W::LocalGet(K),
        W::LocalGet(PCOUNT),
        W::I32Add,
        W::I32Const(1),
        W::I32Sub,
        W::ArrayNewDefault(classes),
        W::LocalTee(NEW_COORDS),
        cast(classes),
        W::I32Const(0),
        W::LocalGet(OLD_COORDS),
        cast(classes),
        W::I32Const(0),
        W::LocalGet(K),
        W::ArrayCopy {
            array_type_index_dst: classes,
            array_type_index_src: classes,
        },
        W::I32Const(0),
        W::LocalSet(IDX),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(IDX),
        W::LocalGet(PCOUNT),
        W::I32Const(1),
        W::I32Sub,
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(NEW_COORDS),
        cast(classes),
        W::LocalGet(K),
        W::LocalGet(IDX),
        W::I32Add,
        W::LocalGet(TO_TYPE),
        W::LocalGet(IDX),
        W::Call(ptype),
        W::ArraySet(classes),
        W::LocalGet(IDX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(IDX),
        W::Br(0),
        W::End,
        W::End,
    ]);

    code.extend([
        W::I32Const(-3),
        W::I32Const(0),
        W::I32Const(0),
        W::LocalGet(NEW_VAR),
        W::LocalGet(NEW_COORDS),
        W::I32Const(FILTER_VALUE),
        W::LocalGet(0),
        W::LocalGet(PCOUNT),
        W::I32Const(1),
        W::I32Sub,
        W::LocalGet(1),
        W::LocalGet(2),
    ]);
    finish_adapter(linker, code)?;

    Ok(vec![
        PAYLOAD,      // 3 TO_TYPE
        PAYLOAD,      // 4 FROM_TYPE
        PAYLOAD,      // 5 TARGET_VAR
        PAYLOAD,      // 6 NEW_VAR
        ValType::I32, // 7 PCOUNT
        ValType::I32, // 8 IDX
        PAYLOAD,      // 9 OLD_COORDS
        PAYLOAD,      // 10 NEW_COORDS
        ValType::I32, // 11 K
        PAYLOAD,      // 12 TEMP
    ])
}

fn emit_filter_coordinates<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    // Params: 0 = target, 1 = pos, 2 = filters (MethodHandle[])
    const OLD_COORDS: u32 = 3;
    const K: u32 = 4;
    const FLEN: u32 = 5;
    const IDX: u32 = 6;
    const FILTER: u32 = 7;
    const FT: u32 = 8;
    const TEMP: u32 = 9;
    const GUARDED: u32 = 10;

    let classes = linker.classes.load("[Ljava/lang/Class;")?;
    let mh_array = linker.classes.load("[Ljava/lang/invoke/MethodHandle;")?;
    let mh_type = virtual_call(MH, "type", "()Ljava/lang/invoke/MethodType;", linker)?;
    let check = check_filter(linker)?;
    let pcount = virtual_call(MT, "parameterCount", "()I", linker)?;
    let ptype = virtual_call(MT, "parameterType", "(I)Ljava/lang/Class;", linker)?;
    let rtype = virtual_call(MT, "returnType", "()Ljava/lang/Class;", linker)?;
    let vh_var = virtual_call(HANDLE, "varType", "()Ljava/lang/Class;", linker)?;

    nonnull(0, linker, code);
    nonnull(2, linker, code);
    read_coords(0, TEMP, OLD_COORDS, K, IDX, classes, linker, code)?;

    code.extend([
        W::LocalGet(2),
        cast(mh_array),
        W::ArrayLen,
        W::LocalSet(FLEN),
        // Reject pos < 0, pos > K, or flen > K - pos
        W::LocalGet(1),
        W::LocalGet(K),
        W::I32GtU,
        W::LocalGet(FLEN),
        W::LocalGet(K),
        W::LocalGet(1),
        W::I32Sub,
        W::I32GtU,
        W::I32Or,
    ]);
    reject(Builtin::IllegalArgumentException, linker, code);

    code.extend([
        W::LocalGet(FLEN),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Return,
        W::End,
        // Keep the checked handles without modifying the caller's array.
        W::LocalGet(FLEN),
        W::ArrayNewDefault(mh_array),
        W::LocalSet(GUARDED),
        W::I32Const(0),
        W::LocalSet(IDX),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(IDX),
        W::LocalGet(FLEN),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(2),
        cast(mh_array),
        W::LocalGet(IDX),
        W::ArrayGet(mh_array),
        W::LocalSet(FILTER),
    ]);
    nonnull(FILTER, linker, code);
    code.extend([W::LocalGet(FILTER), W::Call(check), W::LocalSet(FILTER)]);
    code.extend([
        W::LocalGet(GUARDED),
        cast(mh_array),
        W::LocalGet(IDX),
        W::LocalGet(FILTER),
        W::ArraySet(mh_array),
        W::LocalGet(FILTER),
        W::Call(mh_type),
        W::LocalTee(FT),
        W::Call(pcount),
        W::I32Const(1),
        W::I32Ne,
        W::LocalGet(FT),
        W::Call(rtype),
        W::LocalGet(OLD_COORDS),
        cast(classes),
        W::LocalGet(1),
        W::LocalGet(IDX),
        W::I32Add,
        W::ArrayGet(classes),
        W::RefEq,
        W::I32Eqz,
        W::I32Or,
    ]);
    reject(Builtin::IllegalArgumentException, linker, code);
    code.extend([
        W::LocalGet(OLD_COORDS),
        cast(classes),
        W::LocalGet(1),
        W::LocalGet(IDX),
        W::I32Add,
        W::LocalGet(FT),
        W::I32Const(0),
        W::Call(ptype),
        W::ArraySet(classes),
        W::LocalGet(IDX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(IDX),
        W::Br(0),
        W::End,
        W::End,
    ]);

    code.extend([
        W::I32Const(-3),
        W::I32Const(0),
        W::I32Const(0),
        W::LocalGet(0),
        W::Call(vh_var),
        W::LocalGet(OLD_COORDS),
        W::I32Const(FILTER_COORDINATES),
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(GUARDED),
        W::RefNull(NULL_REF),
    ]);
    finish_adapter(linker, code)?;

    Ok(vec![
        PAYLOAD,      // 3 OLD_COORDS
        ValType::I32, // 4 K
        ValType::I32, // 5 FLEN
        ValType::I32, // 6 IDX
        PAYLOAD,      // 7 FILTER
        PAYLOAD,      // 8 FT
        PAYLOAD,      // 9 TEMP
        PAYLOAD,      // 10 GUARDED
    ])
}

fn emit_insert_coordinates<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    // Params: 0 = target, 1 = pos, 2 = values (Object[])
    const OLD_COORDS: u32 = 3;
    const K: u32 = 4;
    const VLEN: u32 = 5;
    const IDX: u32 = 6;
    const NEW_COORDS: u32 = 7;
    const TEMP: u32 = 8;

    let classes = linker.classes.load("[Ljava/lang/Class;")?;
    let storage = linker
        .classes
        .reference_array()
        .expect("reference array storage");
    let vh_var = virtual_call(HANDLE, "varType", "()Ljava/lang/Class;", linker)?;

    nonnull(0, linker, code);
    nonnull(2, linker, code);
    read_coords(0, TEMP, OLD_COORDS, K, IDX, classes, linker, code)?;

    code.extend([
        W::LocalGet(2),
        cast(storage),
        W::ArrayLen,
        W::LocalSet(VLEN),
        W::LocalGet(1),
        W::LocalGet(K),
        W::I32GtU,
        W::LocalGet(VLEN),
        W::LocalGet(K),
        W::LocalGet(1),
        W::I32Sub,
        W::I32GtU,
        W::I32Or,
    ]);
    reject(Builtin::IllegalArgumentException, linker, code);

    code.extend([
        W::LocalGet(VLEN),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Return,
        W::End,
        W::I32Const(0),
        W::LocalSet(IDX),
        W::Loop(BlockType::Empty),
        W::LocalGet(2),
        cast(storage),
        W::LocalGet(IDX),
        W::ArrayGet(storage),
        W::LocalSet(TEMP),
    ]);
    nonnull(TEMP, linker, code);
    code.extend([
        W::LocalGet(IDX),
        W::I32Const(1),
        W::I32Add,
        W::LocalTee(IDX),
        W::LocalGet(VLEN),
        W::I32LtU,
        W::BrIf(0),
        W::End,
        // Validate values eagerly using MethodHandles.insertArguments on empty((OLD_COORDS)void)
        W::Call(VOID.mirror(linker)),
        W::LocalGet(OLD_COORDS),
        W::Call(static_call(
            class,
            MT,
            "methodType",
            "(Ljava/lang/Class;[Ljava/lang/Class;)Ljava/lang/invoke/MethodType;",
            linker,
        )?),
        W::Call(static_call(
            class,
            HANDLES,
            "empty",
            "(Ljava/lang/invoke/MethodType;)Ljava/lang/invoke/MethodHandle;",
            linker,
        )?),
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(static_call(
            class,
            HANDLES,
            "insertArguments",
            "(Ljava/lang/invoke/MethodHandle;I[Ljava/lang/Object;)Ljava/lang/invoke/MethodHandle;",
            linker,
        )?),
        W::Drop,
        // Build newCoords = OLD_COORDS[0..pos] + OLD_COORDS[pos+vlen..K]
        W::LocalGet(K),
        W::LocalGet(VLEN),
        W::I32Sub,
        W::ArrayNewDefault(classes),
        W::LocalTee(NEW_COORDS),
        cast(classes),
        W::I32Const(0),
        W::LocalGet(OLD_COORDS),
        cast(classes),
        W::I32Const(0),
        W::LocalGet(1),
        W::ArrayCopy {
            array_type_index_dst: classes,
            array_type_index_src: classes,
        },
        W::LocalGet(NEW_COORDS),
        cast(classes),
        W::LocalGet(1),
        W::LocalGet(OLD_COORDS),
        cast(classes),
        W::LocalGet(1),
        W::LocalGet(VLEN),
        W::I32Add,
        W::LocalGet(K),
        W::LocalGet(1),
        W::I32Sub,
        W::LocalGet(VLEN),
        W::I32Sub,
        W::ArrayCopy {
            array_type_index_dst: classes,
            array_type_index_src: classes,
        },
    ]);

    code.extend([
        W::I32Const(-3),
        W::I32Const(0),
        W::I32Const(0),
        W::LocalGet(0),
        W::Call(vh_var),
        W::LocalGet(NEW_COORDS),
        W::I32Const(INSERT_COORDINATES),
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(2),
        W::RefNull(NULL_REF),
    ]);
    finish_adapter(linker, code)?;

    Ok(vec![
        PAYLOAD,      // 3 OLD_COORDS
        ValType::I32, // 4 K
        ValType::I32, // 5 VLEN
        ValType::I32, // 6 IDX
        PAYLOAD,      // 7 NEW_COORDS
        PAYLOAD,      // 8 TEMP
    ])
}

fn emit_permute_coordinates<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    // Params: 0 = target, 1 = newCoordinates (List<Class<?>>), 2 = reorder (int[])
    const OLD_COORDS: u32 = 3;
    const K: u32 = 4;
    const NLEN: u32 = 5;
    const IDX: u32 = 6;
    const NEW_COORDS: u32 = 7;
    const SNAP: u32 = 8;
    const SLOT: u32 = 9;
    const TEMP: u32 = 10;

    let classes = linker.classes.load("[Ljava/lang/Class;")?;
    let ints = linker.classes.load("[I")?;
    let list_size = virtual_call(LIST, "size", "()I", linker)?;
    let list_get = virtual_call(LIST, "get", "(I)Ljava/lang/Object;", linker)?;
    let vh_var = virtual_call(HANDLE, "varType", "()Ljava/lang/Class;", linker)?;

    nonnull(0, linker, code);
    nonnull(1, linker, code);
    nonnull(2, linker, code);
    read_coords(0, TEMP, OLD_COORDS, K, IDX, classes, linker, code)?;

    // reorder.length == K
    code.extend([
        W::LocalGet(2),
        cast(ints),
        W::ArrayLen,
        W::LocalGet(K),
        W::I32Ne,
    ]);
    reject(Builtin::IllegalArgumentException, linker, code);

    // Snapshot newCoordinates -> Class<?>[], validating non-null and != void.class
    code.extend([
        W::LocalGet(1),
        W::Call(list_size),
        W::LocalTee(NLEN),
        W::ArrayNewDefault(classes),
        W::LocalSet(NEW_COORDS),
        W::I32Const(0),
        W::LocalSet(IDX),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(IDX),
        W::LocalGet(NLEN),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(1),
        W::LocalGet(IDX),
        W::Call(list_get),
        W::LocalSet(TEMP),
    ]);
    nonnull(TEMP, linker, code);
    code.extend([W::LocalGet(TEMP), W::Call(VOID.mirror(linker)), W::RefEq]);
    reject(Builtin::IllegalArgumentException, linker, code);
    code.extend([
        W::LocalGet(NEW_COORDS),
        cast(classes),
        W::LocalGet(IDX),
        W::LocalGet(TEMP),
        W::ArraySet(classes),
        W::LocalGet(IDX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(IDX),
        W::Br(0),
        W::End,
        W::End,
    ]);

    // Snapshot and validate reorder[i] in 0..NLEN and newCoords[reorder[i]] == oldCoords[i]
    code.extend([
        W::LocalGet(K),
        W::ArrayNewDefault(ints),
        W::LocalSet(SNAP),
        W::I32Const(0),
        W::LocalSet(IDX),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(IDX),
        W::LocalGet(K),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(2),
        cast(ints),
        W::LocalGet(IDX),
        W::ArrayGet(ints),
        W::LocalTee(SLOT),
        W::LocalGet(NLEN),
        W::I32GeU,
    ]);
    reject(Builtin::IllegalArgumentException, linker, code);
    code.extend([
        W::LocalGet(NEW_COORDS),
        cast(classes),
        W::LocalGet(SLOT),
        W::ArrayGet(classes),
        W::LocalGet(OLD_COORDS),
        cast(classes),
        W::LocalGet(IDX),
        W::ArrayGet(classes),
        W::RefEq,
        W::I32Eqz,
    ]);
    reject(Builtin::IllegalArgumentException, linker, code);
    code.extend([
        W::LocalGet(SNAP),
        cast(ints),
        W::LocalGet(IDX),
        W::LocalGet(SLOT),
        W::ArraySet(ints),
        W::LocalGet(IDX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(IDX),
        W::Br(0),
        W::End,
        W::End,
    ]);

    code.extend([
        W::I32Const(-3),
        W::I32Const(0),
        W::I32Const(0),
        W::LocalGet(0),
        W::Call(vh_var),
        W::LocalGet(NEW_COORDS),
        W::I32Const(PERMUTE_COORDINATES),
        W::LocalGet(0),
        W::I32Const(0),
        W::LocalGet(SNAP),
        W::RefNull(NULL_REF),
    ]);
    finish_adapter(linker, code)?;

    Ok(vec![
        PAYLOAD,      // 3 OLD_COORDS
        ValType::I32, // 4 K
        ValType::I32, // 5 NLEN
        ValType::I32, // 6 IDX
        PAYLOAD,      // 7 NEW_COORDS
        PAYLOAD,      // 8 SNAP
        ValType::I32, // 9 SLOT
        PAYLOAD,      // 10 TEMP
    ])
}

fn emit_collect_coordinates<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    // Params: 0 = target, 1 = pos, 2 = filter (MethodHandle)
    const OLD_COORDS: u32 = 3;
    const K: u32 = 4;
    const FT: u32 = 5;
    const FPARAMS: u32 = 6;
    const FLEN: u32 = 7;
    const CONSUMED: u32 = 8; // 0 if void return, 1 otherwise
    const NEW_COORDS: u32 = 9;
    const IDX: u32 = 10;
    const TEMP: u32 = 11;

    let classes = linker.classes.load("[Ljava/lang/Class;")?;
    let mh_type = virtual_call(MH, "type", "()Ljava/lang/invoke/MethodType;", linker)?;
    let check = check_filter(linker)?;
    let rtype = virtual_call(MT, "returnType", "()Ljava/lang/Class;", linker)?;
    let parray = virtual_call(MT, "parameterArray", "()[Ljava/lang/Class;", linker)?;
    let vh_var = virtual_call(HANDLE, "varType", "()Ljava/lang/Class;", linker)?;

    nonnull(0, linker, code);
    nonnull(2, linker, code);
    code.extend([W::LocalGet(2), W::Call(check), W::LocalSet(2)]);
    read_coords(0, TEMP, OLD_COORDS, K, IDX, classes, linker, code)?;

    code.extend([
        W::LocalGet(2),
        W::Call(mh_type),
        W::LocalTee(FT),
        W::Call(rtype),
        W::LocalTee(TEMP),
        W::Call(VOID.mirror(linker)),
        W::RefEq,
        W::I32Eqz,
        W::LocalTee(CONSUMED),
        W::If(BlockType::Empty),
        // Non-void: pos must be in 0..K and ret == OLD_COORDS[pos]
        W::LocalGet(1),
        W::LocalGet(K),
        W::I32GeU,
    ]);
    reject(Builtin::IllegalArgumentException, linker, code);
    code.extend([
        W::LocalGet(OLD_COORDS),
        cast(classes),
        W::LocalGet(1),
        W::ArrayGet(classes),
        W::LocalGet(TEMP),
        W::RefEq,
        W::I32Eqz,
    ]);
    reject(Builtin::IllegalArgumentException, linker, code);
    code.extend([
        W::Else,
        // Void filters can append coordinates after the final argument.
        W::LocalGet(1),
        W::LocalGet(K),
        W::I32GtU,
    ]);
    reject(Builtin::IllegalArgumentException, linker, code);
    code.extend([
        W::End,
        W::LocalGet(FT),
        W::Call(parray),
        W::LocalTee(FPARAMS),
        cast(classes),
        W::ArrayLen,
        W::LocalSet(FLEN),
        // newCoords len = K - CONSUMED + FLEN
        W::LocalGet(K),
        W::LocalGet(CONSUMED),
        W::I32Sub,
        W::LocalGet(FLEN),
        W::I32Add,
        W::ArrayNewDefault(classes),
        W::LocalTee(NEW_COORDS),
        cast(classes),
        W::I32Const(0),
        W::LocalGet(OLD_COORDS),
        cast(classes),
        W::I32Const(0),
        W::LocalGet(1),
        W::ArrayCopy {
            array_type_index_dst: classes,
            array_type_index_src: classes,
        },
        W::LocalGet(NEW_COORDS),
        cast(classes),
        W::LocalGet(1),
        W::LocalGet(FPARAMS),
        cast(classes),
        W::I32Const(0),
        W::LocalGet(FLEN),
        W::ArrayCopy {
            array_type_index_dst: classes,
            array_type_index_src: classes,
        },
        W::LocalGet(NEW_COORDS),
        cast(classes),
        W::LocalGet(1),
        W::LocalGet(FLEN),
        W::I32Add,
        W::LocalGet(OLD_COORDS),
        cast(classes),
        W::LocalGet(1),
        W::LocalGet(CONSUMED),
        W::I32Add,
        W::LocalGet(K),
        W::LocalGet(1),
        W::I32Sub,
        W::LocalGet(CONSUMED),
        W::I32Sub,
        W::ArrayCopy {
            array_type_index_dst: classes,
            array_type_index_src: classes,
        },
    ]);

    code.extend([
        W::I32Const(-3),
        W::I32Const(0),
        W::I32Const(0),
        W::LocalGet(0),
        W::Call(vh_var),
        W::LocalGet(NEW_COORDS),
        W::I32Const(COLLECT_COORDINATES),
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(2),
        W::RefNull(NULL_REF),
    ]);
    finish_adapter(linker, code)?;

    Ok(vec![
        PAYLOAD,      // 3 OLD_COORDS
        ValType::I32, // 4 K
        PAYLOAD,      // 5 FT
        PAYLOAD,      // 6 FPARAMS
        ValType::I32, // 7 FLEN
        ValType::I32, // 8 CONSUMED
        PAYLOAD,      // 9 NEW_COORDS
        ValType::I32, // 10 IDX
        PAYLOAD,      // 11 TEMP
    ])
}

fn emit_drop_coordinates<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    // Params: 0 = target, 1 = pos, 2 = valueTypes (Class<?>[])
    const OLD_COORDS: u32 = 3;
    const K: u32 = 4;
    const DLEN: u32 = 5;
    const IDX: u32 = 6;
    const SNAP: u32 = 7;
    const NEW_COORDS: u32 = 8;
    const TEMP: u32 = 9;

    let classes = linker.classes.load("[Ljava/lang/Class;")?;
    let vh_var = virtual_call(HANDLE, "varType", "()Ljava/lang/Class;", linker)?;

    nonnull(0, linker, code);
    nonnull(2, linker, code);
    read_coords(0, TEMP, OLD_COORDS, K, IDX, classes, linker, code)?;

    code.extend([W::LocalGet(1), W::LocalGet(K), W::I32GtU]);
    reject(Builtin::IllegalArgumentException, linker, code);

    code.extend([
        W::LocalGet(2),
        cast(classes),
        W::ArrayLen,
        W::LocalTee(DLEN),
        W::ArrayNewDefault(classes),
        W::LocalSet(SNAP),
        W::I32Const(0),
        W::LocalSet(IDX),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(IDX),
        W::LocalGet(DLEN),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(2),
        cast(classes),
        W::LocalGet(IDX),
        W::ArrayGet(classes),
        W::LocalSet(TEMP),
    ]);
    nonnull(TEMP, linker, code);
    code.extend([W::LocalGet(TEMP), W::Call(VOID.mirror(linker)), W::RefEq]);
    reject(Builtin::IllegalArgumentException, linker, code);
    code.extend([
        W::LocalGet(SNAP),
        cast(classes),
        W::LocalGet(IDX),
        W::LocalGet(TEMP),
        W::ArraySet(classes),
        W::LocalGet(IDX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(IDX),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(DLEN),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Return,
        W::End,
        // Build newCoords = OLD_COORDS[0..pos] + SNAP[0..DLEN] + OLD_COORDS[pos..K]
        W::LocalGet(K),
        W::LocalGet(DLEN),
        W::I32Add,
        W::ArrayNewDefault(classes),
        W::LocalTee(NEW_COORDS),
        cast(classes),
        W::I32Const(0),
        W::LocalGet(OLD_COORDS),
        cast(classes),
        W::I32Const(0),
        W::LocalGet(1),
        W::ArrayCopy {
            array_type_index_dst: classes,
            array_type_index_src: classes,
        },
        W::LocalGet(NEW_COORDS),
        cast(classes),
        W::LocalGet(1),
        W::LocalGet(SNAP),
        cast(classes),
        W::I32Const(0),
        W::LocalGet(DLEN),
        W::ArrayCopy {
            array_type_index_dst: classes,
            array_type_index_src: classes,
        },
        W::LocalGet(NEW_COORDS),
        cast(classes),
        W::LocalGet(1),
        W::LocalGet(DLEN),
        W::I32Add,
        W::LocalGet(OLD_COORDS),
        cast(classes),
        W::LocalGet(1),
        W::LocalGet(K),
        W::LocalGet(1),
        W::I32Sub,
        W::ArrayCopy {
            array_type_index_dst: classes,
            array_type_index_src: classes,
        },
    ]);

    code.extend([
        W::I32Const(-3),
        W::I32Const(0),
        W::I32Const(0),
        W::LocalGet(0),
        W::Call(vh_var),
        W::LocalGet(NEW_COORDS),
        W::I32Const(DROP_COORDINATES),
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(SNAP),
        W::RefNull(NULL_REF),
    ]);
    finish_adapter(linker, code)?;

    Ok(vec![
        PAYLOAD,      // 3 OLD_COORDS
        ValType::I32, // 4 K
        ValType::I32, // 5 DLEN
        ValType::I32, // 6 IDX
        PAYLOAD,      // 7 SNAP
        PAYLOAD,      // 8 NEW_COORDS
        PAYLOAD,      // 9 TEMP
    ])
}

/// Handle adapted receivers before falling through to direct VarHandle access.
pub(in crate::wasm::bytecode::language) fn to_method_handle<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    // Params: 0 = this (VarHandle), 1 = mode (AccessMode)
    const BASE_MH: u32 = 2;
    const KIND_ID: u32 = 3;
    const K: u32 = 4;
    const EXTRA: u32 = 5;
    const REORDER: u32 = 6;
    const IDX: u32 = 7;
    const VAL_COUNT: u32 = 8;
    const NLEN: u32 = 9;
    const BIT: u32 = 10;

    let adapted = linker.classes.load_builtin(ADAPTED);
    let mode_cls = linker.classes.load_builtin(MODE);
    let mh_cls = linker.builtin_instance(MH);
    let ints = linker.classes.load("[I")?;
    let classes = linker.classes.load("[Ljava/lang/Class;")?;

    let to_mh = virtual_call(
        HANDLE,
        "toMethodHandle",
        "(Ljava/lang/invoke/VarHandle$AccessMode;)Ljava/lang/invoke/MethodHandle;",
        linker,
    )?;
    let mode_type = virtual_call(
        HANDLE,
        "accessModeType",
        "(Ljava/lang/invoke/VarHandle$AccessMode;)Ljava/lang/invoke/MethodType;",
        linker,
    )?;
    let supported = virtual_call(
        HANDLE,
        "isAccessModeSupported",
        "(Ljava/lang/invoke/VarHandle$AccessMode;)Z",
        linker,
    )?;
    let drop_args = static_call(
        adapted,
        HANDLES,
        "dropArguments",
        "(Ljava/lang/invoke/MethodHandle;I[Ljava/lang/Class;)Ljava/lang/invoke/MethodHandle;",
        linker,
    )?;
    let insert_args = static_call(
        adapted,
        HANDLES,
        "insertArguments",
        "(Ljava/lang/invoke/MethodHandle;I[Ljava/lang/Object;)Ljava/lang/invoke/MethodHandle;",
        linker,
    )?;
    let filter_args = static_call(
        adapted,
        HANDLES,
        "filterArguments",
        "(Ljava/lang/invoke/MethodHandle;I[Ljava/lang/invoke/MethodHandle;)Ljava/lang/invoke/MethodHandle;",
        linker,
    )?;
    let collect_args = static_call(
        adapted,
        HANDLES,
        "collectArguments",
        "(Ljava/lang/invoke/MethodHandle;ILjava/lang/invoke/MethodHandle;)Ljava/lang/invoke/MethodHandle;",
        linker,
    )?;
    let permute_args = static_call(
        adapted,
        HANDLES,
        "permuteArguments",
        "(Ljava/lang/invoke/MethodHandle;Ljava/lang/invoke/MethodType;[I)Ljava/lang/invoke/MethodHandle;",
        linker,
    )?;
    let mh_type = virtual_call(MH, "type", "()Ljava/lang/invoke/MethodType;", linker)?;
    let pcount = virtual_call(MT, "parameterCount", "()I", linker)?;
    let vh_coords = virtual_call(HANDLE, "coordinateTypes", "()Ljava/util/List;", linker)?;
    let list_size = virtual_call(LIST, "size", "()I", linker)?;

    code.extend([
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(adapted)),
        W::If(BlockType::Empty),
        // If mode is not supported on this adapted VarHandle, return UNSUPPORTED handle.
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(supported),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(mode_type),
        W::LocalGet(1),
        W::I32Const(super::super::method_handle::variable::UNSUPPORTED),
        W::I32Const(0),
        W::RefNull(NULL_REF),
        W::StructNew(mh_cls),
        W::Return,
        W::End,
    ]);

    // Bind the supplied values on first use of each mode, as IndirectVarHandle
    // does. Repeated accesses reuse the fully composed method handle.
    let objects = linker.classes.load("[Ljava/lang/Object;")?;
    field(adapted, CACHE, 0, code);
    code.push(cast(objects));
    field(mode_cls, 1, 1, code);
    code.extend([
        W::ArrayGet(objects),
        W::LocalTee(BASE_MH),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(BASE_MH),
        W::Return,
        W::End,
        W::Block(BlockType::Result(PAYLOAD)),
    ]);
    // Recursively obtain target's MethodHandle for this access mode.
    field(adapted, TARGET, 0, code);
    code.extend([W::LocalGet(1), W::Call(to_mh), W::LocalSet(BASE_MH)]);
    field(adapted, ADAPTER_KIND, 0, code);
    code.push(W::LocalSet(KIND_ID));

    // DROP_COORDINATES
    code.extend([
        W::LocalGet(KIND_ID),
        W::I32Const(DROP_COORDINATES),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::LocalGet(BASE_MH),
    ]);
    field(adapted, POS, 0, code);
    field(adapted, ARG1, 0, code);
    code.extend([W::Call(drop_args), W::Br(1), W::End]);

    // INSERT_COORDINATES
    code.extend([
        W::LocalGet(KIND_ID),
        W::I32Const(INSERT_COORDINATES),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::LocalGet(BASE_MH),
    ]);
    field(adapted, POS, 0, code);
    field(adapted, ARG1, 0, code);
    code.extend([W::Call(insert_args), W::Br(1), W::End]);

    // FILTER_COORDINATES
    code.extend([
        W::LocalGet(KIND_ID),
        W::I32Const(FILTER_COORDINATES),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::LocalGet(BASE_MH),
    ]);
    field(adapted, POS, 0, code);
    field(adapted, ARG1, 0, code);
    code.extend([W::Call(filter_args), W::Br(1), W::End]);

    // COLLECT_COORDINATES
    code.extend([
        W::LocalGet(KIND_ID),
        W::I32Const(COLLECT_COORDINATES),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::LocalGet(BASE_MH),
    ]);
    field(adapted, POS, 0, code);
    field(adapted, ARG1, 0, code);
    code.extend([W::Call(collect_args), W::Br(1), W::End]);

    // PERMUTE_COORDINATES
    code.extend([
        W::LocalGet(KIND_ID),
        W::I32Const(PERMUTE_COORDINATES),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    field(adapted, ARG1, 0, code);
    code.extend([cast(ints), W::ArrayLen, W::LocalSet(K)]);
    field(adapted, COORDINATES, 0, code);
    code.extend([
        cast(classes),
        W::ArrayLen,
        W::LocalSet(NLEN),
        W::LocalGet(BASE_MH),
        W::Call(mh_type),
        W::Call(pcount),
        W::LocalGet(K),
        W::I32Sub,
        W::LocalSet(VAL_COUNT),
        W::LocalGet(K),
        W::LocalGet(VAL_COUNT),
        W::I32Add,
        W::ArrayNewDefault(ints),
        W::LocalTee(REORDER),
        cast(ints),
        W::I32Const(0),
    ]);
    field(adapted, ARG1, 0, code);
    code.extend([
        cast(ints),
        W::I32Const(0),
        W::LocalGet(K),
        W::ArrayCopy {
            array_type_index_dst: ints,
            array_type_index_src: ints,
        },
        W::I32Const(0),
        W::LocalSet(IDX),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(IDX),
        W::LocalGet(VAL_COUNT),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(REORDER),
        cast(ints),
        W::LocalGet(K),
        W::LocalGet(IDX),
        W::I32Add,
        W::LocalGet(NLEN),
        W::LocalGet(IDX),
        W::I32Add,
        W::ArraySet(ints),
        W::LocalGet(IDX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(IDX),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(BASE_MH),
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(mode_type),
        W::LocalGet(REORDER),
        W::Call(permute_args),
        W::Br(1),
        W::End,
    ]);

    // FILTER_VALUE
    field(adapted, TARGET, 0, code);
    code.extend([W::Call(vh_coords), W::Call(list_size), W::LocalSet(K)]);
    field(adapted, POS, 0, code);
    code.push(W::LocalSet(EXTRA));
    code.push(W::I32Const(1));
    field(mode_cls, 1, 1, code);
    code.extend([W::I32Shl, W::LocalSet(BIT)]);

    use modes::Group::*;
    // Collect each input filter from right to left so the indices of earlier
    // arguments stay fixed. Filters receive their extra coordinates first.
    let outputs = modes::mask(&[Load, Set, Add, Bits, Exchange]);
    let double = modes::mask(&[Compare, Exchange]);
    let inputs = modes::mask(&[Write, Set, Add, Bits, Compare, Exchange]);
    for (mask, offset) in [(double, 1), (inputs, 0)] {
        code.extend([
            W::LocalGet(BIT),
            W::I32Const(mask),
            W::I32And,
            W::If(BlockType::Empty),
            W::LocalGet(BASE_MH),
            W::LocalGet(K),
            W::I32Const(offset),
            W::I32Add,
        ]);
        field(adapted, ARG1, 0, code);
        code.extend([W::Call(collect_args), W::LocalSet(BASE_MH), W::End]);
    }
    code.extend([
        W::LocalGet(BIT),
        W::I32Const(outputs),
        W::I32And,
        W::If(BlockType::Empty),
    ]);
    field(adapted, ARG2, 0, code);
    code.extend([
        W::LocalGet(EXTRA),
        W::LocalGet(BASE_MH),
        W::Call(collect_args),
        W::LocalSet(BASE_MH),
        W::End,
        W::LocalGet(EXTRA),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(BASE_MH),
        W::Br(1),
        W::End,
        W::LocalGet(BASE_MH),
        W::Call(mh_type),
        W::Call(pcount),
        W::ArrayNewDefault(ints),
        W::LocalSet(REORDER),
        W::I32Const(0),
        W::LocalSet(NLEN),
    ]);
    // The collected handle consumes [extras?, coordinates, (extras, value)*].
    // Reuse the single public extras slice for all of these occurrences.
    code.extend([
        W::LocalGet(BIT),
        W::I32Const(outputs),
        W::I32And,
        W::If(BlockType::Empty),
    ]);
    emit_fill_extra(ints, REORDER, NLEN, K, EXTRA, IDX, code);
    code.extend([W::End, W::I32Const(0), W::LocalSet(VAL_COUNT)]);
    emit_fill_extra(ints, REORDER, NLEN, VAL_COUNT, K, IDX, code);
    for (mask, offset) in [(inputs, 0), (double, 1)] {
        code.extend([
            W::LocalGet(BIT),
            W::I32Const(mask),
            W::I32And,
            W::If(BlockType::Empty),
        ]);
        emit_fill_extra(ints, REORDER, NLEN, K, EXTRA, IDX, code);
        code.extend([
            W::LocalGet(REORDER),
            cast(ints),
            W::LocalGet(NLEN),
            W::LocalGet(K),
            W::LocalGet(EXTRA),
            W::I32Add,
            W::I32Const(offset),
            W::I32Add,
            W::ArraySet(ints),
            W::LocalGet(NLEN),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(NLEN),
            W::End,
        ]);
    }
    code.extend([
        W::LocalGet(BASE_MH),
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(mode_type),
        W::LocalGet(REORDER),
        W::Call(permute_args),
        W::End,
        W::LocalSet(BASE_MH),
    ]);
    field(adapted, CACHE, 0, code);
    code.push(cast(objects));
    field(mode_cls, 1, 1, code);
    code.extend([
        W::LocalGet(BASE_MH),
        W::ArraySet(objects),
        W::LocalGet(BASE_MH),
        W::Return,
        W::End,
    ]);

    Ok(vec![
        PAYLOAD,      // 2 BASE_MH
        ValType::I32, // 3 KIND_ID
        ValType::I32, // 4 K
        ValType::I32, // 5 EXTRA
        PAYLOAD,      // 6 REORDER
        ValType::I32, // 7 IDX
        ValType::I32, // 8 VAL_COUNT
        ValType::I32, // 9 NLEN
        ValType::I32, // 10 BIT
    ])
}

fn emit_fill_extra(
    ints: u32,
    reorder: u32,
    cursor: u32,
    k: u32,
    extra: u32,
    idx: u32,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::I32Const(0),
        W::LocalSet(idx),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(idx),
        W::LocalGet(extra),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(reorder),
        cast(ints),
        W::LocalGet(cursor),
        W::LocalGet(k),
        W::LocalGet(idx),
        W::I32Add,
        W::ArraySet(ints),
        W::LocalGet(cursor),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(cursor),
        W::LocalGet(idx),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(idx),
        W::Br(0),
        W::End,
        W::End,
    ]);
}
