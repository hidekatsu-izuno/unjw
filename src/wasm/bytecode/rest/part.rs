//! REST multipart builders retain caller streams until a consumer requests the body.
pub(super) mod providers;
use super::*;
use crate::wasm::bytecode::{
    collections::constructor,
    concat::word,
    documents::{cast, field, nonnull_with, throw, virtual_call},
    exceptions as errors,
    instant::static_call,
    link::NULL_REF,
};
use W::*;

pub(super) const API: &str = "jakarta/ws/rs/core/EntityPart";
pub(super) const BUILDER_API: &str = "jakarta/ws/rs/core/EntityPart$Builder";
pub(super) const VALUE: &str = "jakarta/ws/rs/core/EntityPart$UnjwPart";
pub(super) const BUILDER: &str = "jakarta/ws/rs/core/EntityPart$UnjwBuilder";
const NAME: u32 = 0;
const FILE: u32 = 1;
const HEADERS: u32 = 2;
const BODY: u32 = 3;
// A builder retains the declared writer type. A finished part stores its media type.
const TYPE: u32 = 4;
const MEDIA: &str = "jakarta/ws/rs/core/MediaType";
const MAP: &str = "java/util/Map";
const COLLECTIONS: &str = "java/util/Collections";
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
const STR: &str = "()Ljava/lang/String;";
const OBJ: &str = "()Ljava/lang/Object;";
const E: BlockType = BlockType::Empty;
const REF: BlockType = BlockType::Result(PAYLOAD);
const NULL: W<'static> = RefNull(NULL_REF);
const INVALID: Builtin = Builtin::IllegalArgumentException;
const STATE: Builtin = Builtin::IllegalStateException;
type Code = Vec<W<'static>>;

fn call<R: Read + Seek>(
    owner: &str,
    name: &str,
    desc: &str,
    l: &mut Linker<R>,
) -> Result<W<'static>> {
    Ok(Call(virtual_call(builtin(owner), name, desc, l)?))
}

fn set(id: u32, slot: u32) -> W<'static> {
    StructSet {
        struct_type_index: id,
        field_index: slot,
    }
}

pub(super) fn create<R: Read + Seek>(
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    nonnull_with(1, INVALID, l, c);
    multivalued::header_map(id, 2, l, c)?;
    c.extend([
        LocalGet(1),
        NULL,
        LocalGet(2),
        NULL,
        NULL,
        StructNew(l.builtin_instance(builtin(BUILDER))),
    ]);
    Ok(vec![PAYLOAD])
}

fn singleton<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.extend([
        Call(static_call(
            id,
            builtin(COLLECTIONS),
            "singletonList",
            "(Ljava/lang/Object;)Ljava/util/List;",
            l,
        )?),
        call(MAP, "put", PUT, l)?,
        Drop,
    ]);
    Ok(())
}

fn media<R: Read + Seek>(id: u32, l: &mut Linker<R>) -> Result<W<'static>> {
    Ok(Call(static_call(
        id,
        builtin(MEDIA),
        "valueOf",
        "(Ljava/lang/String;)Ljakarta/ws/rs/core/MediaType;",
        l,
    )?))
}

fn add_headers<R: Read + Seek>(
    many: bool,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    // Defensive copy on insertion makes the lists shareable across builds.
    let (list, init) = constructor(
        id,
        builtin("java/util/ArrayList"),
        "(Ljava/util/Collection;)V",
        l,
    )?;
    let entry = "java/util/Map$Entry";
    let iter = "java/util/Iterator";
    if many {
        c.extend([
            LocalGet(1),
            call(MAP, "entrySet", "()Ljava/util/Set;", l)?,
            call("java/util/Set", "iterator", "()Ljava/util/Iterator;", l)?,
            LocalSet(2),
            Block(E),
            Loop(E),
            LocalGet(2),
            call(iter, "hasNext", "()Z", l)?,
            I32Eqz,
            BrIf(1),
            LocalGet(2),
            call(iter, "next", OBJ, l)?,
            LocalSet(3),
            LocalGet(3),
            call(entry, "getKey", OBJ, l)?,
            LocalSet(4),
        ]);
        nonnull_with(4, INVALID, l, c);
    } else {
        nonnull_with(2, INVALID, l, c);
        c.extend([LocalGet(1), LocalSet(4)]);
    }
    field(id, HEADERS, 0, c);
    c.extend([LocalGet(4), StructNewDefault(list), LocalTee(5)]);
    if many {
        c.extend([LocalGet(3), call(entry, "getValue", OBJ, l)?]);
    } else {
        c.extend([
            LocalGet(2),
            Call(static_call(
                id,
                builtin("java/util/Arrays"),
                "asList",
                "([Ljava/lang/Object;)Ljava/util/List;",
                l,
            )?),
        ]);
    }
    c.extend([
        Call(init),
        LocalGet(5),
        Call(static_call(
            id,
            builtin(COLLECTIONS),
            "unmodifiableList",
            "(Ljava/util/List;)Ljava/util/List;",
            l,
        )?),
        call(MAP, "put", PUT, l)?,
        Drop,
    ]);
    if many {
        c.extend([Br(0), End, End]);
    }
    c.push(LocalGet(0));
    Ok(vec![PAYLOAD; if many { 4 } else { 3 }])
}

pub(super) fn raw_type<R: Read + Seek>(
    local: u32,
    desc: &str,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    nonnull_with(local, INVALID, l, c);
    c.push(LocalGet(local));
    if desc.contains("GenericType;") {
        c.push(call(
            "jakarta/ws/rs/core/GenericType",
            "getRawType",
            "()Ljava/lang/Class;",
            l,
        )?);
    }
    Ok(())
}

pub(super) fn emit<R: Read + Seek>(
    owner: &str,
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    if owner == VALUE {
        match name {
            "getName" => field(id, NAME, 0, c),
            "getHeaders" => field(id, HEADERS, 0, c),
            "getMediaType" => field(id, TYPE, 0, c),
            "getFileName" => {
                field(id, FILE, 0, c);
                c.push(Call(static_call(
                    id,
                    builtin("java/util/Optional"),
                    "ofNullable",
                    "(Ljava/lang/Object;)Ljava/util/Optional;",
                    l,
                )?));
            }
            "getContent" => return read(id, desc, l, c),
            _ => anyhow::bail!("unknown EntityPart method {name}"),
        }
        return Ok(vec![]);
    }
    if name == "build" {
        return build(id, l, c);
    }
    nonnull_with(1, INVALID, l, c);
    match name {
        "header" | "headers" => return add_headers(name == "headers", id, l, c),
        "mediaType" => {
            field(id, HEADERS, 0, c);
            c.extend([Call(word("Content-Type", l)), LocalGet(1)]);
            if desc.starts_with("(Ljava/lang/String;") {
                c.push(media(id, l)?);
            }
            c.push(call(MEDIA, "toString", STR, l)?);
            singleton(id, l, c)?;
        }
        "fileName" => c.extend([LocalGet(0), cast(id), LocalGet(1), set(id, FILE)]),
        "content" => {
            c.extend([LocalGet(0), cast(id)]);
            if desc.starts_with("(Ljava/io/InputStream;") {
                c.push(NULL);
            } else if desc.starts_with("(Ljava/lang/Object;)") {
                c.extend([
                    LocalGet(1),
                    Call(virtual_call(
                        Builtin::Object,
                        "getClass",
                        "()Ljava/lang/Class;",
                        l,
                    )?),
                ]);
            } else {
                if desc.contains("GenericType;") && providers::enabled(false, l) {
                    nonnull_with(2, INVALID, l, c);
                    c.push(LocalGet(2));
                } else {
                    raw_type(2, desc, l, c)?;
                }
            }
            c.extend([
                set(id, TYPE),
                LocalGet(0),
                cast(id),
                LocalGet(1),
                set(id, BODY),
            ]);
        }
        _ => anyhow::bail!("unknown EntityPart builder method {name}"),
    }
    c.push(LocalGet(0));
    Ok(vec![])
}

// Escape the two quoted-string delimiters and reject line breaks before
// composing the Content-Disposition field.
fn quoted<R: Read + Seek>(id: u32, index: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let find = virtual_call(Builtin::String, "indexOf", "(I)I", l)?;
    for byte in [b'\r', b'\n'] {
        field(id, index, 0, c);
        c.extend([
            I32Const(byte as i32),
            Call(find),
            I32Const(0),
            I32GeS,
            If(E),
        ]);
        throw(INVALID, l, c);
        c.push(End);
    }
    field(id, index, 0, c);
    let replace = virtual_call(
        Builtin::String,
        "replace",
        "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Ljava/lang/String;",
        l,
    )?;
    for (a, b) in [("\\", "\\\\"), ("\"", "\\\"")] {
        c.extend([Call(word(a, l)), Call(word(b, l)), Call(replace)]);
    }
    Ok(())
}

pub(super) fn charset<R: Read + Seek>(local: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.extend([
        LocalGet(local),
        call(MEDIA, "getParameters", "()Ljava/util/Map;", l)?,
        Call(word("charset", l)),
        Call(word("UTF-8", l)),
        call(MAP, "getOrDefault", PUT, l)?,
    ]);
    Ok(())
}

fn build<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    field(id, BODY, 0, c);
    c.push(LocalSet(1));
    nonnull_with(1, STATE, l, c);
    multivalued::header_map(id, 2, l, c)?;
    c.push(LocalGet(2));
    field(id, HEADERS, 0, c);
    c.push(call(MAP, "putAll", "(Ljava/util/Map;)V", l)?);
    c.extend([
        LocalGet(2),
        Call(word("Content-Disposition", l)),
        Call(word("form-data; name=\"", l)),
    ]);
    quoted(id, NAME, l, c)?;
    field(id, FILE, 0, c);
    c.extend([
        RefIsNull,
        If(REF),
        Call(word("\"", l)),
        Else,
        Call(word("\"; filename=\"", l)),
    ]);
    quoted(id, FILE, l, c)?;
    c.extend([
        Call(word("\"", l)),
        Call(l.concatenate_strings(3)),
        End,
        Call(l.concatenate_strings(3)),
    ]);
    singleton(id, l, c)?;
    let key = word("Content-Type", l);
    c.extend([
        LocalGet(2),
        Call(key),
        call(MAP, "get", GET, l)?,
        LocalTee(3),
        RefIsNull,
        If(E),
    ]);
    field(id, FILE, 0, c);
    c.extend([
        RefIsNull,
        If(REF),
        Call(word("text/plain", l)),
        Else,
        Call(word("application/octet-stream", l)),
        End,
        LocalSet(4),
        LocalGet(2),
        Call(key),
        LocalGet(4),
    ]);
    singleton(id, l, c)?;
    c.extend([
        Else,
        LocalGet(3),
        I32Const(0),
        call("java/util/List", "get", "(I)Ljava/lang/Object;", l)?,
        LocalSet(4),
        End,
        LocalGet(4),
        media(id, l)?,
        LocalSet(4),
    ]);
    // Stream content is never read here. Materialize object content using
    // the final media type, including charset changes after content().
    field(id, TYPE, 0, c);
    c.extend([LocalTee(3), RefIsNull, I32Eqz, If(E)]);
    let writer = providers::enabled(false, l);
    if writer {
        providers::write(id, l, c)?;
    }
    let (input, init) = constructor(id, Builtin::ByteArrayInputStream, "([B)V", l)?;
    let string = l.classes.load_builtin(Builtin::String);
    let bytes = l.classes.load("[B")?;
    c.extend([
        LocalGet(3),
        Call(l.class_mirror(string).1),
        RefEq,
        If(E),
        LocalGet(1),
    ]);
    charset(4, l, c)?;
    c.extend([
        Call(virtual_call(
            Builtin::String,
            "getBytes",
            "(Ljava/lang/String;)[B",
            l,
        )?),
        LocalSet(1),
        Else,
        LocalGet(3),
        Call(l.class_mirror(bytes).1),
        RefEq,
        I32Eqz,
        If(E),
    ]);
    throw(STATE, l, c);
    c.extend([End, End]);
    if writer {
        c.push(End);
    }
    c.extend([
        StructNewDefault(input),
        LocalTee(3),
        LocalGet(1),
        Call(init),
        LocalGet(3),
        LocalSet(1),
        End,
    ]);
    field(id, NAME, 0, c);
    field(id, FILE, 0, c);
    c.extend([
        LocalGet(2),
        Call(static_call(
            id,
            builtin(COLLECTIONS),
            "unmodifiableMap",
            "(Ljava/util/Map;)Ljava/util/Map;",
            l,
        )?),
        StructNew(l.builtin_instance(builtin(multivalued::HASH))),
        LocalGet(1),
        LocalGet(4),
        StructNew(l.builtin_instance(builtin(VALUE))),
    ]);
    Ok(vec![PAYLOAD; if writer { 9 } else { 4 }])
}

fn read<R: Read + Seek>(
    id: u32,
    desc: &str,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let raw = desc.starts_with("()");
    let input = if raw { 1 } else { 2 };
    field(id, BODY, 0, c);
    c.push(LocalSet(input));
    nonnull_with(input, STATE, l, c);
    c.extend([LocalGet(0), cast(id), NULL, set(id, BODY)]);
    if raw {
        c.push(LocalGet(input));
        return Ok(vec![PAYLOAD]);
    }
    let bytes = l.classes.load("[B")?;
    let (string, init) = constructor(id, Builtin::String, "([BLjava/lang/String;)V", l)?;
    // Mark consumed before calling user code, including on failed conversion.
    c.push(Block(E));
    errors::open_catch(c);
    raw_type(1, desc, l, c)?;
    c.push(LocalSet(3));
    let reader = providers::enabled(true, l);
    if reader {
        providers::read(id, desc, l, c)?;
    }
    c.extend([
        LocalGet(3),
        Call(l.class_mirror(string).1),
        RefEq,
        LocalGet(3),
        Call(l.class_mirror(bytes).1),
        RefEq,
        I32Or,
        I32Eqz,
        If(E),
    ]);
    throw(INVALID, l, c);
    c.push(End);
    read_bytes(input, 4, l, c)?;
    c.extend([LocalGet(3), Call(l.class_mirror(string).1), RefEq, If(E)]);
    field(id, TYPE, 0, c);
    c.extend([
        LocalSet(3),
        StructNewDefault(string),
        LocalTee(1),
        LocalGet(4),
    ]);
    charset(3, l, c)?;
    c.extend([Call(init), LocalGet(1), LocalSet(4), End]);
    if reader {
        c.push(End);
    }
    c.push(Br(2));
    finish_read(input, 3, 1, l, c)?;
    c.push(LocalGet(4));
    let mut locals = vec![
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::Ref(wasm_encoder::RefType::EXTERNREF),
        ValType::I32,
    ];
    if reader {
        locals.extend([PAYLOAD; 4]);
    }
    Ok(locals)
}

// On Java 8, output + 1 and output + 2 hold the host buffer and byte count.
pub(super) fn read_bytes<R: Read + Seek>(
    input: u32,
    output: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let bytes = l.classes.load("[B")?;
    if l.classes.target_release() >= 9 {
        c.extend([
            LocalGet(input),
            Call(virtual_call(
                Builtin::InputStream,
                "readAllBytes",
                "()[B",
                l,
            )?),
            LocalSet(output),
        ]);
    } else {
        super::super::documents::read_stream(input, output, false, l, c)?;
        c.extend([
            LocalGet(output),
            cast(bytes),
            Call(l.import(crate::wasm::archive_runtime::Import::StreamBufferBytes)),
            LocalSet(output),
        ]);
    }
    Ok(())
}

// Complete a try-with-resources region opened with Block(E), open_catch.
// The successful read branches out of both via Br(2).
pub(super) fn finish_read<R: Read + Seek>(
    input: u32,
    primary: u32,
    secondary: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let close = virtual_call(Builtin::InputStream, "close", "()V", l)?;
    errors::close_catch(c);
    c.push(LocalSet(primary));
    // Preserve the conversion exception if closing also fails.
    c.push(Block(E));
    errors::open_catch(c);
    c.extend([LocalGet(input), Call(close), Br(2)]);
    errors::close_catch(c);
    c.extend([
        LocalTee(secondary),
        LocalGet(primary),
        RefEq,
        I32Eqz,
        If(E),
        LocalGet(primary),
        LocalGet(secondary),
        Call(virtual_call(
            Builtin::Throwable,
            "addSuppressed",
            "(Ljava/lang/Throwable;)V",
            l,
        )?),
        End,
        End,
        LocalGet(primary),
        Throw(errors::TAG),
        End,
        LocalGet(input),
        Call(close),
    ]);
    Ok(())
}
