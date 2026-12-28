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
        for slot in [BUFFER, ENTITY] {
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
