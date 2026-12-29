//! Response filters precede the writer chain, including on an abort or a
//! mapped exception. Only the iterator and context live on the serve frame.
use super::*;
use crate::wasm::bytecode::documents::nonnull_with;
pub(in crate::wasm::bytecode::rest) const FILTER: &str =
    "jakarta/ws/rs/container/ContainerResponseFilter";
pub(in crate::wasm::bytecode::rest) const CONTEXT: &str =
    "jakarta/ws/rs/container/ContainerResponseContext$Unjw";
pub(super) const API: &str = "jakarta/ws/rs/container/ContainerResponseContext";
pub(in crate::wasm::bytecode::rest) const FIELDS: &[ValType] = &[PAYLOAD; 5];
const RSP: &str = "jakarta/ws/rs/core/Response";
const BUILDER: &str = "jakarta/ws/rs/core/Response$ResponseBuilder";
const BUILD: &str = "()Ljakarta/ws/rs/core/Response;";
const GENERIC: &str = "jakarta/ws/rs/core/GenericEntity";
const TYPE: u32 = 4;
pub(super) const ANNS: u32 = 1;
pub(super) const BUFFER: u32 = 2;
pub(super) const STREAM: u32 = 3;
pub(super) const RESULT: u32 = 32;

fn set(id: u32, slot: u32) -> W<'static> {
    StructSet {
        struct_type_index: id,
        field_index: slot,
    }
}

pub(in crate::wasm::bytecode::rest) fn emit<R: Read + Seek>(
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    match name {
        "getEntityAnnotations" => field(id, ANNS, 0, c),
        "getEntity" | "getEntityType" | "getEntityClass" => {
            if name == "getEntityType" {
                field(id, TYPE, 0, c);
                c.extend([
                    LocalTee(1),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(1),
                    Return,
                    End,
                ]);
            }
            let generic = l.classes.load_builtin(builtin(GENERIC));
            field(id, 0, 0, c);
            c.extend([
                v(RSP, "getEntity", OBJ, l)?,
                LocalTee(1),
                RefIsNull,
                If(E),
                NULL,
                Return,
                End,
                LocalGet(1),
            ]);
            l.type_test(generic, c);
            c.extend([
                If(BlockType::Result(PAYLOAD)),
                LocalGet(1),
                v(
                    GENERIC,
                    match name {
                        "getEntityType" => "getType",
                        "getEntityClass" => "getRawType",
                        _ => "getEntity",
                    },
                    desc,
                    l,
                )?,
                Else,
                LocalGet(1),
            ]);
            if name != "getEntity" {
                c.push(v("java/lang/Object", "getClass", "()Ljava/lang/Class;", l)?);
            }
            c.push(End);
            return Ok(vec![PAYLOAD]);
        }
        "setStatus" | "setStatusInfo" => {
            let response = l.builtin_instance(builtin(response::RESPONSE));
            field(id, 0, 0, c);
            c.push(cast(response));
            if name == "setStatus" {
                response::status_value(id, false, l, c)?;
                c.push(set(response, response::STATUS));
                return Ok(vec![PAYLOAD]);
            }
            nonnull_with(1, Builtin::IllegalArgumentException, l, c);
            c.extend([LocalGet(1), set(response, response::STATUS)]);
        }
        "setEntity" => {
            let response = l.builtin_instance(builtin(response::RESPONSE));
            field(id, 0, 0, c);
            c.extend([
                cast(response),
                LocalGet(1),
                set(response, response::ENTITY),
                LocalGet(0),
                cast(id),
                NULL,
                set(id, TYPE),
            ]);
            if desc.contains("[L") {
                let annotations = l.classes.load("[Ljava/lang/annotation/Annotation;")?;
                c.extend([
                    LocalGet(0),
                    cast(id),
                    LocalGet(2),
                    RefIsNull,
                    If(BlockType::Result(PAYLOAD)),
                    I32Const(0),
                    ArrayNewDefault(annotations),
                    Else,
                    LocalGet(2),
                    End,
                    set(id, ANNS),
                ]);
                field(id, 0, 0, c);
                c.extend([
                    v(
                        RSP,
                        "getHeaders",
                        "()Ljakarta/ws/rs/core/MultivaluedMap;",
                        l,
                    )?,
                    LocalSet(1),
                    LocalGet(3),
                    RefIsNull,
                    If(E),
                    LocalGet(1),
                    lit("Content-Type", l),
                    v(
                        "java/util/Map",
                        "remove",
                        "(Ljava/lang/Object;)Ljava/lang/Object;",
                        l,
                    )?,
                    Drop,
                    Else,
                    LocalGet(1),
                    lit("Content-Type", l),
                    LocalGet(3),
                    v(
                        "jakarta/ws/rs/core/MultivaluedMap",
                        "putSingle",
                        "(Ljava/lang/Object;Ljava/lang/Object;)V",
                        l,
                    )?,
                    End,
                ]);
            }
        }
        "getEntityStream" | "setEntityStream" => {
            let (buffer, init) =
                constructor(id, builtin("java/io/ByteArrayOutputStream"), "()V", l)?;
            let tmp = if name == "getEntityStream" { 1 } else { 2 };
            if tmp == 2 {
                nonnull_with(1, Builtin::IllegalArgumentException, l, c);
            }
            field(id, BUFFER, 0, c);
            c.extend([
                RefIsNull,
                If(E),
                StructNewDefault(buffer),
                LocalTee(tmp),
                Call(init),
            ]);
            for slot in [BUFFER, STREAM] {
                c.extend([LocalGet(0), cast(id), LocalGet(tmp), set(id, slot)]);
            }
            c.push(End);
            if tmp == 1 {
                field(id, STREAM, 0, c);
            } else {
                c.extend([LocalGet(0), cast(id), LocalGet(1), set(id, STREAM)]);
            }
            return Ok(vec![PAYLOAD]);
        }
        _ => return client::provider::filters::emit(CONTEXT, name, desc, id, l, c),
    }
    Ok(vec![])
}

pub(super) fn after<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let ctx = l.builtin_instance(builtin(CONTEXT));
    let request = l.builtin_instance(builtin(filters::CONTEXT));
    let annotations = l.classes.load("[Ljava/lang/annotation/Annotation;")?;
    c.extend([NULL, LocalSet(RESULT)]);
    chains::prepare(id, 13, l, c)?;
    c.extend([
        LocalGet(ACTIVE_CHAIN),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(filters::REQUEST),
        RefIsNull,
        If(E),
    ]);
    filters::request(id, l, c)?;
    c.push(End);
    c.extend([
        LocalGet(filters::REQUEST),
        cast(request),
        I32Const(1),
        set(request, filters::RESPONDING),
    ]);
    // A reader can initialize the shared property bag after request filtering.
    c.extend([
        LocalGet(PROPERTIES),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(filters::REQUEST),
        cast(request),
        LocalGet(PROPERTIES),
        set(request, 0),
        End,
        LocalGet(5),
        RefIsNull,
        If(E),
        Call(static_call(
            id,
            builtin(RSP),
            "noContent",
            "()Ljakarta/ws/rs/core/Response$ResponseBuilder;",
            l,
        )?),
        v(BUILDER, "build", BUILD, l)?,
        LocalSet(5),
        Else,
    ]);
    // Copy application-owned responses once. The resulting live headers
    // remain the same map across status and entity changes.
    let response = l.classes.load_builtin(builtin(RSP));
    c.push(LocalGet(5));
    l.type_test(response, c);
    c.extend([
        If(E),
        LocalGet(5),
        Call(static_call(
            id,
            builtin(RSP),
            "fromResponse",
            "(Ljakarta/ws/rs/core/Response;)Ljakarta/ws/rs/core/Response$ResponseBuilder;",
            l,
        )?),
        v(BUILDER, "build", BUILD, l)?,
        LocalSet(5),
        Else,
    ]);
    writers::wrap(id, l, c)?;
    c.extend([End, End]);
    // Make the negotiated type visible to filters before serialization.
    c.extend([
        LocalGet(26),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(5),
        v(RSP, "getMediaType", "()Ljakarta/ws/rs/core/MediaType;", l)?,
        RefIsNull,
        LocalGet(5),
        v(RSP, "hasEntity", "()Z", l)?,
        I32And,
        If(E),
        LocalGet(5),
        v(
            RSP,
            "getHeaders",
            "()Ljakarta/ws/rs/core/MultivaluedMap;",
            l,
        )?,
        lit("Content-Type", l),
        LocalGet(26),
        Call(static_call(
            id,
            builtin("jakarta/ws/rs/core/MediaType"),
            "valueOf",
            "(Ljava/lang/String;)Ljakarta/ws/rs/core/MediaType;",
            l,
        )?),
        v(
            "jakarta/ws/rs/core/MultivaluedMap",
            "putSingle",
            "(Ljava/lang/Object;Ljava/lang/Object;)V",
            l,
        )?,
        End,
        NULL,
        LocalSet(26),
        End,
    ]);
    c.extend([
        LocalGet(5),
        LocalGet(3),
        RefIsNull,
        If(BlockType::Result(PAYLOAD)),
        I32Const(0),
        ArrayNewDefault(annotations),
        Else,
        LocalGet(3),
        v(
            METHOD,
            "getAnnotations",
            "()[Ljava/lang/annotation/Annotation;",
            l,
        )?,
        End,
        NULL,
        NULL,
        LocalGet(25),
        If(BlockType::Result(PAYLOAD)),
        LocalGet(3),
        v(
            METHOD,
            "getGenericReturnType",
            "()Ljava/lang/reflect/Type;",
            l,
        )?,
        Else,
        NULL,
        End,
        StructNew(ctx),
        LocalSet(RESULT),
        Block(E),
        Loop(E),
        LocalGet(ACTIVE_CHAIN),
        v("java/util/Iterator", "hasNext", "()Z", l)?,
        I32Eqz,
        BrIf(1),
        LocalGet(ACTIVE_CHAIN),
        v("java/util/Iterator", "next", OBJ, l)?,
        LocalGet(filters::REQUEST),
        LocalGet(RESULT),
    ]);
    c.push(v(FILTER,"filter","(Ljakarta/ws/rs/container/ContainerRequestContext;Ljakarta/ws/rs/container/ContainerResponseContext;)V",l)?);
    c.extend([Br(0), End, End]);
    field(request, 0, filters::REQUEST, c);
    c.push(LocalSet(PROPERTIES));
    field(ctx, 0, RESULT, c);
    c.push(LocalSet(5));
    field(ctx, TYPE, RESULT, c);
    c.extend([RefIsNull, I32Eqz, LocalSet(25), End]);
    Ok(())
}
