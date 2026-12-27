//! One shared recovery path per linked application. Returning permits exactly
//! one retry on the current channel. All other paths throw the original error.
use super::*;
use crate::wasm::bytecode::{Body, Signature, Value};

// Directory lookup uses locals 1..=8, just as it does during connect().
const ERROR: u32 = 9;
const READER: u32 = 10;
const INDEX: u32 = 11;

pub(in crate::wasm::bytecode) fn reconnect<R: Read + Seek>(
    l: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let owner = l.classes.load_builtin(CLIENT);
    let object = l.classes.load_builtin(Builtin::Object);
    let mut code = vec![];
    let c = &mut code;
    c.push(LocalGet(1));
    let io = l.classes.load_builtin(Builtin::IOException);
    l.type_test(io, c);
    c.push(I32Eqz);
    field(owner, CLOSE_ATTEMPTS, 0, c);
    c.push(I32Or);
    field(owner, RESTARTING, 0, c);
    c.extend([
        I32Or,
        If(E),
        LocalGet(1),
        Throw(exceptions::TAG),
        End,
        LocalGet(1),
        LocalSet(ERROR),
    ]);
    field(owner, SESSION, 0, c);
    c.extend([LocalGet(2), RefEq, I32Eqz, If(E), Return, End]);
    c.extend([
        LocalGet(0),
        cast(owner),
        I32Const(1),
        set(owner, RESTARTING),
        LocalGet(ERROR),
    ]);
    let gone = l
        .classes
        .load_builtin(rmi::builtin(rmi::Class::NoSuchObjectException));
    l.type_test(gone, c);
    c.push(If(E));
    c.push(Block(E));
    exceptions::open_catch(c);
    field(owner, DENY_REDISCOVERY, 0, c);
    reject("Credentials required for reconnection", l, c);
    c.extend([RefNull(NULL_REF), LocalSet(1)]);
    discovery::resolve(owner, l, c)?;
    field(owner, VERIFY, 0, c);
    c.push(If(E));
    rmi::check_jmx_stub(owner, directory::TARGET, wire(ServerStub), 3, l, c)?;
    c.extend([End, LocalGet(directory::TARGET)]);
    field(owner, ENDPOINT, 0, c);
    c.extend([
        RefIsNull,
        If(BlockType::Result(PAYLOAD)),
        RefNull(NULL_REF),
        Else,
    ]);
    field(owner, ENV, 0, c);
    c.extend([
        End,
        Call(virtual_call(
            wire(RMIServer),
            "newClient",
            "(Ljava/lang/Object;)Ljavax/management/remote/rmi/RMIConnection;",
            l,
        )?),
        LocalTee(2),
        RefIsNull,
    ]);
    reject("No client connection", l, c);
    field(owner, VERIFY, 0, c);
    c.push(If(E));
    rmi::check_jmx_stub(owner, 2, wire(ConnectionStub), 3, l, c)?;
    c.push(End);
    field(owner, CLOSE_ATTEMPTS, 0, c);
    reject("Connector closed", l, c);
    put(owner, SESSION, 2, c);
    c.extend([
        LocalGet(2),
        Call(virtual_call(CHANNEL, "getConnectionId", STR, l)?),
        LocalSet(3),
    ]);
    subscriptions::restore(owner, READER, INDEX, l, c)?;
    field(owner, CLOSE_ATTEMPTS, 0, c);
    reject("Connector closed", l, c);
    put(owner, ID, 3, c);
    c.extend([
        LocalGet(0),
        cast(owner),
        I32Const(0),
        set(owner, RESTARTING),
    ]);
    notify(owner, Event::Reopen, 2, l, c)?;
    field(owner, CLOSE_ATTEMPTS, 0, c);
    c.extend([I32Eqz, If(E), Return, End, Br(2)]);
    exceptions::close_catch(c);
    c.extend([Drop, End, Else]);
    // An arbitrary IOException may follow a successful write. Probe the
    // channel but never replay that operation.
    c.push(Block(E));
    exceptions::open_catch(c);
    c.extend([
        LocalGet(2),
        RefNull(NULL_REF),
        Call(virtual_call(
            CHANNEL,
            "getDefaultDomain",
            "(Ljavax/security/auth/Subject;)Ljava/lang/String;",
            l,
        )?),
        Drop,
        LocalGet(0),
        cast(owner),
        I32Const(0),
        set(owner, RESTARTING),
        Br(2),
    ]);
    exceptions::close_catch(c);
    c.push(LocalTee(2));
    l.type_test(io, c);
    c.extend([
        I32Eqz,
        If(E),
        LocalGet(0),
        cast(owner),
        I32Const(0),
        set(owner, RESTARTING),
        LocalGet(2),
        Throw(exceptions::TAG),
        End,
    ]);
    notify(owner, Event::Failed(ERROR), 2, l, c)?;
    c.extend([End, End]);
    field(owner, RESTARTING, 0, c);
    field(owner, CLOSE_ATTEMPTS, 0, c);
    c.extend([I32Eqz, I32And, If(E), Block(E)]);
    exceptions::open_catch(c);
    c.extend([
        LocalGet(0),
        Call(virtual_call(CLIENT, "close", "()V", l)?),
        Br(2),
    ]);
    exceptions::close_catch(c);
    c.extend([Drop, End, End, LocalGet(ERROR)]);
    // RMI wraps exceptions from server code. Only the two kinds allowed
    // by RMIConnector are unwrapped, after the channel health check.
    let wrapped = l
        .classes
        .load_builtin(rmi::builtin(rmi::Class::ServerException));
    let remote = l
        .classes
        .load_builtin(rmi::builtin(rmi::Class::RemoteException));
    let runtime = l.classes.load_builtin(Builtin::RuntimeException);
    l.type_test(wrapped, c);
    c.push(If(E));
    field(remote, rmi::DETAIL, ERROR, c);
    c.push(LocalTee(2));
    l.type_test(io, c);
    c.push(LocalGet(2));
    l.type_test(runtime, c);
    c.extend([
        I32Or,
        If(E),
        LocalGet(2),
        Throw(exceptions::TAG),
        End,
        End,
        LocalGet(ERROR),
        Throw(exceptions::TAG),
        End,
    ]);
    Ok((
        Signature {
            params: vec![Value::Ref(owner), Value::Ref(object), Value::Ref(object)],
            result: None,
        },
        Body::new(
            vec![
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
            ],
            code,
        ),
    ))
}
