mod runtime;
pub(in crate::wasm::bytecode) use runtime::reconnect;
use super::super::rmi;
use super::PAYLOAD;
const fn wire(k: Class) -> Builtin {
    jmx(Jmx::Wire(k))
}
use super::{Class as Jmx, builtin as jmx};
use crate::{
    java::classfile::{ABSTRACT, INTERFACE, PUBLIC},
    wasm::bytecode::{concat::word, exceptions::Builtin, link::Linker},
};
use anyhow::Result;
use std::io::{Read, Seek};
use wasm_encoder::{BlockType, Instruction as W, ValType};
#[derive(Clone, Copy, Eq, PartialEq)]
pub(in crate::wasm::bytecode) enum Class {
    RMIServer,
    RMIConnection,
    RMIConnector,
    RMIServerImpl,
    RMIJRMPServerImpl,
    RMIConnectionImpl,
    RMIConnectorServer,
    ServerStub,
    ConnectionStub,
    ClientView,
    NotificationSink,
    ClientPoll,
}
use Class::*;

impl Class {
    pub(in crate::wasm::bytecode) const ALL: &'static [Self] = &[
        RMIServer,
        RMIConnection,
        RMIConnector,
        RMIServerImpl,
        RMIJRMPServerImpl,
        RMIConnectionImpl,
        RMIConnectorServer,
        ServerStub,
        ConnectionStub,
        ClientView,
        NotificationSink,
        ClientPoll,
    ];
    pub(in crate::wasm::bytecode) fn name(self) -> &'static str {
        match self {
            RMIServerImpl => "javax/management/remote/rmi/RMIServerImpl",
            RMIJRMPServerImpl => "javax/management/remote/rmi/RMIJRMPServerImpl",
            RMIConnectionImpl => "javax/management/remote/rmi/RMIConnectionImpl",
            RMIConnectorServer => "javax/management/remote/rmi/RMIConnectorServer",
            ServerStub => "javax/management/remote/rmi/RMIServerImpl_Stub",
            ClientPoll => "unjw/internal/JmxClientPoll",
            NotificationSink => "unjw/internal/JmxNotificationSink",
            ClientView => "javax/management/remote/rmi/RMIConnector$RemoteMBeanServerConnection",
            ConnectionStub => "javax/management/remote/rmi/RMIConnectionImpl_Stub",
            RMIServer => "javax/management/remote/rmi/RMIServer",
            RMIConnection => "javax/management/remote/rmi/RMIConnection",
            RMIConnector => "javax/management/remote/rmi/RMIConnector",
        }
    }
    pub(in crate::wasm::bytecode) fn flags(self) -> u16 {
        match self {
            RMIServer | RMIConnection => PUBLIC | INTERFACE | ABSTRACT,
            RMIServerImpl => PUBLIC | ABSTRACT,
            ServerStub | ConnectionStub => PUBLIC | crate::java::classfile::FINAL,
            _ => PUBLIC,
        }
    }
    pub(in crate::wasm::bytecode) fn parent(self) -> Builtin {
        match self {
            ClientPoll => Builtin::Concurrent(crate::wasm::bytecode::concurrent::Class::TimerTask),
            RMIJRMPServerImpl => wire(RMIServerImpl),
            RMIConnectorServer => jmx(Jmx::ConnectorServer),
            ServerStub | ConnectionStub => rmi::builtin(rmi::Class::RemoteStub),
            _ => Builtin::Object,
        }
    }
    pub(in crate::wasm::bytecode) fn interfaces(self) -> &'static [Builtin] {
        const REMOTE: Builtin = rmi::builtin(rmi::Class::Remote);
        match self {
            RMIServerImpl => const { &[Builtin::Closeable, wire(RMIServer)] },
            RMIConnectionImpl => {
                const { &[wire(RMIConnection), rmi::builtin(rmi::Class::Unreferenced)] }
            }
            ServerStub => const { &[wire(RMIServer)] },
            ConnectionStub => const { &[wire(RMIConnection)] },
            RMIJRMPServerImpl | RMIConnectorServer | ClientPoll => &[],
            RMIServer => &[REMOTE],
            RMIConnection => &[Builtin::Closeable, REMOTE],
            NotificationSink => const { &[jmx(Jmx::NotificationListener)] },
            ClientView => const { &[jmx(Jmx::ServerConnection)] },
            RMIConnector => {
                const {
                    &[
                        jmx(Jmx::Connector),
                        Builtin::Serializable,
                        jmx(Jmx::Addressable),
                    ]
                }
            }
        }
    }
    pub(in crate::wasm::bytecode) fn fields(self) -> &'static [ValType] {
        match self {
            ClientPoll => &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I64, PAYLOAD],
            ClientView => &[PAYLOAD],
            RMIConnector => &[
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
                ValType::I64,
                ValType::I64, // connection notification sequence
                ValType::I32, // effective stub check
                ValType::I32, // block authenticated URL rediscovery
                ValType::I32, // reconnect in progress
            ],
            RMIConnectionImpl => &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD],
            RMIJRMPServerImpl => &[ValType::I32, PAYLOAD, PAYLOAD],
            NotificationSink => &[PAYLOAD, PAYLOAD, ValType::I32],
            RMIServerImpl => &[
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I64,
                ValType::I64,
                ValType::I32,
            ],
            RMIConnectorServer => &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD],
            _ => &[],
        }
    }
}
// Keep checked exception declarations alongside the remote or management signature.
type Signature = (Class, &'static str, &'static str, &'static [&'static str]);
const METHODS: &[Signature] = &[
    (
        RMIServer,
        "getVersion",
        "()Ljava/lang/String;",
        &["java/rmi/RemoteException"],
    ),
    (
        RMIServer,
        "newClient",
        "(Ljava/lang/Object;)Ljavax/management/remote/rmi/RMIConnection;",
        &["java/io/IOException"],
    ),
    (
        RMIConnection,
        "getConnectionId",
        "()Ljava/lang/String;",
        &["java/io/IOException"],
    ),
    (RMIConnection, "close", "()V", &["java/io/IOException"]),
    (
        RMIConnection,
        "createMBean",
        "(Ljava/lang/String;Ljavax/management/ObjectName;Ljavax/security/auth/Subject;)Ljavax/management/ObjectInstance;",
        &[
            "javax/management/ReflectionException",
            "javax/management/InstanceAlreadyExistsException",
            "javax/management/MBeanRegistrationException",
            "javax/management/MBeanException",
            "javax/management/NotCompliantMBeanException",
            "java/io/IOException",
        ],
    ),
    (
        RMIConnection,
        "createMBean",
        "(Ljava/lang/String;Ljavax/management/ObjectName;Ljavax/management/ObjectName;Ljavax/security/auth/Subject;)Ljavax/management/ObjectInstance;",
        &[
            "javax/management/ReflectionException",
            "javax/management/InstanceAlreadyExistsException",
            "javax/management/MBeanRegistrationException",
            "javax/management/MBeanException",
            "javax/management/NotCompliantMBeanException",
            "javax/management/InstanceNotFoundException",
            "java/io/IOException",
        ],
    ),
    (
        RMIConnection,
        "createMBean",
        "(Ljava/lang/String;Ljavax/management/ObjectName;Ljava/rmi/MarshalledObject;[Ljava/lang/String;Ljavax/security/auth/Subject;)Ljavax/management/ObjectInstance;",
        &[
            "javax/management/ReflectionException",
            "javax/management/InstanceAlreadyExistsException",
            "javax/management/MBeanRegistrationException",
            "javax/management/MBeanException",
            "javax/management/NotCompliantMBeanException",
            "java/io/IOException",
        ],
    ),
    (
        RMIConnection,
        "createMBean",
        "(Ljava/lang/String;Ljavax/management/ObjectName;Ljavax/management/ObjectName;Ljava/rmi/MarshalledObject;[Ljava/lang/String;Ljavax/security/auth/Subject;)Ljavax/management/ObjectInstance;",
        &[
            "javax/management/ReflectionException",
            "javax/management/InstanceAlreadyExistsException",
            "javax/management/MBeanRegistrationException",
            "javax/management/MBeanException",
            "javax/management/NotCompliantMBeanException",
            "javax/management/InstanceNotFoundException",
            "java/io/IOException",
        ],
    ),
    (
        RMIConnection,
        "unregisterMBean",
        "(Ljavax/management/ObjectName;Ljavax/security/auth/Subject;)V",
        &[
            "javax/management/InstanceNotFoundException",
            "javax/management/MBeanRegistrationException",
            "java/io/IOException",
        ],
    ),
    (
        RMIConnection,
        "getObjectInstance",
        "(Ljavax/management/ObjectName;Ljavax/security/auth/Subject;)Ljavax/management/ObjectInstance;",
        &[
            "javax/management/InstanceNotFoundException",
            "java/io/IOException",
        ],
    ),
    (
        RMIConnection,
        "queryMBeans",
        "(Ljavax/management/ObjectName;Ljava/rmi/MarshalledObject;Ljavax/security/auth/Subject;)Ljava/util/Set;",
        &["java/io/IOException"],
    ),
    (
        RMIConnection,
        "queryNames",
        "(Ljavax/management/ObjectName;Ljava/rmi/MarshalledObject;Ljavax/security/auth/Subject;)Ljava/util/Set;",
        &["java/io/IOException"],
    ),
    (
        RMIConnection,
        "isRegistered",
        "(Ljavax/management/ObjectName;Ljavax/security/auth/Subject;)Z",
        &["java/io/IOException"],
    ),
    (
        RMIConnection,
        "getMBeanCount",
        "(Ljavax/security/auth/Subject;)Ljava/lang/Integer;",
        &["java/io/IOException"],
    ),
    (
        RMIConnection,
        "getAttribute",
        "(Ljavax/management/ObjectName;Ljava/lang/String;Ljavax/security/auth/Subject;)Ljava/lang/Object;",
        &[
            "javax/management/MBeanException",
            "javax/management/AttributeNotFoundException",
            "javax/management/InstanceNotFoundException",
            "javax/management/ReflectionException",
            "java/io/IOException",
        ],
    ),
    (
        RMIConnection,
        "getAttributes",
        "(Ljavax/management/ObjectName;[Ljava/lang/String;Ljavax/security/auth/Subject;)Ljavax/management/AttributeList;",
        &[
            "javax/management/InstanceNotFoundException",
            "javax/management/ReflectionException",
            "java/io/IOException",
        ],
    ),
    (
        RMIConnection,
        "setAttribute",
        "(Ljavax/management/ObjectName;Ljava/rmi/MarshalledObject;Ljavax/security/auth/Subject;)V",
        &[
            "javax/management/InstanceNotFoundException",
            "javax/management/AttributeNotFoundException",
            "javax/management/InvalidAttributeValueException",
            "javax/management/MBeanException",
            "javax/management/ReflectionException",
            "java/io/IOException",
        ],
    ),
    (
        RMIConnection,
        "setAttributes",
        "(Ljavax/management/ObjectName;Ljava/rmi/MarshalledObject;Ljavax/security/auth/Subject;)Ljavax/management/AttributeList;",
        &[
            "javax/management/InstanceNotFoundException",
            "javax/management/ReflectionException",
            "java/io/IOException",
        ],
    ),
    (
        RMIConnection,
        "invoke",
        "(Ljavax/management/ObjectName;Ljava/lang/String;Ljava/rmi/MarshalledObject;[Ljava/lang/String;Ljavax/security/auth/Subject;)Ljava/lang/Object;",
        &[
            "javax/management/InstanceNotFoundException",
            "javax/management/MBeanException",
            "javax/management/ReflectionException",
            "java/io/IOException",
        ],
    ),
    (
        RMIConnection,
        "getDefaultDomain",
        "(Ljavax/security/auth/Subject;)Ljava/lang/String;",
        &["java/io/IOException"],
    ),
    (
        RMIConnection,
        "getDomains",
        "(Ljavax/security/auth/Subject;)[Ljava/lang/String;",
        &["java/io/IOException"],
    ),
    (
        RMIConnection,
        "getMBeanInfo",
        "(Ljavax/management/ObjectName;Ljavax/security/auth/Subject;)Ljavax/management/MBeanInfo;",
        &[
            "javax/management/InstanceNotFoundException",
            "javax/management/IntrospectionException",
            "javax/management/ReflectionException",
            "java/io/IOException",
        ],
    ),
    (
        RMIConnection,
        "isInstanceOf",
        "(Ljavax/management/ObjectName;Ljava/lang/String;Ljavax/security/auth/Subject;)Z",
        &[
            "javax/management/InstanceNotFoundException",
            "java/io/IOException",
        ],
    ),
    (
        RMIConnection,
        "addNotificationListener",
        "(Ljavax/management/ObjectName;Ljavax/management/ObjectName;Ljava/rmi/MarshalledObject;Ljava/rmi/MarshalledObject;Ljavax/security/auth/Subject;)V",
        &[
            "javax/management/InstanceNotFoundException",
            "java/io/IOException",
        ],
    ),
    (
        RMIConnection,
        "removeNotificationListener",
        "(Ljavax/management/ObjectName;Ljavax/management/ObjectName;Ljavax/security/auth/Subject;)V",
        &[
            "javax/management/InstanceNotFoundException",
            "javax/management/ListenerNotFoundException",
            "java/io/IOException",
        ],
    ),
    (
        RMIConnection,
        "removeNotificationListener",
        "(Ljavax/management/ObjectName;Ljavax/management/ObjectName;Ljava/rmi/MarshalledObject;Ljava/rmi/MarshalledObject;Ljavax/security/auth/Subject;)V",
        &[
            "javax/management/InstanceNotFoundException",
            "javax/management/ListenerNotFoundException",
            "java/io/IOException",
        ],
    ),
    (
        RMIConnection,
        "addNotificationListeners",
        "([Ljavax/management/ObjectName;[Ljava/rmi/MarshalledObject;[Ljavax/security/auth/Subject;)[Ljava/lang/Integer;",
        &[
            "javax/management/InstanceNotFoundException",
            "java/io/IOException",
        ],
    ),
    (
        RMIConnection,
        "removeNotificationListeners",
        "(Ljavax/management/ObjectName;[Ljava/lang/Integer;Ljavax/security/auth/Subject;)V",
        &[
            "javax/management/InstanceNotFoundException",
            "javax/management/ListenerNotFoundException",
            "java/io/IOException",
        ],
    ),
    (
        RMIConnection,
        "fetchNotifications",
        "(JIJ)Ljavax/management/remote/NotificationResult;",
        &["java/io/IOException"],
    ),
    (
        RMIConnector,
        "<init>",
        "(Ljavax/management/remote/JMXServiceURL;Ljava/util/Map;)V",
        &[],
    ),
    (
        RMIConnector,
        "<init>",
        "(Ljavax/management/remote/rmi/RMIServer;Ljava/util/Map;)V",
        &[],
    ),
    (
        RMIConnector,
        "getAddress",
        "()Ljavax/management/remote/JMXServiceURL;",
        &[],
    ),
];
pub(super) fn checked(owner: &str, name: &str, desc: &str) -> Option<&'static [&'static str]> {
    let owner = match owner {
        "javax/management/remote/rmi/RMIConnector"
            if matches!(
                name,
                "connect" | "getConnectionId" | "getMBeanServerConnection" | "close"
            ) =>
        {
            return Some(&["java/io/IOException"]);
        }
        "javax/management/remote/rmi/RMIConnector"
            if name == "removeConnectionNotificationListener" =>
        {
            return Some(&["javax/management/ListenerNotFoundException"]);
        }
        "javax/management/remote/rmi/RMIConnectionImpl_Stub"
        | "javax/management/remote/rmi/RMIConnectionImpl" => RMIConnection.name(),
        "javax/management/remote/rmi/RMIServerImpl_Stub" => RMIServer.name(),
        "javax/management/remote/rmi/RMIServerImpl"
        | "javax/management/remote/rmi/RMIJRMPServerImpl"
            if matches!(
                name,
                "export"
                    | "toStub"
                    | "makeClient"
                    | "closeClient"
                    | "closeServer"
                    | "clientClosed"
                    | "close"
                    | "newClient"
            ) || (name == "<init>" && owner == RMIJRMPServerImpl.name()) =>
        {
            return Some(&["java/io/IOException"]);
        }
        "javax/management/remote/rmi/RMIConnectorServer"
            if matches!(name, "<init>" | "start" | "stop" | "toJMXConnector") =>
        {
            return Some(&["java/io/IOException"]);
        }
        _ => owner,
    };
    METHODS
        .iter()
        .find(|(k, n, d, _)| k.name() == owner && *n == name && *d == desc)
        .map(|s| s.3)
}
#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Abstract,
    Runtime(runtime::Op),
    Init(&'static str),
    Address,
}
fn client_methods() -> impl Iterator<Item = (&'static str, &'static str)> {
    super::registry::Method::operation_signatures(Jmx::ServerConnection)
}
impl Method {
    pub(in crate::wasm::bytecode) fn find(k: Class, n: &str, d: &str) -> Option<Self> {
        if k == ClientView {
            let (name, desc) = client_methods().find(|&(a, b)| a == n && b == d)?;
            return Some(Self::Runtime(runtime::Op::Forward(name, desc)));
        }
        if let Some(op) = runtime::Op::operation(k, n, d) {
            return Some(Self::Runtime(op));
        }
        if let Some((owner, name, desc)) = runtime::forwards(k).find(|(_, a, b)| *a == n && *b == d)
        {
            return Some(Self::Runtime(if k == RMIConnectionImpl {
                runtime::Op::Dispatch(name, desc)
            } else {
                runtime::Op::Stub(owner, name, desc)
            }));
        }
        let row = METHODS.iter().find(|s| s.0 == k && s.1 == n && s.2 == d)?;
        Some(if k.flags() & INTERFACE != 0 {
            Self::Abstract
        } else if n == "<init>" {
            Self::Init(row.2)
        } else {
            Self::Address
        })
    }
    pub(in crate::wasm::bytecode) fn signatures(
        k: Class,
    ) -> impl Iterator<Item = (&'static str, &'static str)> {
        METHODS
            .iter()
            .filter(move |s| s.0 == k)
            .map(|s| (s.1, s.2))
            .chain((k == ClientView).then(client_methods).into_iter().flatten())
            .chain(runtime::Op::operation_signatures(k))
            .chain(runtime::forwards(k).map(|(_, a, b)| (a, b)))
    }
    pub(in crate::wasm::bytecode) fn flags(self) -> u16 {
        if let Self::Runtime(op) = self {
            return op.flags();
        }
        if matches!(self, Self::Abstract) {
            PUBLIC | ABSTRACT
        } else {
            PUBLIC
        }
    }
    pub(in crate::wasm::bytecode) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        use crate::wasm::bytecode::{
            documents::{cast, field},
            exceptions,
        };
        match self {
            Self::Runtime(op) => return op.emit(class, l, c),
            Self::Abstract => c.push(W::Unreachable),
            Self::Address => field(class, 0, 0, c),
            Self::Init(desc) => {
                c.extend([W::LocalGet(1), W::RefIsNull, W::If(BlockType::Empty)]);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::IllegalArgumentException),
                    W::Call(word("rmiServer and jmxServiceURL both null", l)),
                    c,
                );
                c.extend([
                    W::End,
                    W::LocalGet(0),
                    cast(class),
                    W::LocalGet(1),
                    W::StructSet {
                        struct_type_index: class,
                        field_index: if desc.contains("JMXServiceURL") { 0 } else { 1 },
                    },
                ]);
                // The environment is read-only here, but callers can change the
                // underlying map until connect() takes its credentials.
                c.extend([
                    W::LocalGet(2),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                ]);
                super::remote::check_keys(2, 3, 4, l, c)?;
                c.extend([
                    W::LocalGet(0),
                    cast(class),
                    W::LocalGet(2),
                    W::StructSet {
                        struct_type_index: class,
                        field_index: 2,
                    },
                    W::End,
                ]);
                return Ok(vec![super::PAYLOAD; 2]);
            }
        }
        Ok(vec![])
    }
}
