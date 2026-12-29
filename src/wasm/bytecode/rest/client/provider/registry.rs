//! Client component registration. Snapshots share immutable indexes until
//! registration; no filtering allocations are needed for ordinary targets.
use super::*;
pub(super) const REQUEST_FILTER: &str = "jakarta/ws/rs/client/ClientRequestFilter";
pub(super) const RESPONSE_FILTER: &str = "jakarta/ws/rs/client/ClientResponseFilter";
pub(super) const RX_PROVIDER: &str = "jakarta/ws/rs/client/RxInvokerProvider";
pub(super) const WRITE_CHAIN: u32 = 10;
pub(super) const READ_CHAIN: u32 = 11;
pub(super) const RX: u32 = 6;
pub(super) const READERS: u32 = 9;
pub(super) const WRITERS: u32 = 8;
pub(super) const LAST: u32 = features::ENABLED;
pub(super) const REQUESTS: u32 = 4;
pub(super) const RESPONSES: u32 = 5;
const CLASSES: u32 = 1;
const INSTANCES: u32 = 2;
const CONTRACTS: u32 = 3;
const SET: &str = "java/util/Set";
const LIST: &str = "java/util/List";
const INT: &str = "java/lang/Integer";
const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
const COMPONENT: u32 = 1;
const CLASS: u32 = 2;
const SELECT: u32 = 3;
const PRIORITY: u32 = 4;
const RULES: u32 = 5;
const TEMP: u32 = 6;
const OBJECT: u32 = 7;
const INDEX: u32 = 8;
const FIRST_COPY: u32 = 9;
pub(super) const SIG: &str = "(Ljakarta/ws/rs/core/Configuration$UnjwClient;Ljava/lang/Object;Ljava/lang/Class;Ljava/lang/Object;Ljava/lang/Integer;)V";

pub(super) fn invoke<R: Read + Seek>(
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    nonnull_with(1, INVALID, l, c);
    field(id, 0, 0, c);
    if desc.starts_with("(Ljava/lang/Class;") {
        c.extend([NULL, LocalGet(1)]);
    } else {
        c.extend([
            LocalGet(1),
            LocalGet(1),
            v("java/lang/Object", "getClass", "()Ljava/lang/Class;", l)?,
        ]);
    }
    if desc.contains(";I)") {
        c.extend([NULL, LocalGet(2), box_int(id, l)?]);
    } else if desc.contains(";[") {
        nonnull_with(2, INVALID, l, c);
        c.extend([
            LocalGet(2),
            Call(static_call(
                id,
                builtin("java/util/Arrays"),
                "asList",
                "([Ljava/lang/Object;)Ljava/util/List;",
                l,
            )?),
            NULL,
        ]);
    } else if desc.contains(";Ljava/util/Map;") {
        nonnull_with(2, INVALID, l, c);
        c.extend([LocalGet(2), NULL]);
    } else {
        c.extend([NULL, NULL]);
    }
    c.extend([
        Call(static_call(id, builtin(SETTINGS), "bind", SIG, l)?),
        LocalGet(0),
    ]);
    Ok(vec![])
}
fn box_int<R: Read + Seek>(id: u32, l: &mut Linker<R>) -> Result<W<'static>> {
    Ok(Call(static_call(
        id,
        builtin(INT),
        "valueOf",
        "(I)Ljava/lang/Integer;",
        l,
    )?))
}
fn mirror<R: Read + Seek>(ty: &str, l: &mut Linker<R>) -> W<'static> {
    let class = l.classes.load_builtin(builtin(ty));
    Call(l.class_mirror(class).1)
}
fn readonly<R: Read + Seek>(id: u32, kind: &str, l: &mut Linker<R>) -> Result<W<'static>> {
    Ok(Call(static_call(
        id,
        builtin("java/util/Collections"),
        &format!("unmodifiable{kind}"),
        &format!("(Ljava/util/{kind};)Ljava/util/{kind};"),
        l,
    )?))
}
pub(super) fn lookup<R: Read + Seek>(
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let slot = match name {
        "getClasses" => CLASSES,
        "getInstances" => INSTANCES,
        "isRegistered" if desc.starts_with("(Ljava/lang/Object;") => INSTANCES,
        _ => CONTRACTS,
    };
    field(id, slot, 0, c);
    let temp = if name == "getClasses" || name == "getInstances" {
        1
    } else {
        2
    };
    c.extend([LocalTee(temp), RefIsNull, If(EMPTY)]);
    if name == "isRegistered" {
        c.push(I32Const(0));
    } else {
        let kind = if slot == CONTRACTS { "Map" } else { "Set" };
        c.push(Call(static_call(
            id,
            builtin("java/util/Collections"),
            &format!("empty{kind}"),
            &format!("()Ljava/util/{kind};"),
            l,
        )?));
    }
    c.extend([Return, End, LocalGet(temp)]);
    match name {
        "getContracts" => c.extend([
            LocalGet(1),
            Call(static_call(
                id,
                builtin("java/util/Collections"),
                "emptyMap",
                "()Ljava/util/Map;",
                l,
            )?),
            v(MAP, "getOrDefault", PUT, l)?,
        ]),
        "isRegistered" => {
            c.push(LocalGet(1));
            c.push(if slot == INSTANCES {
                v(SET, "contains", "(Ljava/lang/Object;)Z", l)?
            } else {
                v(MAP, "containsKey", "(Ljava/lang/Object;)Z", l)?
            });
        }
        _ => c.push(readonly(id, "Set", l)?),
    }
    Ok(vec![PAYLOAD])
}
fn select<R: Read + Seek>(contract: &str, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    // A null selection discovers all supported contracts. A list limits
    // contracts; a map also supplies each contract's priority.
    let key = mirror(contract, l);
    let map = l.classes.load_builtin(builtin(MAP));
    c.extend([
        key.clone(),
        LocalGet(CLASS),
        v(
            "java/lang/Class",
            "isAssignableFrom",
            "(Ljava/lang/Class;)Z",
            l,
        )?,
        If(EMPTY),
        LocalGet(PRIORITY),
        LocalSet(TEMP),
        LocalGet(SELECT),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
        LocalGet(SELECT),
    ]);
    l.type_test(map, c);
    c.extend([
        If(EMPTY),
        LocalGet(SELECT),
        key.clone(),
        v(MAP, "get", GET, l)?,
        LocalSet(TEMP),
        Else,
        LocalGet(SELECT),
        key.clone(),
        v(LIST, "contains", "(Ljava/lang/Object;)Z", l)?,
        I32Eqz,
        If(EMPTY),
        NULL,
        LocalSet(TEMP),
        End,
        End,
        End,
        LocalGet(TEMP),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
        LocalGet(RULES),
        key,
        LocalGet(TEMP),
        v(MAP, "put", PUT, l)?,
        Drop,
        End,
        End,
    ]);
    Ok(())
}
fn copy<R: Read + Seek>(slot: u32, id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let (ty, base, add, sig) = match slot {
        CLASSES | INSTANCES => (
            "java/util/LinkedHashSet",
            SET,
            "addAll",
            "(Ljava/util/Collection;)Z",
        ),
        CONTRACTS => (
            "java/util/LinkedHashMap",
            MAP,
            "putAll",
            "(Ljava/util/Map;)V",
        ),
        _ => (
            "java/util/ArrayList",
            LIST,
            "addAll",
            "(Ljava/util/Collection;)Z",
        ),
    };
    let (class, init) = constructor(id, builtin(ty), "()V", l)?;
    let dest = FIRST_COPY + slot;
    c.extend([StructNewDefault(class), LocalTee(dest), Call(init)]);
    field(id, slot, 0, c);
    c.extend([
        LocalTee(TEMP),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
        LocalGet(dest),
        LocalGet(TEMP),
        v(base, add, sig, l)?,
    ]);
    if slot != CONTRACTS {
        c.push(Drop);
    }
    c.push(End);
    Ok(())
}
fn order<R: Read + Seek>(contract: &str, slot: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let key = mirror(contract, l);
    let list = FIRST_COPY + slot;
    c.extend([
        LocalGet(RULES),
        key.clone(),
        v(MAP, "get", GET, l)?,
        LocalTee(TEMP),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
        I32Const(0),
        LocalSet(INDEX),
        Block(EMPTY),
        Loop(EMPTY),
        LocalGet(INDEX),
        LocalGet(list),
        v(LIST, "size", "()I", l)?,
        I32GeU,
        BrIf(1),
        LocalGet(FIRST_COPY + CONTRACTS),
        LocalGet(list),
        LocalGet(INDEX),
        v(LIST, "get", "(I)Ljava/lang/Object;", l)?,
        v("java/lang/Object", "getClass", "()Ljava/lang/Class;", l)?,
        v(MAP, "get", GET, l)?,
        key,
        v(MAP, "get", GET, l)?,
        v(INT, "intValue", "()I", l)?,
        LocalGet(TEMP),
        v(INT, "intValue", "()I", l)?,
        if slot == RESPONSES { I32LtS } else { I32GtS },
        BrIf(1),
        LocalGet(INDEX),
        I32Const(1),
        I32Add,
        LocalSet(INDEX),
        Br(0),
        End,
        End,
        LocalGet(list),
        LocalGet(INDEX),
        LocalGet(OBJECT),
        v(LIST, "add", "(ILjava/lang/Object;)V", l)?,
        End,
    ]);
    Ok(())
}
pub(super) fn bind<R: Read + Seek>(
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let apis = [
        REQUEST_FILTER,
        RESPONSE_FILTER,
        RX_PROVIDER,
        features::FEATURE,
        interceptors::WRITE,
        interceptors::READ,
        bodies::WRITER,
        bodies::READER,
    ];
    let (_, excluded) = crate::wasm::bytecode::rest::contracts::registrations(&apis, "SERVER", l)?;
    for class in excluded {
        c.extend([
            LocalGet(CLASS),
            Call(l.class_mirror(class).1),
            RefEq,
            If(EMPTY),
            Return,
            End,
        ]);
    }
    field(id, CONTRACTS, 0, c);
    c.extend([
        LocalTee(TEMP),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
        LocalGet(TEMP),
        LocalGet(CLASS),
        v(MAP, "containsKey", "(Ljava/lang/Object;)Z", l)?,
        If(EMPTY),
        Return,
        End,
        End,
    ]);
    let annotation = "jakarta/annotation/Priority";
    c.extend([
        LocalGet(PRIORITY),
        RefIsNull,
        If(EMPTY),
        LocalGet(CLASS),
        mirror(annotation, l),
        v(
            "java/lang/Class",
            "getAnnotation",
            "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;",
            l,
        )?,
        LocalTee(TEMP),
        RefIsNull,
        If(BlockType::Result(ValType::I32)),
        I32Const(5000),
        Else,
        LocalGet(TEMP),
        v(annotation, "value", "()I", l)?,
        End,
        box_int(id, l)?,
        LocalSet(PRIORITY),
        End,
    ]);
    let (map, init) = constructor(id, builtin("java/util/LinkedHashMap"), "()V", l)?;
    c.extend([StructNewDefault(map), LocalTee(RULES), Call(init)]);
    for api in apis {
        select(api, l, c)?;
    }
    c.extend([LocalGet(RULES), v(MAP, "isEmpty", "()Z", l)?, If(EMPTY)]);
    throw(Builtin::UnsupportedOperationException, l, c);
    c.push(End);
    for slot in CLASSES..=CONTRACTS {
        copy(slot, id, l, c)?;
    }
    // Preserve shared lists for unrelated contracts. Both filter chains
    // need a common request context, even with only a response filter.
    for (contracts, slots) in [
        (
            &[
                REQUEST_FILTER,
                RESPONSE_FILTER,
                interceptors::READ,
                interceptors::WRITE,
            ][..],
            REQUESTS..=RESPONSES,
        ),
        (&[interceptors::READ][..], READ_CHAIN..=READ_CHAIN),
        (&[interceptors::WRITE][..], WRITE_CHAIN..=WRITE_CHAIN),
        (&[bodies::WRITER][..], WRITERS..=WRITERS),
        (&[bodies::READER][..], READERS..=READERS),
        (&[RX_PROVIDER][..], RX..=RX),
        (&[features::FEATURE][..], features::QUEUE..=features::QUEUE),
    ] {
        for (index, &contract) in contracts.iter().enumerate() {
            c.extend([
                LocalGet(RULES),
                mirror(contract, l),
                v(MAP, "containsKey", "(Ljava/lang/Object;)Z", l)?,
            ]);
            if index > 0 {
                c.push(I32Or);
            }
        }
        c.push(If(EMPTY));
        for slot in slots.clone() {
            copy(slot, id, l, c)?;
        }
        c.push(Else);
        for slot in slots {
            field(id, slot, 0, c);
            c.push(LocalSet(FIRST_COPY + slot));
        }
        c.push(End);
    }
    c.extend([
        LocalGet(COMPONENT),
        RefIsNull,
        If(EMPTY),
        LocalGet(FIRST_COPY + CLASSES),
        LocalGet(CLASS),
        v(SET, "add", "(Ljava/lang/Object;)Z", l)?,
        Drop,
        LocalGet(CLASS),
        v("java/lang/Class", "newInstance", "()Ljava/lang/Object;", l)?,
        LocalSet(OBJECT),
        Else,
        LocalGet(FIRST_COPY + INSTANCES),
        LocalGet(COMPONENT),
        v(SET, "add", "(Ljava/lang/Object;)Z", l)?,
        Drop,
        LocalGet(COMPONENT),
        LocalSet(OBJECT),
        End,
        LocalGet(FIRST_COPY + CONTRACTS),
        LocalGet(CLASS),
        LocalGet(RULES),
        readonly(id, "Map", l)?,
        v(MAP, "put", PUT, l)?,
        Drop,
    ]);
    order(REQUEST_FILTER, REQUESTS, l, c)?;
    order(RESPONSE_FILTER, RESPONSES, l, c)?;
    order(RX_PROVIDER, RX, l, c)?;
    order(features::FEATURE, features::QUEUE, l, c)?;
    order(bodies::WRITER, WRITERS, l, c)?;
    order(bodies::READER, READERS, l, c)?;
    order(interceptors::READ, READ_CHAIN, l, c)?;
    order(interceptors::WRITE, WRITE_CHAIN, l, c)?;
    for slot in CLASSES..=READ_CHAIN {
        put(id, slot, [LocalGet(FIRST_COPY + slot)], c);
    }
    let mut locals = vec![PAYLOAD; 3];
    locals.push(ValType::I32);
    locals.extend([PAYLOAD; READ_CHAIN as usize + 1]);
    Ok(locals)
}

// withConfig accepts application implementations as well as our snapshots.
// Locals 1 and 2 are the source and the still-unpublished destination.
pub(super) fn import<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let iter = "java/util/Iterator";
    for (getter, instance) in [("getClasses", false), ("getInstances", true)] {
        c.extend([
            LocalGet(1),
            v(CONFIG, getter, "()Ljava/util/Set;", l)?,
            v(SET, "iterator", "()Ljava/util/Iterator;", l)?,
            LocalSet(3),
            Block(EMPTY),
            Loop(EMPTY),
            LocalGet(3),
            v(iter, "hasNext", "()Z", l)?,
            I32Eqz,
            BrIf(1),
            LocalGet(3),
            v(iter, "next", "()Ljava/lang/Object;", l)?,
            LocalTee(4),
        ]);
        if instance {
            c.push(v("java/lang/Object", "getClass", "()Ljava/lang/Class;", l)?);
        }
        c.extend([
            LocalSet(5),
            LocalGet(1),
            LocalGet(5),
            v(
                CONFIG,
                "getContracts",
                "(Ljava/lang/Class;)Ljava/util/Map;",
                l,
            )?,
            LocalSet(6),
            LocalGet(2),
            if instance { LocalGet(4) } else { NULL },
            LocalGet(5),
            LocalGet(6),
            v(MAP, "isEmpty", "()Z", l)?,
            If(REF),
            NULL,
            Else,
            LocalGet(6),
            End,
            NULL,
            Call(static_call(id, builtin(SETTINGS), "bind", SIG, l)?),
            Br(0),
            End,
            End,
        ]);
    }
    Ok(())
}
