//! Cookie/NewCookie share the five immutable request attributes. Their
//! builders mirror these slots but every build creates a fresh snapshot.
use super::*;
use crate::wasm::{
    archive_runtime::Import,
    bytecode::{
        concat::word,
        documents::{cast, field, nonnull, nonnull_with, throw, virtual_call},
        enums,
        instant::static_call,
    },
};
use W::*;
const COOKIE: &str = "jakarta/ws/rs/core/Cookie";
const NEW: &str = "jakarta/ws/rs/core/NewCookie";
const BASE: &str = "jakarta/ws/rs/core/Cookie$AbstractCookieBuilder";
const EXT: &str = "jakarta/ws/rs/core/NewCookie$AbstractNewCookieBuilder";
const BUILDER: &str = "jakarta/ws/rs/core/Cookie$Builder";
const NEW_BUILDER: &str = "jakarta/ws/rs/core/NewCookie$Builder";
const SITE: &str = "jakarta/ws/rs/core/NewCookie$SameSite";
const SITES: &[&str] = &["NONE", "LAX", "STRICT"];
const E: BlockType = BlockType::Empty;
type Code = Vec<W<'static>>;
pub(super) fn handles(owner: &str) -> bool {
    matches!(
        owner,
        COOKIE | NEW | BASE | EXT | BUILDER | NEW_BUILDER | SITE
    )
}
pub(super) fn parent(owner: &str) -> Option<Builtin> {
    Some(match owner {
        NEW => builtin(COOKIE),
        EXT | BUILDER => builtin(BASE),
        NEW_BUILDER => builtin(EXT),
        SITE => Builtin::Enum,
        _ => return None,
    })
}
pub(super) fn fields(owner: &str) -> Option<&'static [ValType]> {
    Some(match owner {
        BASE | COOKIE => &[PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32],
        EXT | NEW => &[
            PAYLOAD,
            ValType::I32,
            PAYLOAD,
            ValType::I32,
            ValType::I32,
            PAYLOAD,
        ],
        _ => return None,
    })
}
pub(super) fn constants(owner: &str) -> Option<&'static [&'static str]> {
    (owner == SITE).then_some(SITES)
}
fn set(id: u32, slot: u32) -> W<'static> {
    StructSet {
        struct_type_index: id,
        field_index: slot,
    }
}
fn put(id: u32, slot: u32, val: W<'static>, c: &mut Code) {
    c.extend([LocalGet(0), cast(id), val, set(id, slot)]);
}
fn check_name<R: Read + Seek>(id: u32, obj: u32, l: &mut Linker<R>, c: &mut Code) {
    field(id, 0, obj, c);
    c.extend([RefIsNull, If(E)]);
    throw(Builtin::IllegalArgumentException, l, c);
    c.push(End);
}
fn init<R: Read + Seek>(
    owner: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let extended = matches!(owner, EXT | NEW | NEW_BUILDER);
    let building = matches!(owner, EXT | BASE | NEW_BUILDER | BUILDER);
    if desc.contains("Abstract") {
        nonnull(1, l, c);
        let src = l
            .classes
            .load_builtin(builtin(if extended { EXT } else { BASE }));
        check_name(src, 1, l, c);
        for slot in 0..if extended { 11 } else { 5 } {
            c.extend([LocalGet(0), cast(id)]);
            field(src, slot, 1, c);
            c.push(set(id, slot));
        }
        return Ok(());
    }
    put(id, 4, I32Const(1), c);
    if extended {
        put(id, 6, I32Const(-1), c);
    }
    let copy = desc.starts_with("(Ljakarta/ws/rs/core/Cookie;");
    let mut args = &desc[1..];
    let mut local = 1;
    if copy {
        if !building {
            nonnull_with(1, Builtin::IllegalArgumentException, l, c);
        }
        c.extend([LocalGet(1), RefIsNull, I32Eqz, If(E)]);
        for (slot, name) in ["getName", "getValue", "getPath", "getDomain", "getVersion"]
            .iter()
            .enumerate()
        {
            c.extend([
                LocalGet(0),
                cast(id),
                LocalGet(1),
                Call(virtual_call(
                    builtin(COOKIE),
                    name,
                    if slot == 4 {
                        "()I"
                    } else {
                        "()Ljava/lang/String;"
                    },
                    l,
                )?),
                set(id, slot as u32),
            ]);
        }
        c.push(End);
        args = args.split_once(';').unwrap().1;
        local += 1;
    } else {
        if !building {
            nonnull_with(1, Builtin::IllegalArgumentException, l, c);
        }
        for slot in 0..4 {
            let Some(rest) = args.strip_prefix("Ljava/lang/String;") else {
                break;
            };
            put(id, slot, LocalGet(local), c);
            args = rest;
            local += 1;
        }
    }
    for (slot, ty) in [
        (4, "I"),
        (5, "Ljava/lang/String;"),
        (6, "I"),
        (7, "Ljava/util/Date;"),
        (8, "Z"),
        (9, "Z"),
        (10, "Ljakarta/ws/rs/core/NewCookie$SameSite;"),
    ] {
        if let Some(rest) = args.strip_prefix(ty) {
            put(id, slot, LocalGet(local), c);
            args = rest;
            local += 1;
        }
    }
    anyhow::ensure!(args == ")V", "unknown {owner} constructor {desc}");
    Ok(())
}
fn compare<R: Read + Seek>(
    equal: bool,
    extended: bool,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let objects = builtin("java/util/Objects");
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
    let slots = [0, 1, 4, 2, 3, 5, 6, 7, 8, 9, 10];
    for &slot in &slots[..if extended { 11 } else { 5 }] {
        let int = matches!(slot, 4 | 6 | 8 | 9);
        if !equal {
            c.extend([I32Const(31), I32Mul]);
        }
        field(id, slot, 0, c);
        if equal {
            field(id, slot, 1, c);
            c.push(if int {
                I32Eq
            } else {
                Call(static_call(
                    id,
                    objects,
                    "equals",
                    "(Ljava/lang/Object;Ljava/lang/Object;)Z",
                    l,
                )?)
            });
            c.extend([I32Eqz, If(E), I32Const(0), Return, End]);
        } else {
            if !int {
                c.push(Call(static_call(
                    id,
                    objects,
                    "hashCode",
                    "(Ljava/lang/Object;)I",
                    l,
                )?));
            } else if slot >= 8 {
                c.extend([I32Const(-6), I32Mul, I32Const(1237), I32Add]);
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
    extended: bool,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let slot = super::delegate::is_default(id, l, c)?;
    let (method, sig) = if parse {
        ("fromString", "(Ljava/lang/String;)Ljava/lang/Object;")
    } else {
        ("toString", "(Ljava/lang/Object;)Ljava/lang/String;")
    };
    c.extend([
        I32Eqz,
        If(E),
        GlobalGet(slot),
        Call(l.class_mirror(id).1),
        Call(virtual_call(
            builtin("jakarta/ws/rs/ext/RuntimeDelegate"),
            "createHeaderDelegate",
            "(Ljava/lang/Class;)Ljakarta/ws/rs/ext/RuntimeDelegate$HeaderDelegate;",
            l,
        )?),
        LocalGet(0),
        Call(virtual_call(
            builtin("jakarta/ws/rs/ext/RuntimeDelegate$HeaderDelegate"),
            method,
            sig,
            l,
        )?),
        Return,
        End,
    ]);
    c.push(I32Const(i32::from(extended)));
    if parse {
        nonnull_with(0, Builtin::IllegalArgumentException, l, c);
        let ty = l.builtin_instance(builtin(if extended { NEW } else { COOKIE }));
        c.extend([
            LocalGet(0),
            cast(l.runtime_string()),
            StructNewDefault(ty),
            StructNewDefault(l.builtin_instance(Builtin::Date)),
        ]);
        let site = builtin(SITE);
        let sid = l.classes.load_builtin(site);
        c.push(Call(l.initialize(sid)));
        for &name in SITES {
            c.extend([GlobalGet(l.object_constant(site, name).index), cast(sid)]);
        }
        c.push(Call(l.import(Import::RestCookieParse)));
    } else {
        c.extend([
            LocalGet(0),
            cast(id),
            Call(word("", l)),
            cast(l.runtime_string()),
            Call(l.import(Import::RestCookieText)),
        ]);
    }
    c.push(LocalSet(1));
    nonnull_with(1, Builtin::IllegalArgumentException, l, c);
    c.push(LocalGet(1));
    Ok(vec![PAYLOAD])
}
pub(super) fn emit<R: Read + Seek>(
    owner: &str,
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let extended = matches!(owner, NEW | EXT | NEW_BUILDER);
    match name {
        "values" => enums::values(builtin(SITE), l, c)?,
        "valueOf" if owner == SITE => enums::value_of(builtin(SITE), l, c),
        "<init>" => init(owner, desc, id, l, c)?,
        "valueOf" | "toString" => return header(name == "valueOf", extended, id, l, c),
        "equals" | "hashCode" => compare(name == "equals", extended, id, l, c)?,
        "build" if extended && desc == "()Ljakarta/ws/rs/core/Cookie;" => c.extend([
            LocalGet(0),
            Call(virtual_call(
                builtin(EXT),
                "build",
                "()Ljakarta/ws/rs/core/NewCookie;",
                l,
            )?),
        ]),
        "build" | "toCookie" => {
            let new = extended && name == "build";
            check_name(id, 0, l, c);
            for slot in 0..if new { 11 } else { 5 } {
                field(id, slot, 0, c);
            }
            c.push(StructNew(l.builtin_instance(builtin(if new {
                NEW
            } else {
                COOKIE
            }))));
        }
        _ => {
            let slot = match name {
                "getName" => 0,
                "getValue" | "value" => 1,
                "getPath" | "path" => 2,
                "getDomain" | "domain" => 3,
                "getVersion" | "version" => 4,
                "getComment" | "comment" => 5,
                "getMaxAge" | "maxAge" => 6,
                "getExpiry" | "expiry" => 7,
                "isSecure" | "secure" => 8,
                "isHttpOnly" | "httpOnly" => 9,
                "getSameSite" | "sameSite" => 10,
                _ => anyhow::bail!("unknown cookie method {owner}.{name}{desc}"),
            };
            if desc.starts_with("()") {
                field(id, slot, 0, c);
            } else {
                put(id, slot, LocalGet(1), c);
                c.push(LocalGet(0));
            }
        }
    }
    Ok(vec![])
}
