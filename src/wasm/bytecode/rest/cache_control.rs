//! Mutable CacheControl directives. The first eight slots match rest_cache.rs.
use super::*;
use crate::wasm::{
    archive_runtime::Import,
    bytecode::{
        collections::constructor,
        concat::word,
        documents::{cast, field, nonnull_with, virtual_call},
    },
};
use W::*;
pub(super) const OWNER: &str = "jakarta/ws/rs/core/CacheControl";
pub(super) const FIELDS: &[ValType] = &[
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
];
const E: BlockType = BlockType::Empty;
const MAP: &str = "java/util/Map";
const LIST: &str = "java/util/List";
type Code = Vec<W<'static>>;
fn set(id: u32, index: u32) -> W<'static> {
    StructSet {
        struct_type_index: id,
        field_index: index,
    }
}
fn call<R: Read + Seek>(
    owner: &str,
    name: &str,
    desc: &str,
    l: &mut Linker<R>,
) -> Result<W<'static>> {
    Ok(Call(virtual_call(builtin(owner), name, desc, l)?))
}
fn compare<R: Read + Seek>(equal: bool, id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    if equal {
        let class = virtual_call(Builtin::Object, "getClass", "()Ljava/lang/Class;", l)?;
        c.extend([
            LocalGet(1),
            RefIsNull,
            If(E),
            I32Const(0),
            Return,
            End,
            LocalGet(0),
            Call(class),
            LocalGet(1),
            Call(class),
            RefEq,
            I32Eqz,
            If(E),
            I32Const(0),
            Return,
            End,
        ]);
    } else {
        c.push(I32Const(1));
    }
    for slot in 0..11 {
        let collection = if slot == 10 { MAP } else { LIST };
        if !equal {
            c.extend([I32Const(if slot < 8 { 31 } else { 41 }), I32Mul]);
        }
        field(id, slot, 0, c);
        if equal {
            field(id, slot, 1, c);
            c.push(if slot < 8 {
                I32Eq
            } else {
                call(collection, "equals", "(Ljava/lang/Object;)Z", l)?
            });
            c.extend([I32Eqz, If(E), I32Const(0), Return, End]);
        } else {
            if slot < 6 {
                c.extend([I32Const(-6), I32Mul, I32Const(1237), I32Add]);
            }
            if slot >= 8 {
                c.extend([
                    call(collection, "isEmpty", "()Z", l)?,
                    If(BlockType::Result(ValType::I32)),
                    I32Const(0),
                    Else,
                ]);
                field(id, slot, 0, c);
                c.extend([call(collection, "hashCode", "()I", l)?, End]);
            }
            c.push(I32Add);
        }
    }
    if equal {
        c.push(I32Const(1));
    }
    Ok(())
}
fn header<R: Read + Seek>(
    parse: bool,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let slot = super::delegate::is_default(id, l, c)?;
    let (method, desc) = if parse {
        ("fromString", "(Ljava/lang/String;)Ljava/lang/Object;")
    } else {
        ("toString", "(Ljava/lang/Object;)Ljava/lang/String;")
    };
    c.extend([
        I32Eqz,
        If(E),
        GlobalGet(slot),
        Call(l.class_mirror(id).1),
        call(
            "jakarta/ws/rs/ext/RuntimeDelegate",
            "createHeaderDelegate",
            "(Ljava/lang/Class;)Ljakarta/ws/rs/ext/RuntimeDelegate$HeaderDelegate;",
            l,
        )?,
        LocalGet(0),
        call(
            "jakarta/ws/rs/ext/RuntimeDelegate$HeaderDelegate",
            method,
            desc,
            l,
        )?,
        Return,
        End,
    ]);
    let arr = l.classes.load("[Ljava/lang/Object;")?;
    if !parse {
        c.extend([
            LocalGet(0),
            cast(id),
            Call(word("", l)),
            cast(l.runtime_string()),
        ]);
        for index in 8..12 {
            field(id, index.min(10), 0, c);
            if index == 10 {
                c.push(call(MAP, "keySet", "()Ljava/util/Set;", l)?);
            }
            if index == 11 {
                c.push(call(MAP, "values", "()Ljava/util/Collection;", l)?);
            }
            c.extend([
                call(
                    "java/util/Collection",
                    "toArray",
                    "()[Ljava/lang/Object;",
                    l,
                )?,
                cast(arr),
            ]);
        }
        c.extend([Call(l.import(Import::RestCacheText)), LocalSet(1)]);
        nonnull_with(1, Builtin::IllegalArgumentException, l, c);
        c.push(LocalGet(1));
        return Ok(vec![PAYLOAD]);
    }
    // Result object, private names, no-cache names, keys, values, index.
    nonnull_with(0, Builtin::IllegalArgumentException, l, c);
    let (ty, init) = constructor(id, builtin(OWNER), "()V", l)?;
    c.extend([
        StructNewDefault(ty),
        LocalTee(1),
        Call(init),
        LocalGet(0),
        cast(l.runtime_string()),
        LocalGet(1),
        cast(id),
        I32Const(0),
        ArrayNewDefault(arr),
        Call(l.import(Import::RestCacheParse)),
        LocalSet(5),
        LocalSet(4),
        LocalSet(3),
        LocalSet(2),
    ]);
    nonnull_with(2, Builtin::IllegalArgumentException, l, c);
    for index in 2..=4 {
        c.extend([
            I32Const(0),
            LocalSet(6),
            Block(E),
            Loop(E),
            LocalGet(6),
            LocalGet(index),
            cast(arr),
            ArrayLen,
            I32GeU,
            BrIf(1),
        ]);
        field(id, index + 6, 1, c);
        c.extend([LocalGet(index), cast(arr), LocalGet(6), ArrayGet(arr)]);
        if index == 4 {
            c.extend([
                LocalGet(5),
                cast(arr),
                LocalGet(6),
                ArrayGet(arr),
                call(
                    MAP,
                    "put",
                    "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                    l,
                )?,
            ]);
        } else {
            c.push(call(LIST, "add", "(Ljava/lang/Object;)Z", l)?);
        }
        c.extend([
            Drop,
            LocalGet(6),
            I32Const(1),
            I32Add,
            LocalSet(6),
            Br(0),
            End,
            End,
        ]);
    }
    c.push(LocalGet(1));
    Ok(vec![
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
    ])
}
pub(super) fn emit<R: Read + Seek>(
    name: &str,
    _desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    match name {
        "<init>" => {
            for (slot, value) in [(3, 1), (6, -1), (7, -1)] {
                c.extend([LocalGet(0), cast(id), I32Const(value), set(id, slot)]);
            }
            for slot in 8..=10 {
                let owner = if slot == 10 {
                    "java/util/LinkedHashMap"
                } else {
                    "java/util/ArrayList"
                };
                let (ty, init) = constructor(id, builtin(owner), "()V", l)?;
                c.extend([
                    StructNewDefault(ty),
                    LocalTee(1),
                    Call(init),
                    LocalGet(0),
                    cast(id),
                    LocalGet(1),
                    set(id, slot),
                ]);
            }
            return Ok(vec![PAYLOAD]);
        }
        "equals" | "hashCode" => compare(name == "equals", id, l, c)?,
        "toString" | "valueOf" => return header(name == "valueOf", id, l, c),
        _ => {
            let key = name
                .strip_prefix("get")
                .or_else(|| name.strip_prefix("is"))
                .or_else(|| name.strip_prefix("set"));
            let slot = match key {
                Some("Private") => 0,
                Some("NoCache") => 1,
                Some("NoStore") => 2,
                Some("NoTransform") => 3,
                Some("MustRevalidate") => 4,
                Some("ProxyRevalidate") => 5,
                Some("MaxAge") => 6,
                Some("SMaxAge") => 7,
                Some("PrivateFields") => 8,
                Some("NoCacheFields") => 9,
                Some("CacheExtension") => 10,
                _ => anyhow::bail!("unknown CacheControl method {name}"),
            };
            if name.starts_with("set") {
                c.extend([LocalGet(0), cast(id), LocalGet(1), set(id, slot)]);
            } else {
                field(id, slot, 0, c);
            }
        }
    }
    Ok(vec![])
}
