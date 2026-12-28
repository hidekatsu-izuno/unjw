//! Jakarta REST response factories and in-memory outbound responses.
mod body;
use super::*;
use crate::wasm::bytecode::{
    collections::constructor,
    concat::word,
    documents::{cast, field, nonnull_with, throw, virtual_call},
    enums,
    instant::static_call,
    link::NULL_REF,
};
use W::*;
const TAG: &str = "jakarta/ws/rs/core/EntityTag";
const LINK: &str = "jakarta/ws/rs/core/Link";
const LINK_BUILDER: &str = "jakarta/ws/rs/core/Link$Builder";
const COOKIE: &str = "jakarta/ws/rs/core/NewCookie";
const RSP: &str = "jakarta/ws/rs/core/Response";
const B: &str = "jakarta/ws/rs/core/Response$ResponseBuilder";
const S: &str = "jakarta/ws/rs/core/Response$Status";
const F: &str = "jakarta/ws/rs/core/Response$Status$Family";
const ST: &str = "jakarta/ws/rs/core/Response$StatusType";
const INFO: &str = "jakarta/ws/rs/core/Response$UnjwStatus";
pub(super) const READERS: u32 = 6;
pub(super) const RESPONSE: &str = "jakarta/ws/rs/core/Response$UnjwResponse";
const BUILDER: &str = "jakarta/ws/rs/core/Response$UnjwBuilder";
const MM: &str = "jakarta/ws/rs/core/MultivaluedMap";
const MAP: &str = "jakarta/ws/rs/core/MultivaluedHashMap";
const V: &str = "jakarta/ws/rs/core/Variant";
const MEDIA: &str = "jakarta/ws/rs/core/MediaType";
const STRING: &str = "()Ljava/lang/String;";
const OBJ: &str = "()Ljava/lang/Object;";
const CODE: u32 = 0;
const REASON: u32 = 1;
const STATUS: u32 = 0;
const ENTITY: u32 = 1;
const HEADERS: u32 = 2;
const CLOSED: u32 = 3;
const E: BlockType = BlockType::Empty;
const P: BlockType = BlockType::Result(PAYLOAD);
const NULL: W<'static> = RefNull(NULL_REF);
type Code = Vec<W<'static>>;

macro_rules! statuses {
    ($( $name:ident $code:literal $reason:literal ),* $(,)?) => {
        const NAMES:&[&str]=&[$(stringify!($name)),*];
        const STATUS_TABLE:&[(i32,&str)]=&[$(($code,$reason)),*];
    };
}
statuses! {
    OK 200 "OK", CREATED 201 "Created", ACCEPTED 202 "Accepted", NO_CONTENT 204 "No Content",
    RESET_CONTENT 205 "Reset Content", PARTIAL_CONTENT 206 "Partial Content",
    MULTIPLE_CHOICES 300 "Multiple Choices", MOVED_PERMANENTLY 301 "Moved Permanently", FOUND 302 "Found",
    SEE_OTHER 303 "See Other", NOT_MODIFIED 304 "Not Modified", USE_PROXY 305 "Use Proxy",
    TEMPORARY_REDIRECT 307 "Temporary Redirect", PERMANENT_REDIRECT 308 "Permanent Redirect",
    BAD_REQUEST 400 "Bad Request", UNAUTHORIZED 401 "Unauthorized", PAYMENT_REQUIRED 402 "Payment Required",
    FORBIDDEN 403 "Forbidden", NOT_FOUND 404 "Not Found", METHOD_NOT_ALLOWED 405 "Method Not Allowed",
    NOT_ACCEPTABLE 406 "Not Acceptable", PROXY_AUTHENTICATION_REQUIRED 407 "Proxy Authentication Required",
    REQUEST_TIMEOUT 408 "Request Timeout", CONFLICT 409 "Conflict", GONE 410 "Gone", LENGTH_REQUIRED 411 "Length Required",
    PRECONDITION_FAILED 412 "Precondition Failed", REQUEST_ENTITY_TOO_LARGE 413 "Request Entity Too Large",
    REQUEST_URI_TOO_LONG 414 "Request-URI Too Long", UNSUPPORTED_MEDIA_TYPE 415 "Unsupported Media Type",
    REQUESTED_RANGE_NOT_SATISFIABLE 416 "Requested Range Not Satisfiable", EXPECTATION_FAILED 417 "Expectation Failed",
    PRECONDITION_REQUIRED 428 "Precondition Required", TOO_MANY_REQUESTS 429 "Too Many Requests",
    REQUEST_HEADER_FIELDS_TOO_LARGE 431 "Request Header Fields Too Large", UNAVAILABLE_FOR_LEGAL_REASONS 451 "Unavailable For Legal Reasons",
    INTERNAL_SERVER_ERROR 500 "Internal Server Error", NOT_IMPLEMENTED 501 "Not Implemented", BAD_GATEWAY 502 "Bad Gateway",
    SERVICE_UNAVAILABLE 503 "Service Unavailable", GATEWAY_TIMEOUT 504 "Gateway Timeout",
    HTTP_VERSION_NOT_SUPPORTED 505 "HTTP Version Not Supported", NETWORK_AUTHENTICATION_REQUIRED 511 "Network Authentication Required",
}
const FAMILIES: &[&str] = &[
    "INFORMATIONAL",
    "SUCCESSFUL",
    "REDIRECTION",
    "CLIENT_ERROR",
    "SERVER_ERROR",
    "OTHER",
];
pub(super) fn constants(owner: &str) -> Option<&'static [&'static str]> {
    match owner {
        S => Some(NAMES),
        F => Some(FAMILIES),
        _ => None,
    }
}
pub(super) fn handles(owner: &str) -> bool {
    matches!(
        owner,
        RSP | B | S | F | ST | RESPONSE | BUILDER | INFO | TAG
    )
}
pub(super) fn parent(owner: &str) -> Option<Builtin> {
    match owner {
        S | F => Some(Builtin::Enum),
        RESPONSE => Some(builtin(RSP)),
        BUILDER => Some(builtin(B)),
        _ => None,
    }
}
pub(super) fn fields(owner: &str) -> Option<&'static [ValType]> {
    match owner {
        RESPONSE => Some(&[
            PAYLOAD,
            PAYLOAD,
            PAYLOAD,
            ValType::I32,
            PAYLOAD,
            ValType::I32,
            PAYLOAD,
        ]),
        BUILDER => Some(&[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32]),
        INFO => Some(&[ValType::I32, PAYLOAD]),
        TAG => Some(&[PAYLOAD, ValType::I32]),
        _ => None,
    }
}
pub(super) fn register(api: &mut Vec<Interface>) {
    for (owner, base) in [(RESPONSE, RSP), (BUILDER, B), (INFO, ST)] {
        let class = api
            .iter()
            .find(|k| k.owner == base)
            .expect("REST response API");
        let methods = class
            .methods
            .iter()
            .filter(|m| m.access & ABSTRACT != 0 || (base == RSP && m.name == "isClosed"))
            .map(|m| Entry {
                access: m.access & !ABSTRACT,
                name: m.name,
                descriptor: m.descriptor,
                exceptions: m.exceptions.clone(),
                signature: m.signature,
            })
            .collect();
        api.push(Interface {
            owner,
            parents: if base == ST { vec![ST] } else { vec![] },
            access: 0x11,
            signature: None,
            methods,
        });
    }
}
fn virt<R: Read + Seek>(
    owner: &str,
    name: &str,
    desc: &str,
    l: &mut Linker<R>,
) -> Result<W<'static>> {
    Ok(Call(virtual_call(builtin(owner), name, desc, l)?))
}
fn constant<R: Read + Seek>(owner: &str, name: &str, l: &mut Linker<R>, c: &mut Code) {
    let kind = builtin(owner);
    let ty = l.classes.load_builtin(kind);
    c.extend([
        Call(l.initialize(ty)),
        GlobalGet(l.object_constant(kind, name).index),
    ]);
}
fn enum_from_code<R: Read + Seek>(id: u32, l: &mut Linker<R>) -> Result<W<'static>> {
    Ok(Call(static_call(
        id,
        builtin(S),
        "fromStatusCode",
        "(I)Ljakarta/ws/rs/core/Response$Status;",
        l,
    )?))
}
fn status<R: Read + Seek>(
    owner: &str,
    name: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    match name {
        "values" => enums::values(builtin(owner), l, c)?,
        "valueOf" => enums::value_of(builtin(owner), l, c),
        "fromStatusCode" => {
            for (&(code, _), &name) in STATUS_TABLE.iter().zip(NAMES) {
                c.extend([LocalGet(0), I32Const(code), I32Eq, If(E)]);
                constant(S, name, l, c);
                c.extend([Return, End]);
            }
            c.push(NULL);
        }
        "familyOf" => {
            for (i, &name) in FAMILIES[..5].iter().enumerate() {
                c.extend([
                    LocalGet(0),
                    I32Const(100),
                    I32DivU,
                    I32Const(i as i32 + 1),
                    I32Eq,
                    If(E),
                ]);
                constant(F, name, l, c);
                c.extend([Return, End]);
            }
            constant(F, "OTHER", l, c);
        }
        "toEnum" | "getFamily" => {
            c.extend([LocalGet(0), virt(ST, "getStatusCode", "()I", l)?]);
            c.push(if name == "toEnum" {
                enum_from_code(id, l)?
            } else {
                Call(static_call(
                    id,
                    builtin(F),
                    "familyOf",
                    "(I)Ljakarta/ws/rs/core/Response$Status$Family;",
                    l,
                )?)
            });
        }
        "getStatusCode" | "getReasonPhrase" | "toString" if owner == INFO => {
            field(
                id,
                if name == "getStatusCode" {
                    CODE
                } else {
                    REASON
                },
                0,
                c,
            );
        }
        "getStatusCode" | "getReasonPhrase" | "toString" => {
            for (i, &(code, text)) in STATUS_TABLE.iter().enumerate() {
                field(l.classes.load_builtin(Builtin::Enum), 1, 0, c);
                c.extend([
                    I32Const(i as i32),
                    I32Eq,
                    If(E),
                    if name == "getStatusCode" {
                        I32Const(code)
                    } else {
                        Call(word(text, l))
                    },
                    Return,
                    End,
                ]);
            }
            c.push(Unreachable);
        }
        _ => anyhow::bail!("unexpected REST status method {owner}.{name}"),
    }
    Ok(())
}
fn builder_call<R: Read + Seek>(name: &str, args: &str, l: &mut Linker<R>) -> Result<W<'static>> {
    virt(B, name, &format!("({args})L{B};"), l)
}
fn map<R: Read + Seek>(
    id: u32,
    local: u32,
    copy: Option<u32>,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    multivalued::header_map(id, local, l, c)?;
    c.extend([
        LocalGet(local),
        StructNew(l.builtin_instance(builtin(MAP))),
        LocalSet(local),
    ]);
    if let Some(src) = copy {
        // A source may contain several casings of one name. Append in
        // iteration order, keeping each destination list independent.
        c.extend([
            LocalGet(src),
            virt("java/util/Map", "entrySet", "()Ljava/util/Set;", l)?,
            virt(
                "java/lang/Iterable",
                "iterator",
                "()Ljava/util/Iterator;",
                l,
            )?,
            LocalSet(3),
        ]);
        next(3, l, c)?;
        c.extend([
            LocalSet(4),
            LocalGet(local),
            LocalGet(4),
            virt("java/util/Map$Entry", "getKey", OBJ, l)?,
            LocalGet(4),
            virt("java/util/Map$Entry", "getValue", OBJ, l)?,
            virt(MM, "addAll", "(Ljava/lang/Object;Ljava/util/List;)V", l)?,
            Br(0),
            End,
            End,
        ]);
    }
    c.push(LocalGet(local));
    Ok(())
}
pub(super) fn new_builder<R: Read + Seek>(
    id: u32,
    temp: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    c.extend([NULL, NULL]);
    map(id, temp, None, l, c)?;
    c.extend([I32Const(0), StructNew(l.builtin_instance(builtin(BUILDER)))]);
    Ok(())
}

fn factory<R: Read + Seek>(
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    if name == "newInstance" {
        let delegate = builtin("jakarta/ws/rs/ext/RuntimeDelegate");
        let slot = super::delegate::is_default(id, l, c)?;
        c.extend([If(P)]);
        new_builder(id, 0, l, c)?;
        c.extend([
            Else,
            GlobalGet(slot),
            Call(virtual_call(delegate, "createResponseBuilder", desc, l)?),
            End,
        ]);
        return Ok(vec![PAYLOAD]);
    }
    c.push(Call(static_call(
        id,
        builtin(B),
        "newInstance",
        "()Ljakarta/ws/rs/core/Response$ResponseBuilder;",
        l,
    )?));
    if name == "fromResponse" {
        nonnull_with(0, Builtin::IllegalArgumentException, l, c);
        for (get, put, ty) in [
            ("getStatusInfo", "status", ST),
            ("getEntity", "entity", "java/lang/Object"),
            ("getMetadata", "replaceAll", MM),
        ] {
            c.extend([
                LocalGet(0),
                virt(RSP, get, &format!("()L{ty};"), l)?,
                builder_call(put, &format!("L{ty};"), l)?,
            ]);
        }
    } else if name == "status" {
        c.push(LocalGet(0));
        if desc.starts_with("(IL") {
            c.push(LocalGet(1));
        }
        c.push(virt(B, name, desc, l)?);
    } else {
        let code = match name {
            "ok" => 200,
            "created" => 201,
            "accepted" => 202,
            "noContent" => 204,
            "seeOther" => 303,
            "notModified" => 304,
            "temporaryRedirect" => 307,
            "notAcceptable" => 406,
            "serverError" => 500,
            _ => anyhow::bail!("unknown Response.{name}"),
        };
        c.extend([I32Const(code), builder_call("status", "I", l)?]);
        let args = desc[1..].split_once(')').unwrap().0;
        if !args.is_empty() {
            c.push(LocalGet(0));
            if let Some(rest) = args.strip_prefix("Ljava/lang/Object;") {
                c.push(builder_call("entity", "Ljava/lang/Object;", l)?);
                if !rest.is_empty() {
                    c.extend([
                        LocalGet(1),
                        builder_call(
                            if rest.contains("Variant;") {
                                "variant"
                            } else {
                                "type"
                            },
                            rest,
                            l,
                        )?,
                    ]);
                }
            } else {
                c.push(builder_call(
                    match name {
                        "notModified" => "tag",
                        "notAcceptable" => "variants",
                        _ => "location",
                    },
                    args,
                    l,
                )?);
            }
        }
    }
    Ok(vec![])
}
fn set(id: u32, slot: u32) -> W<'static> {
    StructSet {
        struct_type_index: id,
        field_index: slot,
    }
}
fn header(name: &str) -> Option<&'static str> {
    Some(match name {
        "type" | "getMediaType" => "Content-Type",
        "language" | "getLanguage" => "Content-Language",
        "encoding" => "Content-Encoding",
        "location" | "getLocation" => "Location",
        "contentLocation" => "Content-Location",
        "lastModified" | "getLastModified" => "Last-Modified",
        "expires" => "Expires",
        "cacheControl" => "Cache-Control",
        "tag" | "getEntityTag" => "ETag",
        "getDate" => "Date",
        "getLength" => "Content-Length",
        "allow" | "getAllowedMethods" => "Allow",
        _ => return None,
    })
}
fn set_header<R: Read + Seek>(
    id: u32,
    key: W<'static>,
    value: u32,
    append: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    c.extend([LocalGet(value), RefIsNull, If(E)]);
    field(id, HEADERS, 0, c);
    c.extend([
        key.clone(),
        virt(
            "java/util/Map",
            "remove",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
            l,
        )?,
        Drop,
        Else,
    ]);
    field(id, HEADERS, 0, c);
    c.extend([
        key,
        LocalGet(value),
        virt(
            MM,
            if append { "add" } else { "putSingle" },
            "(Ljava/lang/Object;Ljava/lang/Object;)V",
            l,
        )?,
        End,
    ]);
    Ok(())
}
fn join<R: Read + Seek>(id: u32, array: bool, l: &mut Linker<R>) -> Result<W<'static>> {
    Ok(Call(static_call(
        id,
        Builtin::String,
        "join",
        if array {
            "(Ljava/lang/CharSequence;[Ljava/lang/CharSequence;)Ljava/lang/String;"
        } else {
            "(Ljava/lang/CharSequence;Ljava/lang/Iterable;)Ljava/lang/String;"
        },
        l,
    )?))
}
fn builder<R: Read + Seek>(
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    match name {
        "status" => {
            c.extend([
                LocalGet(1),
                I32Const(100),
                I32Sub,
                I32Const(499),
                I32GtU,
                If(E),
            ]);
            throw(Builtin::IllegalArgumentException, l, c);
            c.push(End);
            let reason = desc.starts_with("(IL");
            let tmp = if reason { 3 } else { 2 };
            c.extend([
                LocalGet(0),
                cast(id),
                LocalGet(1),
                enum_from_code(id, l)?,
                LocalSet(tmp),
            ]);
            if reason {
                // Preserve the standard Status instance if no custom phrase is supplied.
                c.extend([
                    LocalGet(tmp),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(2),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(tmp),
                    virt(ST, "getReasonPhrase", STRING, l)?,
                    LocalGet(2),
                    Call(l.string_equals()),
                    I32Eqz,
                    If(E),
                    NULL,
                    LocalSet(tmp),
                    End,
                    End,
                    End,
                ]);
            }
            c.extend([
                LocalGet(tmp),
                RefIsNull,
                If(P),
                LocalGet(1),
                if reason {
                    LocalGet(2)
                } else {
                    Call(word("", l))
                },
                StructNew(l.builtin_instance(builtin(INFO))),
                Else,
                LocalGet(tmp),
                End,
                set(id, STATUS),
            ]);
            c.push(LocalGet(0));
            return Ok(vec![PAYLOAD]);
        }
        "entity" => c.extend([LocalGet(0), cast(id), LocalGet(1), set(id, ENTITY)]),
        "build" | "clone" => {
            field(id, STATUS, 0, c);
            if name == "build" {
                c.extend([LocalTee(1), RefIsNull, If(P)]);
                field(id, ENTITY, 0, c);
                c.extend([RefIsNull, If(P)]);
                constant(S, "NO_CONTENT", l, c);
                c.push(Else);
                constant(S, "OK", l, c);
                c.extend([End, Else, LocalGet(1), End]);
            }
            field(id, ENTITY, 0, c);
            field(id, HEADERS, 0, c);
            if name == "clone" {
                c.push(LocalSet(1));
                map(id, 2, Some(1), l, c)?;
                c.extend([I32Const(0), StructNew(id)]);
            } else {
                c.extend([
                    I32Const(0),
                    NULL,
                    I32Const(0),
                    NULL,
                    StructNew(l.builtin_instance(builtin(RESPONSE))),
                ]);
                // After build(), the same builder behaves like a new Response.ok().
                c.extend([LocalGet(0), cast(id)]);
                constant(S, "OK", l, c);
                c.extend([
                    set(id, STATUS),
                    LocalGet(0),
                    cast(id),
                    NULL,
                    set(id, ENTITY),
                ]);
                c.extend([LocalGet(0), cast(id)]);
                map(id, 2, None, l, c)?;
                c.push(set(id, HEADERS));
            }
            return Ok(vec![PAYLOAD; if name == "clone" { 4 } else { 2 }]);
        }
        "header" => {
            nonnull_with(1, Builtin::IllegalArgumentException, l, c);
            set_header(id, LocalGet(1), 2, true, l, c)?;
        }
        "replaceAll" => {
            c.extend([LocalGet(0), cast(id), LocalGet(1), RefIsNull, If(P)]);
            map(id, 2, None, l, c)?;
            c.push(Else);
            map(id, 2, Some(1), l, c)?;
            c.extend([End, set(id, HEADERS), LocalGet(0)]);
            return Ok(vec![PAYLOAD; 3]);
        }
        "variant" => {
            for (method, put, ty) in [
                ("getMediaType", "type", MEDIA),
                ("getLanguage", "language", "java/util/Locale"),
                ("getEncoding", "encoding", "java/lang/String"),
            ] {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    RefIsNull,
                    If(P),
                    NULL,
                    Else,
                    LocalGet(1),
                    virt(V, method, &format!("()L{ty};"), l)?,
                    End,
                    builder_call(put, &format!("L{ty};"), l)?,
                    Drop,
                ]);
            }
        }
        "links" | "cookie" => {
            let key = Call(word(
                if name == "links" {
                    "Link"
                } else {
                    "Set-Cookie"
                },
                l,
            ));
            c.extend([LocalGet(1), RefIsNull, If(E)]);
            field(id, HEADERS, 0, c);
            c.extend([
                key.clone(),
                virt(
                    "java/util/Map",
                    "remove",
                    "(Ljava/lang/Object;)Ljava/lang/Object;",
                    l,
                )?,
                Drop,
                Else,
            ]);
            field(id, HEADERS, 0, c);
            c.extend([
                key,
                LocalGet(1),
                virt(MM, "addAll", "(Ljava/lang/Object;[Ljava/lang/Object;)V", l)?,
                End,
            ]);
        }
        "link" => {
            let param = if desc.starts_with("(Ljava/net/URI;") {
                "Ljava/net/URI;"
            } else {
                "Ljava/lang/String;"
            };
            c.extend([
                LocalGet(0),
                Call(word("Link", l)),
                LocalGet(1),
                Call(static_call(
                    id,
                    builtin(LINK),
                    "fromUri",
                    &format!("({param})L{LINK_BUILDER};"),
                    l,
                )?),
                LocalGet(2),
                virt(
                    LINK_BUILDER,
                    "rel",
                    "(Ljava/lang/String;)Ljakarta/ws/rs/core/Link$Builder;",
                    l,
                )?,
                I32Const(0),
                ArrayNewDefault(l.classes.load("[Ljava/lang/Object;")?),
                virt(
                    LINK_BUILDER,
                    "build",
                    "([Ljava/lang/Object;)Ljakarta/ws/rs/core/Link;",
                    l,
                )?,
                builder_call("header", "Ljava/lang/String;Ljava/lang/Object;", l)?,
            ]);
            return Ok(vec![]);
        }
        "variants" => {
            // Collect non-null dimensions into Vary.
            let arr = l
                .classes
                .reference_array()
                .expect("reference array storage");
            c.extend([LocalGet(1), RefIsNull, If(E), NULL, LocalSet(2), Else]);
            if desc.starts_with("(Ljava/util/List;") {
                c.extend([
                    LocalGet(1),
                    virt("java/util/List", "toArray", "()[Ljava/lang/Object;", l)?,
                    LocalSet(1),
                ]);
            }
            let (list, init) = constructor(id, builtin("java/util/ArrayList"), "()V", l)?;
            c.extend([StructNewDefault(list), LocalTee(2), Call(init)]);
            for (getter, ty, key) in [
                ("getMediaType", MEDIA, "Accept"),
                ("getLanguage", "java/util/Locale", "Accept-Language"),
                ("getEncoding", "java/lang/String", "Accept-Encoding"),
            ] {
                c.extend([
                    I32Const(0),
                    LocalSet(3),
                    Block(E),
                    Loop(E),
                    LocalGet(3),
                    LocalGet(1),
                    cast(arr),
                    ArrayLen,
                    I32GeU,
                    BrIf(1),
                    LocalGet(1),
                    cast(arr),
                    LocalGet(3),
                    ArrayGet(arr),
                    virt(V, getter, &format!("()L{ty};"), l)?,
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(2),
                    Call(word(key, l)),
                    virt("java/util/List", "add", "(Ljava/lang/Object;)Z", l)?,
                    Drop,
                    Br(2),
                    End,
                    LocalGet(3),
                    I32Const(1),
                    I32Add,
                    LocalSet(3),
                    Br(0),
                    End,
                    End,
                ]);
            }
            c.extend([
                Call(word(",", l)),
                LocalGet(2),
                join(id, false, l)?,
                LocalSet(2),
                End,
            ]);
            set_header(id, Call(word("Vary", l)), 2, false, l, c)?;
            c.push(LocalGet(0));
            return Ok(vec![PAYLOAD, ValType::I32]);
        }
        _ => {
            let Some(key) = header(name) else {
                anyhow::bail!("unknown builder method {name}{desc}")
            };
            c.extend([LocalGet(1), RefIsNull, I32Eqz, If(E)]);
            match name {
                "allow" => c.extend([
                    Call(word(",", l)),
                    LocalGet(1),
                    join(id, desc.starts_with("(["), l)?,
                    LocalSet(1),
                ]),
                "type" if desc.starts_with("(Ljava/lang/String;") => c.extend([
                    LocalGet(1),
                    Call(static_call(
                        id,
                        builtin(MEDIA),
                        "valueOf",
                        "(Ljava/lang/String;)Ljakarta/ws/rs/core/MediaType;",
                        l,
                    )?),
                    LocalSet(1),
                ]),
                "language" if desc.starts_with("(Ljava/lang/String;") => c.extend([
                    LocalGet(1),
                    Call(static_call(
                        id,
                        builtin("java/util/Locale"),
                        "forLanguageTag",
                        "(Ljava/lang/String;)Ljava/util/Locale;",
                        l,
                    )?),
                    LocalSet(1),
                ]),
                "tag" if desc.starts_with("(Ljava/lang/String;") => c.extend([
                    LocalGet(1),
                    I32Const(0),
                    StructNew(l.builtin_instance(builtin(TAG))),
                    LocalSet(1),
                ]),
                _ => {}
            }
            c.push(End);
            set_header(id, Call(word(key, l)), 1, false, l, c)?;
        }
    }
    c.push(LocalGet(0));
    Ok(vec![])
}
fn next<R: Read + Seek>(local: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.extend([
        Block(E),
        Loop(E),
        LocalGet(local),
        virt("java/util/Iterator", "hasNext", "()Z", l)?,
        I32Eqz,
        BrIf(1),
        LocalGet(local),
        virt("java/util/Iterator", "next", OBJ, l)?,
    ]);
    Ok(())
}
fn strings<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    map(id, 1, None, l, c)?;
    c.push(Drop);
    field(id, HEADERS, 0, c);
    let iter = virt(
        "java/lang/Iterable",
        "iterator",
        "()Ljava/util/Iterator;",
        l,
    )?;
    c.extend([
        virt("java/util/Map", "entrySet", "()Ljava/util/Set;", l)?,
        iter.clone(),
        LocalSet(2),
    ]);
    next(2, l, c)?;
    c.extend([
        LocalTee(3),
        virt("java/util/Map$Entry", "getValue", OBJ, l)?,
        iter,
        LocalSet(4),
    ]);
    next(4, l, c)?;
    c.extend([
        LocalSet(5),
        LocalGet(1),
        LocalGet(3),
        virt("java/util/Map$Entry", "getKey", OBJ, l)?,
        LocalGet(5),
        Call(l.object_to_string()?),
        virt(MM, "add", "(Ljava/lang/Object;Ljava/lang/Object;)V", l)?,
        Br(0),
        End,
        End,
        Br(0),
        End,
        End,
        LocalGet(1),
    ]);
    Ok(vec![PAYLOAD; 5])
}
fn response<R: Read + Seek>(
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    match name {
        "getStatusInfo" => field(id, STATUS, 0, c),
        "getStatus" => {
            field(id, STATUS, 0, c);
            c.push(virt(ST, "getStatusCode", "()I", l)?);
        }
        "getMetadata" => field(id, HEADERS, 0, c),
        "isClosed" => field(id, CLOSED, 0, c),
        "close" | "getEntity" | "hasEntity" | "bufferEntity" | "readEntity" => {
            return body::emit(name, desc, id, l, c);
        }
        "getStringHeaders" => return strings(id, l, c),
        "getHeaderString" => {
            // Only format values for the requested name. Other values may
            // have expensive or application-defined toString methods.
            field(id, HEADERS, 0, c);
            c.extend([
                LocalGet(1),
                virt(
                    "java/util/Map",
                    "get",
                    "(Ljava/lang/Object;)Ljava/lang/Object;",
                    l,
                )?,
                LocalTee(2),
                RefIsNull,
                If(E),
                NULL,
                Return,
                End,
                LocalGet(2),
                virt(
                    "java/lang/Iterable",
                    "iterator",
                    "()Ljava/util/Iterator;",
                    l,
                )?,
                LocalTee(2),
                virt("java/util/Iterator", "hasNext", "()Z", l)?,
                I32Eqz,
                If(E),
                Call(word("", l)),
                Return,
                End,
                LocalGet(2),
                virt("java/util/Iterator", "next", OBJ, l)?,
                Call(l.object_to_string()?),
                LocalSet(3),
                LocalGet(2),
                virt("java/util/Iterator", "hasNext", "()Z", l)?,
                I32Eqz,
                If(E),
                LocalGet(3),
                Return,
                End,
            ]);
            let (ty, init) =
                constructor(id, Builtin::StringJoiner, "(Ljava/lang/CharSequence;)V", l)?;
            let add = virt(
                "java/util/StringJoiner",
                "add",
                "(Ljava/lang/CharSequence;)Ljava/util/StringJoiner;",
                l,
            )?;
            c.extend([
                StructNewDefault(ty),
                LocalTee(4),
                Call(word(",", l)),
                Call(init),
                LocalGet(4),
                LocalGet(3),
                add.clone(),
                Drop,
            ]);
            next(2, l, c)?;
            c.extend([
                LocalSet(3),
                LocalGet(4),
                LocalGet(3),
                Call(l.object_to_string()?),
                add,
                Drop,
                Br(0),
                End,
                End,
                LocalGet(4),
                virt("java/util/StringJoiner", "toString", STRING, l)?,
            ]);
            return Ok(vec![PAYLOAD; 3]);
        }
        "getAllowedMethods" => {
            let (ty, init) = constructor(id, builtin("java/util/LinkedHashSet"), "()V", l)?;
            c.extend([
                StructNewDefault(ty),
                LocalTee(1),
                Call(init),
                LocalGet(0),
                Call(word("Allow", l)),
                virt(
                    RSP,
                    "getHeaderString",
                    "(Ljava/lang/String;)Ljava/lang/String;",
                    l,
                )?,
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(2),
                Call(word("\\s*,\\s*", l)),
                virt(
                    "java/lang/String",
                    "split",
                    "(Ljava/lang/String;)[Ljava/lang/String;",
                    l,
                )?,
                LocalSet(2),
            ]);
            let arr = l.classes.load("[Ljava/lang/String;")?;
            c.extend([
                Block(E),
                Loop(E),
                LocalGet(3),
                LocalGet(2),
                cast(arr),
                ArrayLen,
                I32GeU,
                BrIf(1),
                LocalGet(2),
                cast(arr),
                LocalGet(3),
                ArrayGet(arr),
                LocalTee(4),
                virt("java/lang/String", "isEmpty", "()Z", l)?,
                I32Eqz,
                If(E),
                LocalGet(1),
                LocalGet(4),
                virt("java/util/Set", "add", "(Ljava/lang/Object;)Z", l)?,
                Drop,
                End,
                LocalGet(3),
                I32Const(1),
                I32Add,
                LocalSet(3),
                Br(0),
                End,
                End,
                End,
                LocalGet(1),
            ]);
            return Ok(vec![PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD]);
        }
        "getCookies" | "getLinks" => {
            let cookies = name == "getCookies";
            let (key, kind, collection) = if cookies {
                ("Set-Cookie", COOKIE, "java/util/LinkedHashMap")
            } else {
                ("Link", LINK, "java/util/LinkedHashSet")
            };
            let (ty, init) = constructor(id, builtin(collection), "()V", l)?;
            c.extend([StructNewDefault(ty), LocalTee(1), Call(init)]);
            field(id, HEADERS, 0, c);
            c.extend([
                Call(word(key, l)),
                virt(
                    "java/util/Map",
                    "get",
                    "(Ljava/lang/Object;)Ljava/lang/Object;",
                    l,
                )?,
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(2),
                virt(
                    "java/lang/Iterable",
                    "iterator",
                    "()Ljava/util/Iterator;",
                    l,
                )?,
                LocalSet(2),
            ]);
            next(2, l, c)?;
            c.extend([
                LocalTee(3),
                RefTestNonNull(wasm_encoder::HeapType::Concrete(
                    l.classes.load_builtin(builtin(kind)),
                )),
                I32Eqz,
                If(E),
                LocalGet(3),
                Call(l.object_to_string()?),
                Call(static_call(
                    id,
                    builtin(kind),
                    "valueOf",
                    &format!("(Ljava/lang/String;)L{kind};"),
                    l,
                )?),
                LocalSet(3),
                End,
                LocalGet(1),
                LocalGet(3),
            ]);
            if cookies {
                c.extend([
                    virt("jakarta/ws/rs/core/Cookie", "getName", STRING, l)?,
                    LocalGet(3),
                    virt(
                        "java/util/Map",
                        "put",
                        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                        l,
                    )?,
                ]);
            } else {
                c.push(virt("java/util/Set", "add", "(Ljava/lang/Object;)Z", l)?);
            }
            c.extend([Drop, Br(0), End, End, End, LocalGet(1)]);
            return Ok(vec![PAYLOAD; 3]);
        }
        "hasLink" | "getLinkBuilder" => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                virt(
                    RSP,
                    "getLink",
                    "(Ljava/lang/String;)Ljakarta/ws/rs/core/Link;",
                    l,
                )?,
                LocalTee(2),
                RefIsNull,
            ]);
            if name == "hasLink" {
                c.push(I32Eqz);
            } else {
                c.extend([
                    If(P),
                    NULL,
                    Else,
                    LocalGet(2),
                    Call(static_call(
                        id,
                        builtin(LINK),
                        "fromLink",
                        "(Ljakarta/ws/rs/core/Link;)Ljakarta/ws/rs/core/Link$Builder;",
                        l,
                    )?),
                    End,
                ]);
            }
            return Ok(vec![PAYLOAD]);
        }
        "getLink" => {
            c.extend([
                LocalGet(0),
                virt(RSP, "getLinks", "()Ljava/util/Set;", l)?,
                virt(
                    "java/lang/Iterable",
                    "iterator",
                    "()Ljava/util/Iterator;",
                    l,
                )?,
                LocalSet(2),
            ]);
            next(2, l, c)?;
            c.extend([
                LocalTee(3),
                virt(LINK, "getRels", "()Ljava/util/List;", l)?,
                LocalGet(1),
                virt("java/util/List", "contains", "(Ljava/lang/Object;)Z", l)?,
                If(E),
                LocalGet(3),
                Return,
                End,
                Br(0),
                End,
                End,
                NULL,
            ]);
            return Ok(vec![PAYLOAD; 2]);
        }
        _ => {
            let Some(key) = header(name) else {
                anyhow::bail!("unknown response method {name}{desc}")
            };
            field(id, HEADERS, 0, c);
            c.extend([
                Call(word(key, l)),
                virt(MM, "getFirst", "(Ljava/lang/Object;)Ljava/lang/Object;", l)?,
            ]);
            if matches!(name, "getEntityTag" | "getMediaType") {
                let target = if name == "getEntityTag" { TAG } else { MEDIA };
                c.extend([
                    LocalTee(1),
                    RefIsNull,
                    If(P),
                    NULL,
                    Else,
                    LocalGet(1),
                    RefTestNonNull(wasm_encoder::HeapType::Concrete(
                        l.classes.load_builtin(builtin(target)),
                    )),
                    If(P),
                    LocalGet(1),
                    Else,
                    LocalGet(1),
                    Call(l.object_to_string()?),
                    Call(static_call(
                        id,
                        builtin(target),
                        "valueOf",
                        &format!("(Ljava/lang/String;)L{target};"),
                        l,
                    )?),
                    End,
                    End,
                ]);
                return Ok(vec![PAYLOAD]);
            }
            if name == "getLength" {
                c.extend([
                    LocalTee(1),
                    RefIsNull,
                    If(BlockType::Result(ValType::I32)),
                    I32Const(-1),
                    Else,
                    LocalGet(1),
                    Call(l.object_to_string()?),
                    Call(static_call(
                        id,
                        builtin("java/lang/Integer"),
                        "parseInt",
                        "(Ljava/lang/String;)I",
                        l,
                    )?),
                    End,
                ]);
                return Ok(vec![PAYLOAD]);
            }
        }
    }
    Ok(vec![])
}
pub(super) fn emit<R: Read + Seek>(
    owner: &str,
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    match (owner, name) {
        (TAG, _) => return tag(name, desc, id, l, c),
        (_, "<init>") => {}
        (S | F | ST | INFO, _) => status(owner, name, id, l, c)?,
        (RSP, "getHeaders") => c.extend([LocalGet(0), virt(RSP, "getMetadata", desc, l)?]),
        (RSP, "isClosed") => c.push(I32Const(0)),
        (B, "status") => {
            nonnull_with(1, Builtin::IllegalArgumentException, l, c);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                virt(ST, "getStatusCode", "()I", l)?,
                LocalGet(1),
                virt(ST, "getReasonPhrase", STRING, l)?,
                builder_call("status", "ILjava/lang/String;", l)?,
            ]);
        }
        (B, "clone") => c.extend([
            LocalGet(0),
            virt(
                B,
                "clone",
                "()Ljakarta/ws/rs/core/Response$ResponseBuilder;",
                l,
            )?,
        ]),
        (B | RSP, _) => return factory(name, desc, id, l, c),
        (BUILDER, _) => return builder(name, desc, id, l, c),
        (RESPONSE, _) => return response(name, desc, id, l, c),
        _ => unreachable!(),
    }
    Ok(vec![])
}

fn tag<R: Read + Seek>(
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    if matches!(name, "valueOf" | "toString") {
        let slot = super::delegate::is_default(id, l, c)?;
        let (op, sig) = if name == "valueOf" {
            ("fromString", "(Ljava/lang/String;)Ljava/lang/Object;")
        } else {
            ("toString", "(Ljava/lang/Object;)Ljava/lang/String;")
        };
        c.extend([
            I32Eqz,
            If(E),
            GlobalGet(slot),
            Call(l.class_mirror(id).1),
            virt(
                "jakarta/ws/rs/ext/RuntimeDelegate",
                "createHeaderDelegate",
                "(Ljava/lang/Class;)Ljakarta/ws/rs/ext/RuntimeDelegate$HeaderDelegate;",
                l,
            )?,
            LocalGet(0),
            virt(
                "jakarta/ws/rs/ext/RuntimeDelegate$HeaderDelegate",
                op,
                sig,
                l,
            )?,
            Return,
            End,
        ]);
    }
    match name {
        "<init>" => {
            nonnull_with(1, Builtin::IllegalArgumentException, l, c);
            c.extend([
                LocalGet(0),
                cast(id),
                LocalGet(1),
                set(id, 0),
                LocalGet(0),
                cast(id),
                if desc.contains(";Z") {
                    LocalGet(2)
                } else {
                    I32Const(0)
                },
                set(id, 1),
            ]);
        }
        "isWeak" => field(id, 1, 0, c),
        "getValue" => field(id, 0, 0, c),
        "hashCode" => {
            c.push(I32Const(31));
            field(id, 0, 0, c);
            c.extend([
                virt("java/lang/String", "hashCode", "()I", l)?,
                I32Add,
                I32Const(31),
                I32Mul,
                I32Const(1231),
                I32Const(1237),
            ]);
            field(id, 1, 0, c);
            c.extend([Select, I32Add]);
        }
        "equals" => {
            c.extend([
                LocalGet(1),
                RefTestNonNull(wasm_encoder::HeapType::Concrete(id)),
                I32Eqz,
                If(E),
                I32Const(0),
                Return,
                End,
            ]);
            field(id, 0, 0, c);
            c.extend([
                LocalGet(1),
                virt(TAG, "getValue", STRING, l)?,
                Call(l.string_equals()),
            ]);
            field(id, 1, 0, c);
            c.extend([LocalGet(1), virt(TAG, "isWeak", "()Z", l)?, I32Eq, I32And]);
        }
        "toString" => {
            field(id, 1, 0, c);
            c.extend([If(P), Call(word("W/\"", l)), Else, Call(word("\"", l)), End]);
            field(id, 0, 0, c);
            c.extend([Call(word("\"", l)), Call(l.concatenate_strings(3))]);
        }
        "valueOf" => {
            nonnull_with(0, Builtin::IllegalArgumentException, l, c);
            let starts = virt("java/lang/String", "startsWith", "(Ljava/lang/String;)Z", l)?;
            c.extend([
                LocalGet(0),
                virt("java/lang/String", "trim", STRING, l)?,
                LocalTee(0),
                Call(word("W/\"", l)),
                starts.clone(),
                LocalTee(1),
                LocalGet(0),
                Call(word("\"", l)),
                starts,
                I32Or,
                LocalGet(0),
                Call(word("\"", l)),
                virt("java/lang/String", "endsWith", "(Ljava/lang/String;)Z", l)?,
                I32And,
                LocalGet(0),
                virt("java/lang/String", "length", "()I", l)?,
                LocalTee(2),
                I32Const(4),
                I32Const(2),
                LocalGet(1),
                Select,
                I32GeS,
                I32And,
                I32Eqz,
                If(E),
            ]);
            throw(Builtin::IllegalArgumentException, l, c);
            c.extend([
                End,
                LocalGet(0),
                I32Const(3),
                I32Const(1),
                LocalGet(1),
                Select,
                LocalGet(2),
                I32Const(1),
                I32Sub,
                virt("java/lang/String", "substring", "(II)Ljava/lang/String;", l)?,
                LocalGet(1),
                StructNew(l.builtin_instance(builtin(TAG))),
            ]);
            return Ok(vec![ValType::I32; 2]);
        }
        _ => anyhow::bail!("unknown EntityTag method {name}"),
    }
    Ok(vec![])
}
