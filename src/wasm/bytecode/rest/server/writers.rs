//! Only Application registrations participate. The classfile index provides
//! provider priority and generic type information, not permission to run.
use super::*;
pub(super) use crate::wasm::bytecode::rest::client::provider::bodies::WRITER;
use crate::wasm::bytecode::rest::client::provider::{
    SETTINGS,
    bodies::{ARGS, SIG},
    interceptors,
};

const RESPONSE: &str = "jakarta/ws/rs/core/Response";
const MEDIA: &str = "jakarta/ws/rs/core/MediaType";
const MULTI: &str = "jakarta/ws/rs/core/MultivaluedMap";
const LIST: &str = "java/util/ArrayList";
const GENERIC: &str = "jakarta/ws/rs/core/GenericEntity";

pub(super) fn enabled<R: Read + Seek>(l: &mut Linker<R>) -> bool {
    l.classes.may_supply_spi(WRITER)
}

pub(super) fn handles<R: Read + Seek>(l: &mut Linker<R>) -> bool {
    enabled(l) || l.classes.may_supply_spi(WRITE) || l.classes.may_supply_spi(outgoing::FILTER)
}

pub(super) fn select<R: Read + Seek>(
    id: u32,
    api: &str,
    registered: u32,
    selected: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let (list, init) = constructor(id, builtin(LIST), "()V", l)?;
    c.extend([
        LocalGet(registered),
        v(MAP, "isEmpty", "()Z", l)?,
        I32Eqz,
        If(E),
    ]);
    for (_, name, _) in contracts::candidates(api, l).iter() {
        let info = contracts::provider_info(name, l)?;
        if info.client_only {
            continue;
        }
        let pre = api == filters::FILTER && info.pre_matching;
        let destination = if pre { filters::EARLY_LIST } else { selected };
        c.extend([
            LocalGet(registered),
            lit(&name.replace('/', "."), l),
            v(MAP, "remove", "(Ljava/lang/Object;)Ljava/lang/Object;", l)?,
            LocalTee(6),
            RefIsNull,
            I32Eqz,
            If(E),
            LocalGet(destination),
            RefIsNull,
            If(E),
            StructNewDefault(list),
            LocalTee(destination),
            Call(init),
            End,
            LocalGet(destination),
            LocalGet(6),
            v(LIST, "add", "(Ljava/lang/Object;)Z", l)?,
            Drop,
            End,
        ]);
    }
    c.extend([
        LocalGet(registered),
        v(MAP, "isEmpty", "()Z", l)?,
        I32Eqz,
        If(E),
    ]);
    throw(Builtin::IllegalArgumentException, l, c);
    c.extend([End, End]);
    Ok(())
}

// Reuse the ordinary response header loop, including changes made by writeTo.
pub(super) fn normalize<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    field(id, 7, 0, c);
    c.push(RefIsNull);
    let filtered = l.classes.may_supply_spi(outgoing::FILTER);
    let intercept = l.classes.may_supply_spi(WRITE);
    if intercept || filtered {
        c.extend([NULL, LocalSet(ACTIVE_CHAIN)]);
    }
    if intercept {
        chains::prepare(id, WRITE_CHAIN, l, c)?;
        c.push(LocalGet(ACTIVE_CHAIN));
        c.extend([RefIsNull, I32And]);
    }
    if filtered {
        // The same terminal encoder handles a wrapped stream even if
        // the application did not register a WriterInterceptor.
        let ctx = l.builtin_instance(builtin(outgoing::CONTEXT));
        c.extend([
            NULL,
            LocalSet(10),
            LocalGet(outgoing::RESULT),
            RefIsNull,
            I32Eqz,
            If(E),
        ]);
        field(ctx, outgoing::STREAM, outgoing::RESULT, c);
        c.extend([
            LocalTee(10),
            RefIsNull,
            I32Eqz,
            LocalGet(ACTIVE_CHAIN),
            RefIsNull,
            I32And,
            If(E),
            Call(static_call(
                id,
                builtin("java/util/Collections"),
                "emptyList",
                "()Ljava/util/List;",
                l,
            )?),
            v(
                "java/lang/Iterable",
                "iterator",
                "()Ljava/util/Iterator;",
                l,
            )?,
            LocalSet(ACTIVE_CHAIN),
            End,
            End,
        ]);
    }
    c.extend([I32Eqz, If(E)]);
    wrap(id, l, c)?;
    c.push(End);
    Ok(())
}

pub(super) fn wrap<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let response = l.classes.load_builtin(builtin(RESPONSE));
    c.push(LocalGet(5));
    l.type_test(response, c);
    c.extend([
        I32Eqz,
        If(E),
        LocalGet(5),
        I32Const(1),
        LocalSet(25),
        Call(static_call(
            id,
            builtin(RESPONSE),
            "ok",
            "(Ljava/lang/Object;)Ljakarta/ws/rs/core/Response$ResponseBuilder;",
            l,
        )?),
        v(
            "jakarta/ws/rs/core/Response$ResponseBuilder",
            "build",
            "()Ljakarta/ws/rs/core/Response;",
            l,
        )?,
        LocalSet(5),
        End,
    ]);
    Ok(())
}

pub(super) fn encode<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    field(id, 7, 0, c);
    c.push(LocalSet(4));
    encode_response(
        id,
        ResponseSlots {
            providers: 4,
            intercept: l.classes.may_supply_spi(WRITE)
                || l.classes.may_supply_spi(outgoing::FILTER),
            filtered: l.classes.may_supply_spi(outgoing::FILTER),
            response: 11,
            body: 5,
            selected: 26,
            scratch: 18,
            resource: 3,
            direct: 25,
        },
        l,
        c,
    )
}

// The WAR bridge and SeBootstrap have different local layouts. Both must
// serialize before copying headers, since writeTo may edit the header map.
pub(in crate::wasm::bytecode::rest) struct ResponseSlots {
    pub providers: u32,
    pub intercept: bool,
    pub filtered: bool,
    pub response: u32,
    pub body: u32,
    pub selected: u32,
    pub scratch: u32,
    pub resource: u32,
    pub direct: u32,
}

pub(in crate::wasm::bytecode::rest) fn encode_response<R: Read + Seek>(
    id: u32,
    slots: ResponseSlots,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let ResponseSlots {
        providers,
        intercept,
        filtered,
        response,
        body,
        selected,
        scratch,
        resource,
        direct,
    } = slots;
    let [raw, ty, annotations, media, headers, writer, buffer] =
        std::array::from_fn(|i| scratch + i as u32);
    let generic = l.classes.load_builtin(builtin(GENERIC));
    let anns = l.classes.load("[Ljava/lang/annotation/Annotation;")?;
    let stream = "java/io/ByteArrayOutputStream";
    let (out, init) = constructor(id, builtin(stream), "()V", l)?;
    c.push(Block(E));
    c.extend([LocalGet(providers), RefIsNull]);
    if intercept {
        c.push(LocalGet(ACTIVE_CHAIN));
        c.extend([RefIsNull, I32And]);
    }
    c.extend([BrIf(0), LocalGet(body), RefIsNull, BrIf(0), LocalGet(body)]);
    l.type_test(generic, c);
    c.extend([
        If(E),
        LocalGet(body),
        v(GENERIC, "getRawType", "()Ljava/lang/Class;", l)?,
        LocalSet(raw),
        LocalGet(body),
        v(GENERIC, "getType", "()Ljava/lang/reflect/Type;", l)?,
        LocalSet(ty),
        LocalGet(body),
        v(GENERIC, "getEntity", OBJ, l)?,
        LocalSet(body),
        Else,
        LocalGet(body),
        v("java/lang/Object", "getClass", "()Ljava/lang/Class;", l)?,
        LocalTee(raw),
        LocalSet(ty),
        LocalGet(direct),
        If(E),
        LocalGet(resource),
        v(
            METHOD,
            "getGenericReturnType",
            "()Ljava/lang/reflect/Type;",
            l,
        )?,
        LocalSet(ty),
        End,
        End,
        LocalGet(response),
        v(
            RESPONSE,
            "getMediaType",
            "()Ljakarta/ws/rs/core/MediaType;",
            l,
        )?,
        LocalSet(media),
    ]);
    if filtered {
        let ctx = l.builtin_instance(builtin(outgoing::CONTEXT));
        c.extend([LocalGet(outgoing::RESULT), RefIsNull, I32Eqz, If(E)]);
        field(ctx, outgoing::ANNS, outgoing::RESULT, c);
        c.extend([LocalSet(annotations), Else]);
    }
    c.extend([
        LocalGet(resource),
        RefIsNull,
        If(E),
        I32Const(0),
        ArrayNewDefault(anns),
        LocalSet(annotations),
        Else,
        LocalGet(resource),
        v(
            METHOD,
            "getAnnotations",
            "()[Ljava/lang/annotation/Annotation;",
            l,
        )?,
        LocalSet(annotations),
        End,
    ]);
    if filtered {
        c.push(End);
    }
    c.extend([
        LocalGet(media),
        RefIsNull,
        If(E),
        LocalGet(selected),
        RefIsNull,
        If(BlockType::Result(PAYLOAD)),
        lit("application/octet-stream", l),
        Else,
        LocalGet(selected),
        End,
        Call(static_call(
            id,
            builtin(MEDIA),
            "valueOf",
            "(Ljava/lang/String;)Ljakarta/ws/rs/core/MediaType;",
            l,
        )?),
        LocalSet(media),
        End,
    ]);
    // An interceptor may change the type or short-circuit the writer.
    if intercept {
        c.push(LocalGet(ACTIVE_CHAIN));
        c.extend([RefIsNull, If(E)]);
    }
    c.extend([
        LocalGet(providers),
        LocalGet(raw),
        LocalGet(ty),
        LocalGet(annotations),
        LocalGet(media),
        Call(static_call(id, builtin(SETTINGS), "findWriter", SIG, l)?),
        LocalTee(writer),
        RefIsNull,
        BrIf(u32::from(intercept)),
    ]);
    if intercept {
        c.push(End);
    }
    c.extend([
        LocalGet(response),
        v(
            RESPONSE,
            "getHeaders",
            "()Ljakarta/ws/rs/core/MultivaluedMap;",
            l,
        )?,
        LocalTee(headers),
        lit("Content-Type", l),
        LocalGet(media),
        v(
            MULTI,
            "putSingle",
            "(Ljava/lang/Object;Ljava/lang/Object;)V",
            l,
        )?,
    ]);
    if filtered {
        let ctx = l.builtin_instance(builtin(outgoing::CONTEXT));
        c.extend([LocalGet(10), RefIsNull, I32Eqz, If(E)]);
        field(ctx, outgoing::BUFFER, outgoing::RESULT, c);
        c.extend([LocalSet(buffer), Else]);
    }
    c.extend([StructNewDefault(out), LocalTee(buffer), Call(init)]);
    if filtered {
        c.push(End);
    }
    if intercept {
        c.push(LocalGet(ACTIVE_CHAIN));
        c.extend([
            RefIsNull,
            I32Eqz,
            If(E),
            LocalGet(PROPERTIES),
            LocalGet(raw),
            LocalGet(ty),
            LocalGet(annotations),
            LocalGet(media),
            LocalGet(headers),
        ]);
        if filtered {
            c.extend([
                LocalGet(10),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                LocalGet(buffer),
                Else,
                LocalGet(10),
                End,
            ]);
        } else {
            c.push(LocalGet(buffer));
        }
        c.extend([LocalGet(body), LocalGet(providers)]);
        c.push(LocalGet(ACTIVE_CHAIN));
        c.extend([
            StructNew(l.builtin_instance(builtin(interceptors::OUT))),
            v(interceptors::OUT_API, "proceed", "()V", l)?,
            Else,
        ]);
    }
    c.extend([
        LocalGet(writer),
        LocalGet(body),
        LocalGet(raw),
        LocalGet(ty),
        LocalGet(annotations),
        LocalGet(media),
        LocalGet(headers),
        LocalGet(buffer),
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
    if filtered {
        c.extend([
            LocalGet(10),
            RefIsNull,
            I32Eqz,
            If(E),
            LocalGet(10),
            v("java/io/OutputStream", "close", "()V", l)?,
            End,
        ]);
    }
    c.extend([
        LocalGet(buffer),
        v(stream, "toByteArray", "()[B", l)?,
        LocalSet(body),
        End,
    ]);
    Ok(())
}
