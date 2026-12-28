//! Stream ownership and reusable response bodies.
use super::*;
use crate::wasm::bytecode::exceptions as errors;

const BUFFER: u32 = 4;
const CONSUMED: u32 = 5;
const INPUT: u32 = 3;
const KIND: u32 = 4;
const TMP: u32 = 5;
const OUTPUT: u32 = 6;
const ERROR: &str = "jakarta/ws/rs/ProcessingException";

fn io_end<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) {
    c.push(Br(2));
    errors::close_catch(c);
    c.extend([LocalTee(TMP)]);
    let io = l.classes.load_builtin(Builtin::IOException);
    l.type_test(io, c);
    c.push(If(E));
    c.extend(errors::new_throwable(
        l.exception(builtin(ERROR)),
        LocalGet(TMP),
        NULL,
        true,
    ));
    c.extend([
        Throw(errors::TAG),
        End,
        LocalGet(TMP),
        Throw(errors::TAG),
        End,
    ]);
}

fn stream<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) {
    field(id, ENTITY, 0, c);
    c.push(LocalTee(INPUT));
    let ty = l.classes.load_builtin(Builtin::InputStream);
    l.type_test(ty, c);
}

fn replace<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let (ty, init) = constructor(id, Builtin::ByteArrayInputStream, "([B)V", l)?;
    c.extend([StructNewDefault(ty), LocalTee(INPUT)]);
    field(id, BUFFER, 0, c);
    c.extend([
        Call(init),
        LocalGet(0),
        cast(id),
        LocalGet(INPUT),
        set(id, ENTITY),
    ]);
    Ok(())
}

fn consume<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    // Detach before invoking application code, even when read or close fails.
    c.extend([
        LocalGet(0),
        cast(id),
        NULL,
        set(id, ENTITY),
        LocalGet(0),
        cast(id),
        I32Const(1),
        set(id, CONSUMED),
        Block(E),
    ]);
    errors::open_catch(c);
    part::read_bytes(INPUT, OUTPUT, l, c)?;
    c.push(Br(2));
    part::finish_read(INPUT, TMP, 1, l, c)
}

pub(super) fn emit<R: Read + Seek>(
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    field(id, CLOSED, 0, c);
    c.push(If(E));
    if name == "close" {
        c.push(Return);
    } else {
        throw(Builtin::IllegalStateException, l, c);
    }
    c.push(End);
    if matches!(name, "getEntity" | "hasEntity") {
        field(id, ENTITY, 0, c);
        if name == "hasEntity" {
            c.extend([RefIsNull, I32Eqz]);
        }
        return Ok(vec![]);
    }
    if name == "close" {
        c.extend([LocalGet(0), cast(id), I32Const(1), set(id, CLOSED)]);
        stream(id, l, c);
        for slot in [BUFFER, ENTITY, READERS] {
            c.extend([LocalGet(0), cast(id), NULL, set(id, slot)]);
        }
        c.extend([If(E), Block(E)]);
        errors::open_catch(c);
        c.extend([
            LocalGet(INPUT),
            Call(virtual_call(Builtin::InputStream, "close", "()V", l)?),
        ]);
        io_end(l, c);
        c.push(End);
        return Ok(vec![PAYLOAD; 5]);
    }

    let params = 1 + desc.split(')').next().unwrap().matches(';').count();
    let mut locals = vec![PAYLOAD; OUTPUT as usize + 1 - params];
    locals.extend([ValType::Ref(wasm_encoder::RefType::EXTERNREF), ValType::I32]);
    if name == "bufferEntity" {
        field(id, BUFFER, 0, c);
        c.extend([RefIsNull, I32Eqz, If(E), I32Const(1), Return, End]);
        stream(id, l, c);
        c.extend([I32Eqz, If(E), I32Const(0), Return, End, Block(E)]);
        errors::open_catch(c);
        consume(id, l, c)?;
        c.extend([LocalGet(0), cast(id), LocalGet(OUTPUT), set(id, BUFFER)]);
        replace(id, l, c)?;
        io_end(l, c);
        c.push(I32Const(1));
        return Ok(locals);
    }

    part::raw_type(1, desc, l, c)?;
    c.push(LocalSet(KIND));
    field(id, BUFFER, 0, c);
    c.extend([RefIsNull, If(E)]);
    field(id, CONSUMED, 0, c);
    c.push(If(E));
    throw(Builtin::IllegalStateException, l, c);
    c.push(End);
    stream(id, l, c);
    c.extend([
        I32Eqz,
        If(E),
        LocalGet(KIND),
        LocalGet(INPUT),
        virt("java/lang/Class", "isInstance", "(Ljava/lang/Object;)Z", l)?,
        If(E),
        LocalGet(INPUT),
        Return,
        End,
    ]);
    throw(Builtin::IllegalStateException, l, c);
    c.extend([End, Else]);
    // Each buffered read has a fresh cursor. Cached mutable results cannot
    // modify the buffer used for a later conversion.
    replace(id, l, c)?;
    c.push(End);
    if l.classes.may_supply_spi(client::provider::bodies::READER)
        || l.classes
            .may_supply_spi(client::provider::interceptors::READ)
    {
        custom(id, desc, l, c)?;
        locals.extend([PAYLOAD; 5]);
    }
    if l.classes.may_use_rest_multipart() {
        use crate::wasm::bytecode::rest::client::provider::{SETTINGS, multipart};
        let list = l.classes.load_builtin(builtin("java/util/List"));
        c.extend([LocalGet(KIND), Call(l.class_mirror(list).1), RefEq, If(E)]);
        if desc.contains("GenericType;") {
            c.extend([
                LocalGet(1),
                virt(
                    "jakarta/ws/rs/core/GenericType",
                    "getType",
                    "()Ljava/lang/reflect/Type;",
                    l,
                )?,
            ]);
            multipart::is_parts_type(l, c)?;
            c.extend([I32Eqz, If(E)]);
            throw(builtin(ERROR), l, c);
            c.push(End);
        }
        c.push(Block(E));
        errors::open_catch(c);
        consume(id, l, c)?;
        c.extend([
            LocalGet(OUTPUT),
            LocalGet(0),
            virt(RSP, "getMediaType", "()Ljakarta/ws/rs/core/MediaType;", l)?,
            Call(static_call(
                id,
                builtin(SETTINGS),
                "decodeParts",
                multipart::DECODE,
                l,
            )?),
            LocalSet(OUTPUT),
        ]);
        io_end(l, c);
        c.extend([
            LocalGet(0),
            cast(id),
            LocalGet(OUTPUT),
            set(id, ENTITY),
            LocalGet(OUTPUT),
            Return,
            End,
        ]);
    }
    let input = l.classes.load_builtin(Builtin::InputStream);
    let bytes = l.classes.load("[B")?;
    let (string, init) = constructor(id, Builtin::String, "([BLjava/lang/String;)V", l)?;
    c.extend([
        LocalGet(KIND),
        Call(l.class_mirror(input).1),
        RefEq,
        If(E),
        LocalGet(INPUT),
        Return,
        End,
        LocalGet(KIND),
        Call(l.class_mirror(bytes).1),
        RefEq,
        LocalGet(KIND),
        Call(l.class_mirror(string).1),
        RefEq,
        I32Or,
        I32Eqz,
        If(E),
    ]);
    throw(builtin(ERROR), l, c);
    c.extend([End, Block(E)]);
    errors::open_catch(c);
    consume(id, l, c)?;
    c.extend([
        LocalGet(KIND),
        Call(l.class_mirror(string).1),
        RefEq,
        If(E),
        LocalGet(0),
        virt(RSP, "getMediaType", "()Ljakarta/ws/rs/core/MediaType;", l)?,
        LocalSet(TMP),
        StructNewDefault(string),
        LocalTee(1),
        LocalGet(OUTPUT),
        LocalGet(TMP),
        RefIsNull,
        If(P),
        Call(word("UTF-8", l)),
        Else,
    ]);
    part::charset(TMP, l, c)?;
    c.extend([End, Call(init), LocalGet(1), LocalSet(OUTPUT), End]);
    io_end(l, c);
    c.extend([
        LocalGet(0),
        cast(id),
        LocalGet(OUTPUT),
        set(id, ENTITY),
        LocalGet(OUTPUT),
    ]);
    Ok(locals)
}

// A client response retains only its snapshot of registered readers.
// Each buffered read sees a fresh stream, including after a reader failed.
fn custom<R: Read + Seek>(id: u32, desc: &str, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    use crate::wasm::bytecode::rest::client::provider::{
        SETTINGS,
        bodies::{ARGS, READER, SIG},
        interceptors,
    };
    const TYPE: u32 = 9;
    const ANNS: u32 = 10;
    const MIME: u32 = 11;
    const ITEM: u32 = 12;
    const CONTEXT: u32 = 13;
    let intercept = l.classes.may_supply_spi(interceptors::READ);
    c.push(Block(E));
    field(id, READERS, 0, c);
    c.extend([LocalTee(ITEM), RefIsNull, BrIf(0), LocalGet(1)]);
    if desc.contains("GenericType;") {
        c.push(virt(
            "jakarta/ws/rs/core/GenericType",
            "getType",
            "()Ljava/lang/reflect/Type;",
            l,
        )?);
    }
    c.push(LocalSet(TYPE));
    if desc.contains("[Ljava/lang/annotation/Annotation;") {
        c.extend([LocalGet(2), LocalSet(ANNS)]);
    }
    let array = l.classes.load("[Ljava/lang/annotation/Annotation;")?;
    c.extend([
        LocalGet(ANNS),
        RefIsNull,
        If(E),
        I32Const(0),
        ArrayNewDefault(array),
        LocalSet(ANNS),
        End,
        LocalGet(0),
        virt(RSP, "getMediaType", "()Ljakarta/ws/rs/core/MediaType;", l)?,
        LocalTee(MIME),
        RefIsNull,
        If(E),
        Call(word("application/octet-stream", l)),
        Call(static_call(
            id,
            builtin(MEDIA),
            "valueOf",
            "(Ljava/lang/String;)Ljakarta/ws/rs/core/MediaType;",
            l,
        )?),
        LocalSet(MIME),
        End,
    ]);
    if intercept {
        let ctx = l.builtin_instance(builtin(interceptors::IN));
        c.push(LocalGet(ITEM));
        l.type_test(ctx, c);
        c.push(If(E));
        field(ctx, interceptors::PROPERTIES, ITEM, c);
        c.extend([
            LocalGet(KIND),
            LocalGet(TYPE),
            LocalGet(ANNS),
            LocalGet(MIME),
            LocalGet(0),
            virt(
                RSP,
                "getStringHeaders",
                "()Ljakarta/ws/rs/core/MultivaluedMap;",
                l,
            )?,
            LocalGet(INPUT),
            NULL,
        ]);
        field(ctx, interceptors::PROVIDERS, ITEM, c);
        field(ctx, interceptors::CHAIN, ITEM, c);
        c.extend([
            virt("java/util/List", "iterator", "()Ljava/util/Iterator;", l)?,
            StructNew(ctx),
            LocalSet(CONTEXT),
            Else,
        ]);
    }
    c.extend([
        LocalGet(ITEM),
        LocalGet(KIND),
        LocalGet(TYPE),
        LocalGet(ANNS),
        LocalGet(MIME),
        Call(static_call(id, builtin(SETTINGS), "findReader", SIG, l)?),
        LocalTee(ITEM),
        RefIsNull,
        BrIf(u32::from(intercept)),
    ]);
    if intercept {
        c.push(End);
    }
    c.extend([
        LocalGet(0),
        cast(id),
        NULL,
        set(id, ENTITY),
        LocalGet(0),
        cast(id),
        I32Const(1),
        set(id, CONSUMED),
        Block(E),
    ]);
    errors::open_catch(c);
    c.push(Block(E));
    errors::open_catch(c);
    if intercept {
        c.extend([
            LocalGet(CONTEXT),
            RefIsNull,
            I32Eqz,
            If(P),
            LocalGet(CONTEXT),
            virt(interceptors::IN_API, "proceed", OBJ, l)?,
        ]);
        let ctx = l.classes.load_builtin(builtin(interceptors::IN));
        field(ctx, interceptors::STREAM, CONTEXT, c);
        c.extend([LocalSet(INPUT), Else]);
    }
    c.extend([
        LocalGet(ITEM),
        LocalGet(KIND),
        LocalGet(TYPE),
        LocalGet(ANNS),
        LocalGet(MIME),
        LocalGet(0),
        virt(
            RSP,
            "getStringHeaders",
            "()Ljakarta/ws/rs/core/MultivaluedMap;",
            l,
        )?,
        LocalGet(INPUT),
        virt(
            READER,
            "readFrom",
            &format!("({ARGS}L{MM};Ljava/io/InputStream;)Ljava/lang/Object;"),
            l,
        )?,
    ]);
    if intercept {
        c.push(End);
    }
    // A returned stream belongs to the caller until Response.close().
    // Keep the actual wrapper, which can differ from the HTTP stream.
    c.push(LocalTee(OUTPUT));
    let input = l.classes.load_builtin(Builtin::InputStream);
    l.type_test(input, c);
    c.extend([
        If(E),
        LocalGet(0),
        cast(id),
        LocalGet(OUTPUT),
        set(id, ENTITY),
        LocalGet(0),
        cast(id),
        I32Const(0),
        set(id, CONSUMED),
        LocalGet(OUTPUT),
        Return,
        End,
        Br(2),
    ]);
    part::finish_read(INPUT, TMP, 1, l, c)?;
    io_end(l, c);
    c.extend([
        LocalGet(0),
        cast(id),
        LocalGet(OUTPUT),
        set(id, ENTITY),
        LocalGet(OUTPUT),
        Return,
        End,
    ]);
    Ok(())
}
