//! REST value lists retain their identity across putSingle. Copies made by
//! the MultivaluedMap constructor instead own one fresh list per key.
use super::*;
use crate::wasm::bytecode::{
    collections::constructor,
    documents::{cast, field, nonnull, virtual_call, virtual_call_from},
    link::NULL_REF,
};
use W::*;
pub(super) const BASE: &str = "jakarta/ws/rs/core/AbstractMultivaluedMap";
pub(super) const HASH: &str = "jakarta/ws/rs/core/MultivaluedHashMap";
pub(super) const FORM: &str = "jakarta/ws/rs/core/Form";
const MULTI: &str = "jakarta/ws/rs/core/MultivaluedMap";
const MAP: &str = "java/util/Map";
const LIST: &str = "java/util/List";
const PAIR: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const ADD: &str = "(Ljava/lang/Object;Ljava/lang/Object;)V";
const LIST_GET: &str = "(Ljava/lang/Object;)Ljava/util/List;";
const E: BlockType = BlockType::Empty;
type Code = Vec<W<'static>>;

fn call<R: Read + Seek>(
    owner: &str,
    name: &str,
    desc: &str,
    l: &mut Linker<R>,
) -> Result<W<'static>> {
    Ok(Call(virtual_call(builtin(owner), name, desc, l)?))
}

pub(super) fn header_map<R: Read + Seek>(
    id: u32,
    local: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let (map, init) = constructor(
        id,
        builtin("java/util/TreeMap"),
        "(Ljava/util/Comparator;)V",
        l,
    )?;
    let order = l.object_constant(Builtin::String, "CASE_INSENSITIVE_ORDER");
    c.extend([
        StructNewDefault(map),
        LocalTee(local),
        Call(l.initialize(order.owner)),
        GlobalGet(order.index),
        Call(init),
    ]);
    Ok(())
}

fn store(id: u32) -> W<'static> {
    StructSet {
        struct_type_index: id,
        field_index: 0,
    }
}

fn form<R: Read + Seek>(
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    if name == "asMap" {
        field(id, 0, 0, c);
        return Ok(vec![]);
    }
    if name == "<init>" {
        c.extend([LocalGet(0), cast(id)]);
        if desc.starts_with("(Ljakarta/") {
            c.extend([LocalGet(1), store(id)]);
            return Ok(vec![]);
        }
        let temp = if desc == "()V" { 1 } else { 3 };
        let (backing, init) = constructor(id, builtin("java/util/LinkedHashMap"), "()V", l)?;
        c.extend([
            StructNewDefault(backing),
            LocalTee(temp),
            Call(init),
            LocalGet(temp),
            StructNew(l.builtin_instance(builtin(HASH))),
            store(id),
        ]);
        if temp == 3 {
            field(id, 0, 0, c);
            c.extend([LocalGet(1), LocalGet(2), call(MULTI, "add", ADD, l)?]);
        }
        return Ok(vec![PAYLOAD]);
    }
    field(id, 0, 0, c);
    c.extend([
        LocalGet(1),
        LocalGet(2),
        call(MULTI, "add", ADD, l)?,
        LocalGet(0),
    ]);
    Ok(vec![])
}

fn iterate<R: Read + Seek>(slot: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.extend([
        call(
            "java/util/Collection",
            "iterator",
            "()Ljava/util/Iterator;",
            l,
        )?,
        LocalSet(slot),
        Block(E),
        Loop(E),
        LocalGet(slot),
        call("java/util/Iterator", "hasNext", "()Z", l)?,
        I32Eqz,
        BrIf(1),
        LocalGet(slot),
        call("java/util/Iterator", "next", "()Ljava/lang/Object;", l)?,
    ]);
    Ok(())
}

fn hash<R: Read + Seek>(
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let copy = desc.starts_with("(L");
    let (ty, init) = constructor(
        id,
        builtin("java/util/HashMap"),
        if copy { "()V" } else { desc },
        l,
    )?;
    let tmp = match desc {
        "()V" => 1,
        "(IF)V" => 3,
        _ => 2,
    };
    c.extend([StructNewDefault(ty), LocalTee(tmp)]);
    if !copy {
        c.extend((1..tmp).map(LocalGet));
    }
    c.extend([Call(init), LocalGet(0), cast(id), LocalGet(tmp), store(id)]);
    if !copy {
        return Ok(vec![PAYLOAD]);
    }
    nonnull(1, l, c);
    c.extend([LocalGet(1), call(MAP, "entrySet", "()Ljava/util/Set;", l)?]);
    iterate(3, l, c)?;
    c.push(LocalSet(4));
    let entry = "java/util/Map$Entry";
    let multivalued = desc.starts_with("(Ljakarta/");
    c.extend([
        LocalGet(if multivalued { 2 } else { 0 }),
        LocalGet(4),
        call(entry, "getKey", "()Ljava/lang/Object;", l)?,
    ]);
    if multivalued {
        let (list, copy_list) = constructor(
            id,
            builtin("java/util/ArrayList"),
            "(Ljava/util/Collection;)V",
            l,
        )?;
        c.extend([
            StructNewDefault(list),
            LocalTee(5),
            LocalGet(4),
            call(entry, "getValue", "()Ljava/lang/Object;", l)?,
            Call(copy_list),
            LocalGet(5),
            call(MAP, "put", PAIR, l)?,
            Drop,
        ]);
    } else {
        c.extend([
            LocalGet(4),
            call(entry, "getValue", "()Ljava/lang/Object;", l)?,
            call(BASE, "putSingle", ADD, l)?,
        ]);
    }
    c.extend([Br(0), End, End]);
    Ok(vec![PAYLOAD; 4])
}

fn equal_values<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    nonnull(1, l, c);
    let keys = call(MAP, "keySet", "()Ljava/util/Set;", l)?;
    let get = call(MAP, "get", GET, l)?;
    let size = call(LIST, "size", "()I", l)?;
    c.extend([
        LocalGet(0),
        LocalGet(1),
        RefEq,
        If(E),
        I32Const(1),
        Return,
        End,
        LocalGet(0),
        keys.clone(),
        LocalGet(1),
        keys.clone(),
        call("java/lang/Object", "equals", "(Ljava/lang/Object;)Z", l)?,
        I32Eqz,
        If(E),
        I32Const(0),
        Return,
        End,
        LocalGet(0),
        keys,
    ]);
    iterate(2, l, c)?;
    c.extend([
        LocalSet(3),
        LocalGet(0),
        LocalGet(3),
        get.clone(),
        LocalTee(4),
        size.clone(),
        LocalGet(1),
        LocalGet(3),
        get,
        LocalTee(5),
        size,
        I32Ne,
        If(E),
        I32Const(0),
        Return,
        End,
        LocalGet(4),
    ]);
    iterate(6, l, c)?;
    c.extend([
        LocalSet(7),
        LocalGet(5),
        LocalGet(7),
        call(LIST, "contains", "(Ljava/lang/Object;)Z", l)?,
        I32Eqz,
        If(E),
        I32Const(0),
        Return,
        End,
        Br(0),
        End,
        End,
        Br(0),
        End,
        End,
        I32Const(1),
    ]);
    Ok(vec![PAYLOAD; 6])
}

pub(super) fn emit<R: Read + Seek>(
    owner: &str,
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    if owner == FORM {
        return form(name, desc, id, l, c);
    }
    if owner == HASH {
        return hash(desc, id, l, c);
    }
    match name {
        "<init>" => {
            nonnull(1, l, c);
            c.extend([LocalGet(0), cast(id), LocalGet(1), store(id)]);
        }
        "addNull" | "addFirstNull" => {}
        "getValues" | "getFirst" => {
            field(id, 0, 0, c);
            c.extend([
                LocalGet(1),
                call(MAP, "get", GET, l)?,
                LocalTee(2),
                RefIsNull,
                If(E),
            ]);
            if name == "getValues" {
                let (ty, init) = constructor(id, builtin("java/util/LinkedList"), "()V", l)?;
                c.extend([StructNewDefault(ty), LocalTee(2), Call(init)]);
                field(id, 0, 0, c);
                c.extend([
                    LocalGet(1),
                    LocalGet(2),
                    call(MAP, "put", PAIR, l)?,
                    Drop,
                    End,
                    LocalGet(2),
                ]);
            } else {
                c.extend([
                    RefNull(NULL_REF),
                    Return,
                    End,
                    LocalGet(2),
                    call(LIST, "isEmpty", "()Z", l)?,
                    If(E),
                    RefNull(NULL_REF),
                    Return,
                    End,
                    LocalGet(2),
                    I32Const(0),
                    call(LIST, "get", "(I)Ljava/lang/Object;", l)?,
                ]);
            }
            return Ok(vec![PAYLOAD]);
        }
        "putSingle" | "add" | "addFirst" => {
            let first = name == "addFirst";
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(virtual_call_from(
                    id,
                    builtin(BASE),
                    "getValues",
                    LIST_GET,
                    l,
                )?),
                LocalSet(3),
            ]);
            if name == "putSingle" {
                c.extend([LocalGet(3), call(LIST, "clear", "()V", l)?]);
            }
            c.extend([
                LocalGet(2),
                RefIsNull,
                If(E),
                LocalGet(0),
                LocalGet(3),
                Call(virtual_call_from(
                    id,
                    builtin(BASE),
                    if first { "addFirstNull" } else { "addNull" },
                    "(Ljava/util/List;)V",
                    l,
                )?),
                Else,
                LocalGet(3),
            ]);
            if first {
                c.extend([
                    I32Const(0),
                    LocalGet(2),
                    call(LIST, "add", "(ILjava/lang/Object;)V", l)?,
                ]);
            } else {
                c.extend([
                    LocalGet(2),
                    call(LIST, "add", "(Ljava/lang/Object;)Z", l)?,
                    Drop,
                ]);
            }
            c.push(End);
            return Ok(vec![PAYLOAD]);
        }
        "addAll" => {
            nonnull(2, l, c);
            let add = call(BASE, "add", ADD, l)?;
            if desc.contains('[') {
                let array = l
                    .classes
                    .reference_array()
                    .expect("reference array storage");
                c.extend([
                    Block(E),
                    Loop(E),
                    LocalGet(3),
                    LocalGet(2),
                    cast(array),
                    ArrayLen,
                    I32GeU,
                    BrIf(1),
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    cast(array),
                    LocalGet(3),
                    ArrayGet(array),
                    add,
                    LocalGet(3),
                    I32Const(1),
                    I32Add,
                    LocalSet(3),
                    Br(0),
                    End,
                    End,
                ]);
                return Ok(vec![ValType::I32]);
            }
            c.push(LocalGet(2));
            iterate(3, l, c)?;
            c.extend([
                LocalSet(4),
                LocalGet(0),
                LocalGet(1),
                LocalGet(4),
                add,
                Br(0),
                End,
                End,
            ]);
            return Ok(vec![PAYLOAD; 2]);
        }
        "equalsIgnoreValueOrder" => return equal_values(l, c),
        _ => {
            field(id, 0, 0, c);
            let (target, params) = match name {
                "get" | "remove" => (GET, 1),
                "put" => (PAIR, 2),
                "containsKey" | "containsValue" | "equals" | "putAll" => (desc, 1),
                "size" | "isEmpty" | "clear" | "keySet" | "values" | "entrySet" | "hashCode"
                | "toString" => (desc, 0),
                _ => anyhow::bail!("unsupported multivalued map method {name}{desc}"),
            };
            c.extend((1..=params).map(LocalGet));
            if name == "put" && desc == PAIR {
                let list = l.classes.load(LIST)?;
                l.checked_cast(list, 2, c);
            }
            let receiver = if matches!(name, "toString" | "hashCode" | "equals") {
                "java/lang/Object"
            } else {
                MAP
            };
            c.push(call(receiver, name, target, l)?);
        }
    }
    Ok(vec![])
}
