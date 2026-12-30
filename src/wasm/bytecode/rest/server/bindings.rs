//! Materialize the binding plan once, before the listener is opened.
use super::*;
use crate::wasm::bytecode::rest::client::provider::{SETTINGS, multipart};
const MEDIA: &str = "jakarta/ws/rs/core/MediaType";
const PARAM: &str = "java/lang/reflect/Parameter";
const RESPONSE: &str = "jakarta/ws/rs/core/Response";
const ITER: &str = "java/util/Iterator";
const ENTRY: &str = "java/util/Map$Entry";
pub(super) const EXT: ValType = ValType::Ref(wasm_encoder::RefType::EXTERNREF);
pub(super) fn register<R: Read + Seek>(
    id: u32,
    converters: bool,
    single: bool,
    inject: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let objects = l.classes.load("[Ljava/lang/Object;")?;
    let params = l.classes.load("[Ljava/lang/reflect/Parameter;")?;
    let readers = readers::enabled(l) || l.classes.may_supply_spi(READ);
    let form = readers || l.classes.may_use_rest_multipart();
    let mask = direct::context_mask(l)?;
    let view = contexts::scoped(mask, l);
    let extended = view || inject || direct::extended_parameters(l);
    let width = if extended {
        9
    } else if form {
        6
    } else {
        5
    };
    let first = if view {
        4
    } else if extended {
        2
    } else if readers {
        3
    } else if form {
        2
    } else {
        1
    };
    c.extend([
        LocalGet(14),
        v(
            METHOD,
            "getParameters",
            "()[Ljava/lang/reflect/Parameter;",
            l,
        )?,
        LocalSet(18),
    ]);
    if inject {
        injection::register(single, l, c)?;
    }
    let params = if inject { objects } else { params };
    let annotated = if inject { injection::ELEMENT } else { PARAM };
    c.extend([LocalGet(18), cast(params)]);
    if converters {
        c.extend([
            ArrayLen,
            ArrayNewDefault(objects),
            LocalSet(36),
            LocalGet(18),
            cast(params),
        ]);
    }
    c.extend([
        ArrayLen,
        I32Const(width),
        I32Mul,
        I32Const(first),
        I32Add,
        ArrayNewDefault(objects),
        LocalTee(20),
        cast(objects),
        I32Const(0),
        LocalGet(15),
        ArraySet(objects),
    ]);
    if extended {
        c.extend([
            LocalGet(20),
            cast(objects),
            I32Const(1),
            lit(
                match (readers, view) {
                    (true, true) => "@parameters+readers+uri",
                    (true, false) => "@parameters+readers",
                    (false, true) => "@parameters+uri",
                    (false, false) => "@parameters",
                },
                l,
            ),
            ArraySet(objects),
        ]);
        if view {
            c.extend([
                LocalGet(20),
                cast(objects),
                I32Const(2),
                LocalGet(2),
                v(CONFIG, "rootPath", STR, l)?,
                ArraySet(objects),
                LocalGet(20),
                cast(objects),
                I32Const(3),
                LocalGet(12),
                ArraySet(objects),
            ]);
        }
        // The path has already been added to the route key. Reuse its
        // temporary for the method/class default, once per registration.
        annotation(14, METHOD, "jakarta/ws/rs/Encoded", l, c)?;
        c.extend([LocalTee(6), RefIsNull, If(E)]);
        annotation(11, CLASS, "jakarta/ws/rs/Encoded", l, c)?;
        c.extend([LocalSet(6), End]);
    }
    c.extend([
        I32Const(0),
        LocalSet(21),
        Block(E),
        Loop(E),
        LocalGet(21),
        LocalGet(18),
        cast(params),
        ArrayLen,
        I32GeU,
        BrIf(1),
        LocalGet(18),
        cast(params),
        LocalGet(21),
        ArrayGet(params),
        LocalSet(19),
    ]);
    if inject {
        injection::types(l, c)?;
    }
    for (index, kind) in [
        "",
        "PathParam",
        "QueryParam",
        "HeaderParam",
        "DefaultValue",
        "FormParam",
        "MatrixParam",
        "CookieParam",
        "Encoded",
    ][..width as usize]
        .iter()
        .enumerate()
    {
        c.extend([
            LocalGet(20),
            cast(objects),
            LocalGet(21),
            I32Const(width),
            I32Mul,
            I32Const(index as i32 + first),
            I32Add,
        ]);
        if *kind == "Encoded" {
            annotation(19, annotated, "jakarta/ws/rs/Encoded", l, c)?;
            c.extend([
                RefIsNull,
                LocalGet(6),
                RefIsNull,
                I32And,
                If(BlockType::Result(PAYLOAD)),
                NULL,
                Else,
                lit("1", l),
                End,
            ]);
        } else if kind.is_empty() {
            if mask != 0 {
                annotation(19, annotated, "jakarta/ws/rs/core/Context", l, c)?;
                c.extend([
                    RefIsNull,
                    I32Eqz,
                    If(BlockType::Result(PAYLOAD)),
                    lit("@Context ", l),
                    Else,
                    lit("", l),
                    End,
                ]);
            }
            if inject {
                annotation(19, annotated, "jakarta/ws/rs/BeanParam", l, c)?;
                c.extend([
                    RefIsNull,
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(46),
                    v("java/lang/reflect/Type", "getTypeName", STR, l)?,
                    Else,
                    lit("@Bean", l),
                    End,
                ]);
            } else {
                c.extend([
                    LocalGet(19),
                    v(
                        PARAM,
                        "getParameterizedType",
                        "()Ljava/lang/reflect/Type;",
                        l,
                    )?,
                    v("java/lang/reflect/Type", "getTypeName", STR, l)?,
                ]);
            }
            if mask != 0 {
                c.push(v(
                    STRING,
                    "concat",
                    "(Ljava/lang/String;)Ljava/lang/String;",
                    l,
                )?);
            }
        } else {
            let ty = format!("jakarta/ws/rs/{kind}");
            annotation(19, annotated, &ty, l, c)?;
            c.extend([
                LocalTee(23),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                NULL,
                Else,
                LocalGet(23),
                v(&ty, "value", STR, l)?,
                End,
            ]);
        }
        c.push(ArraySet(objects));
    }
    if converters {
        converters::prepare(id, first, width, inject, l, c)?;
    }
    c.extend([
        LocalGet(21),
        I32Const(1),
        I32Add,
        LocalSet(21),
        Br(0),
        End,
        End,
    ]);
    if inject {
        injection::encoded_sites(single, first, width, l, c)?;
    }
    if converters {
        c.extend([
            LocalGet(33),
            LocalGet(30),
            LocalGet(36),
            v(
                MAP,
                "put",
                "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                l,
            )?,
            Drop,
        ]);
    }
    c.extend([
        LocalGet(17),
        LocalGet(20),
        cast(objects),
        I32Const(l.classes.target_release().into()),
    ]);
    let strings = l.classes.load("[Ljava/lang/String;")?;
    for ty in ["jakarta/ws/rs/Consumes", "jakarta/ws/rs/Produces"] {
        annotation(14, METHOD, ty, l, c)?;
        c.extend([LocalTee(23), RefIsNull, If(E)]);
        annotation(11, CLASS, ty, l, c)?;
        c.extend([
            LocalSet(23),
            End,
            LocalGet(23),
            RefIsNull,
            If(BlockType::Result(PAYLOAD)),
            NULL,
            Else,
            LocalGet(23),
            v(ty, "value", "()[Ljava/lang/String;", l)?,
            End,
            RefCastNullable(wasm_encoder::HeapType::Concrete(strings)),
        ]);
    }
    c.extend([
        Call(l.import(Import::RestRegisterMedia)),
        LocalTee(17),
        RefIsNull,
        If(E),
    ]);
    throw(Builtin::IllegalArgumentException, l, c);
    c.push(End);
    Ok(())
}
// The route resolver has already checked media before decoding the body.
pub(super) fn negotiate<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let chars = l.classes.load("[C")?;
    let bytes = l.classes.load("[B")?;
    c.extend([
        LocalGet(6),
        RefAsNonNull,
        I32Const(-3),
        I32Const(0),
        ArrayNewDefault(chars),
        I32Const(0),
        ArrayNewDefault(bytes),
        Call(l.import(Import::RestArgument)),
        LocalSet(26),
        LocalTee(9),
        If(E),
        LocalGet(6),
        RefAsNonNull,
        LocalGet(9),
        I32Const(0),
        ArrayNewDefault(bytes),
        Call(l.import(Import::RestReply)),
        I32Const(0),
        Return,
        End,
        LocalGet(26),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(26),
        cast(chars),
        StructNew(l.runtime_string()),
        LocalSet(26),
        End,
    ]);
    Ok(())
}
pub(super) fn bind_or_throw<R: Read + Seek>(
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    c.push(Block(E));
    ex::open_catch(c);
    let converters = converters::enabled(l);
    arguments(id, converters, l, c)?;
    c.push(Br(2));
    ex::close_catch(c);
    c.push(LocalTee(10));
    let number = l.classes.load_builtin(Builtin::NumberFormatException);
    l.type_test(number, c);
    if converters {
        c.extend([LocalGet(9), I32Const(18), I32Eq, LocalGet(10)]);
        let runtime = l.classes.load_builtin(Builtin::RuntimeException);
        l.type_test(runtime, c);
        c.extend([I32And, LocalGet(10)]);
        let web = l
            .classes
            .load_builtin(builtin("jakarta/ws/rs/WebApplicationException"));
        l.type_test(web, c);
        c.extend([I32Eqz, I32And, I32Or]);
    }
    c.extend([I32Eqz, If(E), LocalGet(10), Throw(ex::TAG), End]);

    // Consult the parameter annotation only on failure. The successful
    // conversion path uses the binding plan and needs no reflection.
    let inject = !injection::routes(l)?.is_empty();
    let annotated = if inject { injection::ELEMENT } else { PARAM };
    let params = if inject {
        c.push(LocalGet(27));
        l.classes.load("[Ljava/lang/Object;")?
    } else {
        c.extend([
            LocalGet(3),
            v(
                METHOD,
                "getParameters",
                "()[Ljava/lang/reflect/Parameter;",
                l,
            )?,
        ]);
        l.classes.load("[Ljava/lang/reflect/Parameter;")?
    };
    c.extend([cast(params), LocalGet(8), ArrayGet(params), LocalSet(12)]);
    annotation(12, annotated, "jakarta/ws/rs/HeaderParam", l, c)?;
    c.push(RefIsNull);
    if inject || direct::extended_parameters(l) {
        annotation(12, annotated, "jakarta/ws/rs/CookieParam", l, c)?;
        c.extend([RefIsNull, I32And]);
    }
    if l.classes.may_use_rest_multipart() {
        annotation(12, annotated, "jakarta/ws/rs/FormParam", l, c)?;
        c.extend([RefIsNull, I32And]);
    }
    c.push(If(E));
    for exception in ["NotFoundException", "BadRequestException"] {
        let (class, init) = constructor(
            id,
            builtin(&format!("jakarta/ws/rs/{exception}")),
            "(Ljava/lang/Throwable;)V",
            l,
        )?;
        c.extend([
            StructNewDefault(class),
            LocalTee(12),
            LocalGet(10),
            Call(init),
            LocalGet(12),
            Throw(ex::TAG),
        ]);
        if exception == "NotFoundException" {
            c.push(Else);
        }
    }
    c.extend([End, End]);
    Ok(())
}

fn arguments<R: Read + Seek>(
    id: u32,
    converters: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let objects = l.classes.load("[Ljava/lang/Object;")?;
    let chars = l.classes.load("[C")?;
    let bytes = l.classes.load("[B")?;
    if !injection::routes(l)?.is_empty() {
        c.extend([LocalGet(27), cast(objects), ArrayLen]);
    } else {
        c.extend([LocalGet(3), v(METHOD, "getParameterCount", "()I", l)?]);
    }
    c.extend([
        ArrayNewDefault(objects),
        LocalSet(7),
        Block(E),
        Loop(E),
        LocalGet(8),
        LocalGet(7),
        cast(objects),
        ArrayLen,
        I32GeU,
        BrIf(1),
        NULL,
        LocalSet(12),
        Block(E),
        Loop(E),
        LocalGet(6),
        RefAsNonNull,
        LocalGet(8),
        I32Const(0),
        ArrayNewDefault(chars),
        I32Const(0),
        ArrayNewDefault(bytes),
        Call(l.import(Import::RestArgument)),
        LocalSet(10),
        LocalSet(9),
        LocalGet(9),
        I32Const(8),
        I32ShrU,
        LocalSet(15),
        LocalGet(9),
        I32Const(255),
        I32And,
        LocalSet(9),
    ]);
    if converters {
        converters::convert(id, l, c)?;
    }
    c.extend([LocalGet(15), If(E), LocalGet(12), RefIsNull, If(E)]);
    let collections = [
        (1, "ArrayList", "List"),
        (2, "LinkedHashSet", "Set"),
        (3, "TreeSet", "SortedSet"),
    ];
    for (shape, implementation, _) in collections {
        let (class, init) = constructor(
            id,
            builtin(&format!("java/util/{implementation}")),
            "()V",
            l,
        )?;
        c.extend([
            LocalGet(15),
            I32Const(shape),
            I32Eq,
            If(E),
            StructNewDefault(class),
            LocalTee(12),
            Call(init),
            End,
        ]);
    }
    c.extend([
        End,
        End,
        LocalGet(10),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(9),
        I32Const(1),
        I32Ne,
        If(E),
        LocalGet(10),
        cast(chars),
        StructNew(l.runtime_string()),
        LocalSet(10),
    ]);
    if readers::enabled(l) || l.classes.may_supply_spi(READ) {
        readers::decode(id, l, c)?;
    }
    if l.classes.may_use_rest_multipart() {
        c.extend([
            LocalGet(9),
            I32Const(9),
            I32GeU,
            LocalGet(9),
            I32Const(12),
            I32LeU,
            I32And,
            If(E),
            LocalGet(16),
            RefIsNull,
            If(E),
            LocalGet(10),
            v(STRING, "isEmpty", "()Z", l)?,
            If(E),
        ]);
        reply(415, bytes, l, c);
        c.extend([End, Block(E)]);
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
            LocalTee(10),
            v(MEDIA, "getType", STR, l)?,
            lit("multipart", l),
            v(STRING, "equalsIgnoreCase", "(Ljava/lang/String;)Z", l)?,
            LocalGet(10),
            v(MEDIA, "getSubtype", STR, l)?,
            lit("form-data", l),
            v(STRING, "equalsIgnoreCase", "(Ljava/lang/String;)Z", l)?,
            I32And,
            I32Eqz,
            If(E),
        ]);
        reply(415, bytes, l, c);
        c.extend([
            End,
            LocalGet(6),
            RefAsNonNull,
            I32Const(-1),
            I32Const(0),
            ArrayNewDefault(chars),
            I32Const(0),
            ArrayNewDefault(bytes),
            Call(l.import(Import::RestArgument)),
            LocalSet(12),
            Drop,
            LocalGet(12),
            LocalGet(10),
            Call(static_call(
                id,
                builtin(SETTINGS),
                "decodeParts",
                multipart::DECODE,
                l,
            )?),
            LocalSet(16),
            Br(2),
        ]);
        ex::close_catch(c);
        c.push(LocalSet(12));
        for ty in [
            "jakarta/ws/rs/ProcessingException",
            "java/lang/IllegalArgumentException",
        ] {
            let class = l.classes.load_builtin(builtin(ty));
            c.push(LocalGet(12));
            l.type_test(class, c);
            c.push(If(E));
            reply(400, bytes, l, c);
            c.push(End);
        }
        c.extend([
            LocalGet(12),
            Throw(ex::TAG),
            End,
            End,
            LocalGet(16),
            LocalSet(10),
            LocalGet(9),
            I32Const(9),
            I32Ne,
            If(E),
        ]);
        named_part(id, l, c)?;
        c.extend([End, End]);
    }
    for (kind, ty) in [
        (2, "Integer"),
        (3, "Long"),
        (4, "Boolean"),
        (5, "Short"),
        (6, "Byte"),
        (7, "Float"),
        (8, "Double"),
    ] {
        c.extend([
            LocalGet(9),
            I32Const(kind),
            I32Eq,
            If(E),
            LocalGet(10),
            Call(static_call(
                id,
                builtin(&format!("java/lang/{ty}")),
                "valueOf",
                &format!("(Ljava/lang/String;)Ljava/lang/{ty};"),
                l,
            )?),
            LocalSet(10),
            End,
        ]);
    }
    c.extend([
        End,
        LocalGet(15),
        If(E),
        LocalGet(12),
        LocalGet(10),
        v("java/util/Collection", "add", "(Ljava/lang/Object;)Z", l)?,
        Drop,
        Br(2),
        End,
        End,
        Br(1),
        End,
        End,
    ]);
    for (shape, _, interface) in collections {
        c.extend([
            LocalGet(15),
            I32Const(shape),
            I32Eq,
            If(E),
            LocalGet(12),
            Call(static_call(
                id,
                builtin("java/util/Collections"),
                &format!("unmodifiable{interface}"),
                &format!("(Ljava/util/{interface};)Ljava/util/{interface};"),
                l,
            )?),
            LocalSet(10),
            End,
        ]);
    }
    let mask = direct::context_mask(l)?;
    contexts::bind(id, mask, l, c)?;
    if contexts::events(mask) {
        events::bind(id, l, c);
    }
    c.extend([
        LocalGet(7),
        cast(objects),
        LocalGet(8),
        LocalGet(10),
        ArraySet(objects),
        LocalGet(8),
        I32Const(1),
        I32Add,
        LocalSet(8),
        Br(0),
        End,
        End,
    ]);
    Ok(())
}
// Read the parameter name and optional default from the binding plan.
// The ordered list is parsed once per request. A scalar uses the first match.
fn named_part<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let chars = l.classes.load("[C")?;
    let bytes = l.classes.load("[B")?;
    let arg = l.import(Import::RestArgument);
    c.extend([
        LocalGet(6),
        RefAsNonNull,
        LocalGet(8),
        I32Const(0),
        ArrayNewDefault(chars),
        I32Const(0),
        ArrayNewDefault(bytes),
        Call(arg),
        cast(chars),
        StructNew(l.runtime_string()),
        LocalSet(13),
        Drop,
        LocalGet(16),
        LocalGet(13),
        LocalGet(9),
        I32Const(10),
        I32Sub,
        Call(static_call(
            id,
            builtin(SETTINGS),
            "namedPart",
            multipart::NAMED,
            l,
        )?),
        LocalTee(10),
        RefIsNull,
        LocalGet(9),
        I32Const(10),
        I32Eq,
        I32And,
        If(E),
        LocalGet(6),
        RefAsNonNull,
        LocalGet(8),
        I32Const(0),
        ArrayNewDefault(chars),
        I32Const(0),
        ArrayNewDefault(bytes),
        Call(arg),
        LocalSet(10),
        Drop,
        LocalGet(10),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(10),
        cast(chars),
        StructNew(l.runtime_string()),
        LocalSet(10),
        End,
        End,
    ]);
    Ok(())
}
pub(super) fn iterate<R: Read + Seek>(slot: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.extend([
        v(
            "java/lang/Iterable",
            "iterator",
            "()Ljava/util/Iterator;",
            l,
        )?,
        LocalSet(slot),
        Block(E),
        Loop(E),
        LocalGet(slot),
        v(ITER, "hasNext", "()Z", l)?,
        I32Eqz,
        BrIf(1),
        LocalGet(slot),
        v(ITER, "next", OBJ, l)?,
    ]);
    Ok(())
}
fn header<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let chars = l.classes.load("[C")?;
    c.extend([LocalGet(6), RefAsNonNull]);
    for slot in [12, 13] {
        field(l.runtime_string(), 0, slot, c);
        c.push(cast(chars));
    }
    c.extend([Call(l.import(Import::RestHeader)), I32Eqz, If(E)]);
    throw(Builtin::IllegalArgumentException, l, c);
    c.push(End);
    Ok(())
}
// Only a declared List<EntityPart> selects the multipart writer implicitly.
pub(super) fn wrap_parts<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    multipart::is_list(5, l, c);
    c.extend([
        If(E),
        LocalGet(3),
        v(
            METHOD,
            "getGenericReturnType",
            "()Ljava/lang/reflect/Type;",
            l,
        )?,
    ]);
    multipart::is_parts_type(l, c)?;
    c.extend([
        If(E),
        LocalGet(5),
        lit("multipart/form-data", l),
        Call(static_call(
            id,
            builtin(RESPONSE),
            "ok",
            "(Ljava/lang/Object;Ljava/lang/String;)Ljakarta/ws/rs/core/Response$ResponseBuilder;",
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
        End,
    ]);
    Ok(())
}

pub(super) fn response<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let bytes = l.classes.load("[B")?;
    let resp = l.classes.load_builtin(builtin(RESPONSE));
    c.extend([I32Const(200), LocalSet(9), LocalGet(5)]);
    l.type_test(resp, c);
    c.extend([
        If(E),
        LocalGet(5),
        LocalTee(11),
        v(RESPONSE, "getStatus", "()I", l)?,
        LocalSet(9),
        LocalGet(11),
        v(RESPONSE, "getEntity", OBJ, l)?,
        LocalSet(5),
    ]);
    if writers::handles(l) {
        writers::encode(id, l, c)?;
    }
    c.extend([
        LocalGet(11),
        v(
            RESPONSE,
            "getMediaType",
            "()Ljakarta/ws/rs/core/MediaType;",
            l,
        )?,
        RefIsNull,
        I32Eqz,
        If(E),
        NULL,
        LocalSet(26),
        End,
    ]);
    outbound::unwrap_entity(5, l, c)?;
    if l.classes.may_use_rest_multipart() {
        // Serialize first so getStringHeaders includes the generated boundary.
        multipart::is_list(5, l, c);
        c.extend([
            If(E),
            LocalGet(11),
            v(
                RESPONSE,
                "getMediaType",
                "()Ljakarta/ws/rs/core/MediaType;",
                l,
            )?,
            LocalTee(12),
            RefIsNull,
            I32Eqz,
            If(E),
            LocalGet(12),
            v(MEDIA, "getType", STR, l)?,
            lit("multipart", l),
            v(STRING, "equalsIgnoreCase", "(Ljava/lang/String;)Z", l)?,
            If(E),
            LocalGet(5),
            LocalGet(12),
            LocalGet(11),
            v(
                RESPONSE,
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
            LocalSet(5),
            End,
            End,
            End,
        ]);
    }
    c.extend([
        LocalGet(11),
        v(
            RESPONSE,
            "getStringHeaders",
            "()Ljakarta/ws/rs/core/MultivaluedMap;",
            l,
        )?,
        v("java/util/Map", "entrySet", "()Ljava/util/Set;", l)?,
    ]);
    iterate(7, l, c)?;
    c.extend([
        LocalTee(10),
        v(ENTRY, "getKey", OBJ, l)?,
        LocalSet(12),
        LocalGet(10),
        v(ENTRY, "getValue", OBJ, l)?,
    ]);
    iterate(14, l, c)?;
    c.push(LocalSet(13));
    header(l, c)?;
    c.extend([Br(0), End, End, Br(0), End, End, Else]);
    outbound::unwrap_entity(5, l, c)?;
    c.extend([
        End,
        LocalGet(26),
        RefIsNull,
        I32Eqz,
        If(E),
        lit("Content-Type", l),
        LocalSet(12),
        LocalGet(26),
        LocalSet(13),
    ]);
    header(l, c)?;
    c.extend([
        End,
        LocalGet(5),
        RefIsNull,
        If(E),
        I32Const(0),
        ArrayNewDefault(bytes),
        LocalSet(5),
        Else,
        LocalGet(5),
    ]);
    l.type_test(bytes, c);
    c.extend([
        If(E),
        LocalGet(11),
        RefIsNull,
        If(BlockType::Result(ValType::I32)),
        I32Const(1),
        Else,
        LocalGet(11),
        v(
            RESPONSE,
            "getMediaType",
            "()Ljakarta/ws/rs/core/MediaType;",
            l,
        )?,
        RefIsNull,
        End,
        LocalGet(26),
        RefIsNull,
        I32And,
        If(E),
        lit("Content-Type", l),
        LocalSet(12),
        lit("application/octet-stream", l),
        LocalSet(13),
    ]);
    header(l, c)?;
    c.extend([
        End,
        Else,
        LocalGet(5),
        Call(l.object_to_string()?),
        LocalGet(26),
        RefIsNull,
        If(BlockType::Result(PAYLOAD)),
        LocalGet(11),
        RefIsNull,
        If(BlockType::Result(PAYLOAD)),
        NULL,
        Else,
        LocalGet(11),
        v(
            RESPONSE,
            "getMediaType",
            "()Ljakarta/ws/rs/core/MediaType;",
            l,
        )?,
        End,
        Else,
        LocalGet(26),
        Call(static_call(
            id,
            builtin(MEDIA),
            "valueOf",
            "(Ljava/lang/String;)Ljakarta/ws/rs/core/MediaType;",
            l,
        )?),
        End,
        LocalTee(12),
        RefIsNull,
        If(BlockType::Result(PAYLOAD)),
        lit("UTF-8", l),
        Else,
    ]);
    part::charset(12, l, c)?;
    c.extend([
        End,
        v(STRING, "getBytes", "(Ljava/lang/String;)[B", l)?,
        LocalSet(5),
        End,
        End,
        LocalGet(11),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(11),
        v(RESPONSE, "close", "()V", l)?,
        End,
        LocalGet(6),
        RefAsNonNull,
        LocalGet(9),
        LocalGet(5),
        cast(bytes),
        Call(l.import(Import::RestReply)),
        I32Const(0),
        Return,
    ]);
    Ok(())
}
