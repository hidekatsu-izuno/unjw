//! Lower REST entity selection, decoding and binary output to the Servlet ABI.
use super::{
    Binding, Code, Entity, Input, Pool, REQ, RES, Result, STRING, VerificationType, emit_if,
    interface, literal, status,
};

pub(super) const PARTS: &str = "jakarta/ws/rs/core/Configuration$UnjwClient";

pub(super) fn request_text(
    pool: &mut Pool,
    code: &mut Code,
    locals: &mut Vec<VerificationType>,
    getter: &str,
    fallback: &str,
) -> Result<u16> {
    let slot = locals.len() as u16;
    code.op(&[0x2b], 0, 1)?;
    interface(
        code,
        pool.member(11, REQ, getter, "()Ljava/lang/String;")?,
        1,
        1,
    )?;
    code.local(0x3a, slot, 1, 0)?;
    locals.push(VerificationType::Object(pool.class(STRING)?));
    code.local(0x19, slot, 0, 1)?;
    emit_if(code, locals, 0xc6, 1, |c| {
        literal(pool, c, fallback)?;
        c.local(0x3a, slot, 1, 0)
    })?;
    Ok(slot)
}

pub(super) fn check_media(
    pool: &mut Pool,
    code: &mut Code,
    locals: &mut Vec<VerificationType>,
    consumes: &[String],
) -> Result<()> {
    if consumes.is_empty() {
        return Ok(());
    }
    let slot = request_text(
        pool,
        code,
        locals,
        "getContentType",
        "application/octet-stream",
    )?;
    // Match only type/subtype. Leave the original header on the request for charset lookup.
    code.local(0x19, slot, 0, 1)?;
    code.op(&[0x10, b';'], 0, 1)?;
    code.indexed(0xb6, pool.member(10, STRING, "indexOf", "(I)I")?, 2, 1)?;
    let end = locals.len() as u16;
    code.local(0x36, end, 1, 0)?;
    locals.push(VerificationType::Integer);
    code.local(0x15, end, 0, 1)?;
    emit_if(code, locals, 0x9c, 1, |c| {
        c.local(0x19, slot, 0, 1)?;
        c.op(&[0x03], 0, 1)?;
        c.local(0x15, end, 0, 1)?;
        c.indexed(
            0xb6,
            pool.member(10, STRING, "substring", "(II)Ljava/lang/String;")?,
            3,
            1,
        )?;
        c.local(0x3a, slot, 1, 0)
    })?;
    code.local(0x19, slot, 0, 1)?;
    code.indexed(
        0xb6,
        pool.member(10, STRING, "trim", "()Ljava/lang/String;")?,
        1,
        1,
    )?;
    code.local(0x3a, slot, 1, 0)?;
    for (i, expected) in consumes.iter().enumerate() {
        code.local(0x19, slot, 0, 1)?;
        if let Some(prefix) = expected.strip_suffix('*') {
            code.op(&[0x04, 0x03], 0, 2)?;
            literal(pool, code, prefix)?;
            code.op(&[0x03], 0, 1)?;
            code.indexed(
                0x13,
                pool.integer(prefix.encode_utf16().count() as i32)?,
                0,
                1,
            )?;
            code.indexed(
                0xb6,
                pool.member(10, STRING, "regionMatches", "(ZILjava/lang/String;II)Z")?,
                6,
                1,
            )?;
        } else {
            literal(pool, code, expected)?;
            code.indexed(
                0xb6,
                pool.member(10, STRING, "equalsIgnoreCase", "(Ljava/lang/String;)Z")?,
                2,
                1,
            )?;
        }
        if i > 0 {
            code.op(&[0x80], 2, 1)?;
        }
    }
    emit_if(code, locals, 0x99, 1, |c| status(pool, c, 415))
}

// A one-element array distinguishes a selected reader returning null from
// the absence of a reader. In the latter case the stream is still untouched.
pub(super) fn read_provider(
    pool: &mut Pool,
    code: &mut Code,
    locals: &mut Vec<VerificationType>,
    endpoint: &super::Endpoint,
    method: u16,
) -> Result<Option<u16>> {
    let Some((index, kind)) = endpoint.inputs.iter().enumerate().find_map(|(i, arg)| {
        if let Input::Body(kind) = &arg.input {
            Some((i, *kind))
        } else {
            None
        }
    }) else {
        return read(pool, code, locals, &endpoint.inputs);
    };
    let media = request_text(
        pool,
        code,
        locals,
        "getContentType",
        "application/octet-stream",
    )?;
    code.op(&[0x2b], 0, 1)?;
    code.indexed(0xb2, method, 0, 1)?;
    code.indexed(0x13, pool.integer(index as i32)?, 0, 1)?;
    code.local(0x19, media, 0, 1)?;
    code.indexed(0xb8, pool.member(10, "unjw/internal/ArchiveServletRequest", "readRestEntity",
        "(Ljakarta/servlet/http/HttpServletRequest;Ljava/lang/reflect/Method;ILjava/lang/String;)[Ljava/lang/Object;")?, 4, 1)?;
    let result = locals.len() as u16;
    code.local(0x3a, result, 1, 0)?;
    locals.push(VerificationType::Object(pool.class("[Ljava/lang/Object;")?));
    let body = locals.len() as u16;
    let ty = &endpoint.validation.types[index];
    let owner = ty
        .strip_prefix('L')
        .and_then(|s| s.strip_suffix(';'))
        .unwrap_or(ty);
    let class = pool.class(owner)?;
    code.op(&[0x01], 0, 1)?;
    code.local(0x3a, body, 1, 0)?;
    locals.push(VerificationType::Object(class));
    code.local(0x19, result, 0, 1)?;
    emit_if(code, locals, 0xc7, 1, |c| {
        c.local(0x19, result, 0, 1)?;
        c.op(&[0x03], 0, 1)?;
        c.op(&[0x32], 2, 1)?;
        c.indexed(0xc0, class, 1, 1)?;
        c.local(0x3a, body, 1, 0)
    })?;
    code.local(0x19, result, 0, 1)?;
    let mut nested = locals.clone();
    emit_if(code, locals, 0xc6, 1, |c| {
        if kind == Entity::Custom {
            return status(pool, c, 415);
        }
        let slot = read(pool, c, &mut nested, &endpoint.inputs)?.unwrap();
        c.local(0x19, slot, 0, 1)?;
        c.local(0x3a, body, 1, 0)
    })?;
    Ok(Some(body))
}

// Consume the stream once, before Servlet parameter lookup can parse a form body.
pub(super) fn read(
    pool: &mut Pool,
    code: &mut Code,
    locals: &mut Vec<VerificationType>,
    inputs: &[Binding],
) -> Result<Option<u16>> {
    let Some(kind) = inputs.iter().find_map(|binding| match &binding.input {
        Input::Part(..) => Some(Entity::Parts),
        Input::Body(kind) => Some(*kind),
        _ => None,
    }) else {
        return Ok(None);
    };
    if kind == Entity::Text {
        let charset = request_text(pool, code, locals, "getCharacterEncoding", "UTF-8")?;
        code.indexed(0xbb, pool.class(STRING)?, 0, 1)?;
        code.op(&[0x59], 1, 2)?;
        read_bytes(pool, code)?;
        code.local(0x19, charset, 0, 1)?;
        code.indexed(
            0xb7,
            pool.member(10, STRING, "<init>", "([BLjava/lang/String;)V")?,
            3,
            0,
        )?;
    } else if kind == Entity::Parts {
        let media = request_text(pool, code, locals, "getContentType", "")?;
        read_bytes(pool, code)?;
        code.local(0x19, media, 0, 1)?;
        code.indexed(
            0xb8,
            pool.member(
                10,
                PARTS,
                "readParts",
                "([BLjava/lang/String;)Ljava/util/List;",
            )?,
            2,
            1,
        )?;
    } else if kind == Entity::Bytes {
        read_bytes(pool, code)?;
    } else {
        input_stream(pool, code)?;
        code.indexed(
            0xb8,
            pool.member(
                10,
                "jakarta/json/Json",
                "createReader",
                "(Ljava/io/InputStream;)Ljakarta/json/JsonReader;",
            )?,
            1,
            1,
        )?;
        let read = match kind {
            Entity::JsonObject => "readObject",
            Entity::JsonArray => "readArray",
            Entity::JsonStructure => "read",
            Entity::JsonValue => "readValue",
            _ => unreachable!(),
        };
        code.op(&[0x59], 1, 2)?;
        interface(
            code,
            pool.member(
                11,
                "jakarta/json/JsonReader",
                read,
                &format!("()L{};", kind.class()),
            )?,
            1,
            1,
        )?;
        code.op(&[0x5f], 2, 2)?;
        interface(
            code,
            pool.member(11, "jakarta/json/JsonReader", "close", "()V")?,
            1,
            0,
        )?;
    }
    let slot = locals.len() as u16;
    code.local(0x3a, slot, 1, 0)?;
    locals.push(VerificationType::Object(pool.class(kind.class())?));
    if kind == Entity::Parts {
        code.local(0x19, slot, 0, 1)?;
        emit_if(code, locals, 0xc6, 1, |c| status(pool, c, 400))?;
    }
    Ok(Some(slot))
}

fn input_stream(pool: &mut Pool, code: &mut Code) -> Result<()> {
    code.op(&[0x2b], 0, 1)?;
    interface(
        code,
        pool.member(
            11,
            REQ,
            "getInputStream",
            "()Ljakarta/servlet/ServletInputStream;",
        )?,
        1,
        1,
    )
}

fn read_bytes(pool: &mut Pool, code: &mut Code) -> Result<()> {
    input_stream(pool, code)?;
    code.indexed(
        0xb6,
        pool.member(
            10,
            "jakarta/servlet/ServletInputStream",
            "readAllBytes",
            "()[B",
        )?,
        1,
        1,
    )
}

pub(super) fn write(pool: &mut Pool, code: &mut Code, slot: u16, kind: Entity) -> Result<()> {
    if !matches!(kind, Entity::Text | Entity::Bytes) {
        code.op(&[0x2c], 0, 1)?;
        interface(
            code,
            pool.member(
                11,
                RES,
                "getOutputStream",
                "()Ljakarta/servlet/ServletOutputStream;",
            )?,
            1,
            1,
        )?;
        code.indexed(
            0xb8,
            pool.member(
                10,
                "jakarta/json/Json",
                "createWriter",
                "(Ljava/io/OutputStream;)Ljakarta/json/JsonWriter;",
            )?,
            1,
            1,
        )?;
        code.op(&[0x59], 1, 2)?;
        code.local(0x19, slot, 0, 1)?;
        let descriptor = if kind == Entity::JsonValue {
            "(Ljakarta/json/JsonValue;)V"
        } else {
            "(Ljakarta/json/JsonStructure;)V"
        };
        interface(
            code,
            pool.member(11, "jakarta/json/JsonWriter", "write", descriptor)?,
            2,
            0,
        )?;
        return interface(
            code,
            pool.member(11, "jakarta/json/JsonWriter", "close", "()V")?,
            1,
            0,
        );
    }
    let (getter, result, owner, descriptor) = if kind == Entity::Bytes {
        (
            "getOutputStream",
            "()Ljakarta/servlet/ServletOutputStream;",
            "jakarta/servlet/ServletOutputStream",
            "([B)V",
        )
    } else {
        (
            "getWriter",
            "()Ljava/io/PrintWriter;",
            "java/io/PrintWriter",
            "(Ljava/lang/String;)V",
        )
    };
    code.op(&[0x2c], 0, 1)?;
    interface(code, pool.member(11, RES, getter, result)?, 1, 1)?;
    code.local(0x19, slot, 0, 1)?;
    code.indexed(0xb6, pool.member(10, owner, "write", descriptor)?, 2, 0)
}
