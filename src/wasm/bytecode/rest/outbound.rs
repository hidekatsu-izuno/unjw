//! Adapt a REST response to the servlet chain that handled the request.
//! Calling the servlet interfaces also preserves application response wrappers.
use super::*;
use crate::wasm::bytecode::{concat::word, documents::virtual_call, link::NULL_REF};
use W::*;

const REST: &str = "jakarta/ws/rs/core/Response";
const HTTP: &str = "jakarta/servlet/http/HttpServletResponse";
const RES: &str = "jakarta/servlet/ServletResponse";
const OBJ: &str = "()Ljava/lang/Object;";
const E: BlockType = BlockType::Empty;
const BODY: u32 = 10;
const ENTRIES: u32 = 11;
const ENTRY: u32 = 5;
const KEY: u32 = 6;
const VALUES: u32 = 7;
const VALUE: u32 = 8;
const STATUS: u32 = 9;

fn call<R: Read + Seek>(
    owner: &str,
    name: &str,
    desc: &str,
    l: &mut Linker<R>,
) -> Result<W<'static>> {
    Ok(Call(virtual_call(builtin(owner), name, desc, l)?))
}

fn iterate<R: Read + Seek>(slot: u32, l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    c.extend([
        call(
            "java/lang/Iterable",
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
        call("java/util/Iterator", "next", OBJ, l)?,
    ]);
    Ok(())
}

pub(in crate::wasm::bytecode) fn emit<R: Read + Seek>(
    id: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    // 0 Response, 1 HttpServletResponse, 2 negotiated media type,
    // 3 resource Method, 4 whether the entity was returned directly.
    c.extend([
        LocalGet(1),
        LocalGet(0),
        call(REST, "getStatus", "()I", l)?,
        LocalTee(STATUS),
        call(HTTP, "setStatus", "(I)V", l)?,
    ]);
    let writers = part::providers::servlet_writers(l);
    if writers {
        use super::{client::provider::SETTINGS, server::writers};
        use crate::wasm::bytecode::instant::static_call;
        c.extend([Block(E), LocalGet(STATUS), I32Const(200), I32LtS, BrIf(0)]);
        for status in [204, 205, 304] {
            c.extend([LocalGet(STATUS), I32Const(status), I32Eq, BrIf(0)]);
        }
        c.extend([
            LocalGet(0),
            call(REST, "getEntity", OBJ, l)?,
            LocalTee(BODY),
            RefIsNull,
            BrIf(0),
            I32Const(part::providers::servlet_kind(0, l)),
            Call(static_call(
                id,
                builtin(SETTINGS),
                "partProviders",
                part::providers::FACTORY,
                l,
            )?),
            LocalSet(12),
        ]);
        writers::encode_response(
            id,
            writers::ResponseSlots {
                providers: 12,
                intercept: false,
                filtered: false,
                response: 0,
                body: BODY,
                selected: 2,
                scratch: 13,
                resource: 3,
                direct: 4,
            },
            l,
            c,
        )?;
        c.push(End);
    }
    c.extend([
        LocalGet(0),
        call(
            REST,
            "getStringHeaders",
            "()Ljakarta/ws/rs/core/MultivaluedMap;",
            l,
        )?,
        call("java/util/Map", "entrySet", "()Ljava/util/Set;", l)?,
    ]);
    iterate(ENTRIES, l, c)?;
    c.extend([
        LocalTee(ENTRY),
        call("java/util/Map$Entry", "getKey", OBJ, l)?,
        LocalSet(KEY),
        LocalGet(ENTRY),
        call("java/util/Map$Entry", "getValue", OBJ, l)?,
    ]);
    iterate(VALUES, l, c)?;
    // Let the servlet transport frame the final bytes. Content-Type must
    // reach setContentType so servlet writers observe the specified charset.
    let same = call(
        "java/lang/String",
        "equalsIgnoreCase",
        "(Ljava/lang/String;)Z",
        l,
    )?;
    c.push(LocalSet(VALUE));
    for header in ["Content-Length", "Transfer-Encoding", "Connection"] {
        c.extend([LocalGet(KEY), Call(word(header, l)), same.clone(), BrIf(0)]);
    }
    c.extend([
        LocalGet(KEY),
        Call(word("Content-Type", l)),
        same,
        If(E),
        LocalGet(1),
        LocalGet(VALUE),
        call(RES, "setContentType", "(Ljava/lang/String;)V", l)?,
        RefNull(NULL_REF),
        LocalSet(2),
        Else,
        LocalGet(1),
        LocalGet(KEY),
        LocalGet(VALUE),
        call(
            HTTP,
            "addHeader",
            "(Ljava/lang/String;Ljava/lang/String;)V",
            l,
        )?,
        End,
        Br(0),
        End,
        End,
        Br(0),
        End,
        End,
    ]);
    if !writers {
        for status in [204, 205, 304] {
            c.extend([
                LocalGet(STATUS),
                I32Const(status),
                I32Eq,
                If(E),
                Return,
                End,
            ]);
        }
        c.extend([
            LocalGet(STATUS),
            I32Const(200),
            I32LtS,
            If(E),
            Return,
            End,
            LocalGet(0),
            call(REST, "getEntity", OBJ, l)?,
            LocalSet(BODY),
        ]);
    }
    c.extend([
        LocalGet(BODY),
        RefIsNull,
        If(E),
        Return,
        End,
        LocalGet(2),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(1),
        LocalGet(2),
        call(RES, "setContentType", "(Ljava/lang/String;)V", l)?,
        End,
    ]);
    unwrap_entity(BODY, l, c)?;
    if l.classes.may_use_rest_multipart() {
        use super::client::provider::{SETTINGS, multipart};
        use crate::wasm::bytecode::instant::static_call;
        multipart::is_list(BODY, l, c);
        c.extend([
            If(E),
            LocalGet(0),
            call(REST, "getMediaType", "()Ljakarta/ws/rs/core/MediaType;", l)?,
            LocalTee(VALUE),
            RefIsNull,
            I32Eqz,
            If(E),
            LocalGet(BODY),
            LocalGet(VALUE),
            LocalGet(0),
            call(
                REST,
                "getHeaders",
                "()Ljakarta/ws/rs/core/MultivaluedMap;",
                l,
            )?,
            Call(static_call(
                id,
                builtin(SETTINGS),
                "encodeParts",
                multipart::ENCODE,
                l,
            )?),
            LocalSet(BODY),
            LocalGet(1),
            LocalGet(0),
            Call(word("Content-Type", l)),
            call(
                REST,
                "getHeaderString",
                "(Ljava/lang/String;)Ljava/lang/String;",
                l,
            )?,
            call(RES, "setContentType", "(Ljava/lang/String;)V", l)?,
            End,
            End,
        ]);
    }
    let output = call(
        RES,
        "getOutputStream",
        "()Ljakarta/servlet/ServletOutputStream;",
        l,
    )?;
    c.extend([
        LocalGet(BODY),
        RefTestNonNull(wasm_encoder::HeapType::Concrete(l.classes.load("[B")?)),
        If(E),
        LocalGet(1),
        output.clone(),
        LocalGet(BODY),
        call("java/io/OutputStream", "write", "([B)V", l)?,
        Return,
        End,
    ]);
    let stream = "jakarta/ws/rs/core/StreamingOutput";
    let ty = l.classes.load_builtin(builtin(stream));
    c.push(LocalGet(BODY));
    l.type_test(ty, c);
    c.extend([
        If(E),
        LocalGet(BODY),
        LocalGet(1),
        output,
        call(stream, "write", "(Ljava/io/OutputStream;)V", l)?,
        Return,
        End,
    ]);
    for ty in ["java/lang/String", "jakarta/json/JsonValue"] {
        let id = l.classes.load_builtin(builtin(ty));
        c.push(LocalGet(BODY));
        l.type_test(id, c);
        c.extend([
            If(E),
            LocalGet(1),
            call(RES, "getWriter", "()Ljava/io/PrintWriter;", l)?,
            LocalGet(BODY),
        ]);
        if ty != "java/lang/String" {
            c.push(Call(l.object_to_string()?));
        }
        c.extend([
            call("java/io/PrintWriter", "write", "(Ljava/lang/String;)V", l)?,
            Return,
            End,
        ]);
    }
    // No registered MessageBodyWriter for this entity.
    c.extend([
        LocalGet(1),
        I32Const(500),
        call(HTTP, "sendError", "(I)V", l)?,
    ]);
    let mut locals = vec![PAYLOAD; 4];
    locals.extend([ValType::I32, PAYLOAD, PAYLOAD]);
    if writers {
        locals.extend([PAYLOAD; 8]);
    }
    Ok(locals)
}

pub(super) fn unwrap_entity<R: Read + Seek>(
    body: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let generic = "jakarta/ws/rs/core/GenericEntity";
    let ty = l.classes.load_builtin(builtin(generic));
    c.push(LocalGet(body));
    l.type_test(ty, c);
    c.extend([
        If(E),
        LocalGet(body),
        call(generic, "getEntity", OBJ, l)?,
        LocalSet(body),
        End,
    ]);
    Ok(())
}
