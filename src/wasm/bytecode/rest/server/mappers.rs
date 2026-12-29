//! Keep the live Application's choice separate from classfile metadata.
use super::*;
use crate::java::compiler::emit::rest::mapper::MAPPER;

const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";

// start() locals. Only the selected instances survive startup.
const REGISTERED: u32 = 24;
const SELECTED: u32 = 25;
pub(super) fn collect<R: Read + Seek>(
    id: u32,
    single: bool,
    api: &str,
    registered: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let contract = l.classes.load_builtin(builtin(api));
    c.extend([
        Call(l.class_mirror(contract).1),
        LocalGet(11),
        v(CLASS, "isAssignableFrom", "(Ljava/lang/Class;)Z", l)?,
        If(E),
        LocalGet(registered),
        LocalGet(11),
        v(CLASS, "getName", STR, l)?,
    ]);
    if single {
        c.extend([LocalGet(10), LocalTee(6)]);
    } else {
        c.extend([LocalGet(6), RefIsNull, If(E)]);
        shared::construct(id, api, l, c)?;
        c.extend([LocalSet(6), End, LocalGet(6)]);
    }
    c.extend([v(MAP, "put", PUT, l)?, Drop, End]);
    Ok(())
}

pub(super) fn select<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    for (_, name, error) in super::super::contracts::candidates(MAPPER, l).iter() {
        if super::super::contracts::provider_info(name, l)?.client_only {
            continue;
        }
        c.extend([
            LocalGet(REGISTERED),
            lit(&name.replace('/', "."), l),
            v(MAP, "remove", GET, l)?,
            LocalTee(6),
            RefIsNull,
            I32Eqz,
            If(E),
            LocalGet(SELECTED),
            lit(&error.replace('/', "."), l),
            LocalGet(6),
            v(MAP, "putIfAbsent", PUT, l)?,
            Drop,
            End,
        ]);
    }
    c.extend([
        LocalGet(REGISTERED),
        v(MAP, "isEmpty", "()Z", l)?,
        I32Eqz,
        If(E),
    ]);
    throw(Builtin::IllegalArgumentException, l, c);
    c.push(End);
    Ok(())
}

// Walk from the thrown class to Throwable. Branch to the common response
// writer on the first match, including when toResponse returns null.
pub(super) fn dispatch<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.push(Block(E));
    field(id, 6, 0, c);
    c.extend([
        RefIsNull,
        BrIf(0),
        LocalGet(5),
        v("java/lang/Object", "getClass", "()Ljava/lang/Class;", l)?,
        LocalSet(12),
        Loop(E),
    ]);
    field(id, 6, 0, c);
    c.extend([
        LocalGet(12),
        v(CLASS, "getName", STR, l)?,
        v(MAP, "get", GET, l)?,
        LocalTee(10),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(10),
        LocalGet(5),
        v(
            MAPPER,
            "toResponse",
            "(Ljava/lang/Throwable;)Ljakarta/ws/rs/core/Response;",
            l,
        )?,
        LocalSet(5),
        Br(3),
        End,
        LocalGet(12),
        v(CLASS, "getSuperclass", "()Ljava/lang/Class;", l)?,
        LocalTee(12),
        RefIsNull,
        I32Eqz,
        BrIf(0),
        End,
        End,
    ]);
    Ok(())
}
