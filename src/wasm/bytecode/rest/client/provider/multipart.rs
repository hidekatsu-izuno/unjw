//! Convert a List<EntityPart> without converting payloads to text. The host
//! consumes one flat array of byte[], alternating header names/values and
//! a null terminator per part. Decoded records also start with name/file.
use super::*;
use crate::wasm::archive_runtime::Import;
pub(in crate::wasm::bytecode::rest) const DECODE: &str =
    "([BLjakarta/ws/rs/core/MediaType;)Ljava/util/List;";
pub(in crate::wasm::bytecode::rest) const ENCODE: &str =
    "(Ljava/lang/Object;Ljakarta/ws/rs/core/MediaType;Ljakarta/ws/rs/core/MultivaluedMap;)[B";
const LIST: &str = "java/util/List";
const ARRAY: &str = "java/util/ArrayList";
const MULTI: &str = "jakarta/ws/rs/core/MultivaluedMap";
const FAIL: &str = "jakarta/ws/rs/ProcessingException";
const ADD: &str = "(Ljava/lang/Object;)Z";
const BUILDER: &str = part::BUILDER_API;
const ITER: &str = "java/util/Iterator";

pub(in crate::wasm::bytecode::rest) fn is_list<R: Read + Seek>(
    local: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) {
    c.push(LocalGet(local));
    let list = l.classes.load_builtin(builtin(LIST));
    l.type_test(list, c);
}

// The raw List class alone cannot distinguish a part reader from e.g.
// GenericType<List<String>>. Inspect the declared type before consuming bytes.
pub(in crate::wasm::bytecode::rest) fn is_parts_type<R: Read + Seek>(
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    c.extend([
        v("java/lang/reflect/Type", "getTypeName", "()Ljava/lang/String;", l)?,
        literal("java.util.List<jakarta.ws.rs.core.EntityPart>", l),
        v("java/lang/String", "equals", "(Ljava/lang/Object;)Z", l)?,
    ]);
    Ok(())
}

fn start<R: Read + Seek>(slot: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.extend([
        v(
            "java/lang/Iterable",
            "iterator",
            "()Ljava/util/Iterator;",
            l,
        )?,
        LocalSet(slot),
        Block(EMPTY),
        Loop(EMPTY),
        LocalGet(slot),
        v(ITER, "hasNext", "()Z", l)?,
        I32Eqz,
        BrIf(1),
        LocalGet(slot),
        v(ITER, "next", NO_ARGS, l)?,
    ]);
    Ok(())
}

fn media<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    nonnull_with(1, builtin(FAIL), l, c);
    c.extend([
        LocalGet(1),
        v(MEDIA, "toString", STR, l)?,
        cast(l.runtime_string()),
    ]);
    Ok(())
}

pub(super) fn encode<R: Read + Seek>(
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    // 0 list, 1 media, 2 outgoing headers, 3 records, 4..6 iterators,
    // 7 current part, 8 header entry, 9 current value.
    let (list, init) = constructor(id, builtin(ARRAY), "()V", l)?;
    let part = l.classes.load_builtin(builtin(part::API));
    let bytes = l.classes.load("[B")?;
    let arr = l.classes.load("[Ljava/lang/Object;")?;
    let add = v(LIST, "add", ADD, l)?;
    c.extend([StructNewDefault(list), LocalTee(3), Call(init), LocalGet(0)]);
    start(4, l, c)?;
    c.push(LocalTee(7));
    l.type_test(part, c);
    c.extend([I32Eqz, If(EMPTY)]);
    throw(builtin(FAIL), l, c);
    // Transfer the original stream. A byte[] reader must never rewrite
    // a part that has already been serialized by its writer.
    c.extend([
        End,
        LocalGet(7),
        v(part::API, "getContent", "()Ljava/io/InputStream;", l)?,
        LocalSet(8),
        Block(EMPTY),
    ]);
    exceptions::open_catch(c);
    part::read_bytes(8, 10, l, c)?;
    c.push(Br(2));
    part::finish_read(8, 9, 7, l, c)?;
    c.extend([
        LocalGet(3),
        LocalGet(10),
        add.clone(),
        Drop,
        LocalGet(7),
        v(
            part::API,
            "getHeaders",
            "()Ljakarta/ws/rs/core/MultivaluedMap;",
            l,
        )?,
        v(MAP, "entrySet", "()Ljava/util/Set;", l)?,
    ]);
    start(5, l, c)?;
    c.extend([
        LocalTee(8),
        v("java/util/Map$Entry", "getValue", NO_ARGS, l)?,
    ]);
    start(6, l, c)?;
    c.extend([
        LocalSet(9),
        LocalGet(3),
        LocalGet(8),
        v("java/util/Map$Entry", "getKey", NO_ARGS, l)?,
        add.clone(),
        Drop,
        LocalGet(3),
        LocalGet(9),
        add.clone(),
        Drop,
        Br(0),
        End,
        End,
        Br(0),
        End,
        End,
        LocalGet(3),
        NULL,
        add,
        Drop,
        Br(0),
        End,
        End,
        I32Const(1),
    ]);
    media(l, c)?;
    c.extend([
        LocalGet(3),
        v(LIST, "toArray", "()[Ljava/lang/Object;", l)?,
        cast(arr),
        I32Const(0),
        ArrayNewDefault(bytes),
        Call(l.import(Import::RestMultipart)),
        LocalSet(3),
    ]);
    nonnull_with(3, builtin(FAIL), l, c);
    c.extend([
        LocalGet(2),
        literal("Content-Type", l),
        LocalGet(3),
        cast(arr),
        I32Const(0),
        ArrayGet(arr),
        v(
            MULTI,
            "putSingle",
            "(Ljava/lang/Object;Ljava/lang/Object;)V",
            l,
        )?,
        LocalGet(3),
        cast(arr),
        I32Const(1),
        ArrayGet(arr),
    ]);
    let mut locals = vec![PAYLOAD; 8];
    locals.extend([ValType::Ref(wasm_encoder::RefType::EXTERNREF), ValType::I32]);
    Ok(locals)
}

fn next(arr: u32, c: &mut Code) {
    c.extend([
        LocalGet(2),
        cast(arr),
        LocalGet(7),
        ArrayGet(arr),
        LocalGet(7),
        I32Const(1),
        I32Add,
        LocalSet(7),
    ]);
}

pub(super) fn decode<R: Read + Seek>(
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    // 0 bytes, 1 media, 2 records, 3 result, 4 builder, 5 headers,
    // 6 current field, 7 index.
    let arr = l.classes.load("[Ljava/lang/Object;")?;
    let bytes = l.classes.load("[B")?;
    let (list, init) = constructor(id, builtin(ARRAY), "()V", l)?;
    let (map, make) = constructor(id, builtin(multivalued::HASH), "()V", l)?;
    c.push(I32Const(0));
    media(l, c)?;
    c.extend([
        I32Const(0),
        ArrayNewDefault(arr),
        LocalGet(0),
        cast(bytes),
        Call(l.import(Import::RestMultipart)),
        LocalSet(2),
    ]);
    nonnull_with(2, builtin(FAIL), l, c);
    c.extend([
        StructNewDefault(list),
        LocalTee(3),
        Call(init),
        Block(EMPTY),
        Loop(EMPTY),
        LocalGet(7),
        LocalGet(2),
        cast(arr),
        ArrayLen,
        I32GeU,
        BrIf(1),
    ]);
    next(arr, c);
    c.extend([
        Call(static_call(
            id,
            builtin(part::API),
            "withName",
            "(Ljava/lang/String;)Ljakarta/ws/rs/core/EntityPart$Builder;",
            l,
        )?),
        LocalSet(4),
    ]);
    next(arr, c);
    c.extend([
        LocalTee(6),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
        LocalGet(4),
        LocalGet(6),
        v(
            BUILDER,
            "fileName",
            "(Ljava/lang/String;)Ljakarta/ws/rs/core/EntityPart$Builder;",
            l,
        )?,
        LocalSet(4),
        End,
        LocalGet(4),
    ]);
    let (stream, open) = constructor(id, Builtin::ByteArrayInputStream, "([B)V", l)?;
    c.extend([StructNewDefault(stream), LocalTee(6)]);
    next(arr, c);
    c.extend([
        Call(open),
        LocalGet(6),
        v(
            BUILDER,
            "content",
            "(Ljava/io/InputStream;)Ljakarta/ws/rs/core/EntityPart$Builder;",
            l,
        )?,
        LocalSet(4),
        StructNewDefault(map),
        LocalTee(5),
        Call(make),
        Block(EMPTY),
        Loop(EMPTY),
    ]);
    next(arr, c);
    c.extend([LocalTee(6), RefIsNull, BrIf(1), LocalGet(5), LocalGet(6)]);
    next(arr, c);
    c.extend([
        v(MULTI, "add", "(Ljava/lang/Object;Ljava/lang/Object;)V", l)?,
        Br(0),
        End,
        End,
        LocalGet(3),
        LocalGet(4),
        LocalGet(5),
        v(
            BUILDER,
            "headers",
            "(Ljakarta/ws/rs/core/MultivaluedMap;)Ljakarta/ws/rs/core/EntityPart$Builder;",
            l,
        )?,
        v(BUILDER, "build", "()Ljakarta/ws/rs/core/EntityPart;", l)?,
        v(LIST, "add", ADD, l)?,
        Drop,
        Br(0),
        End,
        End,
        LocalGet(3),
    ]);
    Ok(vec![
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
    ])
}

pub(super) const READ: &str = "([BLjava/lang/String;)Ljava/util/List;";
pub(in crate::wasm::bytecode::rest) const NAMED: &str =
    "(Ljava/util/List;Ljava/lang/String;I)Ljava/lang/Object;";

// Generated servlet adapters use a null result to send 400 before entering
// the resource method. Preserve unrelated failures for the normal error path.
pub(super) fn read<R: Read + Seek>(
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    c.push(Block(EMPTY));
    exceptions::open_catch(c);
    c.extend([
        LocalGet(0),
        LocalGet(1),
        Call(static_call(
            id,
            builtin(MEDIA),
            "valueOf",
            "(Ljava/lang/String;)Ljakarta/ws/rs/core/MediaType;",
            l,
        )?),
        Call(static_call(
            id,
            builtin(SETTINGS),
            "decodeParts",
            DECODE,
            l,
        )?),
        Return,
    ]);
    exceptions::close_catch(c);
    c.push(LocalSet(2));
    for ty in [INVALID, builtin(FAIL)] {
        c.push(LocalGet(2));
        let class = l.classes.load_builtin(ty);
        l.type_test(class, c);
        c.extend([If(EMPTY), NULL, Return, End]);
    }
    c.extend([LocalGet(2), Throw(exceptions::TAG), End, NULL]);
    Ok(vec![PAYLOAD])
}

pub(super) fn named<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    let string = l.classes.load_builtin(Builtin::String);
    c.push(LocalGet(0));
    start(3, l, c)?;
    c.extend([
        LocalTee(4),
        v(part::API, "getName", STR, l)?,
        LocalGet(1),
        v("java/lang/String", "equals", "(Ljava/lang/Object;)Z", l)?,
        I32Eqz,
        BrIf(0),
        LocalGet(2),
        I32Eqz,
        If(EMPTY),
        LocalGet(4),
        Call(l.class_mirror(string).1),
        v(
            part::API,
            "getContent",
            "(Ljava/lang/Class;)Ljava/lang/Object;",
            l,
        )?,
        Return,
        End,
        LocalGet(2),
        I32Const(1),
        I32Eq,
        If(EMPTY),
        LocalGet(4),
        v(part::API, "getContent", "()Ljava/io/InputStream;", l)?,
        Return,
        End,
        LocalGet(4),
        Return,
        End,
        End,
        NULL,
    ]);
    Ok(vec![PAYLOAD; 2])
}
