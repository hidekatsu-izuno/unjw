//! Jakarta REST errors share Throwable state and retain the actual Response.
use super::*;
use crate::wasm::bytecode::{
    collections::constructor,
    documents::{cast, field, throw, virtual_call},
    exceptions as errors,
    instant::static_call,
    link::NULL_REF,
};
use W::*;
const ROOT: &str = "jakarta/ws/rs/WebApplicationException";
const PROCESSING: &str = "jakarta/ws/rs/ProcessingException";
const CLIENT: &str = "jakarta/ws/rs/ClientErrorException";
const SERVER: &str = "jakarta/ws/rs/ServerErrorException";
const REDIRECT: &str = "jakarta/ws/rs/RedirectionException";
const RESPONSE_ERROR: &str = "jakarta/ws/rs/client/ResponseProcessingException";
const RESPONSE: &str = "jakarta/ws/rs/core/Response";
const BUILDER: &str = "jakarta/ws/rs/core/Response$ResponseBuilder";
const STATUS: &str = "jakarta/ws/rs/core/Response$StatusType";
const SLOT: u32 = errors::THROWABLE_FIELDS.len() as u32;
const E: BlockType = BlockType::Empty;

fn status(owner: &str) -> Option<i32> {
    Some(match owner {
        "jakarta/ws/rs/BadRequestException" => 400,
        "jakarta/ws/rs/NotAuthorizedException" => 401,
        "jakarta/ws/rs/ForbiddenException" => 403,
        "jakarta/ws/rs/NotFoundException" => 404,
        "jakarta/ws/rs/NotAllowedException" => 405,
        "jakarta/ws/rs/NotAcceptableException" => 406,
        "jakarta/ws/rs/NotSupportedException" => 415,
        "jakarta/ws/rs/InternalServerErrorException" => 500,
        "jakarta/ws/rs/ServiceUnavailableException" => 503,
        _ => return None,
    })
}

pub(super) fn owns(owner: &str) -> bool {
    owner.starts_with("jakarta/ws/rs/") && owner.ends_with("Exception")
}
pub(super) fn parent(owner: &str) -> Option<Builtin> {
    Some(match owner {
        ROOT | PROCESSING | "jakarta/ws/rs/core/UriBuilderException" => Builtin::RuntimeException,
        "jakarta/ws/rs/core/NoContentException" => Builtin::IOException,
        RESPONSE_ERROR => builtin(PROCESSING),
        CLIENT | SERVER | REDIRECT => builtin(ROOT),
        _ => builtin(if status(owner)? >= 500 {
            SERVER
        } else {
            CLIENT
        }),
    })
}
pub(super) fn fields(owner: &str) -> Option<&'static [ValType]> {
    if !owns(owner) {
        return None;
    }
    Some(match owner {
        ROOT | RESPONSE_ERROR | "jakarta/ws/rs/NotAuthorizedException" => &[PAYLOAD],
        _ => &[],
    })
}

fn text<R: Read + Seek>(s: &str, l: &mut Linker<R>) -> W<'static> {
    Call(l.string_literal(&s.encode_utf16().collect::<Vec<_>>()).1)
}
fn reject<R: Read + Seek>(error: Builtin, l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    c.push(If(E));
    throw(error, l, c);
    c.push(End);
}

pub(super) fn emit<R: Read + Seek>(
    owner: &str,
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if name != "<init>" {
        field(id, SLOT, 0, c);
        match name {
            "getResponse" => {}
            "getLocation" => c.push(Call(virtual_call(
                builtin(RESPONSE),
                "getLocation",
                "()Ljava/net/URI;",
                l,
            )?)),
            "hasRetryAfter" => has_header("Retry-After", l, c)?,
            "getRetryTime" => return retry_time(id, l, c),
            "getChallenges" => {
                c.push(Drop);
                field(id, SLOT + 1, 0, c);
                c.extend([RefIsNull, If(E), LocalGet(0), cast(id)]);
                field(id, SLOT, 0, c);
                c.extend([
                    Call(virtual_call(
                        builtin(RESPONSE),
                        "getHeaders",
                        "()Ljakarta/ws/rs/core/MultivaluedMap;",
                        l,
                    )?),
                    text("WWW-Authenticate", l),
                    Call(virtual_call(
                        builtin("java/util/Map"),
                        "get",
                        "(Ljava/lang/Object;)Ljava/lang/Object;",
                        l,
                    )?),
                    StructSet {
                        struct_type_index: id,
                        field_index: SLOT + 1,
                    },
                    End,
                ]);
                field(id, SLOT + 1, 0, c);
            }
            _ => anyhow::bail!("unsupported REST error {owner}.{name}"),
        }
        return Ok(vec![]);
    }
    if matches!(
        owner,
        PROCESSING
            | RESPONSE_ERROR
            | "jakarta/ws/rs/core/NoContentException"
            | "jakarta/ws/rs/core/UriBuilderException"
    ) {
        let descriptor = desc.replace("Ljakarta/ws/rs/core/Response;", "");
        let (_, init) = constructor(id, parent(owner).unwrap(), &descriptor, l)?;
        c.push(LocalGet(0));
        let start = if owner == RESPONSE_ERROR { 2 } else { 1 };
        c.extend((start..start + descriptor.matches(';').count() as u32).map(LocalGet));
        c.push(Call(init));
        if owner == RESPONSE_ERROR {
            c.extend([
                LocalGet(0),
                cast(id),
                LocalGet(1),
                StructSet {
                    struct_type_index: id,
                    field_index: SLOT,
                },
            ]);
        }
        return Ok(vec![]);
    }
    web(owner, desc, id, l, c)
}

fn has_header<R: Read + Seek>(key: &str, l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    c.extend([
        Call(virtual_call(
            builtin(RESPONSE),
            "getHeaders",
            "()Ljakarta/ws/rs/core/MultivaluedMap;",
            l,
        )?),
        text(key, l),
        Call(virtual_call(
            builtin("java/util/Map"),
            "containsKey",
            "(Ljava/lang/Object;)Z",
            l,
        )?),
    ]);
    Ok(())
}

// Only constructor arguments occur here: object references, one-dimensional
// reference arrays and the primitive int status each occupy one local.
fn arguments(desc: &str) -> Vec<&str> {
    let mut args = Vec::new();
    let mut rest = desc.strip_prefix('(').unwrap();
    while !rest.starts_with(')') {
        let n = if rest.starts_with('I') {
            1
        } else {
            rest.find(';').unwrap() + 1
        };
        args.push(&rest[..n]);
        rest = &rest[n..];
    }
    args
}

fn web<R: Read + Seek>(
    owner: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let args = arguments(desc);
    let slot = |ty: &str| args.iter().position(|arg| *arg == ty).map(|i| i as u32 + 1);
    let cause = slot("Ljava/lang/Throwable;");
    let supplied = slot("Ljakarta/ws/rs/core/Response;");
    let code = status(owner);
    let allow = slot("[Ljava/lang/String;");
    let extra = slot("[Ljava/lang/Object;");
    let has_message =
        args.first() == Some(&"Ljava/lang/String;") && !(allow == Some(2) && cause.is_none());
    let response = args.len() as u32 + 1;
    let scratch = response + 1;
    let index = response + 2;
    let response_ty = builtin(RESPONSE);
    if let Some(r) = supplied {
        c.extend([LocalGet(r), LocalSet(response)]);
        if owner == ROOT {
            c.extend([LocalGet(response), RefIsNull, If(E)]);
        } else {
            c.extend([LocalGet(response), RefIsNull]);
            reject(Builtin::NullPointerException, l, c);
        }
    }
    if supplied.is_none() || owner == ROOT {
        if let Some(s) = slot("Ljakarta/ws/rs/core/Response$Status;") {
            c.extend([LocalGet(s), RefIsNull]);
            reject(Builtin::IllegalArgumentException, l, c);
            c.extend([
                LocalGet(s),
                Call(virtual_call(builtin(STATUS), "getStatusCode", "()I", l)?),
            ]);
        } else {
            c.push(
                slot("I")
                    .map(LocalGet)
                    .unwrap_or(I32Const(code.unwrap_or(500))),
            );
        }
        c.push(Call(static_call(
            id,
            response_ty,
            "status",
            "(I)Ljakarta/ws/rs/core/Response$ResponseBuilder;",
            l,
        )?));
        if let Some(uri) = slot("Ljava/net/URI;") {
            c.extend([
                LocalGet(uri),
                Call(virtual_call(
                    builtin(BUILDER),
                    "location",
                    "(Ljava/net/URI;)Ljakarta/ws/rs/core/Response$ResponseBuilder;",
                    l,
                )?),
            ]);
        }
        if let Some(retry) = slot("Ljava/lang/Long;").or_else(|| slot("Ljava/util/Date;")) {
            c.extend([text("Retry-After", l), LocalGet(retry), header(l)?]);
        }
        if let Some(array) = allow.or(extra) {
            headers(
                id,
                array,
                extra.is_some(),
                cause.is_some(),
                response,
                scratch,
                index,
                l,
                c,
            )?;
        }
        c.extend([
            Call(virtual_call(
                builtin(BUILDER),
                "build",
                "()Ljakarta/ws/rs/core/Response;",
                l,
            )?),
            LocalSet(response),
        ]);
        if supplied.is_some() {
            c.push(End);
        }
    }
    if owner != ROOT {
        c.extend([
            LocalGet(response),
            Call(virtual_call(response_ty, "getStatus", "()I", l)?),
        ]);
        if let Some(expected) = code {
            c.push(I32Const(expected));
        } else {
            c.extend([
                I32Const(100),
                I32DivS,
                I32Const(match owner {
                    REDIRECT => 3,
                    CLIENT => 4,
                    SERVER => 5,
                    _ => unreachable!(),
                }),
            ]);
        }
        c.push(I32Ne);
        reject(Builtin::IllegalArgumentException, l, c);
    }
    if allow.is_some() && cause.is_some() {
        c.push(LocalGet(response));
        has_header("Allow", l, c)?;
        c.push(I32Eqz);
        reject(Builtin::IllegalArgumentException, l, c);
    }
    c.push(LocalGet(0));
    if has_message {
        c.push(LocalGet(1));
    } else {
        c.extend([
            LocalGet(response),
            Call(virtual_call(
                response_ty,
                "getStatusInfo",
                "()Ljakarta/ws/rs/core/Response$StatusType;",
                l,
            )?),
            LocalSet(scratch),
            text("HTTP ", l),
            LocalGet(scratch),
            Call(virtual_call(builtin(STATUS), "getStatusCode", "()I", l)?),
            Call(static_call(
                id,
                Builtin::String,
                "valueOf",
                "(I)Ljava/lang/String;",
                l,
            )?),
            text(" ", l),
            LocalGet(scratch),
            Call(virtual_call(
                builtin(STATUS),
                "getReasonPhrase",
                "()Ljava/lang/String;",
                l,
            )?),
            Call(l.concatenate_strings(4)),
        ]);
    }
    let (_, init) = constructor(
        id,
        Builtin::RuntimeException,
        "(Ljava/lang/String;Ljava/lang/Throwable;)V",
        l,
    )?;
    c.extend([
        cause.map(LocalGet).unwrap_or(RefNull(NULL_REF)),
        Call(init),
        LocalGet(0),
        cast(id),
        LocalGet(response),
        StructSet {
            struct_type_index: id,
            field_index: SLOT,
        },
    ]);
    Ok(vec![PAYLOAD, PAYLOAD, ValType::I32])
}

fn header<R: Read + Seek>(l: &mut Linker<R>) -> Result<W<'static>> {
    Ok(Call(virtual_call(
        builtin(BUILDER),
        "header",
        "(Ljava/lang/String;Ljava/lang/Object;)Ljakarta/ws/rs/core/Response$ResponseBuilder;",
        l,
    )?))
}

// Keep the original challenge objects, independent of the response's mutable headers.
#[allow(clippy::too_many_arguments)]
fn headers<R: Read + Seek>(
    id: u32,
    array: u32,
    challenge: bool,
    has_cause: bool,
    builder: u32,
    values: u32,
    index: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    if !challenge && has_cause {
        c.extend([
            LocalGet(array),
            Call(virtual_call(
                builtin(BUILDER),
                "allow",
                "([Ljava/lang/String;)Ljakarta/ws/rs/core/Response$ResponseBuilder;",
                l,
            )?),
        ]);
        return Ok(());
    }
    let first = array - 1;
    c.extend([LocalSet(builder), LocalGet(first), RefIsNull]);
    reject(Builtin::NullPointerException, l, c);
    let list = builtin(if challenge {
        "java/util/ArrayList"
    } else {
        "java/util/HashSet"
    });
    let (ty, init) = constructor(id, list, "()V", l)?;
    let add = virtual_call(
        builtin("java/util/Collection"),
        "add",
        "(Ljava/lang/Object;)Z",
        l,
    )?;
    c.extend([StructNewDefault(ty), LocalTee(values), Call(init)]);
    let array_type = l
        .classes
        .reference_array()
        .expect("reference array storage");
    for primary in [true, false] {
        if !primary {
            c.extend([
                LocalGet(array),
                RefIsNull,
                I32Eqz,
                If(E),
                Block(E),
                Loop(E),
                LocalGet(index),
                LocalGet(array),
                cast(array_type),
                ArrayLen,
                I32GeU,
                BrIf(1),
            ]);
        }
        let value = |c: &mut Vec<W<'static>>| {
            if primary {
                c.push(LocalGet(first));
            } else {
                c.extend([
                    LocalGet(array),
                    cast(array_type),
                    LocalGet(index),
                    ArrayGet(array_type),
                ]);
            }
        };
        c.push(LocalGet(values));
        value(c);
        c.extend([Call(add), Drop]);
        if challenge {
            c.extend([LocalGet(builder), text("WWW-Authenticate", l)]);
            value(c);
            c.extend([header(l)?, Drop]);
        }
        if !primary {
            c.extend([
                LocalGet(index),
                I32Const(1),
                I32Add,
                LocalSet(index),
                Br(0),
                End,
                End,
                End,
            ]);
        }
    }
    if challenge {
        c.extend([
            LocalGet(0),
            cast(id),
            LocalGet(values),
            Call(static_call(
                id,
                builtin("java/util/Collections"),
                "unmodifiableList",
                "(Ljava/util/List;)Ljava/util/List;",
                l,
            )?),
            StructSet {
                struct_type_index: id,
                field_index: SLOT + 1,
            },
            LocalGet(builder),
        ]);
    } else {
        c.extend([
            LocalGet(builder),
            LocalGet(values),
            Call(virtual_call(
                builtin(BUILDER),
                "allow",
                "(Ljava/util/Set;)Ljakarta/ws/rs/core/Response$ResponseBuilder;",
                l,
            )?),
        ]);
    }
    Ok(())
}

fn retry_time<R: Read + Seek>(
    id: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    c.extend([
        text("Retry-After", l),
        Call(virtual_call(
            builtin(RESPONSE),
            "getHeaderString",
            "(Ljava/lang/String;)Ljava/lang/String;",
            l,
        )?),
        LocalTee(2),
        RefIsNull,
        If(E),
        RefNull(NULL_REF),
        Return,
        End,
    ]);
    let (date, init) = constructor(id, Builtin::Date, "(J)V", l)?;
    errors::open_catch(c);
    c.extend([
        LocalGet(2),
        Call(static_call(
            id,
            builtin("java/lang/Long"),
            "parseLong",
            "(Ljava/lang/String;)J",
            l,
        )?),
        LocalSet(4),
        StructNewDefault(date),
        LocalTee(3),
        LocalGet(1),
        Call(virtual_call(Builtin::Date, "getTime", "()J", l)?),
        LocalGet(4),
        I64Const(1000),
        I64Mul,
        I64Add,
        Call(init),
        LocalGet(3),
        Return,
    ]);
    errors::close_catch(c);
    let delegate = builtin("jakarta/ws/rs/ext/RuntimeDelegate");
    c.extend([
        LocalTee(3),
        RefTestNonNull(wasm_encoder::HeapType::Concrete(
            l.exception(Builtin::NumberFormatException),
        )),
        I32Eqz,
        If(E),
        LocalGet(3),
        Throw(errors::TAG),
        End,
    ]);
    let slot = super::delegate::is_default(id, l, c)?;
    c.extend([
        If(E),
        StructNewDefault(date),
        LocalTee(3),
        LocalGet(2),
        Call(static_call(
            id,
            Builtin::Date,
            "parse",
            "(Ljava/lang/String;)J",
            l,
        )?),
        Call(init),
        LocalGet(3),
        Return,
        End,
        GlobalGet(slot),
        Call(l.class_mirror(date).1),
        Call(virtual_call(
            delegate,
            "createHeaderDelegate",
            "(Ljava/lang/Class;)Ljakarta/ws/rs/ext/RuntimeDelegate$HeaderDelegate;",
            l,
        )?),
        LocalGet(2),
        Call(virtual_call(
            builtin("jakarta/ws/rs/ext/RuntimeDelegate$HeaderDelegate"),
            "fromString",
            "(Ljava/lang/String;)Ljava/lang/Object;",
            l,
        )?),
    ]);
    Ok(vec![PAYLOAD, PAYLOAD, ValType::I64])
}
