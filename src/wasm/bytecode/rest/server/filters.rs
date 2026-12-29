//! Pre- and post-matching request filters operate on a per-request context. No
//! context or header copy is made when the selected route has no filters.
use super::*;
use crate::wasm::bytecode::documents::nonnull_with;
pub(in crate::wasm::bytecode::rest) const FILTER: &str =
    "jakarta/ws/rs/container/ContainerRequestFilter";
pub(in crate::wasm::bytecode::rest) const CONTEXT: &str =
    "jakarta/ws/rs/container/ContainerRequestContext$Unjw";
pub(in crate::wasm::bytecode::rest) const SECURITY: &str =
    "jakarta/ws/rs/core/SecurityContext$Unjw";
pub(super) const API: &str = "jakarta/ws/rs/container/ContainerRequestContext";
pub(in crate::wasm::bytecode::rest) const FIELDS: &[ValType] = &[
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    bindings::EXT,
    ValType::I32, // Original entity
    ValType::I32, // Response phase
    PAYLOAD,      // SecurityContext
    ValType::I32, // Pre-matching phase
    PAYLOAD,      // Live UriInfo
    PAYLOAD,      // Matched ResourceInfo for shared providers
];
const RESPONSE: &str = "jakarta/ws/rs/core/Response";
const STREAM: u32 = 4;
pub(super) const EXCHANGE: u32 = 5;
const PRESENT: u32 = 6;
pub(super) const RESPONDING: u32 = 7;
const IDENTITY: u32 = 8;
const BEFORE_MATCH: u32 = 9;
pub(super) const URI_INFO: u32 = 10;
pub(super) const RESOURCE_INFO: u32 = 11;
pub(super) const EARLY_LIST: u32 = 55;
pub(super) const EARLY: u32 = 14;
pub(super) fn pre_match<R: Read + Seek>(name: &str, l: &mut Linker<R>) -> Result<bool> {
    let Some(file) = l.classes.bean_file(name) else {
        return Ok(false);
    };
    Ok(!file
        .runtime_annotations(|a| a == "Ljakarta/ws/rs/container/PreMatching;")?
        .is_empty())
}
pub(super) fn may_pre_match<R: Read + Seek>(l: &mut Linker<R>) -> Result<bool> {
    if l.classes.may_supply_spi(FILTER) {
        for (_, name, _) in contracts::candidates(FILTER, l).iter() {
            if pre_match(name, l)? {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

pub(in crate::wasm::bytecode::rest) fn security(
    name: &str,
    id: u32,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    match name {
        "getUserPrincipal" | "getAuthenticationScheme" => c.push(NULL),
        "isUserInRole" => c.push(I32Const(0)),
        "isSecure" => field(id, 0, 0, c),
        _ => anyhow::bail!("unknown REST SecurityContext operation {name}"),
    }
    Ok(vec![])
}
pub(super) const REQUEST: u32 = 31;
const LIST: &str = "java/util/ArrayList";

// The outer dispatch block reaches this point after normal replies, aborts,
// exceptions and SSE handoff. Release request-owned data even when a filter
// retains a reference to its context or to the separate UriInfo view.
pub(super) fn finish<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) {
    let request = l.builtin_instance(builtin(CONTEXT));
    let info = l.builtin_instance(builtin(uri_info::CONTEXT));
    c.extend([LocalGet(REQUEST), RefIsNull, I32Eqz, If(E)]);
    field(request, URI_INFO, REQUEST, c);
    c.push(LocalSet(19));
    for (slot, ty, fields) in [(19, info, uri_info::FIELDS), (REQUEST, request, FIELDS)] {
        for (index, kind) in fields.iter().enumerate() {
            let empty = if *kind == PAYLOAD {
                NULL
            } else if *kind == bindings::EXT {
                RefNull(wasm_encoder::RefType::EXTERNREF.heap_type)
            } else {
                continue;
            };
            c.extend([
                LocalGet(slot),
                cast(ty),
                empty,
                StructSet {
                    struct_type_index: ty,
                    field_index: index as u32,
                },
            ]);
        }
    }
    c.push(End);
}

// A live view always has an array, including an empty entity or parameter list.
pub(super) fn read_view<R: Read + Seek>(local: u32, l: &mut Linker<R>, c: &mut Code) {
    c.extend([Call(l.import(Import::RestArgument)), LocalSet(local), Drop]);
    nonnull_with(local, Builtin::IllegalStateException, l, c);
}

pub(super) fn require_active<R: Read + Seek>(
    id: u32,
    exchange: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) {
    field(id, exchange, 0, c);
    c.extend([RefIsNull, If(E)]);
    throw(Builtin::IllegalStateException, l, c);
    c.push(End);
}

pub(in crate::wasm::bytecode::rest) fn emit<R: Read + Seek>(
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    require_active(id, EXCHANGE, l, c);
    match name {
        "getProperty" | "hasProperty" | "setProperty" | "removeProperty" | "getPropertyNames" => {
            return client::provider::filters::property(id, 0, name, l, c);
        }
        "getCookies" | "getAcceptableLanguages" | "getAcceptableMediaTypes" => {
            return response::request_headers::values(id, name, l, c);
        }
        "getMethod" => field(id, 2, 0, c),
        "containsHeaderString" => return client::provider::filters::contains(id, 1, l, c),
        "getRequest" => c.extend([
            LocalGet(0),
            StructNew(l.builtin_instance(builtin(request::CONTEXT))),
        ]),
        "getUriInfo" => field(id, URI_INFO, 0, c),
        "setMethod" | "setRequestUri" => {
            field(id, BEFORE_MATCH, 0, c);
            c.push(I32Eqz);
            field(id, RESPONDING, 0, c);
            c.extend([I32Or, If(E)]);
            throw(Builtin::IllegalStateException, l, c);
            c.push(End);
            nonnull_with(1, Builtin::IllegalArgumentException, l, c);
            if name == "setMethod" {
                c.extend([
                    LocalGet(0),
                    cast(id),
                    LocalGet(1),
                    StructSet {
                        struct_type_index: id,
                        field_index: 2,
                    },
                ]);
            } else {
                uri_info::update(id, desc, l, c)?;
                return Ok(vec![PAYLOAD; 2]);
            }
        }
        "getHeaders" | "getHeaderString" | "getMediaType" | "getLanguage" | "getLength"
        | "getDate" => {
            field(id, 1, 0, c);
            if name == "getHeaderString" {
                c.push(LocalGet(1));
            }
            c.push(v(RESPONSE, name, desc, l)?);
        }
        "getSecurityContext" => field(id, IDENTITY, 0, c),
        "abortWith" | "setEntityStream" | "setSecurityContext" => {
            field(id, RESPONDING, 0, c);
            c.push(If(E));
            throw(Builtin::IllegalStateException, l, c);
            c.push(End);
            nonnull_with(1, Builtin::IllegalArgumentException, l, c);
            c.extend([
                LocalGet(0),
                cast(id),
                LocalGet(1),
                StructSet {
                    struct_type_index: id,
                    field_index: match name {
                        "abortWith" => 3,
                        "setSecurityContext" => IDENTITY,
                        _ => STREAM,
                    },
                },
            ]);
            if name == "setEntityStream" {
                c.extend([
                    LocalGet(0),
                    cast(id),
                    I32Const(1),
                    StructSet {
                        struct_type_index: id,
                        field_index: PRESENT,
                    },
                ]);
            }
        }
        "hasEntity" => field(id, PRESENT, 0, c),
        "getEntityStream" => {
            let chars = l.classes.load("[C")?;
            let bytes = l.classes.load("[B")?;
            let (stream, init) =
                constructor(id, builtin("java/io/ByteArrayInputStream"), "([B)V", l)?;
            field(id, STREAM, 0, c);
            c.extend([RefIsNull, If(E)]);
            field(id, EXCHANGE, 0, c);
            c.extend([
                RefAsNonNull,
                I32Const(-1),
                I32Const(0),
                ArrayNewDefault(chars),
                I32Const(0),
                ArrayNewDefault(bytes),
            ]);
            read_view(1, l, c);
            c.extend([
                StructNewDefault(stream),
                LocalTee(2),
                LocalGet(1),
                Call(init),
                LocalGet(0),
                cast(id),
                LocalGet(2),
                StructSet {
                    struct_type_index: id,
                    field_index: STREAM,
                },
                End,
            ]);
            field(id, STREAM, 0, c);
            return Ok(vec![PAYLOAD; 2]);
        }
        _ => throw(Builtin::UnsupportedOperationException, l, c),
    }
    Ok(vec![])
}

pub(super) fn before<R: Read + Seek>(
    id: u32,
    early: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    chains::prepare(id, if early { EARLY } else { 12 }, l, c)?;
    let chars = l.classes.load("[C")?;
    let bytes = l.classes.load("[B")?;
    let context = l.builtin_instance(builtin(CONTEXT));
    c.extend([LocalGet(ACTIVE_CHAIN), RefIsNull, I32Eqz, If(E)]);
    c.extend([LocalGet(REQUEST), RefIsNull, If(E)]);
    request(id, l, c)?;
    c.push(End);
    if early {
        c.extend([
            LocalGet(REQUEST),
            cast(context),
            I32Const(1),
            StructSet {
                struct_type_index: context,
                field_index: BEFORE_MATCH,
            },
        ]);
    }
    c.extend([
        Block(E),
        Loop(E),
        LocalGet(ACTIVE_CHAIN),
        v("java/util/Iterator", "hasNext", "()Z", l)?,
        I32Eqz,
        BrIf(1),
        LocalGet(ACTIVE_CHAIN),
        v("java/util/Iterator", "next", OBJ, l)?,
        LocalGet(REQUEST),
        v(
            FILTER,
            "filter",
            "(Ljakarta/ws/rs/container/ContainerRequestContext;)V",
            l,
        )?,
    ]);
    field(context, 3, REQUEST, c);
    c.extend([LocalTee(5), RefIsNull, BrIf(0), End, End]);
    if early {
        c.extend([
            LocalGet(REQUEST),
            cast(context),
            I32Const(0),
            StructSet {
                struct_type_index: context,
                field_index: BEFORE_MATCH,
            },
        ]);
    }
    field(context, 0, REQUEST, c);
    // Same exit as a successful resource invocation, before any binding,
    // resource construction or exception mapping.
    c.extend([
        LocalSet(PROPERTIES),
        LocalGet(5),
        RefIsNull,
        I32Eqz,
        BrIf(3),
    ]);
    rebind(id, context, early, chars, bytes, l, c)?;
    if early {
        c.extend([
            LocalGet(REQUEST),
            cast(context),
            NULL,
            StructSet {
                struct_type_index: context,
                field_index: STREAM,
            },
            LocalGet(6),
            RefAsNonNull,
        ]);
        field(id, 4, 0, c);
        c.extend([
            I32Const(0),
            ArrayNewDefault(chars),
            Call(l.import(Import::RestMatch)),
            LocalSet(2),
        ]);
    }
    c.push(End);
    Ok(())
}

fn rebind<R: Read + Seek>(
    id: u32,
    context: u32,
    early: bool,
    chars: u32,
    bytes: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let (list, init) = constructor(id, builtin(LIST), "()V", l)?;
    let entry = "java/util/Map$Entry";
    c.extend([StructNewDefault(list), LocalTee(18), Call(init)]);
    if early {
        uri_info::route_values(context, l, c)?;
    }
    field(context, 1, REQUEST, c);
    c.extend([
        v(
            RESPONSE,
            "getHeaders",
            "()Ljakarta/ws/rs/core/MultivaluedMap;",
            l,
        )?,
        v("java/util/Map", "entrySet", "()Ljava/util/Set;", l)?,
    ]);
    bindings::iterate(19, l, c)?;
    c.extend([
        LocalTee(20),
        v(entry, "getKey", OBJ, l)?,
        LocalSet(21),
        LocalGet(20),
        v(entry, "getValue", OBJ, l)?,
    ]);
    bindings::iterate(24, l, c)?;
    c.push(LocalSet(20));
    for slot in [21, 20] {
        c.extend([
            LocalGet(18),
            LocalGet(slot),
            v(LIST, "add", "(Ljava/lang/Object;)Z", l)?,
            Drop,
        ]);
    }
    c.extend([Br(0), End, End, Br(0), End, End, NULL, LocalSet(24)]);
    field(context, STREAM, REQUEST, c);
    c.extend([LocalTee(20), RefIsNull, I32Eqz, If(E)]);
    read_replacement(id, bytes, l, c)?;
    c.extend([End, LocalGet(6), RefAsNonNull]);
    field(id, 4, 0, c);
    if early {
        c.extend([I32Const(0), ArrayNewDefault(chars)]);
    } else {
        field(l.runtime_string(), 0, 2, c);
    }
    let objects = l.classes.load("[Ljava/lang/Object;")?;
    c.extend([
        cast(chars),
        LocalGet(18),
        v(LIST, "toArray", "()[Ljava/lang/Object;", l)?,
        cast(objects),
        LocalGet(24),
        RefCastNullable(wasm_encoder::HeapType::Concrete(bytes)),
    ]);
    field(id, 5, 0, c);
    c.extend([
        Call(l.import(Import::RestRebind)),
        LocalTee(9),
        If(E),
        LocalGet(6),
        RefAsNonNull,
        LocalGet(9),
        I32Const(0),
        ArrayNewDefault(bytes),
        Call(l.import(Import::RestReply)),
        I32Const(0),
        Return,
        End,
    ]);
    Ok(())
}

// The filter can supply an arbitrary stream. Bound the read itself to the
// listener limit plus one byte, including on Java 8 without readNBytes.
fn read_replacement<R: Read + Seek>(
    id: u32,
    bytes: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    const OUTPUT: &str = "java/io/ByteArrayOutputStream";
    const CHUNK: i32 = 8192;
    let (out, init) = constructor(id, builtin(OUTPUT), "()V", l)?;
    field(id, 5, 0, c);
    c.extend([
        LocalSet(15),
        I32Const(CHUNK),
        ArrayNewDefault(bytes),
        LocalSet(19),
        StructNewDefault(out),
        LocalTee(21),
        Call(init),
        Block(E),
    ]);
    ex::open_catch(c);
    c.extend([
        Block(E),
        Loop(E),
        LocalGet(20),
        LocalGet(19),
        I32Const(0),
        LocalGet(15),
        I32Const(CHUNK),
        I32LtU,
        If(BlockType::Result(ValType::I32)),
        LocalGet(15),
        I32Const(1),
        I32Add,
        Else,
        I32Const(CHUNK),
        End,
        Call(virtual_call(Builtin::InputStream, "read", "([BII)I", l)?),
        LocalTee(9),
        I32Const(-1),
        I32Eq,
        BrIf(1),
        LocalGet(9),
        I32Eqz,
        If(E),
    ]);
    throw(Builtin::IOException, l, c);
    c.extend([
        End,
        LocalGet(9),
        LocalGet(15),
        I32GtU,
        BrIf(1),
        LocalGet(15),
        LocalGet(9),
        I32Sub,
        LocalSet(15),
        LocalGet(21),
        LocalGet(19),
        I32Const(0),
        LocalGet(9),
        v(OUTPUT, "write", "([BII)V", l)?,
        Br(0),
        End,
        End,
        Br(2),
    ]);
    part::finish_read(20, 19, 22, l, c)?;
    c.extend([LocalGet(9), I32Const(-1), I32Ne, If(E)]);
    reply(413, bytes, l, c);
    c.extend([
        End,
        LocalGet(21),
        v(OUTPUT, "toByteArray", "()[B", l)?,
        LocalSet(24),
    ]);
    Ok(())
}

pub(super) fn request<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let chars = l.classes.load("[C")?;
    let bytes = l.classes.load("[B")?;
    let context = l.builtin_instance(builtin(CONTEXT));
    let headers = l.builtin_instance(builtin(response::RESPONSE));

    readers::request_headers(id, l, c)?;
    // Delegate header access to the same case-insensitive implementation
    // used by the response and client contexts.
    c.extend([
        StructNewDefault(headers),
        LocalTee(21),
        LocalGet(22),
        StructSet {
            struct_type_index: headers,
            field_index: response::HEADERS,
        },
        LocalGet(6),
        RefAsNonNull,
        I32Const(-4),
        I32Const(0),
        ArrayNewDefault(chars),
        I32Const(0),
        ArrayNewDefault(bytes),
        Call(l.import(Import::RestArgument)),
        LocalSet(24),
        LocalSet(15),
        LocalGet(PROPERTIES),
        LocalGet(21),
        LocalGet(24),
        cast(chars),
        StructNew(l.runtime_string()),
        NULL,
        NULL,
        LocalGet(6),
        LocalGet(15),
        I32Const(0),
        LocalGet(1),
    ]);
    let ssl = l.classes.load_builtin(builtin("javax/net/ssl/SSLSocket"));
    l.type_test(ssl, c);
    c.extend([
        StructNew(l.builtin_instance(builtin(SECURITY))),
        I32Const(0),
    ]);
    uri_info::create(id, l, c)?;
    c.extend([NULL, StructNew(context), LocalSet(REQUEST)]);
    Ok(())
}
