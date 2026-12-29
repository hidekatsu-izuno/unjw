//! Per-invocation contexts. proceed() advances the iterator, so a nested
//! call can change the type, entity or stream before provider selection.
use super::*;
use bodies::{ARGS, READER, SIG, WRITER};

pub(in crate::wasm::bytecode::rest) const READ: &str = "jakarta/ws/rs/ext/ReaderInterceptor";
pub(in crate::wasm::bytecode::rest) const WRITE: &str = "jakarta/ws/rs/ext/WriterInterceptor";
pub(super) const COMMON: &str = "jakarta/ws/rs/ext/InterceptorContext";
pub(in crate::wasm::bytecode::rest) const IN: &str =
    "jakarta/ws/rs/ext/ReaderInterceptorContext$Unjw";
pub(in crate::wasm::bytecode::rest) const OUT: &str =
    "jakarta/ws/rs/ext/WriterInterceptorContext$Unjw";
pub(in crate::wasm::bytecode::rest) const IN_API: &str =
    "jakarta/ws/rs/ext/ReaderInterceptorContext";
pub(in crate::wasm::bytecode::rest) const OUT_API: &str =
    "jakarta/ws/rs/ext/WriterInterceptorContext";
const ITER: &str = "java/util/Iterator";
const MULTI: &str = "jakarta/ws/rs/core/MultivaluedMap";
pub(in crate::wasm::bytecode::rest) const PROPERTIES: u32 = 0;
const RAW: u32 = 1;
const GENERIC: u32 = 2;
const ANNS: u32 = 3;
const MIME: u32 = 4;
const HEADERS: u32 = 5;
pub(in crate::wasm::bytecode::rest) const STREAM: u32 = 6;
const VALUE: u32 = 7;
pub(in crate::wasm::bytecode::rest) const PROVIDERS: u32 = 8;
pub(in crate::wasm::bytecode::rest) const CHAIN: u32 = 9;

pub(super) fn emit<R: Read + Seek>(
    read: bool,
    name: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let slot = match name {
        "getProperty" | "hasProperty" | "setProperty" | "removeProperty" | "getPropertyNames" => {
            return filters::property(id, PROPERTIES, name, l, c);
        }
        "getAnnotations" | "setAnnotations" => ANNS,
        "getType" | "setType" => RAW,
        "getGenericType" | "setGenericType" => GENERIC,
        "getMediaType" | "setMediaType" => MIME,
        "getHeaders" => HEADERS,
        "getEntity" | "setEntity" => VALUE,
        "getInputStream" | "getOutputStream" | "setInputStream" | "setOutputStream" => STREAM,
        "proceed" => return proceed(read, id, l, c),
        _ => anyhow::bail!("unknown REST interceptor operation {name}"),
    };
    if name.starts_with("set") {
        if matches!(slot, ANNS | STREAM) {
            nonnull_with(1, INVALID, l, c);
        }
        put(id, slot, [LocalGet(1)], c);
        if slot == MIME && !read {
            field(id, HEADERS, 0, c);
            c.extend([
                literal("Content-Type", l),
                LocalGet(1),
                v(
                    MULTI,
                    "putSingle",
                    "(Ljava/lang/Object;Ljava/lang/Object;)V",
                    l,
                )?,
            ]);
        }
    } else {
        field(id, slot, 0, c);
    }
    Ok(vec![])
}

fn proceed<R: Read + Seek>(
    read: bool,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    field(id, CHAIN, 0, c);
    c.extend([
        LocalTee(1),
        v(ITER, "hasNext", "()Z", l)?,
        If(EMPTY),
        LocalGet(1),
        v(ITER, "next", NO_ARGS, l)?,
        LocalGet(0),
        if read {
            v(
                READ,
                "aroundReadFrom",
                &format!("(L{IN_API};)Ljava/lang/Object;"),
                l,
            )?
        } else {
            v(WRITE, "aroundWriteTo", &format!("(L{OUT_API};)V"), l)?
        },
        Return,
        End,
    ]);
    field(id, PROVIDERS, 0, c);
    c.extend([LocalTee(1), RefIsNull, I32Eqz, If(EMPTY), LocalGet(1)]);
    for i in RAW..=MIME {
        field(id, i, 0, c);
    }
    c.extend([
        Call(static_call(
            id,
            builtin(SETTINGS),
            if read { "findReader" } else { "findWriter" },
            SIG,
            l,
        )?),
        LocalTee(1),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
        LocalGet(1),
    ]);
    if !read {
        field(id, VALUE, 0, c);
    }
    for i in RAW..=STREAM {
        field(id, i, 0, c);
    }
    c.extend([
        if read {
            v(
                READER,
                "readFrom",
                &format!("({ARGS}L{MULTI};Ljava/io/InputStream;)Ljava/lang/Object;"),
                l,
            )?
        } else {
            v(
                WRITER,
                "writeTo",
                &format!("(Ljava/lang/Object;{ARGS}L{MULTI};Ljava/io/OutputStream;)V"),
                l,
            )?
        },
        Return,
        End,
        End,
    ]);
    field(id, MIME, 0, c);
    c.push(LocalSet(2));
    field(id, STREAM, 0, c);
    if !read {
        field(id, VALUE, 0, c);
        c.push(LocalSet(1));
        let parts = l.classes.may_use_rest_multipart();
        if parts {
            multipart::is_list(1, l, c);
            c.extend([If(EMPTY), LocalGet(1), LocalGet(2)]);
            field(id, HEADERS, 0, c);
            c.extend([
                Call(static_call(
                    id,
                    builtin(SETTINGS),
                    "encodeParts",
                    multipart::ENCODE,
                    l,
                )?),
                LocalSet(1),
                Else,
            ]);
        }
        c.push(LocalGet(1));
        transport::encode(1, 2, l, c)?;
        if parts {
            c.push(End);
        }
        c.extend([LocalGet(1), v("java/io/OutputStream", "write", "([B)V", l)?]);
        return Ok(vec![PAYLOAD; 2]);
    }
    c.push(LocalSet(1));
    let input = l.classes.load_builtin(Builtin::InputStream);
    field(id, RAW, 0, c);
    c.extend([
        Call(l.class_mirror(input).1),
        RefEq,
        If(EMPTY),
        LocalGet(1),
        Return,
        End,
    ]);
    if l.classes.may_use_rest_multipart() {
        let list = l.classes.load_builtin(builtin("java/util/List"));
        field(id, RAW, 0, c);
        c.extend([Call(l.class_mirror(list).1), RefEq, If(EMPTY)]);
        field(id, GENERIC, 0, c);
        c.extend([Call(l.class_mirror(list).1), RefEq, I32Eqz, If(EMPTY)]);
        field(id, GENERIC, 0, c);
        multipart::is_parts_type(l, c)?;
        c.extend([I32Eqz, If(EMPTY)]);
        throw(builtin("jakarta/ws/rs/ProcessingException"), l, c);
        c.extend([End, End]);
        part::read_bytes(1, 4, l, c)?;
        c.extend([
            LocalGet(4),
            LocalGet(2),
            Call(static_call(
                id,
                builtin(SETTINGS),
                "decodeParts",
                multipart::DECODE,
                l,
            )?),
            Return,
            End,
        ]);
    }
    let bytes = l.classes.load("[B")?;
    let (string, string_init) = constructor(id, Builtin::String, "([BLjava/lang/String;)V", l)?;
    field(id, RAW, 0, c);
    c.extend([
        LocalTee(3),
        Call(l.class_mirror(bytes).1),
        RefEq,
        LocalGet(3),
        Call(l.class_mirror(string).1),
        RefEq,
        I32Or,
        I32Eqz,
        If(EMPTY),
    ]);
    // Reader contexts have no entity. The server stores the original
    // parameter class here to distinguish HTTP 415 from a client failure.
    field(id, VALUE, 0, c);
    c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
    let (error, init) = constructor(id, builtin("jakarta/ws/rs/NotSupportedException"), "()V", l)?;
    c.extend([
        StructNewDefault(error),
        LocalTee(3),
        Call(init),
        LocalGet(3),
        Throw(crate::wasm::bytecode::exceptions::TAG),
        End,
    ]);
    throw(builtin("jakarta/ws/rs/ProcessingException"), l, c);
    c.push(End);
    part::read_bytes(1, 4, l, c)?;
    c.extend([
        LocalGet(3),
        Call(l.class_mirror(string).1),
        RefEq,
        If(REF),
        StructNewDefault(string),
        LocalTee(3),
        LocalGet(4),
    ]);
    part::charset(2, l, c)?;
    c.extend([Call(string_init), LocalGet(3), Else, LocalGet(4), End]);
    Ok(vec![
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::Ref(wasm_encoder::RefType::EXTERNREF),
        ValType::I32,
    ])
}
