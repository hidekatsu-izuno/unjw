//! Resolve the erased provider type and media declarations once at conversion.
//! The live target still selects the instances and their priority order.
use super::*;
use crate::java::classfile::AnnotationValue;
pub(in crate::wasm::bytecode::rest) const READER: &str = "jakarta/ws/rs/ext/MessageBodyReader";
pub(in crate::wasm::bytecode::rest) const SIG: &str = "(Ljava/util/List;Ljava/lang/Class;Ljava/lang/reflect/Type;[Ljava/lang/annotation/Annotation;Ljakarta/ws/rs/core/MediaType;)Ljava/lang/Object;";
pub(in crate::wasm::bytecode::rest) const WRITER: &str = "jakarta/ws/rs/ext/MessageBodyWriter";
const GENERIC: &str = "jakarta/ws/rs/core/GenericEntity";
const CLASS: &str = "java/lang/Class";
const MULTI: &str = "jakarta/ws/rs/core/MultivaluedMap";
pub(in crate::wasm::bytecode::rest) const ARGS: &str = "Ljava/lang/Class;Ljava/lang/reflect/Type;[Ljava/lang/annotation/Annotation;Ljakarta/ws/rs/core/MediaType;";
pub(super) const BYTES: u32 = 23;
const LIST: u32 = 24;
const VALUE: u32 = 25;
const RAW: u32 = 26;
const TYPE: u32 = 27;
const ANNS: u32 = 28;
const MIME: u32 = 29;
const ITEM: u32 = 30;
const STREAM: u32 = filters::STREAM;
const HEAD: u32 = 31;
const CHAIN: u32 = 32;

fn media<R: Read + Seek>(
    owner: &str,
    reader: bool,
    l: &mut Linker<R>,
) -> Result<Vec<(i32, String)>> {
    let mut entries = Vec::new();
    if let Some(file) = l.classes.bean_file(owner) {
        for annotation in file.runtime_annotations(|d| {
            d == if reader {
                "Ljakarta/ws/rs/Consumes;"
            } else {
                "Ljakarta/ws/rs/Produces;"
            }
        })? {
            if let Some(AnnotationValue::Array(values)) = annotation.elements.get("value") {
                for value in values {
                    if let AnnotationValue::String(units) = value {
                        let name = String::from_utf16_lossy(units);
                        let ty = name.split(';').next().unwrap_or_default().trim();
                        let rank = if ty.starts_with('*') {
                            2
                        } else if ty.ends_with("/*") {
                            1
                        } else {
                            0
                        };
                        entries.push((rank, name));
                    }
                }
            }
        }
    }
    if entries.is_empty() {
        entries.push((2, "*/*".into()));
    }
    entries.sort_unstable();
    Ok(entries)
}

pub(super) fn prepare<R: Read + Seek>(
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let intercept = l.classes.may_supply_spi(interceptors::WRITE);
    let parts = l.classes.may_use_rest_multipart();
    if !parts && !intercept && !l.classes.may_supply_spi(WRITER) {
        return Ok(vec![]);
    }
    let conf = l.classes.load_builtin(builtin(SETTINGS));
    c.extend([Block(EMPTY), LocalGet(filters::BODY), RefIsNull, BrIf(0)]);
    if intercept {
        field(conf, registry::WRITE_CHAIN, filters::CFG, c);
        c.push(LocalSet(CHAIN));
    }
    field(conf, registry::WRITERS, filters::CFG, c);
    let generic = l.classes.load_builtin(builtin(GENERIC));
    let class = v("java/lang/Object", "getClass", "()Ljava/lang/Class;", l)?;
    c.push(LocalSet(LIST));
    if !parts {
        c.extend([
            LocalGet(LIST),
            RefIsNull,
            LocalGet(CHAIN),
            RefIsNull,
            I32And,
            BrIf(0),
        ]);
    }
    c.extend([
        LocalGet(filters::BODY),
        v(ENTITY, "getEntity", NO_ARGS, l)?,
        LocalTee(VALUE),
        RefIsNull,
        BrIf(0),
        LocalGet(VALUE),
    ]);
    l.type_test(generic, c);
    c.extend([
        If(EMPTY),
        LocalGet(VALUE),
        v(GENERIC, "getRawType", "()Ljava/lang/Class;", l)?,
        LocalSet(RAW),
        LocalGet(VALUE),
        v(GENERIC, "getType", "()Ljava/lang/reflect/Type;", l)?,
        LocalSet(TYPE),
        LocalGet(VALUE),
        v(GENERIC, "getEntity", NO_ARGS, l)?,
        LocalSet(VALUE),
        Else,
        LocalGet(VALUE),
        class.clone(),
        LocalTee(RAW),
        LocalSet(TYPE),
        End,
        LocalGet(filters::BODY),
        v(
            ENTITY,
            "getAnnotations",
            "()[Ljava/lang/annotation/Annotation;",
            l,
        )?,
        LocalSet(ANNS),
        LocalGet(filters::BODY),
        v(
            ENTITY,
            "getMediaType",
            "()Ljakarta/ws/rs/core/MediaType;",
            l,
        )?,
        LocalSet(MIME),
        LocalGet(CHAIN),
        RefIsNull,
        If(EMPTY),
        LocalGet(LIST),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
        LocalGet(LIST),
        LocalGet(RAW),
        LocalGet(TYPE),
        LocalGet(ANNS),
        LocalGet(MIME),
        Call(static_call(id, builtin(SETTINGS), "findWriter", SIG, l)?),
        LocalSet(ITEM),
        End,
        LocalGet(ITEM),
        RefIsNull,
    ]);
    if parts {
        multipart::is_list(VALUE, l, c);
        c.extend([I32Eqz, I32And]);
    }
    c.extend([BrIf(1), End]);
    write(id, intercept, parts, l, c)?;
    c.push(End);
    Ok(vec![PAYLOAD; (CHAIN - BYTES + 1) as usize])
}

// Interceptors share request properties, without retaining the request
// or its HTTP client after the response has been delivered.
fn properties<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.extend([
        LocalGet(filters::REQ),
        v(
            filters::REQ_API,
            "getPropertyNames",
            "()Ljava/util/Collection;",
            l,
        )?,
        Drop,
    ]);
    let req = l.classes.load_builtin(builtin(filters::IN));
    field(req, 6, filters::REQ, c);
    Ok(())
}
pub(super) fn attach<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let intercept = l.classes.may_supply_spi(interceptors::READ);
    if !intercept && !l.classes.may_supply_spi(READER) {
        return Ok(());
    }
    let conf = l.classes.load_builtin(builtin(SETTINGS));
    let response = l
        .classes
        .load_builtin(builtin(crate::wasm::bytecode::rest::response::RESPONSE));
    // A response filter can rebuild the response, replacing its stream.
    // A foreign response supplied by abortWith owns its own readEntity.
    c.push(LocalGet(filters::RESULT));
    l.type_test(response, c);
    c.extend([If(EMPTY), LocalGet(filters::RESULT), cast(response)]);
    if intercept {
        field(conf, registry::READ_CHAIN, filters::CFG, c);
        c.extend([LocalTee(filters::SINK), RefIsNull, I32Eqz, If(REF)]);
        properties(l, c)?;
        c.extend(std::iter::repeat_n(NULL, 7));
        field(conf, registry::READERS, filters::CFG, c);
        c.extend([LocalGet(filters::SINK), new(interceptors::IN, l), Else]);
    }
    field(conf, registry::READERS, filters::CFG, c);
    if intercept {
        c.push(End);
    }
    c.push(StructSet {
        struct_type_index: response,
        field_index: crate::wasm::bytecode::rest::response::READERS,
    });
    c.push(End);
    Ok(())
}

pub(super) fn select<R: Read + Seek>(
    reader: bool,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    const LIST: u32 = 0;
    const RAW: u32 = 1;
    const TYPE: u32 = 2;
    const ANNS: u32 = 3;
    const MIME: u32 = 4;
    const CURRENT: u32 = 5;
    const PARENT: u32 = 6;
    const ITEM: u32 = 7;
    const RANK: u32 = 8;
    const INDEX: u32 = 9;
    let api = if reader { READER } else { WRITER };
    let candidates = crate::wasm::bytecode::rest::contracts::candidates(api, l);
    let class = v("java/lang/Object", "getClass", "()Ljava/lang/Class;", l)?;
    c.extend([LocalGet(RAW), LocalSet(CURRENT), Loop(EMPTY)]);
    // Readers use media specificity and priority. Writers first traverse
    // the entity hierarchy from the actual class towards Object.
    if !reader {
        c.extend([
            LocalGet(CURRENT),
            v(CLASS, "getSuperclass", "()Ljava/lang/Class;", l)?,
            LocalSet(PARENT),
        ]);
    }
    c.extend([
        I32Const(0),
        LocalSet(RANK),
        Loop(EMPTY),
        I32Const(0),
        LocalSet(INDEX),
        Block(EMPTY),
        Loop(EMPTY),
        LocalGet(INDEX),
        LocalGet(LIST),
        v("java/util/List", "size", "()I", l)?,
        I32GeU,
        BrIf(1),
        LocalGet(LIST),
        LocalGet(INDEX),
        v("java/util/List", "get", "(I)Ljava/lang/Object;", l)?,
        LocalSet(ITEM),
        LocalGet(INDEX),
        I32Const(1),
        I32Add,
        LocalSet(INDEX),
        Block(EMPTY),
    ]);
    let assign = v(CLASS, "isAssignableFrom", "(Ljava/lang/Class;)Z", l)?;
    for (_, owner, ty) in candidates.iter() {
        let names = media(owner, reader, l)?;
        let provider = l.classes.load(owner)?;
        let arg = l.classes.load(ty)?;
        // Match at the last superclass that still implements the contract.
        // A provider with several compatible media types is asked only once.
        c.extend([
            LocalGet(ITEM),
            class.clone(),
            Call(l.class_mirror(provider).1),
            RefEq,
            If(EMPTY),
            Call(l.class_mirror(arg).1),
            LocalGet(CURRENT),
            assign.clone(),
            I32Eqz,
            BrIf(2),
            LocalGet(PARENT),
            RefIsNull,
            I32Eqz,
            If(EMPTY),
            Call(l.class_mirror(arg).1),
            LocalGet(PARENT),
            assign.clone(),
            BrIf(3),
            End,
        ]);
        for (rank, name) in names {
            if rank != 2 {
                c.extend([
                    LocalGet(MIME),
                    RefIsNull,
                    I32Eqz,
                    If(BlockType::Result(ValType::I32)),
                    LocalGet(MIME),
                    literal(&name, l),
                    Call(static_call(
                        id,
                        builtin(MEDIA),
                        "valueOf",
                        "(Ljava/lang/String;)Ljakarta/ws/rs/core/MediaType;",
                        l,
                    )?),
                    v(
                        MEDIA,
                        "isCompatible",
                        "(Ljakarta/ws/rs/core/MediaType;)Z",
                        l,
                    )?,
                    Else,
                    I32Const(0),
                    End,
                ]);
            } else {
                c.push(I32Const(1));
            }
            c.extend([
                If(EMPTY),
                LocalGet(RANK),
                I32Const(rank),
                I32Eq,
                BrIf(2),
                Br(3),
                End,
            ]);
        }
        c.push(End);
    }
    c.extend([
        Br(1),
        End,
        LocalGet(ITEM),
        LocalGet(RAW),
        LocalGet(TYPE),
        LocalGet(ANNS),
        LocalGet(MIME),
        v(
            api,
            if reader { "isReadable" } else { "isWriteable" },
            &format!("({ARGS})Z"),
            l,
        )?,
        I32Eqz,
        BrIf(0),
    ]);
    c.extend([
        LocalGet(ITEM),
        Return,
        End,
        End,
        LocalGet(RANK),
        I32Const(1),
        I32Add,
        LocalTee(RANK),
        I32Const(3),
        I32LtU,
        BrIf(0),
        End,
        LocalGet(PARENT),
        LocalTee(CURRENT),
        RefIsNull,
        I32Eqz,
        BrIf(0),
        End,
        NULL,
    ]);
    Ok(vec![PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, ValType::I32])
}

fn write<R: Read + Seek>(
    id: u32,
    intercept: bool,
    parts: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let stream = "java/io/ByteArrayOutputStream";
    let (ty, init) = constructor(id, builtin(stream), "()V", l)?;
    c.extend([
        LocalGet(filters::HEADERS),
        Call(static_call(
            id,
            builtin(RESPONSE),
            "fromResponse",
            filters::FROM,
            l,
        )?),
        v(RB, "build", filters::BUILD, l)?,
        LocalTee(filters::HEADERS),
        v(
            RESPONSE,
            "getHeaders",
            "()Ljakarta/ws/rs/core/MultivaluedMap;",
            l,
        )?,
        LocalSet(HEAD),
        LocalGet(MIME),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
        LocalGet(HEAD),
        literal("Content-Type", l),
        LocalGet(MIME),
        v(
            MULTI,
            "putSingle",
            "(Ljava/lang/Object;Ljava/lang/Object;)V",
            l,
        )?,
        End,
    ]);
    // With no wrapper or interceptor, pass the encoded array directly
    // to the HTTP publisher. A filter may have already written a prefix.
    if parts {
        c.extend([
            LocalGet(ITEM),
            RefIsNull,
            LocalGet(CHAIN),
            RefIsNull,
            I32And,
            If(EMPTY),
            LocalGet(VALUE),
            LocalGet(MIME),
            LocalGet(HEAD),
            Call(static_call(
                id,
                builtin(SETTINGS),
                "encodeParts",
                multipart::ENCODE,
                l,
            )?),
            LocalSet(BYTES),
            LocalGet(STREAM),
            RefIsNull,
            BrIf(1),
            LocalGet(STREAM),
            LocalGet(BYTES),
            v("java/io/OutputStream", "write", "([B)V", l)?,
        ]);
        filters::finish(BYTES, l, c)?;
        c.extend([Br(1), End]);
    }
    c.extend([
        LocalGet(STREAM),
        RefIsNull,
        If(EMPTY),
        StructNewDefault(ty),
        LocalTee(filters::SINK),
        LocalTee(STREAM),
        Call(init),
        End,
    ]);
    if intercept {
        c.extend([LocalGet(CHAIN), RefIsNull, I32Eqz, If(EMPTY)]);
        properties(l, c)?;
        c.extend([
            LocalGet(RAW),
            LocalGet(TYPE),
            LocalGet(ANNS),
            LocalGet(MIME),
            LocalGet(HEAD),
            LocalGet(STREAM),
            LocalGet(VALUE),
            LocalGet(LIST),
            LocalGet(CHAIN),
            v("java/util/List", "iterator", "()Ljava/util/Iterator;", l)?,
            new(interceptors::OUT, l),
            LocalTee(ITEM),
            v(interceptors::OUT_API, "proceed", "()V", l)?,
        ]);
        let ctx = l.classes.load_builtin(builtin(interceptors::OUT));
        field(ctx, interceptors::STREAM, ITEM, c);
        c.extend([LocalSet(STREAM), Else]);
    }
    c.extend([
        LocalGet(ITEM),
        LocalGet(VALUE),
        LocalGet(RAW),
        LocalGet(TYPE),
        LocalGet(ANNS),
        LocalGet(MIME),
        LocalGet(HEAD),
        LocalGet(STREAM),
        v(
            WRITER,
            "writeTo",
            &format!("(Ljava/lang/Object;{ARGS}L{MULTI};Ljava/io/OutputStream;)V"),
            l,
        )?,
    ]);
    if intercept {
        c.push(End);
    }
    filters::finish(BYTES, l, c)
}
