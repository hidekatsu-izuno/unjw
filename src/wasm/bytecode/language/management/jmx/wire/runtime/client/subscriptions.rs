//! One reader per active connector. Only the filter crosses the RMI boundary.
//! Listener IDs map to [ObjectName, listener, original filter, handback].
mod delegate;
use super::*;
use crate::wasm::bytecode::concurrent;
const READER: u32 = 8;
// JMXConnectionNotification.NOTIFS_LOST has an independent sequence.
const LOST_SEQUENCE: u32 = 9;
fn advance(owner: u32, client: u32, c: &mut Vec<W<'static>>) {
    c.extend([LocalGet(client), cast(owner)]);
    field(owner, LOST_SEQUENCE, client, c);
    c.extend([I64Const(1), I64Add, set(owner, LOST_SEQUENCE)]);
}

// ClientPoll extends TimerTask.
const OWNER: u32 = 3;
const CLOCK: u32 = 4;
const ENTRIES: u32 = 5;
const SEQUENCE: u32 = 6;
const TIMER: Builtin = Builtin::Concurrent(concurrent::Class::Timer);
const RESULT: Builtin = jmx(Jmx::NotificationResult);
const TARGET: Builtin = jmx(Jmx::TargetedNotification);
const FETCH: &str = "(JIJ)Ljavax/management/remote/NotificationResult;";
const ADD: &str = "([Ljavax/management/ObjectName;[Ljava/rmi/MarshalledObject;[Ljavax/security/auth/Subject;)[Ljava/lang/Integer;";
const REMOVE: &str =
    "(Ljavax/management/ObjectName;[Ljava/lang/Integer;Ljavax/security/auth/Subject;)V";
const IDS: &str = "[Ljava/lang/Integer;";
const OBJECTS: &str = "[Ljava/lang/Object;";
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const NULL: W<'static> = RefNull(NULL_REF);

pub(super) fn stop<R: Read + Seek>(
    owner: u32,
    client: u32,
    tmp: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    field(owner, READER, client, c);
    c.extend([
        LocalTee(tmp),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(client),
        cast(owner),
        NULL,
        set(owner, READER),
    ]);
    field(l.classes.load_builtin(wire(ClientPoll)), CLOCK, tmp, c);
    c.extend([Call(virtual_call(TIMER, "cancel", "()V", l)?), End]);
    Ok(())
}

// Listener IDs are scoped to one channel. Reuse the original Java listener,
// filter and handback, rebuilding the cursor and delegate subscription once.
pub(super) fn restore<R: Read + Seek>(
    owner: u32,
    reader: u32,
    index: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let task = l.classes.load_builtin(wire(ClientPoll));
    let objects = l.classes.load(OBJECTS)?;
    stop(owner, 0, reader, l, c)?;
    c.extend([LocalGet(reader), RefIsNull, I32Eqz, If(E)]);
    field(task, ENTRIES, reader, c);
    c.extend([
        Call(virtual_call(MAP, "values", "()Ljava/util/Collection;", l)?),
        Call(virtual_call(
            Builtin::Collections(Coll::Collection),
            "toArray",
            "()[Ljava/lang/Object;",
            l,
        )?),
        LocalSet(4),
        Block(E),
        Loop(E),
        LocalGet(index),
        LocalGet(4),
        cast(objects),
        ArrayLen,
        I32GeU,
        BrIf(1),
        LocalGet(4),
        cast(objects),
        LocalGet(index),
        ArrayGet(objects),
        LocalSet(5),
        Block(E),
    ]);
    exceptions::open_catch(c);
    field(owner, VIEW, 0, c);
    for i in 0..4 {
        c.extend([LocalGet(5), cast(objects), I32Const(i), ArrayGet(objects)]);
    }
    c.extend([Call(virtual_call(wire(ClientView),"addNotificationListener","(Ljavax/management/ObjectName;Ljavax/management/NotificationListener;Ljavax/management/NotificationFilter;Ljava/lang/Object;)V",l)?),Br(2)]);
    exceptions::close_catch(c);
    c.push(LocalTee(6));
    let missing = l.classes.load_builtin(jmx(Jmx::InstanceNotFound));
    l.type_test(missing, c);
    c.extend([
        I32Eqz,
        If(E),
        LocalGet(6),
        Throw(exceptions::TAG),
        End,
        End,
        LocalGet(index),
        I32Const(1),
        I32Add,
        LocalSet(index),
        Br(0),
        End,
        End,
        End,
    ]);
    Ok(())
}

fn array(ty: u32, len: u32) -> W<'static> {
    ArrayNewFixed {
        array_type_index: ty,
        array_size: len,
    }
}

fn missing<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    c.push(If(E));
    exceptions::throw_new_with_message(
        l.exception(jmx(Jmx::ListenerNotFound)),
        Call(word("Listener not found", l)),
        c,
    );
    c.push(End);
}

pub(super) fn update<R: Read + Seek>(
    class: u32,
    owner: u32,
    client: u32,
    add: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let task = l.classes.load_builtin(wire(ClientPoll));
    let objects = l.classes.load(OBJECTS)?;
    let ids = l.classes.load(IDS)?;
    let reader = client + 1;
    let map = client + 2;
    let keys = client + 3;
    let row = client + 4;
    let tmp = client + 5;
    let i = client + 6;
    let count = client + 7;
    let mut locals = vec![PAYLOAD; 6];
    locals.extend([ValType::I32, ValType::I32]);
    c.extend([LocalGet(2), RefIsNull, If(E)]);
    exceptions::throw_new_with_message(
        l.exception(Builtin::NullPointerException),
        Call(word("listener", l)),
        c,
    );
    c.push(End);
    // A replacement connection assigns new listener IDs. Repeat the lookup
    // in the restored map, never send IDs from the previous connection.
    let session = client + 8;
    let retried = client + 9;
    let filter = client + 10;
    locals.extend([PAYLOAD, ValType::I32, PAYLOAD]);
    c.push(Loop(E));
    field(owner, SESSION, client, c);
    c.extend([
        LocalSet(session),
        I32Const(0),
        LocalSet(i),
        I32Const(0),
        LocalSet(count),
    ]);
    exceptions::open_catch(c);
    field(owner, READER, client, c);
    c.extend([LocalTee(reader), RefIsNull]);
    if add {
        // Initialize the cursor once. An empty subscription set retains no
        // timer, listener references or sequence from a previous connection.
        c.push(If(E));
        field(owner, SESSION, client, c);
        c.extend([
            I64Const(-1),
            I32Const(0),
            I64Const(0),
            Call(virtual_call(CHANNEL, "fetchNotifications", FETCH, l)?),
            LocalTee(tmp),
            RefIsNull,
        ]);
        reject("Connection closed", l, c);
        c.push(End);
        let (wrapper, init) = collections::constructor(
            class,
            rmi::builtin(rmi::Class::Marshalled),
            "(Ljava/lang/Object;)V",
            l,
        )?;
        c.extend([
            LocalGet(filter),
            RefIsNull,
            If(E),
            StructNewDefault(wrapper),
            LocalTee(filter),
            LocalGet(3),
            Call(init),
            End,
        ]);
        field(owner, SESSION, client, c);
        c.extend([
            LocalGet(1),
            array(l.classes.load("[Ljavax/management/ObjectName;")?, 1),
            LocalGet(filter),
            array(l.classes.load("[Ljava/rmi/MarshalledObject;")?, 1),
            NULL,
            Call(virtual_call(CHANNEL, "addNotificationListeners", ADD, l)?),
            LocalTee(keys),
            RefIsNull,
        ]);
        reject("Missing listener ID", l, c);
        c.extend([LocalGet(keys), cast(ids), ArrayLen, I32Const(1), I32Ne]);
        reject("Invalid listener ID count", l, c);
        c.extend([
            LocalGet(keys),
            cast(ids),
            I32Const(0),
            ArrayGet(ids),
            LocalTee(keys),
            RefIsNull,
        ]);
        reject("Missing listener ID", l, c);
        let (ty, init) =
            collections::constructor(class, Builtin::Collections(Coll::LinkedHashMap), "()V", l)?;
        let (timer, start) = collections::constructor(class, TIMER, "(Z)V", l)?;
        c.extend([
            LocalGet(reader),
            RefIsNull,
            If(E),
            StructNewDefault(ty),
            LocalTee(map),
            Call(init),
            StructNewDefault(timer),
            LocalTee(row),
            I32Const(1),
            Call(start),
            LocalGet(client),
            cast(owner),
            I32Const(0),
            I64Const(0),
            I64Const(0),
            LocalGet(client),
            LocalGet(row),
            LocalGet(map),
            LocalGet(tmp),
            Call(virtual_call(RESULT, "getNextSequenceNumber", "()J", l)?),
            NULL,
            StructNew(l.builtin_instance(wire(ClientPoll))),
            LocalTee(reader),
            set(owner, READER),
            I32Const(1),
            LocalSet(i),
        ]);
        delegate::watch(owner, client, reader, tmp, row, true, l, c)?;
        c.push(End);
        field(task, ENTRIES, reader, c);
        c.extend([
            LocalGet(keys),
            LocalGet(1),
            LocalGet(2),
            LocalGet(3),
            LocalGet(4),
            array(objects, 4),
            Call(virtual_call(
                MAP,
                "put",
                "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                l,
            )?),
            Drop,
        ]);
        // Do not start the timer until registration (including the optional
        // delegate request) has finished and the ID is visible to the reader.
        c.extend([LocalGet(i), If(E)]);
        field(task, CLOCK, reader, c);
        c.extend([
            LocalGet(reader),
            I64Const(50),
            I64Const(50),
            Call(virtual_call(
                TIMER,
                "schedule",
                "(Ljava/util/TimerTask;JJ)V",
                l,
            )?),
            End,
        ]);
        finish_update(client, session, retried, tmp, l, c);
        return Ok(locals);
    }
    missing(l, c);
    // Snapshot keys so that removing every registration is one remote call.
    // Match ObjectNames by equality, and listener, filter and handback by identity.
    field(task, ENTRIES, reader, c);
    c.extend([
        LocalTee(map),
        Call(virtual_call(MAP, "keySet", "()Ljava/util/Set;", l)?),
        Call(virtual_call(
            Builtin::Collections(Coll::Set),
            "toArray",
            "()[Ljava/lang/Object;",
            l,
        )?),
        LocalTee(keys),
        cast(objects),
        ArrayLen,
        LocalSet(i),
        Block(E),
        Loop(E),
        LocalGet(i),
        I32Eqz,
        BrIf(1),
        LocalGet(map),
        LocalGet(keys),
        cast(objects),
        LocalGet(i),
        I32Const(1),
        I32Sub,
        LocalTee(i),
        ArrayGet(objects),
        Call(virtual_call(MAP, "get", GET, l)?),
        LocalSet(row),
    ]);
    let exact = client == 5;
    for slot in 0..if exact { 4 } else { 2 } {
        c.extend([
            LocalGet(row),
            cast(objects),
            I32Const(slot),
            ArrayGet(objects),
            LocalGet(slot as u32 + 1),
        ]);
        if slot == 0 {
            c.push(Call(virtual_call(
                Builtin::Object,
                "equals",
                "(Ljava/lang/Object;)Z",
                l,
            )?));
        } else {
            c.push(RefEq);
        }
        c.extend([I32Eqz, BrIf(0)]);
    }
    // Compact matches into the already visited suffix.
    c.extend([
        LocalGet(keys),
        cast(objects),
        LocalGet(keys),
        cast(objects),
        ArrayLen,
        LocalGet(count),
        I32Const(1),
        I32Add,
        LocalTee(count),
        I32Sub,
        LocalGet(keys),
        cast(objects),
        LocalGet(i),
        ArrayGet(objects),
        ArraySet(objects),
        Br(if exact { 1 } else { 0 }),
        End,
        End,
        LocalGet(count),
        I32Eqz,
    ]);
    missing(l, c);
    c.extend([
        LocalGet(count),
        ArrayNewDefault(ids),
        LocalSet(tmp),
        LocalGet(tmp),
        cast(ids),
        I32Const(0),
        LocalGet(keys),
        cast(objects),
        LocalGet(keys),
        cast(objects),
        ArrayLen,
        LocalGet(count),
        I32Sub,
        LocalGet(count),
        ArrayCopy {
            array_type_index_dst: ids,
            array_type_index_src: objects,
        },
    ]);
    field(owner, SESSION, client, c);
    c.extend([
        LocalGet(1),
        LocalGet(tmp),
        NULL,
        Call(virtual_call(
            CHANNEL,
            "removeNotificationListeners",
            REMOVE,
            l,
        )?),
        Loop(E),
        LocalGet(map),
        LocalGet(tmp),
        cast(ids),
        LocalGet(count),
        I32Const(1),
        I32Sub,
        LocalTee(count),
        ArrayGet(ids),
        Call(virtual_call(MAP, "remove", GET, l)?),
        Drop,
        LocalGet(count),
        BrIf(0),
        End,
        LocalGet(map),
        Call(virtual_call(MAP, "isEmpty", "()Z", l)?),
        If(E),
    ]);
    delegate::watch(owner, client, reader, tmp, row, false, l, c)?;
    stop(owner, client, tmp, l, c)?;
    c.push(End);
    finish_update(client, session, retried, tmp, l, c);
    Ok(locals)
}

fn finish_update<R: Read + Seek>(
    client: u32,
    session: u32,
    retried: u32,
    error: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) {
    c.push(Return);
    exceptions::close_catch(c);
    c.push(LocalTee(error));
    let gone = l
        .classes
        .load_builtin(rmi::builtin(rmi::Class::NoSuchObjectException));
    l.type_test(gone, c);
    c.extend([
        I32Eqz,
        LocalGet(retried),
        I32Or,
        If(E),
        LocalGet(error),
        Throw(exceptions::TAG),
        End,
        I32Const(1),
        LocalSet(retried),
        LocalGet(client),
        LocalGet(error),
        LocalGet(session),
        Call(l.jmx_reconnect()),
        Br(0),
        End,
    ]);
}

// Cooperative scheduling cannot block an application thread waiting for
// events. Read a bounded batch without waiting on each daemon timer tick.
pub(in super::super) fn poll<R: Read + Seek>(
    task: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let owner = l.classes.load_builtin(CLIENT);
    let objects = l.classes.load(OBJECTS)?;
    let targets = l
        .classes
        .load("[Ljavax/management/remote/TargetedNotification;")?;
    let (client, result, batch, target, row, error, index, missed) = (1, 2, 3, 4, 5, 6, 7, 8);
    field(task, OWNER, 0, c);
    c.push(LocalSet(client));
    active(owner, client, c);
    c.push(Block(E));
    exceptions::open_catch(c);
    field(owner, SESSION, client, c);
    c.push(LocalTee(batch));
    field(task, SEQUENCE, 0, c);
    c.extend([
        I32Const(1000),
        I64Const(0),
        Call(virtual_call(CHANNEL, "fetchNotifications", FETCH, l)?),
        LocalTee(result),
        RefIsNull,
        I32Eqz,
        BrIf(2),
    ]);
    active(owner, client, c);
    stop(owner, client, row, l, c)?;
    c.push(Return);
    exceptions::close_catch(c);
    c.push(LocalTee(error));
    let io = l.classes.load_builtin(Builtin::IOException);
    l.type_test(io, c);
    c.extend([I32Eqz, If(E), LocalGet(error), Throw(exceptions::TAG), End]);
    active(owner, client, c);
    c.push(LocalGet(error));
    let gone = l
        .classes
        .load_builtin(rmi::builtin(rmi::Class::NoSuchObjectException));
    l.type_test(gone, c);
    c.push(If(E));
    exceptions::open_catch(c);
    c.extend([
        LocalGet(client),
        LocalGet(error),
        LocalGet(batch),
        Call(l.jmx_reconnect()),
        Return,
    ]);
    exceptions::close_catch(c);
    c.extend([Drop, Return, End]);
    stop(owner, client, row, l, c)?;
    c.extend([Return, End]);
    active(owner, client, c);
    c.extend([
        LocalGet(result),
        Call(virtual_call(RESULT, "getEarliestSequenceNumber", "()J", l)?),
    ]);
    field(task, SEQUENCE, 0, c);
    c.extend([
        I64Sub,
        LocalSet(missed),
        LocalGet(0),
        cast(task),
        LocalGet(result),
        Call(virtual_call(RESULT, "getNextSequenceNumber", "()J", l)?),
        set(task, SEQUENCE),
    ]);
    // Publish the next cursor before any application callback can reenter.
    c.extend([LocalGet(missed), I64Const(0), I64GtS, If(E)]);
    field(owner, BROADCASTER, client, c);
    c.extend([RefIsNull, I32Eqz, If(E)]);
    let (ty, init) = collections::constructor(
        task,
        jmx(Jmx::ConnectionNotification),
        "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/String;JLjava/lang/String;Ljava/lang/Object;)V",
        l,
    )?;
    c.extend([
        StructNewDefault(ty),
        LocalTee(row),
        Call(word("jmx.remote.connection.notifs.lost", l)),
        LocalGet(client),
    ]);
    field(owner, ID, client, c);
    field(owner, LOST_SEQUENCE, client, c);
    c.extend([
        Call(word("May have lost up to ", l)),
        LocalGet(missed),
        Call(static_call(
            task,
            Builtin::Wrapper(Primitive::Long),
            "toString",
            "(J)Ljava/lang/String;",
            l,
        )?),
        LocalGet(missed),
        I64Const(1),
        I64Eq,
        If(BlockType::Result(PAYLOAD)),
        Call(word(" notification", l)),
        Else,
        Call(word(" notifications", l)),
        End,
        Call(l.concatenate_strings(3)),
        LocalGet(missed),
        Call(l.wrapper_factory(Primitive::Long)),
        Call(init),
    ]);
    field(owner, BROADCASTER, client, c);
    c.extend([
        LocalGet(row),
        Call(virtual_call(
            SUPPORT,
            "sendNotification",
            "(Ljavax/management/Notification;)V",
            l,
        )?),
        End,
    ]);
    advance(owner, client, c);
    c.extend([
        End,
        LocalGet(result),
        Call(virtual_call(
            RESULT,
            "getTargetedNotifications",
            "()[Ljavax/management/remote/TargetedNotification;",
            l,
        )?),
        LocalSet(batch),
        Block(E),
        Loop(E),
        LocalGet(index),
        LocalGet(batch),
        cast(targets),
        ArrayLen,
        I32GeU,
        BrIf(1),
    ]);
    active(owner, client, c);
    field(task, ENTRIES, 0, c);
    c.extend([
        LocalGet(batch),
        cast(targets),
        LocalGet(index),
        ArrayGet(targets),
        LocalTee(target),
        Call(virtual_call(
            TARGET,
            "getListenerID",
            "()Ljava/lang/Integer;",
            l,
        )?),
        LocalTee(error),
        Call(virtual_call(MAP, "get", GET, l)?),
        LocalTee(row),
        RefIsNull,
        I32Eqz,
        If(E),
    ]);
    // Application RuntimeExceptions must not abort the remaining listeners.
    c.push(Block(E));
    exceptions::open_catch(c);
    c.extend([
        LocalGet(row),
        cast(objects),
        I32Const(1),
        ArrayGet(objects),
        LocalGet(target),
        Call(virtual_call(
            TARGET,
            "getNotification",
            "()Ljavax/management/Notification;",
            l,
        )?),
        LocalGet(row),
        cast(objects),
        I32Const(3),
        ArrayGet(objects),
        Call(virtual_call(
            jmx(Jmx::NotificationListener),
            "handleNotification",
            "(Ljavax/management/Notification;Ljava/lang/Object;)V",
            l,
        )?),
        Br(2),
    ]);
    exceptions::close_catch(c);
    c.push(LocalTee(error));
    let runtime = l.classes.load_builtin(Builtin::RuntimeException);
    l.type_test(runtime, c);
    c.extend([BrIf(0), LocalGet(error), Throw(exceptions::TAG), End, Else]);
    delegate::unregister(task, target, error, row, result, l, c)?;
    c.extend([
        End,
        LocalGet(index),
        I32Const(1),
        I32Add,
        LocalSet(index),
        Br(0),
        End,
        End,
    ]);
    active(owner, client, c);
    field(task, ENTRIES, 0, c);
    c.extend([Call(virtual_call(MAP, "isEmpty", "()Z", l)?), If(E)]);
    delegate::watch(owner, client, 0, row, error, false, l, c)?;
    stop(owner, client, row, l, c)?;
    c.push(End);
    let mut locals = vec![PAYLOAD; 6];
    locals.extend([ValType::I32, ValType::I64]);
    Ok(locals)
}

fn active(owner: u32, client: u32, c: &mut Vec<W<'static>>) {
    field(owner, READER, client, c);
    c.extend([LocalGet(0), RefEq, I32Eqz, If(E), Return, End]);
}
