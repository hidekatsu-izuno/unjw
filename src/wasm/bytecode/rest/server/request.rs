//! Request delegates to the filter context, including after a pre-match rewrite.
use super::*;
use crate::wasm::bytecode::documents::nonnull_with;
pub(in crate::wasm::bytecode::rest) const CONTEXT: &str = "jakarta/ws/rs/core/Request$Unjw";
pub(super) const API: &str = "jakarta/ws/rs/core/Request";
const VARIANT: &str = "jakarta/ws/rs/core/Variant";
const LIST: &str = "java/util/List";

fn header<R: Read + Seek>(id: u32, key: &str, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    field(id, 0, 0, c);
    c.extend([
        lit(key, l),
        v(
            filters::API,
            "getHeaderString",
            "(Ljava/lang/String;)Ljava/lang/String;",
            l,
        )?,
    ]);
    Ok(())
}
pub(in crate::wasm::bytecode::rest) fn emit<R: Read + Seek>(
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    if name == "selectVariant" {
        return select(id, l, c);
    }
    field(id, 0, 0, c);
    c.push(v(filters::API, "getMethod", STR, l)?);
    if name == "getMethod" {
        return Ok(vec![]);
    }
    let date = desc.starts_with("(Ljava/util/Date;");
    let tag = desc.contains("Ljakarta/ws/rs/core/EntityTag;");
    let tag_slot = 1 + u32::from(date);
    let result = tag_slot + u32::from(tag);
    if date {
        nonnull_with(1, Builtin::IllegalArgumentException, l, c);
    }
    if tag {
        nonnull_with(tag_slot, Builtin::IllegalArgumentException, l, c);
        c.extend([LocalGet(tag_slot), Call(l.object_to_string()?)]);
    } else {
        c.push(NULL);
    }
    for key in [
        "If-Match",
        "If-None-Match",
        "If-Modified-Since",
        "If-Unmodified-Since",
    ] {
        header(id, key, l, c)?;
    }
    c.push(ArrayNewFixed {
        array_type_index: l.classes.load("[Ljava/lang/Object;")?,
        array_size: 6,
    });
    c.push(I32Const(i32::from(date)));
    if date {
        c.extend([LocalGet(1), v("java/util/Date", "getTime", "()J", l)?]);
    } else {
        c.push(I64Const(0));
    }
    c.extend([
        Call(l.import(Import::RestPreconditions)),
        LocalTee(result),
        I32Eqz,
        If(E),
        NULL,
        Return,
        End,
        LocalGet(result),
        Call(static_call(
            id,
            builtin("jakarta/ws/rs/core/Response"),
            "status",
            "(I)Ljakarta/ws/rs/core/Response$ResponseBuilder;",
            l,
        )?),
    ]);
    if tag {
        c.extend([
            LocalGet(tag_slot),
            v(
                "jakarta/ws/rs/core/Response$ResponseBuilder",
                "tag",
                "(Ljakarta/ws/rs/core/EntityTag;)Ljakarta/ws/rs/core/Response$ResponseBuilder;",
                l,
            )?,
        ]);
    }
    Ok(vec![ValType::I32])
}

fn select<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    nonnull_with(1, Builtin::IllegalArgumentException, l, c);
    let objects = l.classes.load("[Ljava/lang/Object;")?;
    c.extend([
        LocalGet(1),
        v(LIST, "toArray", "()[Ljava/lang/Object;", l)?,
        LocalTee(1),
        cast(objects),
        ArrayLen,
        I32Eqz,
        If(E),
    ]);
    throw(Builtin::IllegalArgumentException, l, c);
    c.push(End);
    let (ty, init) = constructor(id, builtin("java/util/ArrayList"), "()V", l)?;
    let add = v(LIST, "add", "(Ljava/lang/Object;)Z", l)?;
    c.extend([StructNewDefault(ty), LocalTee(2), Call(init)]);
    for key in ["Accept", "Accept-Language", "Accept-Encoding"] {
        c.push(LocalGet(2));
        header(id, key, l, c)?;
        c.extend([add.clone(), Drop]);
    }
    c.extend([
        I32Const(0),
        LocalSet(3),
        Block(E),
        Loop(E),
        LocalGet(3),
        LocalGet(1),
        cast(objects),
        ArrayLen,
        I32GeU,
        BrIf(1),
        LocalGet(1),
        cast(objects),
        LocalGet(3),
        ArrayGet(objects),
        LocalSet(4),
    ]);
    nonnull_with(4, Builtin::IllegalArgumentException, l, c);
    c.extend([
        LocalGet(2),
        LocalGet(4),
        v(
            VARIANT,
            "getMediaType",
            "()Ljakarta/ws/rs/core/MediaType;",
            l,
        )?,
        LocalTee(5),
        RefIsNull,
        If(BlockType::Result(PAYLOAD)),
        NULL,
        Else,
        LocalGet(5),
        Call(l.object_to_string()?),
        End,
        add.clone(),
        Drop,
    ]);
    for key in ["getLanguageString", "getEncoding"] {
        c.extend([
            LocalGet(2),
            LocalGet(4),
            v(VARIANT, key, STR, l)?,
            add.clone(),
            Drop,
        ]);
    }
    c.extend([
        LocalGet(3),
        I32Const(1),
        I32Add,
        LocalSet(3),
        Br(0),
        End,
        End,
    ]);
    let context = l.builtin_instance(builtin(filters::CONTEXT));
    field(id, 0, 0, c);
    c.extend([
        cast(context),
        StructGet {
            struct_type_index: context,
            field_index: filters::EXCHANGE,
        },
        RefAsNonNull,
        LocalGet(2),
        v(LIST, "toArray", "()[Ljava/lang/Object;", l)?,
        cast(objects),
        Call(l.import(Import::RestSelectVariant)),
        LocalTee(3),
        I32Const(-1),
        I32LtS,
        If(E),
    ]);
    throw(Builtin::IllegalStateException, l, c);
    c.extend([
        End,
        LocalGet(3),
        I32Const(0),
        I32LtS,
        If(BlockType::Result(PAYLOAD)),
        NULL,
        Else,
        LocalGet(1),
        cast(objects),
        LocalGet(3),
        ArrayGet(objects),
        End,
    ]);
    Ok(vec![PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD])
}
