//! Read the request entity once, after route selection and before invocation.
use super::*;
pub(super) use crate::wasm::bytecode::rest::client::provider::bodies::READER;
use crate::wasm::bytecode::rest::client::provider::{
    SETTINGS,
    bodies::{ARGS, SIG},
    interceptors,
};
const MEDIA: &str = "jakarta/ws/rs/core/MediaType";
const MULTI: &str = "jakarta/ws/rs/core/MultivaluedMap";
const PARAM: &str = "java/lang/reflect/Parameter";

pub(super) fn enabled<R: Read + Seek>(l: &mut Linker<R>) -> bool {
    l.classes.may_supply_spi(READER)
}

pub(super) fn decode<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let chars = l.classes.load("[C")?;
    let bytes = l.classes.load("[B")?;
    let params = l.classes.load("[Ljava/lang/reflect/Parameter;")?;
    let input = "java/io/ByteArrayInputStream";
    let (stream, init) = constructor(id, builtin(input), "([B)V", l)?;
    let (string, new_string) = constructor(id, Builtin::String, "([BLjava/lang/String;)V", l)?;
    c.extend([
        LocalGet(9),
        I32Const(15),
        I32GeU,
        If(E),
        LocalGet(10),
        v(STRING, "isEmpty", "()Z", l)?,
        If(E),
        lit("application/octet-stream", l),
        LocalSet(10),
        End,
        Block(E),
    ]);
    ex::open_catch(c);
    c.extend([
        LocalGet(10),
        Call(static_call(
            id,
            builtin(MEDIA),
            "valueOf",
            "(Ljava/lang/String;)Ljakarta/ws/rs/core/MediaType;",
            l,
        )?),
        LocalSet(21),
        Br(2),
    ]);
    ex::close_catch(c);
    c.push(LocalTee(10));
    let invalid = l.classes.load_builtin(Builtin::IllegalArgumentException);
    l.type_test(invalid, c);
    c.push(If(E));
    reply(400, bytes, l, c);
    c.extend([
        End,
        LocalGet(10),
        Throw(ex::TAG),
        End,
        LocalGet(6),
        RefAsNonNull,
        I32Const(-1),
        I32Const(0),
        ArrayNewDefault(chars),
        I32Const(0),
        ArrayNewDefault(bytes),
        Call(l.import(Import::RestArgument)),
        LocalSet(10),
        Drop,
        Block(E),
    ]);
    let intercept = l.classes.may_supply_spi(READ);
    field(id, 8, 0, c);
    c.push(RefIsNull);
    if intercept {
        chains::prepare(id, READ_CHAIN, l, c)?;
        c.push(LocalGet(ACTIVE_CHAIN));
        c.extend([RefIsNull, I32And]);
    }
    c.extend([
        BrIf(0),
        LocalGet(3),
        v(
            METHOD,
            "getParameters",
            "()[Ljava/lang/reflect/Parameter;",
            l,
        )?,
        cast(params),
        LocalGet(8),
        ArrayGet(params),
        LocalSet(22),
    ]);
    parameter(22, [18, 19, 20], l, c)?;
    if intercept {
        c.push(LocalGet(ACTIVE_CHAIN));
        c.extend([RefIsNull, If(E)]);
    }
    field(id, 8, 0, c);
    select(id, [18, 19, 20], 21, l, c)?;
    c.extend([LocalTee(23), RefIsNull, BrIf(u32::from(intercept))]);
    if intercept {
        c.push(End);
    }
    request_headers(id, l, c)?;
    c.extend([
        I32Const(0),
        LocalSet(15),
        StructNewDefault(stream),
        LocalTee(24),
        LocalGet(10),
        Call(init),
    ]);
    if intercept {
        let (map, create) = constructor(id, builtin("java/util/LinkedHashMap"), "()V", l)?;
        c.push(LocalGet(ACTIVE_CHAIN));
        c.extend([
            RefIsNull,
            I32Eqz,
            If(BlockType::Result(PAYLOAD)),
            LocalGet(PROPERTIES),
            RefIsNull,
            If(E),
            StructNewDefault(map),
            LocalTee(PROPERTIES),
            Call(create),
            End,
            LocalGet(PROPERTIES),
            LocalGet(18),
            LocalGet(19),
            LocalGet(20),
            LocalGet(21),
            LocalGet(22),
            LocalGet(24),
            LocalGet(18), // Non-null server marker in the unused reader entity slot.
        ]);
        field(id, 8, 0, c);
        c.push(LocalGet(ACTIVE_CHAIN));
        c.extend([
            StructNew(l.builtin_instance(builtin(interceptors::IN))),
            v(interceptors::IN_API, "proceed", OBJ, l)?,
            Else,
        ]);
    }
    c.extend([
        LocalGet(23),
        LocalGet(18),
        LocalGet(19),
        LocalGet(20),
        LocalGet(21),
        LocalGet(22),
        LocalGet(24),
        v(
            READER,
            "readFrom",
            &format!("({ARGS}L{MULTI};Ljava/io/InputStream;)Ljava/lang/Object;"),
            l,
        )?,
    ]);
    if intercept {
        c.push(End);
    }
    c.extend([
        LocalSet(10),
        Br(1),
        End,
        LocalGet(9),
        I32Const(15),
        I32Eq,
        If(E),
    ]);
    reply(415, bytes, l, c);
    c.extend([
        End,
        LocalGet(9),
        I32Const(16),
        I32Eq,
        If(E),
        StructNewDefault(string),
        LocalTee(24),
        LocalGet(10),
    ]);
    part::charset(21, l, c)?;
    c.extend([Call(new_string), LocalGet(24), LocalSet(10), End, End]);
    Ok(())
}

fn parameter<R: Read + Seek>(
    param: u32,
    [raw, ty, annotations]: [u32; 3],
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    // Method.getParameters returns final Parameter objects. Use the same
    // descriptor field as getType; generic types require the signature parser.
    field(
        l.builtin_instance(Builtin::ReflectParameter),
        crate::wasm::bytecode::reflection::parameters::TYPE,
        param,
        c,
    );
    c.push(LocalSet(raw));
    for (slot, name, desc) in [
        (ty, "getParameterizedType", "()Ljava/lang/reflect/Type;"),
        (
            annotations,
            "getAnnotations",
            "()[Ljava/lang/annotation/Annotation;",
        ),
    ] {
        c.extend([LocalGet(param), v(PARAM, name, desc, l)?, LocalSet(slot)]);
    }
    Ok(())
}

// The registered provider list is already on the Wasm operand stack.
fn select<R: Read + Seek>(
    id: u32,
    [raw, ty, annotations]: [u32; 3],
    media: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    c.extend([
        LocalGet(raw),
        LocalGet(ty),
        LocalGet(annotations),
        LocalGet(media),
        Call(static_call(id, builtin(SETTINGS), "findReader", SIG, l)?),
    ]);
    Ok(())
}

// Return null if no reader accepts this parameter. Delay getInputStream
// until selection so default readers and request wrappers see the same stream.
pub(in crate::wasm::bytecode) fn servlet_reader<R: Read + Seek>(
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    const REQ: &str = "jakarta/servlet/http/HttpServletRequest";
    const ENUM: &str = "java/util/Enumeration";
    let params = l.classes.load("[Ljava/lang/reflect/Parameter;")?;
    let objects = l.classes.load("[Ljava/lang/Object;")?;
    c.extend([
        LocalGet(3),
        Call(static_call(
            id,
            builtin(MEDIA),
            "valueOf",
            "(Ljava/lang/String;)Ljakarta/ws/rs/core/MediaType;",
            l,
        )?),
        LocalSet(4),
        LocalGet(1),
        v(
            METHOD,
            "getParameters",
            "()[Ljava/lang/reflect/Parameter;",
            l,
        )?,
        cast(params),
        LocalGet(2),
        ArrayGet(params),
        LocalSet(5),
        I32Const(part::providers::servlet_kind(1, l)),
        Call(static_call(
            id,
            builtin(SETTINGS),
            "partProviders",
            part::providers::FACTORY,
            l,
        )?),
    ]);
    parameter(5, [6, 7, 8], l, c)?;
    select(id, [6, 7, 8], 4, l, c)?;
    c.extend([LocalTee(9), RefIsNull, If(E), NULL, Return, End]);
    multivalued::header_map(id, 10, l, c)?;
    c.extend([
        LocalGet(10),
        StructNew(l.builtin_instance(builtin(multivalued::HASH))),
        LocalSet(10),
        LocalGet(0),
        v(REQ, "getHeaderNames", "()Ljava/util/Enumeration;", l)?,
        LocalSet(11),
        Block(E),
        LocalGet(11),
        RefIsNull,
        BrIf(0),
        Loop(E),
        LocalGet(11),
        v(ENUM, "hasMoreElements", "()Z", l)?,
        I32Eqz,
        BrIf(1),
        LocalGet(0),
        LocalGet(11),
        v(ENUM, "nextElement", OBJ, l)?,
        LocalTee(12),
        v(
            REQ,
            "getHeaders",
            "(Ljava/lang/String;)Ljava/util/Enumeration;",
            l,
        )?,
        LocalSet(13),
        Block(E),
        LocalGet(13),
        RefIsNull,
        BrIf(0),
        Loop(E),
        LocalGet(13),
        v(ENUM, "hasMoreElements", "()Z", l)?,
        I32Eqz,
        BrIf(1),
        LocalGet(10),
        LocalGet(12),
        LocalGet(13),
        v(ENUM, "nextElement", OBJ, l)?,
        v(MULTI, "add", "(Ljava/lang/Object;Ljava/lang/Object;)V", l)?,
        Br(0),
        End,
        End,
        Br(0),
        End,
        End,
        LocalGet(9),
        LocalGet(6),
        LocalGet(7),
        LocalGet(8),
        LocalGet(4),
        LocalGet(10),
        LocalGet(0),
        v(
            "jakarta/servlet/ServletRequest",
            "getInputStream",
            "()Ljakarta/servlet/ServletInputStream;",
            l,
        )?,
        v(
            READER,
            "readFrom",
            &format!("({ARGS}L{MULTI};Ljava/io/InputStream;)Ljava/lang/Object;"),
            l,
        )?,
        ArrayNewFixed {
            array_type_index: objects,
            array_size: 1,
        },
    ]);
    Ok(vec![PAYLOAD; 10])
}

pub(super) fn request_headers<R: Read + Seek>(
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let chars = l.classes.load("[C")?;
    let objects = l.classes.load("[Ljava/lang/Object;")?;
    multivalued::header_map(id, 22, l, c)?;
    c.extend([
        LocalGet(22),
        StructNew(l.builtin_instance(builtin(multivalued::HASH))),
        LocalSet(22),
        LocalGet(6),
        RefAsNonNull,
        I32Const(-2),
        I32Const(0),
        ArrayNewDefault(chars),
        I32Const(0),
        ArrayNewDefault(objects),
        Call(l.import(Import::RestArgument)),
        LocalSet(24),
        Drop,
    ]);
    append_pairs(22, 24, 15, 0, l, c)
}

pub(super) fn append_pairs<R: Read + Seek>(
    map: u32,
    pairs: u32,
    index: u32,
    start: i32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let chars = l.classes.load("[C")?;
    let objects = l.classes.load("[Ljava/lang/Object;")?;
    c.extend([
        I32Const(start),
        LocalSet(index),
        Block(E),
        Loop(E),
        LocalGet(index),
        LocalGet(pairs),
        cast(objects),
        ArrayLen,
        I32GeU,
        BrIf(1),
        LocalGet(map),
    ]);
    for _ in 0..2 {
        c.extend([
            LocalGet(pairs),
            cast(objects),
            LocalGet(index),
            ArrayGet(objects),
            cast(chars),
            StructNew(l.runtime_string()),
            LocalGet(index),
            I32Const(1),
            I32Add,
            LocalSet(index),
        ]);
    }
    c.extend([
        v(MULTI, "add", "(Ljava/lang/Object;Ljava/lang/Object;)V", l)?,
        Br(0),
        End,
        End,
    ]);
    Ok(())
}
