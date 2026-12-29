//! Per-invocation filter contexts. Header mutations belong to a single
//! request even when the caller invokes the same Invocation more than once.
use super::*;
pub(super) const IN: &str = "jakarta/ws/rs/client/ClientRequestContext$Unjw";
pub(super) const OUT: &str = "jakarta/ws/rs/client/ClientResponseContext$Unjw";
pub(super) const REQ_API: &str = "jakarta/ws/rs/client/ClientRequestContext";
pub(super) const RES_API: &str = "jakarta/ws/rs/client/ClientResponseContext";
pub(super) const FROM: &str =
    "(Ljakarta/ws/rs/core/Response;)Ljakarta/ws/rs/core/Response$ResponseBuilder;";
pub(super) const BUILD: &str = "()Ljakarta/ws/rs/core/Response;";

const ITER: &str = "java/util/Iterator";
const OBJ: &str = "()Ljava/lang/Object;";
pub(super) const REQ: u32 = 10;
// Reuse property-copy scratch locals once the request context exists.
pub(super) const SINK: u32 = 20;
pub(super) const STREAM: u32 = 21;
const BUFFER_FIELD: u32 = 7;
const STREAM_FIELD: u32 = 8;
const RES: u32 = 11;
pub(super) const CFG: u32 = 12;
const CHAIN: u32 = 13;
const IT: u32 = 14;
pub(super) const ADDRESS: u32 = 15;
pub(super) const HEADERS: u32 = 16;
pub(super) const METHOD: u32 = 17;
pub(super) const BODY: u32 = 18;
pub(super) const RESULT: u32 = 19;

fn start<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.extend([
        LocalGet(CHAIN),
        v("java/util/List", "iterator", "()Ljava/util/Iterator;", l)?,
        LocalSet(IT),
        Block(EMPTY),
        Loop(EMPTY),
        LocalGet(IT),
        v(ITER, "hasNext", "()Z", l)?,
        I32Eqz,
        BrIf(1),
        LocalGet(IT),
        v(ITER, "next", OBJ, l)?,
        LocalGet(REQ),
    ]);
    Ok(())
}
pub(super) fn before<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let web = l.classes.load_builtin(builtin(WEB));
    let conf = l.classes.load_builtin(builtin(SETTINGS));
    let input = l.builtin_instance(builtin(IN));
    field(id, 0, 0, c);
    c.push(LocalSet(REQ));
    field(web, 0, REQ, c);
    c.extend([
        LocalSet(CFG),
        LocalGet(REQ),
        v(TARGET, "getUri", "()Ljava/net/URI;", l)?,
        LocalSet(ADDRESS),
    ]);
    for (slot, local) in [(1, HEADERS), (2, METHOD), (3, BODY)] {
        field(id, slot, 0, c);
        c.push(LocalSet(local));
    }
    // Skip context and header copies entirely if neither chain is registered.
    field(conf, registry::REQUESTS, CFG, c);
    c.extend([
        LocalTee(CHAIN),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
        LocalGet(REQ),
        LocalGet(HEADERS),
        Call(static_call(id, builtin(RESPONSE), "fromResponse", FROM, l)?),
        v(RB, "build", BUILD, l)?,
        LocalGet(METHOD),
        LocalGet(BODY),
        LocalGet(ADDRESS),
        NULL,
    ]);
    field(id, 4, 0, c);
    property_copy(id, 20, l, c)?;
    c.extend([
        NULL,
        NULL,
        StructNew(input),
        LocalSet(REQ),
        NULL,
        LocalSet(SINK),
        NULL,
        LocalSet(STREAM),
    ]);
    start(l, c)?;
    c.push(v(
        registry::REQUEST_FILTER,
        "filter",
        "(Ljakarta/ws/rs/client/ClientRequestContext;)V",
        l,
    )?);
    field(input, 5, REQ, c);
    c.extend([LocalTee(RESULT), RefIsNull, BrIf(0), End, End]);
    for (slot, local) in [
        (1, HEADERS),
        (2, METHOD),
        (3, BODY),
        (4, ADDRESS),
        (BUFFER_FIELD, SINK),
        (STREAM_FIELD, STREAM),
    ] {
        field(input, slot, REQ, c);
        c.push(LocalSet(local));
    }
    c.push(End);
    Ok(())
}
pub(super) fn after<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let conf = l.classes.load_builtin(builtin(SETTINGS));
    let output = l.builtin_instance(builtin(OUT));
    field(conf, registry::RESPONSES, CFG, c);
    c.extend([
        LocalTee(CHAIN),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
        LocalGet(RESULT),
        StructNew(output),
        LocalSet(RES),
    ]);
    start(l, c)?;
    c.extend([LocalGet(RES),v(registry::RESPONSE_FILTER,"filter","(Ljakarta/ws/rs/client/ClientRequestContext;Ljakarta/ws/rs/client/ClientResponseContext;)V",l)?,Br(0),End,End]);
    field(output, 0, RES, c);
    c.extend([LocalSet(RESULT), End, LocalGet(RESULT)]);
    Ok(())
}
pub(super) fn property_copy<R: Read + Seek>(
    id: u32,
    temp: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let (map, init) = constructor(
        id,
        builtin("java/util/LinkedHashMap"),
        "(Ljava/util/Map;)V",
        l,
    )?;
    c.extend([
        LocalTee(temp),
        RefIsNull,
        If(REF),
        NULL,
        Else,
        StructNewDefault(map),
    ]);
    c.extend([
        LocalTee(temp + 1),
        LocalGet(temp),
        Call(init),
        LocalGet(temp + 1),
        End,
    ]);
    Ok(())
}
pub(in crate::wasm::bytecode::rest) fn property<R: Read + Seek>(
    id: u32,
    slot: u32,
    name: &str,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let change = matches!(name, "property" | "setProperty");
    let tmp = if change {
        3
    } else if name == "getPropertyNames" {
        1
    } else {
        2
    };
    let (map, init) = constructor(id, builtin("java/util/LinkedHashMap"), "()V", l)?;
    field(id, slot, 0, c);
    c.extend([
        LocalTee(tmp),
        RefIsNull,
        If(EMPTY),
        StructNewDefault(map),
        LocalTee(tmp),
        Call(init),
    ]);
    put(id, slot, [LocalGet(tmp)], c);
    c.push(End);
    match name {
        "getPropertyNames" => c.extend([LocalGet(tmp), v(MAP, "keySet", "()Ljava/util/Set;", l)?]),
        "hasProperty" => c.extend([
            LocalGet(tmp),
            LocalGet(1),
            v(MAP, "containsKey", "(Ljava/lang/Object;)Z", l)?,
        ]),
        "getProperty" => c.extend([LocalGet(tmp), LocalGet(1), v(MAP, "get", GET, l)?]),
        _ => {
            if change {
                c.extend([
                    LocalGet(2),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(tmp),
                    LocalGet(1),
                    LocalGet(2),
                    v(
                        MAP,
                        "put",
                        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                        l,
                    )?,
                    Drop,
                    Else,
                ]);
            }
            c.extend([LocalGet(tmp), LocalGet(1), v(MAP, "remove", GET, l)?, Drop]);
            if change {
                c.push(End);
            }
            if name == "property" {
                c.push(LocalGet(0));
            }
        }
    }
    Ok(vec![PAYLOAD])
}
pub(in crate::wasm::bytecode::rest) fn emit<R: Read + Seek>(
    owner: &str,
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let req = owner == IN;
    let header = if req { 1 } else { 0 };
    match name {
        "containsHeaderString" => return contains(id, header, l, c),
        "getProperty" | "hasProperty" | "getPropertyNames" | "removeProperty" | "setProperty" => {
            return property(id, 6, name, l, c);
        }
        "getClient" | "getConfiguration" => {
            field(id, 0, 0, c);
            let web = l.classes.load_builtin(builtin(WEB));
            c.extend([
                cast(web),
                StructGet {
                    struct_type_index: web,
                    field_index: u32::from(name == "getClient"),
                },
            ]);
        }
        "getCookies" | "getAcceptableLanguages" | "getAcceptableMediaTypes" if req => {
            return response::request_headers::values(id, name, l, c);
        }
        "getUri" => field(id, 4, 0, c),
        "getMethod" => field(id, 2, 0, c),
        "setUri" | "setMethod" | "abortWith" => {
            nonnull_with(1, INVALID, l, c);
            put(
                id,
                match name {
                    "setUri" => 4,
                    "setMethod" => 2,
                    _ => 5,
                },
                [LocalGet(1)],
                c,
            );
        }
        "getEntity"
        | "getEntityClass"
        | "getEntityType"
        | "getEntityAnnotations"
        | "hasEntity"
        | "getMediaType"
            if req =>
        {
            field(id, 3, 0, c);
            c.extend([LocalTee(1), RefIsNull]);
            if name == "hasEntity" {
                c.push(I32Eqz);
            } else {
                c.extend([If(REF), NULL, Else, LocalGet(1)]);
                match name {
                    "getMediaType" => c.push(v(ENTITY, name, desc, l)?),
                    "getEntityAnnotations" => c.push(v(ENTITY, "getAnnotations", desc, l)?),
                    _ => {
                        let generic = "jakarta/ws/rs/core/GenericEntity";
                        let ty = l.classes.load_builtin(builtin(generic));
                        c.extend([v(ENTITY, "getEntity", OBJ, l)?, LocalTee(1)]);
                        l.type_test(ty, c);
                        let method = match name {
                            "getEntityType" => "getType",
                            "getEntityClass" => "getRawType",
                            _ => "getEntity",
                        };
                        c.extend([
                            If(REF),
                            LocalGet(1),
                            v(generic, method, desc, l)?,
                            Else,
                            LocalGet(1),
                        ]);
                        if name != "getEntity" {
                            c.push(v("java/lang/Object", "getClass", "()Ljava/lang/Class;", l)?);
                        }
                        c.push(End);
                    }
                }
                c.push(End);
            }
            return Ok(vec![PAYLOAD]);
        }
        "setEntity" => {
            c.extend([LocalGet(0), cast(id), LocalGet(1)]);
            let sig = if desc.contains("[L") {
                c.extend([LocalGet(3), LocalGet(2)]);
                "(Ljava/lang/Object;Ljakarta/ws/rs/core/MediaType;[Ljava/lang/annotation/Annotation;)Ljakarta/ws/rs/client/Entity;"
            } else {
                c.extend([
                    LocalGet(0),
                    v(
                        REQ_API,
                        "getMediaType",
                        "()Ljakarta/ws/rs/core/MediaType;",
                        l,
                    )?,
                ]);
                "(Ljava/lang/Object;Ljakarta/ws/rs/core/MediaType;)Ljakarta/ws/rs/client/Entity;"
            };
            c.extend([
                Call(static_call(id, builtin(ENTITY), "entity", sig, l)?),
                StructSet {
                    struct_type_index: id,
                    field_index: 3,
                },
            ]);
        }
        "getEntityStream" | "setEntityStream" if req => {
            let (ty, init) = constructor(id, builtin("java/io/ByteArrayOutputStream"), "()V", l)?;
            field(id, BUFFER_FIELD, 0, c);
            c.extend([
                RefIsNull,
                If(EMPTY),
                StructNewDefault(ty),
                LocalTee(2),
                Call(init),
            ]);
            put(id, BUFFER_FIELD, [LocalGet(2)], c);
            put(id, STREAM_FIELD, [LocalGet(2)], c);
            c.push(End);
            if name == "getEntityStream" {
                field(id, STREAM_FIELD, 0, c);
                return Ok(vec![PAYLOAD; 2]);
            }
            nonnull_with(1, INVALID, l, c);
            put(id, STREAM_FIELD, [LocalGet(1)], c);
            return Ok(vec![PAYLOAD]);
        }
        "setStatus" | "setStatusInfo" | "setEntityStream" if !req => {
            c.extend([LocalGet(0), cast(id)]);
            field(id, 0, 0, c);
            let (op, arg) = match name {
                "setStatus" => ("status", "I"),
                "setStatusInfo" => ("status", "Ljakarta/ws/rs/core/Response$StatusType;"),
                _ => ("entity", "Ljava/lang/Object;"),
            };
            c.extend([
                Call(static_call(id, builtin(RESPONSE), "fromResponse", FROM, l)?),
                LocalGet(1),
                v(RB, op, &format!("({arg})L{RB};"), l)?,
                v(RB, "build", BUILD, l)?,
                StructSet {
                    struct_type_index: id,
                    field_index: 0,
                },
            ]);
        }
        "getEntityStream" if !req => {
            field(id, 0, 0, c);
            c.extend([v(RESPONSE, "getEntity", OBJ, l)?, LocalTee(1)]);
            let input = l.classes.load_builtin(Builtin::InputStream);
            l.type_test(input, c);
            c.extend([If(REF), LocalGet(1), Else, NULL, End]);
            return Ok(vec![PAYLOAD]);
        }
        "getHeaders" | "getStringHeaders" | "getHeaderString" | "getDate" | "getLanguage"
        | "getMediaType" | "getStatus" | "getStatusInfo" | "getAllowedMethods" | "getLength"
        | "getEntityTag" | "getLastModified" | "getLocation" | "getLinks" | "hasLink"
        | "getLink" | "getLinkBuilder" | "hasEntity" | "getCookies" => {
            field(id, header, 0, c);
            if desc.starts_with("(Ljava/lang/String;") {
                c.push(LocalGet(1));
            }
            c.push(v(RESPONSE, name, desc, l)?);
        }
        _ => throw(Builtin::UnsupportedOperationException, l, c),
    }
    Ok(vec![])
}

pub(super) fn finish<R: Read + Seek>(dest: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.extend([
        LocalGet(STREAM),
        v("java/io/OutputStream", "close", "()V", l)?,
        LocalGet(SINK),
        v("java/io/ByteArrayOutputStream", "toByteArray", "()[B", l)?,
        LocalSet(dest),
    ]);
    Ok(())
}

// A header can have several physical values. Preserve their boundaries
// when the caller disables splitting or chooses a non-comma separator.
pub(in crate::wasm::bytecode::rest) fn contains<R: Read + Seek>(
    id: u32,
    slot: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    const STRING: &str = "java/lang/String";
    let array = l.classes.load("[Ljava/lang/String;")?;
    let trim = v(STRING, "trim", "()Ljava/lang/String;", l)?;
    let test = v(
        "java/util/function/Predicate",
        "test",
        "(Ljava/lang/Object;)Z",
        l,
    )?;
    field(id, slot, 0, c);
    c.extend([
        v(
            RESPONSE,
            "getHeaders",
            "()Ljakarta/ws/rs/core/MultivaluedMap;",
            l,
        )?,
        LocalGet(1),
        v(
            "java/util/Map",
            "get",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
            l,
        )?,
        LocalTee(4),
        RefIsNull,
        If(EMPTY),
        I32Const(0),
        Return,
        End,
        LocalGet(4),
        v(
            "java/lang/Iterable",
            "iterator",
            "()Ljava/util/Iterator;",
            l,
        )?,
        LocalSet(4),
        Block(EMPTY),
        Loop(EMPTY),
        LocalGet(4),
        v(ITER, "hasNext", "()Z", l)?,
        I32Eqz,
        BrIf(1),
        LocalGet(4),
        v(ITER, "next", OBJ, l)?,
        LocalTee(5),
        RefIsNull,
        BrIf(0),
        LocalGet(3),
        LocalGet(5),
        Call(l.object_to_string()?),
        LocalTee(5),
        trim.clone(),
        test.clone(),
        If(EMPTY),
        I32Const(1),
        Return,
        End,
        LocalGet(2),
        RefIsNull,
        BrIf(0),
        LocalGet(5),
        LocalGet(2),
        v(
            STRING,
            "split",
            "(Ljava/lang/String;)[Ljava/lang/String;",
            l,
        )?,
        LocalTee(6),
        cast(array),
        ArrayLen,
        I32Const(1),
        I32Eq,
        If(EMPTY),
        LocalGet(6),
        cast(array),
        I32Const(0),
        ArrayGet(array),
        LocalGet(5),
        Call(l.string_equals()),
        BrIf(1),
        End,
        I32Const(0),
        LocalSet(7),
        Block(EMPTY),
        Loop(EMPTY),
        LocalGet(7),
        LocalGet(6),
        cast(array),
        ArrayLen,
        I32GeU,
        BrIf(1),
        LocalGet(3),
        LocalGet(6),
        cast(array),
        LocalGet(7),
        ArrayGet(array),
        trim,
        test,
        If(EMPTY),
        I32Const(1),
        Return,
        End,
        LocalGet(7),
        I32Const(1),
        I32Add,
        LocalSet(7),
        Br(0),
        End,
        End,
        Br(0),
        End,
        End,
        I32Const(0),
    ]);
    Ok(vec![PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32])
}
