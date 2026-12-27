//! REST links use the URI builder for template expansion, and take a snapshot
//! of the mutable parameter map at build time.
use super::*;
use crate::wasm::bytecode::{
    collections::constructor,
    concat::word,
    documents::{cast, field, nonnull_with, throw, virtual_call},
    instant::static_call,
    link::NULL_REF,
};
use W::*;
const LINK: &str = "jakarta/ws/rs/core/Link";
const BUILDER: &str = "jakarta/ws/rs/core/Link$Builder";
const VALUE: &str = "jakarta/ws/rs/core/Link$UnjwLink";
const IMPL: &str = "jakarta/ws/rs/core/Link$UnjwBuilder";
const URI: &str = "java/net/URI";
const URI_BUILDER: &str = "jakarta/ws/rs/core/UriBuilder";
const MAP: &str = "java/util/Map";
const MAP_IMPL: &str = "java/util/LinkedHashMap";
const COLLECTIONS: &str = "java/util/Collections";
const URL: u32 = 0;
const PARAMS: u32 = 1;
const BASE: u32 = 2;
const E: BlockType = BlockType::Empty;
const P: BlockType = BlockType::Result(PAYLOAD);
const ERR: Builtin = Builtin::IllegalArgumentException;
const NULL: W<'static> = RefNull(NULL_REF);
const OBJ: &str = "()Ljava/lang/Object;";
const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const URI_CTOR: &str = "(Ljava/net/URI;)Ljakarta/ws/rs/core/UriBuilder;";
const TEXT_CTOR: &str = "(Ljava/lang/String;)Ljakarta/ws/rs/core/UriBuilder;";
const REPLACE: &str = "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;";
type Code = Vec<W<'static>>;

pub(super) fn handles(owner: &str) -> bool {
    matches!(owner, LINK | VALUE | IMPL)
}
pub(super) fn parent(owner: &str) -> Option<Builtin> {
    (owner == VALUE).then(|| builtin(LINK))
}
pub(super) fn fields(owner: &str) -> Option<&'static [ValType]> {
    match owner {
        VALUE => Some(&[PAYLOAD; 2]),
        IMPL => Some(&[PAYLOAD; 3]),
        _ => None,
    }
}
pub(super) fn register(api: &mut Vec<Interface>) {
    for (owner, base) in [(VALUE, LINK), (IMPL, BUILDER)] {
        let mut methods: Vec<_> = api
            .iter()
            .find(|k| k.owner == base)
            .expect("REST Link API")
            .methods
            .iter()
            .filter(|m| m.access & ABSTRACT != 0)
            .map(|m| Entry {
                access: m.access & !ABSTRACT,
                name: m.name,
                descriptor: m.descriptor,
                exceptions: m.exceptions.clone(),
                signature: m.signature,
            })
            .collect();
        if owner == VALUE {
            for (name, descriptor) in [("equals", "(Ljava/lang/Object;)Z"), ("hashCode", "()I")] {
                methods.push(Entry {
                    name,
                    descriptor,
                    access: 1,
                    exceptions: vec![],
                    signature: None,
                });
            }
        }
        api.push(Interface {
            owner,
            parents: if base == BUILDER {
                vec![BUILDER]
            } else {
                vec![]
            },
            access: 0x11,
            methods,
            signature: None,
        });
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
pub(super) fn new_builder<R: Read + Seek>(
    id: u32,
    temp: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let (map, init) = constructor(id, builtin(MAP_IMPL), "()V", l)?;
    c.extend([
        StructNewDefault(map),
        LocalTee(temp),
        Call(init),
        NULL,
        LocalGet(temp),
        NULL,
        StructNew(l.builtin_instance(builtin(IMPL))),
    ]);
    Ok(())
}

fn factory<R: Read + Seek>(
    id: u32,
    name: &str,
    desc: &str,
    l: &mut Linker<R>,
) -> Result<W<'static>> {
    Ok(Call(static_call(id, builtin(URI_BUILDER), name, desc, l)?))
}
fn set(id: u32, index: u32) -> W<'static> {
    StructSet {
        struct_type_index: id,
        field_index: index,
    }
}
pub(super) fn emit<R: Read + Seek>(
    owner: &str,
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    match owner {
        LINK if name == "<init>" => Ok(vec![]),
        LINK => open(name, desc, id, l, c),
        IMPL => builder(name, desc, id, l, c),
        VALUE => value(name, desc, id, l, c),
        _ => unreachable!(),
    }
}
fn open<R: Read + Seek>(
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    if matches!(name, "fromPath" | "fromResource" | "fromMethod") {
        c.push(LocalGet(0));
        if name == "fromMethod" {
            c.push(LocalGet(1));
        }
        c.extend([
            factory(id, name, &desc.replace("Link$Builder", "UriBuilder"), l)?,
            Call(static_call(
                id,
                builtin(LINK),
                "fromUriBuilder",
                "(Ljakarta/ws/rs/core/UriBuilder;)Ljakarta/ws/rs/core/Link$Builder;",
                l,
            )?),
        ]);
        return Ok(vec![]);
    }
    let slot = delegate::is_default(id, l, c)?;
    let (target, sig) = match name {
        "fromUri" => ("uri", desc),
        "fromUriBuilder" => ("uriBuilder", desc),
        "fromLink" => ("link", desc),
        "valueOf" => (
            "link",
            "(Ljava/lang/String;)Ljakarta/ws/rs/core/Link$Builder;",
        ),
        _ => anyhow::bail!("unknown Link factory {name}"),
    };
    c.extend([If(P)]);
    new_builder(id, 1, l, c)?;
    c.extend([
        Else,
        GlobalGet(slot),
        call(
            "jakarta/ws/rs/ext/RuntimeDelegate",
            "createLinkBuilder",
            "()Ljakarta/ws/rs/core/Link$Builder;",
            l,
        )?,
        End,
        LocalTee(1),
        LocalGet(0),
        call(BUILDER, target, sig, l)?,
        Drop,
        LocalGet(1),
    ]);
    if name == "valueOf" {
        c.extend([
            I32Const(0),
            ArrayNewDefault(l.classes.load("[Ljava/lang/Object;")?),
            call(
                BUILDER,
                "build",
                "([Ljava/lang/Object;)Ljakarta/ws/rs/core/Link;",
                l,
            )?,
        ]);
    }
    Ok(vec![PAYLOAD])
}
fn builder<R: Read + Seek>(
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let text = desc.starts_with("(Ljava/lang/String;");
    if name != "build" {
        nonnull_with(1, ERR, l, c);
    }
    match name {
        "uri" | "baseUri" | "uriBuilder" => {
            c.extend([LocalGet(0), cast(id), LocalGet(1)]);
            let slot = if name == "baseUri" {
                if text {
                    c.push(Call(static_call(
                        id,
                        builtin(URI),
                        "create",
                        "(Ljava/lang/String;)Ljava/net/URI;",
                        l,
                    )?));
                }
                BASE
            } else {
                if name == "uriBuilder" {
                    c.push(call(
                        URI_BUILDER,
                        "clone",
                        "()Ljakarta/ws/rs/core/UriBuilder;",
                        l,
                    )?);
                } else {
                    c.push(factory(
                        id,
                        "fromUri",
                        if text { TEXT_CTOR } else { URI_CTOR },
                        l,
                    )?);
                }
                URL
            };
            c.push(set(id, slot));
        }
        "link" if text => return parse(id, l, c),
        "link" => {
            c.extend([
                LocalGet(0),
                cast(id),
                LocalGet(1),
                call(LINK, "getUri", "()Ljava/net/URI;", l)?,
                factory(id, "fromUri", URI_CTOR, l)?,
                set(id, URL),
            ]);
            field(id, PARAMS, 0, c);
            c.push(call(MAP, "clear", "()V", l)?);
            field(id, PARAMS, 0, c);
            c.extend([
                LocalGet(1),
                call(LINK, "getParams", "()Ljava/util/Map;", l)?,
                call(MAP, "putAll", "(Ljava/util/Map;)V", l)?,
            ]);
        }
        "param" | "rel" | "title" | "type" => {
            if name == "param" {
                nonnull_with(2, ERR, l, c);
            }
            if name == "rel" {
                field(id, PARAMS, 0, c);
                c.extend([
                    Call(word("rel", l)),
                    call(MAP, "get", GET, l)?,
                    LocalTee(2),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(2),
                    Call(word(" ", l)),
                    LocalGet(1),
                    Call(l.concatenate_strings(3)),
                    LocalSet(1),
                    End,
                ]);
            }
            field(id, PARAMS, 0, c);
            if name == "param" {
                c.extend([LocalGet(1), LocalGet(2)]);
            } else {
                c.extend([Call(word(name, l)), LocalGet(1)]);
            }
            c.extend([call(MAP, "put", PUT, l)?, Drop]);
        }
        "build" | "buildRelativized" => {
            let relative = name == "buildRelativized";
            let args = if relative { 2 } else { 1 };
            let uri = args + 1;
            let copy = uri + 1;
            field(id, URL, 0, c);
            c.extend([
                LocalGet(args),
                call(
                    URI_BUILDER,
                    "build",
                    "([Ljava/lang/Object;)Ljava/net/URI;",
                    l,
                )?,
                LocalSet(uri),
            ]);
            field(id, BASE, 0, c);
            c.extend([RefIsNull, I32Eqz, If(E)]);
            field(id, BASE, 0, c);
            c.extend([
                LocalGet(uri),
                call(URI, "resolve", "(Ljava/net/URI;)Ljava/net/URI;", l)?,
                LocalSet(uri),
                End,
            ]);
            if relative {
                c.extend([
                    LocalGet(1),
                    LocalGet(uri),
                    call(URI, "relativize", "(Ljava/net/URI;)Ljava/net/URI;", l)?,
                ]);
            } else {
                c.push(LocalGet(uri));
            }
            let (map, init) = constructor(id, builtin(MAP_IMPL), "(Ljava/util/Map;)V", l)?;
            c.extend([StructNewDefault(map), LocalTee(copy)]);
            field(id, PARAMS, 0, c);
            c.extend([
                Call(init),
                LocalGet(copy),
                Call(static_call(
                    id,
                    builtin(COLLECTIONS),
                    "unmodifiableMap",
                    "(Ljava/util/Map;)Ljava/util/Map;",
                    l,
                )?),
                StructNew(l.builtin_instance(builtin(VALUE))),
            ]);
            return Ok(vec![PAYLOAD; 2]);
        }
        _ => anyhow::bail!("unknown Link.Builder method {name}"),
    }
    c.push(LocalGet(0));
    Ok(if name == "rel" { vec![PAYLOAD] } else { vec![] })
}
fn value<R: Read + Seek>(
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    match name {
        "getUri" => field(id, URL, 0, c),
        "getParams" => field(id, PARAMS, 0, c),
        "getUriBuilder" => {
            field(id, URL, 0, c);
            c.push(factory(id, "fromUri", URI_CTOR, l)?);
        }
        "getRel" | "getTitle" | "getType" | "getRels" => {
            field(id, PARAMS, 0, c);
            c.extend([
                Call(word(
                    match name {
                        "getTitle" => "title",
                        "getType" => "type",
                        _ => "rel",
                    },
                    l,
                )),
                call(MAP, "get", GET, l)?,
            ]);
            if name == "getRels" {
                c.extend([
                    LocalTee(1),
                    RefIsNull,
                    If(P),
                    Call(static_call(
                        id,
                        builtin(COLLECTIONS),
                        "emptyList",
                        "()Ljava/util/List;",
                        l,
                    )?),
                    Else,
                    LocalGet(1),
                    Call(word(r"\s+", l)),
                    call(
                        "java/lang/String",
                        "split",
                        "(Ljava/lang/String;)[Ljava/lang/String;",
                        l,
                    )?,
                    Call(static_call(
                        id,
                        builtin("java/util/Arrays"),
                        "asList",
                        "([Ljava/lang/Object;)Ljava/util/List;",
                        l,
                    )?),
                    Call(static_call(
                        id,
                        builtin(COLLECTIONS),
                        "unmodifiableList",
                        "(Ljava/util/List;)Ljava/util/List;",
                        l,
                    )?),
                    End,
                ]);
                return Ok(vec![PAYLOAD]);
            }
        }
        "equals" => {
            let ty = l.classes.load_builtin(builtin(LINK));
            c.push(LocalGet(1));
            l.type_test(ty, c);
            c.extend([I32Eqz, If(E), I32Const(0), Return, End]);
            for (i, get, sig) in [
                (URL, "getUri", "()Ljava/net/URI;"),
                (PARAMS, "getParams", "()Ljava/util/Map;"),
            ] {
                field(id, i, 0, c);
                c.extend([
                    LocalGet(1),
                    call(LINK, get, sig, l)?,
                    Call(virtual_call(Builtin::Object, "equals", desc, l)?),
                ]);
            }
            c.push(I32And);
        }
        "hashCode" => {
            field(id, URL, 0, c);
            field(id, PARAMS, 0, c);
            c.extend([
                ArrayNewFixed {
                    array_type_index: l.classes.load("[Ljava/lang/Object;")?,
                    array_size: 2,
                },
                Call(static_call(
                    id,
                    Builtin::Objects,
                    "hash",
                    "([Ljava/lang/Object;)I",
                    l,
                )?),
            ]);
        }
        "toString" => {
            c.push(Call(word("<", l)));
            field(id, URL, 0, c);
            c.extend([
                Call(l.object_to_string()?),
                Call(word(">", l)),
                Call(l.concatenate_strings(3)),
                LocalSet(1),
            ]);
            field(id, PARAMS, 0, c);
            c.extend([
                call(MAP, "entrySet", "()Ljava/util/Set;", l)?,
                call("java/util/Set", "iterator", "()Ljava/util/Iterator;", l)?,
                LocalSet(2),
                Block(E),
                Loop(E),
                LocalGet(2),
                call("java/util/Iterator", "hasNext", "()Z", l)?,
                I32Eqz,
                BrIf(1),
                LocalGet(1),
                Call(word("; ", l)),
                LocalGet(2),
                call("java/util/Iterator", "next", OBJ, l)?,
                LocalTee(3),
                call("java/util/Map$Entry", "getKey", OBJ, l)?,
                Call(word("=\"", l)),
                LocalGet(3),
                call("java/util/Map$Entry", "getValue", OBJ, l)?,
                Call(word(r#"(["\\])"#, l)),
                Call(word(r"\\$1", l)),
                call("java/lang/String", "replaceAll", REPLACE, l)?,
                Call(word("\"", l)),
                Call(l.concatenate_strings(6)),
                LocalSet(1),
                Br(0),
                End,
                End,
                LocalGet(1),
            ]);
            return Ok(vec![PAYLOAD; 3]);
        }
        _ => anyhow::bail!("unknown Link method {name}"),
    }
    Ok(vec![])
}

// Consume one complete field parameter at a time. Semicolons inside quoted
// strings belong to the value. Do not silently skip malformed trailing input.
fn parse<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    const MATCHER: &str = "java/util/regex/Matcher";
    const PATTERN: &str = "java/util/regex/Pattern";
    let compile = static_call(
        id,
        builtin(PATTERN),
        "compile",
        "(Ljava/lang/String;)Ljava/util/regex/Pattern;",
        l,
    )?;
    let matcher = virtual_call(
        builtin(PATTERN),
        "matcher",
        "(Ljava/lang/CharSequence;)Ljava/util/regex/Matcher;",
        l,
    )?;
    let group = virtual_call(builtin(MATCHER), "group", "(I)Ljava/lang/String;", l)?;
    let next = virtual_call(Builtin::String, "substring", "(I)Ljava/lang/String;", l)?;
    let accept = virtual_call(builtin(MATCHER), "lookingAt", "()Z", l)?;
    let end = virtual_call(builtin(MATCHER), "end", "()I", l)?;
    c.extend([
        Call(word(r"[ \t]*<([^<>\r\n]*)>[ \t]*", l)),
        Call(compile),
        LocalGet(1),
        Call(matcher),
        LocalTee(2),
        Call(accept),
        I32Eqz,
        If(E),
    ]);
    throw(ERR, l, c);
    c.extend([
        End,
        LocalGet(2),
        I32Const(1),
        Call(group),
        factory(id, "fromUri", TEXT_CTOR, l)?,
        LocalSet(3),
    ]);
    let (map, init) = constructor(id, builtin(MAP_IMPL), "()V", l)?;
    c.extend([StructNewDefault(map),LocalTee(4),Call(init),
        Call(word(r#";[ \t]*([!#$%&'*+.^_~|A-Za-z0-9-]+)[ \t]*=[ \t]*(?:"((?:[^"\\\r\n]|\\.)*)"|([^; \t\r\n"]+))[ \t]*"#,l)),Call(compile),LocalSet(5),
        Block(E),Loop(E),LocalGet(1),LocalGet(2),Call(end),Call(next),LocalTee(1),Call(virtual_call(Builtin::String,"isEmpty","()Z",l)?),BrIf(1),
        LocalGet(5),LocalGet(1),Call(matcher),LocalTee(2),Call(accept),I32Eqz,If(E)]);
    throw(ERR, l, c);
    c.extend([
        End,
        LocalGet(4),
        LocalGet(2),
        I32Const(1),
        Call(group),
        LocalGet(2),
        I32Const(2),
        Call(group),
        LocalTee(6),
        RefIsNull,
        If(P),
        LocalGet(2),
        I32Const(3),
        Call(group),
        Else,
        LocalGet(6),
        Call(word(r"\\(.)", l)),
        Call(word("$1", l)),
        call("java/lang/String", "replaceAll", REPLACE, l)?,
        End,
        call(MAP, "put", PUT, l)?,
        Drop,
        Br(0),
        End,
        End,
        LocalGet(0),
        cast(id),
        LocalGet(3),
        set(id, URL),
        LocalGet(0),
        cast(id),
        LocalGet(4),
        set(id, PARAMS),
        LocalGet(0),
    ]);
    Ok(vec![PAYLOAD; 5])
}
