//! Bridge JMX remote calls to the archive's MBeanServer and RemoteRef implementations.
use super::*;
use crate::{
    java::classfile::{MethodRef, PROTECTED, SYNCHRONIZED},
    wasm::bytecode::{
        boxing::Primitive,
        collections::{self, Class as Coll},
        documents::{cast, field, nonnull, throw, virtual_call, virtual_call_from},
        exceptions,
        instant::static_call,
        link::NULL_REF,
        reflection::Type,
    },
};
use W::*;
use anyhow::Context;
mod buffer;
mod client;
pub(in crate::wasm::bytecode) use client::reconnect;
mod connector;
mod directory;
use connector::EVENT;
mod stubs;
const SERVER: Builtin = wire(RMIServerImpl);
const CONNECTION: Builtin = wire(RMIConnectionImpl);
const UNICAST: Builtin = rmi::builtin(rmi::Class::Unicast);
const REMOTE_OBJECT: Builtin = rmi::builtin(rmi::Class::RemoteObject);
const STR: &str = "()Ljava/lang/String;";
const MBEAN: &str = "()Ljavax/management/MBeanServer;";
const NEW_CONNECTION: &str = "(Ljavax/management/remote/rmi/RMIServerImpl;Ljava/lang/String;Ljava/lang/ClassLoader;Ljavax/security/auth/Subject;Ljava/util/Map;)V";
const CLOSE: &str = "(Ljavax/management/remote/rmi/RMIConnection;)V";
const MAKE: &str =
    "(Ljava/lang/String;Ljavax/security/auth/Subject;)Ljavax/management/remote/rmi/RMIConnection;";
const GET_LOADER: &str = "()Ljava/lang/ClassLoader;";
const MAP: Builtin = Builtin::Collections(Coll::Map);
const CLIENTS: Builtin = Builtin::Collections(Coll::ArrayList);
const COLLECTIONS: Builtin = Builtin::Collections(Coll::Collections);

pub(super) fn forwards(k: Class) -> impl Iterator<Item = (Class, &'static str, &'static str)> {
    METHODS
        .iter()
        .filter(move |s| match k {
            ServerStub => s.0 == RMIServer,
            ConnectionStub => s.0 == RMIConnection,
            RMIConnectionImpl => {
                s.0 == RMIConnection
                    && matches!(
                        s.1,
                        "getObjectInstance"
                            | "getAttribute"
                            | "getAttributes"
                            | "setAttribute"
                            | "setAttributes"
                            | "getMBeanCount"
                            | "getMBeanInfo"
                            | "getDefaultDomain"
                            | "getDomains"
                            | "createMBean"
                            | "isRegistered"
                            | "isInstanceOf"
                            | "invoke"
                            | "queryMBeans"
                            | "queryNames"
                            | "unregisterMBean"
                            | "addNotificationListener"
                            | "removeNotificationListener"
                    )
            }
            _ => false,
        })
        .map(|s| (s.0, s.1, s.2))
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Op {
    Forward(&'static str, &'static str),
    Connect(bool),
    ClientId,
    ClientViewGet,
    ClientClose,
    Listen(bool, bool),
    Display(bool),
    Forwarder,
    Subscribe,
    Unsubscribe,
    Receive,
    Poll,
    Fetch,
    InitServer,
    InitJrmp,
    InitConnection,
    InitStub,
    Get(u32),
    Set(u32),
    Version,
    NewClient,
    ClientClosed,
    CloseServer,
    Abstract(bool),
    Protocol,
    Export,
    ToStub,
    Make,
    Unexport(u32),
    Id,
    Close,
    Unreferenced,
    Dispatch(&'static str, &'static str),
    Stub(Class, &'static str, &'static str),
    InitConnector(u32),
    Event(&'static str),
    Address,
    Attributes,
    Active,
    Start,
    Stop,
    Connector,
}

impl Op {
    runtime_methods! {
        [pub(super) fn] class,name,descriptor=>Self;
        (RMIConnector,"connect","()V"|"(Ljava/util/Map;)V")=>Self::Connect(descriptor!="()V"),
        (RMIConnector,"getConnectionId",STR)=>Self::ClientId,
        (RMIConnector,"getMBeanServerConnection","()Ljavax/management/MBeanServerConnection;")=>Self::ClientViewGet,
        (RMIConnector,"close","()V")=>Self::ClientClose,
        (RMIConnector,"addConnectionNotificationListener"|"removeConnectionNotificationListener","(Ljavax/management/NotificationListener;Ljavax/management/NotificationFilter;Ljava/lang/Object;)V")=>Self::Listen(name=="addConnectionNotificationListener",true),
        (RMIConnector,"removeConnectionNotificationListener","(Ljavax/management/NotificationListener;)V")=>Self::Listen(false,false),
        (ServerStub|ConnectionStub,"<init>","(Ljava/rmi/server/RemoteRef;)V")=>Self::InitStub,
        (RMIServerImpl,"<init>","(Ljava/util/Map;)V")=>Self::InitServer,
        (RMIServerImpl,"getDefaultClassLoader",GET_LOADER)=>Self::Get(0),
        (RMIServerImpl,"setDefaultClassLoader","(Ljava/lang/ClassLoader;)V")=>Self::Set(0),
        (RMIServerImpl,"getMBeanServer",MBEAN)=>Self::Get(1),
        (RMIServerImpl,"setMBeanServer","(Ljavax/management/MBeanServer;)V")=>Self::Set(1),
        (RMIServerImpl,"getVersion",STR)=>Self::Version,
        (RMIServerImpl,"clientClosed",CLOSE)=>Self::ClientClosed,
        (RMIServerImpl,"close","()V")=>Self::CloseServer,
        (RMIServerImpl,"newClient","(Ljava/lang/Object;)Ljavax/management/remote/rmi/RMIConnection;")=>Self::NewClient,
        (RMIServerImpl,"export"|"closeServer","()V")=>Self::Abstract(false),
        (RMIServerImpl,"makeClient",MAKE)=>Self::Abstract(false),
        (RMIServerImpl,"closeClient",CLOSE)=>Self::Abstract(false),
        (RMIServerImpl,"getProtocol",STR)=>Self::Abstract(false),
        (RMIServerImpl,"toStub","()Ljava/rmi/Remote;")=>Self::Abstract(true),
        (RMIJRMPServerImpl,"<init>","(ILjava/rmi/server/RMIClientSocketFactory;Ljava/rmi/server/RMIServerSocketFactory;Ljava/util/Map;)V")=>Self::InitJrmp,
        (RMIJRMPServerImpl,"getProtocol",STR)=>Self::Protocol,
        (RMIJRMPServerImpl,"toStub","()Ljava/rmi/Remote;")=>Self::ToStub,
        (RMIJRMPServerImpl,"export","()V")=>Self::Export,
        (RMIJRMPServerImpl,"closeServer","()V")=>Self::Unexport(0),
        (RMIJRMPServerImpl,"closeClient",CLOSE)=>Self::Unexport(1),
        (RMIJRMPServerImpl,"makeClient",MAKE)=>Self::Make,
        (RMIConnectionImpl,"<init>",NEW_CONNECTION)=>Self::InitConnection,
        (RMIConnectionImpl,"getConnectionId",STR)=>Self::Id,
        (RMIConnectionImpl|RMIConnector,"toString",STR)=>Self::Display(class==RMIConnector),
        (RMIConnectorServer,"setMBeanServerForwarder","(Ljavax/management/remote/MBeanServerForwarder;)V")=>Self::Forwarder,
        (RMIConnectionImpl,"addNotificationListeners","([Ljavax/management/ObjectName;[Ljava/rmi/MarshalledObject;[Ljavax/security/auth/Subject;)[Ljava/lang/Integer;")=>Self::Subscribe,
        (RMIConnectionImpl,"removeNotificationListeners","(Ljavax/management/ObjectName;[Ljava/lang/Integer;Ljavax/security/auth/Subject;)V")=>Self::Unsubscribe,
        (RMIConnectionImpl,"fetchNotifications","(JIJ)Ljavax/management/remote/NotificationResult;")=>Self::Fetch,
        (ClientPoll,"run","()V")=>Self::Poll,
        (NotificationSink,"handleNotification","(Ljavax/management/Notification;Ljava/lang/Object;)V")=>Self::Receive,
        (RMIConnectionImpl,"close","()V")=>Self::Close,
        (RMIConnectionImpl,"unreferenced","()V")=>Self::Unreferenced,
        (RMIConnectorServer,"<init>","(Ljavax/management/remote/JMXServiceURL;Ljava/util/Map;)V")=>Self::InitConnector(2),
        (RMIConnectorServer,"<init>","(Ljavax/management/remote/JMXServiceURL;Ljava/util/Map;Ljavax/management/MBeanServer;)V")=>Self::InitConnector(3),
        (RMIConnectorServer,"<init>","(Ljavax/management/remote/JMXServiceURL;Ljava/util/Map;Ljavax/management/remote/rmi/RMIServerImpl;Ljavax/management/MBeanServer;)V")=>Self::InitConnector(4),
        (RMIConnectorServer,"getAddress","()Ljavax/management/remote/JMXServiceURL;")=>Self::Address,
        (RMIConnectorServer,"getAttributes","()Ljava/util/Map;")=>Self::Attributes,
        (RMIConnectorServer,"isActive","()Z")=>Self::Active,
        (RMIConnectorServer,"connectionOpened"|"connectionClosed"|"connectionFailed",EVENT)=>Self::Event(match name {
            "connectionOpened"=>"connectionOpened", "connectionClosed"=>"connectionClosed", _=>"connectionFailed"
        }),
        (RMIConnectorServer,"start","()V")=>Self::Start,
        (RMIConnectorServer,"stop","()V")=>Self::Stop,
        (RMIConnectorServer,"toJMXConnector","(Ljava/util/Map;)Ljavax/management/remote/JMXConnector;")=>Self::Connector,
    }
    pub(super) fn flags(self) -> u16 {
        use Op::*;
        match self {
            Abstract(public) => ABSTRACT | if public { PUBLIC } else { PROTECTED },
            Connect(true) | ClientId | ClientViewGet | Get(_) | Set(_) | CloseServer | Active
            | Start | Forwarder => PUBLIC | SYNCHRONIZED,
            ClientClosed | Export | Make | Unexport(_) | Protocol | Event(_) => PROTECTED,
            _ => PUBLIC,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        use Op::*;
        match self {
            Forward(name, desc) => return client::forward(class, name, desc, l, c),
            Connect(_) | ClientId | ClientClose | ClientViewGet | Listen(_, _) => {
                return client::emit(self, class, l, c);
            }
            Display(false) => {
                let (base, _) = l.special_call(
                    class,
                    &MethodRef {
                        class: Builtin::Object.name().into(),
                        name: "toString".into(),
                        descriptor: STR.into(),
                    },
                    false,
                )?;
                c.extend([LocalGet(0), Call(base), Call(word(": connectionId=", l))]);
                field(class, 1, 0, c);
                c.push(Call(l.concatenate_strings(3)));
            }
            Display(true) => {
                c.extend([
                    LocalGet(0),
                    Call(virtual_call(
                        Builtin::Object,
                        "getClass",
                        "()Ljava/lang/Class;",
                        l,
                    )?),
                    Call(virtual_call(Builtin::Class, "getName", STR, l)?),
                ]);
                field(class, 1, 0, c);
                c.extend([
                    RefIsNull,
                    If(BlockType::Result(PAYLOAD)),
                    Call(word(": jmxServiceURL=", l)),
                ]);
                field(class, 0, 0, c);
                c.extend([
                    Call(l.object_to_string()?),
                    Call(l.concatenate_strings(2)),
                    Else,
                    Call(word(": rmiServer=", l)),
                ]);
                field(class, 1, 0, c);
                c.extend([
                    Call(l.object_to_string()?),
                    Call(l.concatenate_strings(2)),
                    End,
                    Call(l.concatenate_strings(2)),
                ]);
            }
            Subscribe => return buffer::subscribe(class, l, c),
            Unsubscribe => return buffer::unsubscribe(class, l, c),
            Fetch => return buffer::fetch(class, l, c),
            Poll => return client::subscriptions::poll(class, l, c),
            Receive => return buffer::receive(class, l, c),
            Abstract(_) => c.push(Unreachable),
            Get(i) => field(class, i, 0, c),
            Set(i) => put(class, i, 1, c),
            InitStub => put(class, 0, 1, c),
            Stub(owner, name, desc) => return stubs::forward(class, owner, name, desc, l, c),
            Dispatch(name, desc) => return dispatch(class, name, desc, l, c),
            InitServer | InitJrmp => {
                let jrmp = matches!(self, InitJrmp);
                if jrmp {
                    c.extend([LocalGet(1), I32Const(0), I32LtS, If(BlockType::Empty)]);
                    throw(Builtin::IllegalArgumentException, l, c);
                    c.push(End);
                    for i in 1..=3 {
                        put(class, i + buffer::SERIAL, i, c);
                    }
                }
                let env = if jrmp { 4 } else { 1 };
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(env),
                    RefIsNull,
                    If(BlockType::Result(PAYLOAD)),
                    Call(static_call(
                        class,
                        COLLECTIONS,
                        "emptyMap",
                        "()Ljava/util/Map;",
                        l,
                    )?),
                    Else,
                    LocalGet(env),
                    End,
                    set(class, 2),
                ]);
                if jrmp {
                    attribute(class, 2, "jmx.remote.rmi.server.credential.types", l, c)?;
                    c.extend([RefIsNull, I32Eqz]);
                    attribute(
                        class,
                        2,
                        "jmx.remote.rmi.server.credentials.filter.pattern",
                        l,
                        c,
                    )?;
                    c.extend([RefIsNull, I32Eqz, I32And, If(BlockType::Empty)]);
                    throw(Builtin::IllegalArgumentException, l, c);
                    c.push(End);
                }
            }
            Version => c.extend([
                Call(word("1.0 java_runtime_", l)),
                Call(word("java.runtime.version", l)),
                Call(word("null", l)),
                Call(static_call(
                    class,
                    Builtin::System,
                    "getProperty",
                    "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                    l,
                )?),
                Call(l.concatenate_strings(2)),
            ]),
            Protocol => c.push(Call(word("rmi", l))),
            ToStub => c.extend([
                LocalGet(0),
                Call(static_call(
                    class,
                    REMOTE_OBJECT,
                    "toStub",
                    "(Ljava/rmi/Remote;)Ljava/rmi/Remote;",
                    l,
                )?),
            ]),
            Export => export(class, 0, l, c)?,
            Unexport(i) => c.extend([
                LocalGet(i),
                I32Const(1),
                Call(static_call(
                    class,
                    UNICAST,
                    "unexportObject",
                    "(Ljava/rmi/Remote;Z)Z",
                    l,
                )?),
                Drop,
            ]),
            Make => {
                nonnull(1, l, c);
                let (ty, init) = collections::constructor(class, CONNECTION, NEW_CONNECTION, l)?;
                c.extend([
                    StructNewDefault(ty),
                    LocalTee(3),
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(0),
                    Call(virtual_call(
                        SERVER,
                        "getDefaultClassLoader",
                        GET_LOADER,
                        l,
                    )?),
                    LocalGet(2),
                ]);
                field(class, 2, 0, c);
                c.push(Call(init));
                export(class, 3, l, c)?;
                c.push(LocalGet(3));
                return Ok(vec![PAYLOAD]);
            }
            NewClient => return connector::new_client(class, l, c),
            ClientClosed => {
                nonnull(1, l, c);
                field(class, 5, 0, c);
                c.extend([
                    LocalTee(2),
                    RefIsNull,
                    I32Eqz,
                    If(BlockType::Empty),
                    LocalGet(2),
                    LocalGet(1),
                    Call(virtual_call(CLIENTS, "remove", "(Ljava/lang/Object;)Z", l)?),
                    Drop,
                    End,
                ]);
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    Call(virtual_call_from(class, SERVER, "closeClient", CLOSE, l)?),
                ]);
                field(class, 3, 0, c);
                c.extend([LocalTee(2), RefIsNull, If(BlockType::Empty)]);
                throw(Builtin::NullPointerException, l, c);
                c.extend([
                    End,
                    LocalGet(2),
                    LocalGet(1),
                    Call(virtual_call(
                        wire(RMIConnection),
                        "getConnectionId",
                        STR,
                        l,
                    )?),
                    Call(word("Client connection closed", l)),
                    RefNull(NULL_REF),
                    Call(virtual_call_from(
                        class,
                        wire(RMIConnectorServer),
                        "connectionClosed",
                        connector::EVENT,
                        l,
                    )?),
                ]);
                return Ok(vec![PAYLOAD]);
            }
            CloseServer => return connector::close_server(class, l, c),
            InitConnection => {
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    LocalGet(2),
                    RefIsNull,
                    I32Or,
                    If(BlockType::Empty),
                ]);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::NullPointerException),
                    Call(word("Illegal null argument", l)),
                    c,
                );
                c.push(End);
                put(class, 0, 1, c);
                put(class, 1, 2, c);
                c.extend([
                    LocalGet(1),
                    Call(virtual_call(SERVER, "getMBeanServer", MBEAN, l)?),
                    LocalSet(1),
                ]);
                nonnull(1, l, c);
                put(class, 2, 1, c);
            }
            Id => field(class, 1, 0, c),
            Close => {
                field(class, 3, 0, c);
                c.extend([
                    If(BlockType::Empty),
                    Return,
                    End,
                    LocalGet(0),
                    cast(class),
                    I32Const(1),
                    set(class, 3),
                ]);
                buffer::disconnect(class, c);
                field(class, 0, 0, c);
                c.extend([
                    LocalGet(0),
                    Call(virtual_call_from(class, SERVER, "clientClosed", CLOSE, l)?),
                ]);
                return Ok(vec![]);
            }
            Unreferenced => {
                exceptions::open_catch(c);
                c.extend([
                    LocalGet(0),
                    Call(virtual_call(CONNECTION, "close", "()V", l)?),
                    Return,
                ]);
                exceptions::close_catch(c);
                c.extend([
                    LocalTee(1),
                    RefTestNonNull(wasm_encoder::HeapType::Concrete(
                        l.exception(Builtin::IOException),
                    )),
                    I32Eqz,
                    If(BlockType::Empty),
                    LocalGet(1),
                    Throw(exceptions::TAG),
                    End,
                ]);
                return Ok(vec![PAYLOAD]);
            }
            _ => return connector::emit(self, class, l, c),
        }
        Ok(vec![])
    }
}

fn set(class: u32, index: u32) -> W<'static> {
    StructSet {
        struct_type_index: class,
        field_index: index,
    }
}
fn put(class: u32, index: u32, local: u32, c: &mut Vec<W<'static>>) {
    c.extend([LocalGet(0), cast(class), LocalGet(local), set(class, index)]);
}

fn attribute<R: Read + Seek>(
    class: u32,
    index: u32,
    key: &str,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    field(class, index, 0, c);
    c.extend([
        Call(word(key, l)),
        Call(virtual_call(
            MAP,
            "get",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
            l,
        )?),
    ]);
    Ok(())
}

fn export<R: Read + Seek>(
    class: u32,
    local: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    // Unicast export cannot enforce per-object serialization filters yet.
    for key in [
        "jmx.remote.rmi.server.credential.types",
        "jmx.remote.rmi.server.credentials.filter.pattern",
        "jmx.remote.rmi.server.serial.filter.pattern",
        "com.sun.jmx.remote.rmi.exporter",
    ] {
        attribute(class, 2, key, l, c)?;
        c.extend([RefIsNull, I32Eqz, If(BlockType::Empty)]);
        throw(Builtin::UnsupportedOperationException, l, c);
        c.push(End);
    }
    c.push(LocalGet(local));
    for i in buffer::SERIAL + 1..=buffer::SERIAL + 3 {
        field(class, i, 0, c);
    }
    c.extend([Call(static_call(class,UNICAST,"exportObject","(Ljava/rmi/Remote;ILjava/rmi/server/RMIClientSocketFactory;Ljava/rmi/server/RMIServerSocketFactory;)Ljava/rmi/Remote;",l)?),Drop]);
    Ok(())
}

fn dispatch<R: Read + Seek>(
    class: u32,
    name: &str,
    desc: &str,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    // Only reference parameters occur on these MBeanServer operations.
    let (params, result) = desc[1..].split_once(')').context("RMI method descriptor")?;
    let args = params
        .strip_suffix("Ljavax/security/auth/Subject;")
        .context("RMI delegation parameter")?;
    let subject = args.matches(';').count() as u32 + 1;
    c.extend([LocalGet(subject), RefIsNull, I32Eqz, If(BlockType::Empty)]);
    exceptions::throw_new_with_message(
        l.exception(Builtin::UnsupportedOperationException),
        Call(word("Subject Delegation has been removed.", l)),
        c,
    );
    c.push(End);
    let mut descriptor = String::from("(");
    field(class, 2, 0, c);
    for (i, arg) in args.split_inclusive(';').enumerate() {
        let local = i as u32 + 1;
        if arg != "Ljava/rmi/MarshalledObject;" {
            descriptor.push_str(arg);
            c.push(LocalGet(local));
            continue;
        }
        let ty = match name {
            "setAttribute" => "Ljavax/management/Attribute;",
            "setAttributes" => "Ljavax/management/AttributeList;",
            "invoke" | "createMBean" => "[Ljava/lang/Object;",
            "queryNames" | "queryMBeans" => "Ljavax/management/QueryExp;",
            _ if i == 2 => "Ljavax/management/NotificationFilter;",
            _ => "Ljava/lang/Object;",
        };
        descriptor.push_str(ty);
        c.extend([
            LocalGet(local),
            RefIsNull,
            If(BlockType::Result(PAYLOAD)),
            RefNull(NULL_REF),
            Else,
            LocalGet(local),
            Call(virtual_call(
                rmi::builtin(rmi::Class::Marshalled),
                "get",
                "()Ljava/lang/Object;",
                l,
            )?),
            End,
        ]);
        let Type::Reference(target) = Type::parse(&mut &*ty, l)? else {
            unreachable!()
        };
        l.checked_cast(target, subject, c);
    }
    descriptor.push(')');
    descriptor.push_str(result);
    c.push(Call(virtual_call(jmx(Jmx::Server), name, &descriptor, l)?));
    Ok(vec![])
}
