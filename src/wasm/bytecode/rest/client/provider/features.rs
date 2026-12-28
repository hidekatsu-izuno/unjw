//! Configure features on a private copy. Nested registrations are processed
//! in a following pass. Publish only after every configure call returns.
use super::*;

pub(super) const CONTEXT: &str = "jakarta/ws/rs/core/FeatureContext$Unjw";
pub(super) const API: &str = "jakarta/ws/rs/core/FeatureContext";
pub(super) const FEATURE: &str = "jakarta/ws/rs/core/Feature";
pub(super) const QUEUE: u32 = 7;
pub(super) const ENABLED: u32 = 12;
pub(super) const SIG: &str = "(Ljakarta/ws/rs/core/Configuration$UnjwClient;)V";

pub(super) fn enabled<R: Read + Seek>(
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    field(id, ENABLED, 0, c);
    c.extend([
        LocalTee(2),
        RefIsNull,
        If(BlockType::Result(ValType::I32)),
        I32Const(0),
        Else,
        LocalGet(2),
        LocalGet(1),
        v(
            MAP,
            if desc.starts_with("(Ljava/lang/Class;") {
                "containsKey"
            } else {
                "containsValue"
            },
            "(Ljava/lang/Object;)Z",
            l,
        )?,
        End,
    ]);
    Ok(vec![PAYLOAD])
}

pub(super) fn prepare<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    if l.classes.may_supply_spi(FEATURE) {
        c.push(Call(static_call(
            id,
            builtin(SETTINGS),
            "activate",
            SIG,
            l,
        )?));
    } else {
        c.push(Drop);
    }
    Ok(())
}

pub(super) fn activate<R: Read + Seek>(
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    const COPY: u32 = 1;
    const ACTIVE: u32 = 2;
    const CONTEXT_REF: u32 = 3;
    const ITER: u32 = 4;
    const ITEM: u32 = 5;
    const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
    let (map, init) = constructor(id, builtin("java/util/LinkedHashMap"), "()V", l)?;
    field(id, QUEUE, 0, c);
    c.extend([RefIsNull, If(EMPTY), Return, End, LocalGet(0)]);
    config(id, COPY, l, c)?;
    c.extend([
        LocalTee(COPY),
        new(CONTEXT, l),
        LocalSet(CONTEXT_REF),
        StructNewDefault(map),
        LocalTee(ACTIVE),
        Call(init),
    ]);
    field(id, ENABLED, 0, c);
    c.extend([
        LocalTee(ITEM),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
        LocalGet(ACTIVE),
        LocalGet(ITEM),
        v(MAP, "putAll", "(Ljava/util/Map;)V", l)?,
        End,
        LocalGet(COPY),
        cast(id),
        LocalGet(ACTIVE),
        StructSet {
            struct_type_index: id,
            field_index: ENABLED,
        },
        Block(EMPTY),
        Loop(EMPTY),
    ]);
    field(id, QUEUE, COPY, c);
    c.extend([
        LocalTee(ITER),
        RefIsNull,
        BrIf(1),
        LocalGet(COPY),
        cast(id),
        NULL,
        StructSet {
            struct_type_index: id,
            field_index: QUEUE,
        },
        LocalGet(ITER),
        v("java/util/List", "iterator", "()Ljava/util/Iterator;", l)?,
        LocalSet(ITER),
        Block(EMPTY),
        Loop(EMPTY),
        LocalGet(ITER),
        v("java/util/Iterator", "hasNext", "()Z", l)?,
        I32Eqz,
        BrIf(1),
        LocalGet(ITER),
        v("java/util/Iterator", "next", NO_ARGS, l)?,
        LocalTee(ITEM),
        LocalGet(CONTEXT_REF),
        v(
            FEATURE,
            "configure",
            "(Ljakarta/ws/rs/core/FeatureContext;)Z",
            l,
        )?,
        If(EMPTY),
        LocalGet(ACTIVE),
        LocalGet(ITEM),
        v("java/lang/Object", "getClass", "()Ljava/lang/Class;", l)?,
        LocalGet(ITEM),
        v(MAP, "put", PUT, l)?,
        Drop,
        End,
        Br(0),
        End,
        End,
        Br(0),
        End,
        End,
    ]);
    for slot in 0..=ENABLED {
        c.extend([LocalGet(0), cast(id)]);
        field(id, slot, COPY, c);
        c.push(StructSet {
            struct_type_index: id,
            field_index: slot,
        });
    }
    Ok(vec![PAYLOAD; 5])
}
