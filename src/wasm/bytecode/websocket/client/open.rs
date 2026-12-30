//! Client session membership is scoped to a container and endpoint instance.
use super::*;
const OPEN: u32 = 5;
const SET: Builtin = Builtin::Collections(Collection::Set);
const ITER: Builtin = Builtin::Collections(Collection::Iterator);

pub(super) fn join<R: Read + Seek>(
    class: u32,
    session: u32,
    tmp: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let (ty, init) = constructor(class, Builtin::Collections(Collection::HashSet), "()V", l)?;
    field(class, OPEN, 0, c);
    c.extend([
        LocalTee(tmp),
        RefIsNull,
        If(E),
        StructNewDefault(ty),
        LocalTee(tmp),
        Call(init),
    ]);
    set(class, OPEN, LocalGet(tmp), c);
    c.extend([
        End,
        LocalGet(tmp),
        LocalGet(session),
        Call(virtual_call(SET, "add", "(Ljava/lang/Object;)Z", l)?),
        Drop,
    ]);
    Ok(())
}

fn container_set<R: Read + Seek>(class: u32, session: u32, l: &mut Linker<R>, c: &mut Code) {
    let container = l.classes.load_builtin(B(ClientContainer));
    field(class, CONTAINER, session, c);
    c.extend([
        cast(container),
        StructGet {
            struct_type_index: container,
            field_index: OPEN,
        },
    ]);
}

pub(super) fn leave<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    container_set(class, 0, l, c);
    c.extend([RefIsNull, I32Eqz, If(E)]);
    container_set(class, 0, l, c);
    c.extend([
        LocalGet(0),
        Call(virtual_call(SET, "remove", "(Ljava/lang/Object;)Z", l)?),
        Drop,
        End,
    ]);
    detach(class, c);
    Ok(())
}

pub(super) fn finish<R: Read + Seek>(session: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.extend([
        LocalGet(session),
        Call(session_call("finishSession", "()V", l)?),
    ]);
    Ok(())
}

// A retained Session or getOpenSessions snapshot must not retain the
// endpoint, registered handlers or user properties after onClose returns.
// Keep the transport for existing RemoteEndpoint and stream objects.
fn detach(class: u32, c: &mut Code) {
    for slot in [
        TEXT_BUFFER,
        BINARY_BUFFER,
        FRAGMENT_HANDLER,
        FRAGMENT_TARGET,
        ENDPOINT,
        CONTAINER,
        URI,
        PROPERTIES,
        QUERY_MAP,
        SENDER,
        ASYNC,
        ID,
        TEXT_HANDLER,
        BINARY_HANDLER,
        PONG_HANDLER,
        TEXT_TARGET,
        BINARY_TARGET,
    ] {
        set(class, slot, RefNull(NULL_REF), c);
    }
}

fn endpoint(class: u32, session: u32, adapter: u32, c: &mut Code) {
    field(class, ENDPOINT, session, c);
    c.extend([
        LocalTee(4),
        RefTestNonNull(HeapType::Concrete(adapter)),
        If(BlockType::Result(PAYLOAD)),
    ]);
    field(adapter, 0, 4, c);
    c.extend([Else, LocalGet(4), End]);
}

pub(super) fn snapshot<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let (ty, init) = constructor(class, Builtin::Collections(Collection::HashSet), "()V", l)?;
    let adapter = l.classes.load_builtin(B(AnnotatedEndpoint));
    c.extend([StructNewDefault(ty), LocalTee(1), Call(init)]);
    container_set(class, 0, l, c);
    c.extend([
        LocalTee(2),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(2),
        Call(virtual_call(SET, "iterator", "()Ljava/util/Iterator;", l)?),
        LocalSet(2),
        Block(E),
        Loop(E),
        LocalGet(2),
        Call(virtual_call(ITER, "hasNext", "()Z", l)?),
        I32Eqz,
        BrIf(1),
        LocalGet(2),
        Call(virtual_call(ITER, "next", "()Ljava/lang/Object;", l)?),
        LocalSet(3),
    ]);
    endpoint(class, 0, adapter, c);
    endpoint(class, 3, adapter, c);
    c.extend([
        RefEq,
        If(E),
        LocalGet(3),
        Call(virtual_call(B(Session), "isOpen", "()Z", l)?),
        If(E),
        LocalGet(1),
        LocalGet(3),
        Call(virtual_call(SET, "add", "(Ljava/lang/Object;)Z", l)?),
        Drop,
        End,
        End,
        Br(0),
        End,
        End,
        End,
        LocalGet(1),
    ]);
    Ok(vec![PAYLOAD; 4])
}
