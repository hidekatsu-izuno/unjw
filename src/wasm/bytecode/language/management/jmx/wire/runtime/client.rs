//! The MBeanServerConnection view keeps the connector, never the actual MBeanServer.
//! All requests therefore pass through the supplied RMIConnection, including guest stubs.
use super::*;
mod discovery;
mod recovery;
pub(in crate::wasm::bytecode) use recovery::reconnect;
const EVENT_NUMBER: u32 = 10;
const VERIFY: u32 = 11;
const DENY_REDISCOVERY: u32 = 12;
const RESTARTING: u32 = 13;
enum Event {
    Open,
    Reopen,
    Failed(u32),
    Closed,
}
pub(super) mod subscriptions;
const ENDPOINT: u32 = 1;
const ENV: u32 = 2;
const SESSION: u32 = 3;
const VIEW: u32 = 4;
const ID: u32 = 5;
const BROADCASTER: u32 = 6;
const CLOSE_ATTEMPTS: u32 = 7;
const E: BlockType = BlockType::Empty;
const CLIENT: Builtin = wire(RMIConnector);
const CHANNEL: Builtin = wire(RMIConnection);
const SUPPORT: Builtin = jmx(Jmx::NotificationSupport);
const LISTEN: &str = "(Ljavax/management/NotificationListener;Ljavax/management/NotificationFilter;Ljava/lang/Object;)V";

fn reject<R: Read + Seek>(message: &str, l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    c.push(If(E));
    exceptions::throw_new_with_message(
        l.exception(Builtin::IOException),
        Call(word(message, l)),
        c,
    );
    c.push(End);
}

// Connect-time overrides include an explicit null entry. Local 2 is scratch.
fn setting<R: Read + Seek>(
    class: u32,
    key: &str,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    field(class, ENV, 0, c);
    c.extend([
        LocalSet(2),
        LocalGet(1),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(1),
        Call(word(key, l)),
        Call(virtual_call(
            MAP,
            "containsKey",
            "(Ljava/lang/Object;)Z",
            l,
        )?),
        If(E),
        LocalGet(1),
        LocalSet(2),
        End,
        End,
        LocalGet(2),
        RefIsNull,
        If(BlockType::Result(PAYLOAD)),
        RefNull(NULL_REF),
        Else,
        LocalGet(2),
        Call(word(key, l)),
        Call(virtual_call(
            MAP,
            "get",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
            l,
        )?),
        End,
    ]);
    Ok(())
}

fn notify<R: Read + Seek>(
    class: u32,
    event: Event,
    local: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let (ty, init) = collections::constructor(
        class,
        jmx(Jmx::ConnectionNotification),
        "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/String;JLjava/lang/String;Ljava/lang/Object;)V",
        l,
    )?;
    let (name, message) = match event {
        Event::Open => ("jmx.remote.connection.opened", "Successful connection"),
        Event::Reopen => ("jmx.remote.connection.opened", "Reconnected to server"),
        Event::Failed(_) => (
            "jmx.remote.connection.failed",
            "Failed to communicate with the server: ",
        ),
        Event::Closed => ("jmx.remote.connection.closed", "Client has been closed"),
    };
    c.extend([LocalGet(0), cast(class)]);
    field(class, EVENT_NUMBER, 0, c);
    c.extend([I64Const(1), I64Add, set(class, EVENT_NUMBER)]);
    field(class, BROADCASTER, 0, c);
    c.extend([
        RefIsNull,
        I32Eqz,
        If(E),
        StructNewDefault(ty),
        LocalTee(local),
        Call(word(name, l)),
        LocalGet(0),
    ]);
    field(class, ID, 0, c);
    field(class, EVENT_NUMBER, 0, c);
    c.extend([I64Const(1), I64Sub, Call(word(message, l))]);
    if let Event::Failed(error) = event {
        c.extend([
            LocalGet(error),
            Call(virtual_call(Builtin::Throwable, "toString", STR, l)?),
            Call(l.concatenate_strings(2)),
            LocalGet(error),
        ]);
    } else {
        c.push(RefNull(NULL_REF));
    }
    c.push(Call(init));
    field(class, BROADCASTER, 0, c);
    c.extend([
        LocalGet(local),
        Call(virtual_call(
            SUPPORT,
            "sendNotification",
            "(Ljavax/management/Notification;)V",
            l,
        )?),
        End,
    ]);
    Ok(())
}

pub(super) fn emit<R: Read + Seek>(
    op: Op,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use Op::*;
    match op {
        Connect(false) => c.extend([
            LocalGet(0),
            RefNull(NULL_REF),
            Call(virtual_call(CLIENT, "connect", "(Ljava/util/Map;)V", l)?),
        ]),
        Connect(true) => {
            field(class, CLOSE_ATTEMPTS, 0, c);
            reject("Connector closed", l, c);
            field(class, SESSION, 0, c);
            c.extend([RefIsNull, I32Eqz, If(E), Return, End]);
            c.extend([LocalGet(1), RefIsNull, I32Eqz, If(E)]);
            super::super::super::remote::check_keys(1, 2, 3, l, c)?;
            c.push(End);
            // Snapshot both maps before any provider callback. Later mutations
            // must not change the registry socket factory on reconnect.
            field(class, ENDPOINT, 0, c);
            c.extend([RefIsNull, If(E)]);
            let (map, init) =
                collections::constructor(class, Builtin::Collections(Coll::HashMap), "()V", l)?;
            c.extend([StructNewDefault(map), LocalTee(10), Call(init)]);
            field(class, ENV, 0, c);
            c.push(LocalSet(2));
            for source in [2, 1] {
                c.extend([
                    LocalGet(source),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(10),
                    LocalGet(source),
                    Call(virtual_call(MAP, "putAll", "(Ljava/util/Map;)V", l)?),
                    End,
                ]);
            }
            c.extend([LocalGet(10), LocalSet(1), End]);
            discovery::resolve(class, l, c)?;
            const CHECK_STUB: u32 = 9;
            setting(class, "jmx.remote.x.check.stub", l, c)?;
            directory::boolean(l, c)?;
            c.extend([LocalTee(CHECK_STUB), If(E)]);
            rmi::check_jmx_stub(class, directory::TARGET, wire(ServerStub), 3, l, c)?;
            c.extend([End, LocalGet(directory::TARGET)]);
            setting(class, "jmx.remote.credentials", l, c)?;
            c.push(LocalTee(10));
            c.extend([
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
            c.extend([LocalGet(CHECK_STUB), If(E)]);
            rmi::check_jmx_stub(class, 2, wire(ConnectionStub), 3, l, c)?;
            c.push(End);
            c.extend([
                LocalGet(2),
                Call(virtual_call(CHANNEL, "getConnectionId", STR, l)?),
                LocalSet(3),
            ]);
            put(class, VERIFY, CHECK_STUB, c);
            // Direct connectors keep the exact credentials object only for
            // the original RMIServer instance. Never retain secrets for URL lookup.
            c.extend([LocalGet(0), cast(class), RefNull(NULL_REF), set(class, ENV)]);
            field(class, ENDPOINT, 0, c);
            c.extend([
                RefIsNull,
                If(E),
                LocalGet(10),
                RefIsNull,
                LocalGet(1),
                Call(word("java.naming.security.credentials", l)),
                Call(virtual_call(
                    MAP,
                    "get",
                    "(Ljava/lang/Object;)Ljava/lang/Object;",
                    l,
                )?),
                RefIsNull,
                I32And,
                If(E),
            ]);
            put(class, ENV, 1, c);
            c.extend([
                Else,
                LocalGet(0),
                cast(class),
                I32Const(1),
                set(class, DENY_REDISCOVERY),
                End,
                Else,
            ]);
            put(class, ENV, 10, c);
            c.push(End);
            put(class, ID, 3, c);
            put(class, SESSION, 2, c);
            let view = l.builtin_instance(wire(ClientView));
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(0),
                StructNew(view),
                set(class, VIEW),
            ]);
            notify(class, self::Event::Open, 2, l, c)?;
            let mut locals = vec![PAYLOAD; 6];
            locals.extend([ValType::I32, ValType::I32, PAYLOAD]);
            return Ok(locals);
        }
        ClientId | ClientViewGet => {
            field(class, CLOSE_ATTEMPTS, 0, c);
            reject(
                if matches!(op, ClientViewGet) {
                    "Connection closed"
                } else {
                    "Not connected"
                },
                l,
                c,
            );
            field(class, SESSION, 0, c);
            c.push(RefIsNull);
            reject("Not connected", l, c);
            if matches!(op, ClientId) {
                field(class, SESSION, 0, c);
                c.push(Call(virtual_call(CHANNEL, "getConnectionId", STR, l)?));
            } else {
                field(class, VIEW, 0, c);
            }
        }
        ClientClose => {
            c.extend([LocalGet(0), cast(class), RefNull(NULL_REF), set(class, ENV)]);
            subscriptions::stop(class, 0, 3, l, c)?;
            // A terminated connector may retain its session solely for a retry.
            // Never reopen it to callers while a close is pending.
            field(class, SESSION, 0, c);
            c.extend([
                RefIsNull,
                If(E),
                LocalGet(0),
                cast(class),
                I32Const(1),
                set(class, CLOSE_ATTEMPTS),
                Return,
                End,
            ]);
            c.extend([LocalGet(0), cast(class)]);
            field(class, CLOSE_ATTEMPTS, 0, c);
            c.extend([I32Const(1), I32Add, set(class, CLOSE_ATTEMPTS)]);
            field(class, SESSION, 0, c);
            c.extend([
                LocalSet(1),
                LocalGet(0),
                cast(class),
                RefNull(NULL_REF),
                set(class, SESSION),
                Block(E),
            ]);
            // A server may have already unexported this connection. Treat
            // that as a successful close. Other IO failures are reported
            // after dispatching the CLOSED notification.
            exceptions::open_catch(c);
            c.extend([
                LocalGet(1),
                Call(virtual_call(CHANNEL, "close", "()V", l)?),
                Br(2),
            ]);
            exceptions::close_catch(c);
            c.push(LocalTee(3));
            let gone = l
                .classes
                .load_builtin(rmi::builtin(rmi::Class::NoSuchObjectException));
            l.type_test(gone, c);
            c.extend([BrIf(0), LocalGet(3)]);
            let io = l.classes.load_builtin(Builtin::IOException);
            l.type_test(io, c);
            c.extend([
                I32Eqz,
                If(E),
                LocalGet(3),
                Throw(exceptions::TAG),
                End,
                LocalGet(3),
                LocalSet(2),
            ]);
            put(class, SESSION, 1, c);
            c.push(End);
            notify(class, self::Event::Closed, 1, l, c)?;
            c.extend([
                LocalGet(2),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(2),
                Throw(exceptions::TAG),
                End,
            ]);
            return Ok(vec![PAYLOAD; 3]);
        }
        Listen(add, exact) => {
            c.extend([LocalGet(1), RefIsNull, If(E)]);
            exceptions::throw_new_with_message(
                l.exception(Builtin::NullPointerException),
                Call(word("listener", l)),
                c,
            );
            c.push(End);
            let tmp = if exact { 4 } else { 2 };
            let (ty, init) = collections::constructor(class, SUPPORT, "()V", l)?;
            field(class, BROADCASTER, 0, c);
            c.extend([
                RefIsNull,
                If(E),
                StructNewDefault(ty),
                LocalTee(tmp),
                Call(init),
            ]);
            put(class, BROADCASTER, tmp, c);
            c.push(End);
            field(class, BROADCASTER, 0, c);
            c.push(LocalGet(1));
            if exact {
                c.extend([LocalGet(2), LocalGet(3)]);
            }
            c.push(Call(virtual_call(
                SUPPORT,
                if add {
                    "addNotificationListener"
                } else {
                    "removeNotificationListener"
                },
                if exact {
                    LISTEN
                } else {
                    "(Ljavax/management/NotificationListener;)V"
                },
                l,
            )?));
            return Ok(vec![PAYLOAD]);
        }
        _ => unreachable!(),
    }
    Ok(vec![])
}

pub(super) fn forward<R: Read + Seek>(
    class: u32,
    name: &str,
    desc: &str,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (args, result) = desc[1..]
        .split_once(')')
        .context("MBeanServerConnection descriptor")?;
    let tmp = args.matches(';').count() as u32 + 1;
    let owner = l.classes.load_builtin(CLIENT);
    field(class, 0, 0, c);
    c.push(LocalSet(tmp));
    field(owner, CLOSE_ATTEMPTS, tmp, c);
    reject("Connection closed", l, c);
    if desc.contains("Ljavax/management/NotificationListener;") {
        return subscriptions::update(class, owner, tmp, name == "addNotificationListener", l, c);
    }
    field(owner, SESSION, tmp, c);
    let session = tmp + 1;
    let error = tmp + 2;
    let mut next = tmp + 3;
    c.push(LocalSet(session));
    let mut invoke = vec![LocalGet(session)];
    let mut remote = String::from("(");
    for (i, ty) in args.split_inclusive(';').enumerate() {
        let arg = LocalGet(i as u32 + 1);
        if matches!(
            ty,
            "[Ljava/lang/Object;"
                | "Ljavax/management/QueryExp;"
                | "Ljavax/management/Attribute;"
                | "Ljavax/management/AttributeList;"
                | "Ljavax/management/NotificationFilter;"
                | "Ljava/lang/Object;"
        ) {
            let (wrapper, init) = collections::constructor(
                class,
                rmi::builtin(rmi::Class::Marshalled),
                "(Ljava/lang/Object;)V",
                l,
            )?;
            c.extend([StructNewDefault(wrapper), LocalTee(next), arg, Call(init)]);
            invoke.push(LocalGet(next));
            next += 1;
            remote.push_str("Ljava/rmi/MarshalledObject;");
        } else {
            remote.push_str(ty);
            invoke.push(arg);
        }
    }
    remote.push_str("Ljavax/security/auth/Subject;)");
    remote.push_str(result);
    invoke.extend([
        RefNull(NULL_REF),
        Call(virtual_call(CHANNEL, name, &remote, l)?),
    ]);
    // Retry only the remote invocation. Marshalling can run user code.
    exceptions::open_catch(c);
    c.extend(invoke.iter().cloned());
    c.push(Return);
    exceptions::close_catch(c);
    c.extend([
        LocalSet(error),
        LocalGet(tmp),
        LocalGet(error),
        LocalGet(session),
        Call(l.jmx_reconnect()),
    ]);
    field(owner, SESSION, tmp, c);
    c.push(LocalSet(session));
    c.extend(invoke);
    Ok(vec![PAYLOAD; (next - tmp) as usize])
}
