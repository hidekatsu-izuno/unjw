//! RMI identifiers, leases, exceptions and service contracts.
//! UID's three components stay unboxed in ObjID and VMID.
mod invocation;
mod loader;
mod log;
pub(in crate::wasm::bytecode) mod marshalled;
use loader::{ANNOTATION, LOAD, LOADER, NAME, PAIR, PROXY, SECURITY, URL_NAME};
mod references;
mod ref_stream;
mod registry;
mod server;
mod sockets;
mod unicast;
mod local_ref;
mod network;
pub(super) use network::check_jmx_stub;
mod legacy;
mod transfer;
mod streams;
mod stubs;
pub(in crate::wasm::bytecode) mod wire;
use super::{Builtin, Linker, PAYLOAD, field, virtual_call};
use crate::{
    java::classfile::{ABSTRACT, FINAL, INTERFACE, PUBLIC, STATIC},
    wasm::{
        archive_runtime::Import,
        bytecode::documents::{self, cast, nonnull},
    },
};
use crate::{
    java::classfile::{MethodRef, PROTECTED, TRANSIENT},
    wasm::bytecode::{concat::word, exceptions},
};
use ValType::{I32, I64};
use anyhow::{Context, Result};
use std::io::{Read, Seek};
use wasm_encoder::{BlockType, Instruction as W, ValType};

pub(super) const DETAIL: u32 = exceptions::THROWABLE_FIELDS.len() as u32;
const EMPTY: &str = "()V";
const MESSAGE: &str = "(Ljava/lang/String;)V";
const NESTED: &str = "(Ljava/lang/String;Ljava/lang/Exception;)V";
const CAUSE: &str = "(Ljava/lang/String;Ljava/lang/Throwable;)V";
const ERROR: &str = "(Ljava/lang/String;Ljava/lang/Error;)V";
const STR: &str = "()Ljava/lang/String;";

macro_rules! rmi_classes {
    ($($kind:ident => $name:literal,)+) => {
        #[derive(Clone,Copy,Eq,PartialEq)]
        pub(in crate::wasm::bytecode) enum Class { $($kind,)+ }
        impl Class {
            pub(super) fn name(self)->&'static str {
                match self { $(Self::$kind=>$name,)+ }
            }
            pub(in crate::wasm::bytecode) const ALL:&[Self]=&[$(Self::$kind,)+];
        }
    }
}
rmi_classes! {
    RmiSecurityManager => "java/rmi/RMISecurityManager",
    RemoteServer => "java/rmi/server/RemoteServer",
    Unicast => "java/rmi/server/UnicastRemoteObject",
    CallLog => "unjw/internal/RmiCallLog",
    CallHandler => "unjw/internal/RmiCallHandler",
    LogStream => "java/rmi/server/LogStream",
    LoaderHandler => "java/rmi/server/LoaderHandler",
    RmiLoader => "java/rmi/server/RMIClassLoader",
    LoaderSpi => "java/rmi/server/RMIClassLoaderSpi",
    LocalLoader => "unjw/internal/RmiLocalLoader",
    Marshalled => "java/rmi/MarshalledObject",
    RemoteObject => "java/rmi/server/RemoteObject",
    Invocation => "java/rmi/server/RemoteObjectInvocationHandler",
    RemoteStub => "java/rmi/server/RemoteStub",
    RemoteRef => "java/rmi/server/RemoteRef",
    LocalRef => "unjw/internal/RmiLocalRef",
    NetworkRef => "unjw/internal/RmiNetworkRef",
    LocalCall => "unjw/internal/RmiLocalCall",
    CallOutput => "unjw/internal/RmiCallOutput",
    NetworkOutput => "unjw/internal/RmiNetworkOutput",
    NetworkInput => "unjw/internal/RmiNetworkInput",
    CallInput => "unjw/internal/RmiCallInput",
    CallToken => "unjw/internal/RmiCallToken",
    RemoteCall => "java/rmi/server/RemoteCall",
    Skeleton => "java/rmi/server/Skeleton",
    Remote => "java/rmi/Remote",
    Uid => "java/rmi/server/UID",
    ObjId => "java/rmi/server/ObjID",
    Vmid => "java/rmi/dgc/VMID",
    Lease => "java/rmi/dgc/Lease",
    Dgc => "java/rmi/dgc/DGC",
    Naming => "java/rmi/Naming",
    Locate => "java/rmi/registry/LocateRegistry",
    LocalRegistry => "unjw/internal/LocalRegistry",
    RegistryStub => "sun/rmi/registry/RegistryImpl_Stub",
    Registry => "java/rmi/registry/Registry",
    Handler => "java/rmi/registry/RegistryHandler",
    Unreferenced => "java/rmi/server/Unreferenced",
    Operation => "java/rmi/server/Operation",
    SocketFactory => "java/rmi/server/RMISocketFactory",
    TcpSockets => "unjw/internal/RmiTcpSocketFactory",
    FailureHandler => "java/rmi/server/RMIFailureHandler",
    ServerRef => "java/rmi/server/ServerRef",
    ClientSockets => "java/rmi/server/RMIClientSocketFactory",
    ServerSockets => "java/rmi/server/RMIServerSocketFactory",
    AccessException => "java/rmi/AccessException",
    AlreadyBoundException => "java/rmi/AlreadyBoundException",
    ConnectException => "java/rmi/ConnectException",
    ConnectIOException => "java/rmi/ConnectIOException",
    MarshalException => "java/rmi/MarshalException",
    NoSuchObjectException => "java/rmi/NoSuchObjectException",
    NotBoundException => "java/rmi/NotBoundException",
    RMISecurityException => "java/rmi/RMISecurityException",
    RemoteException => "java/rmi/RemoteException",
    ServerError => "java/rmi/ServerError",
    ServerException => "java/rmi/ServerException",
    ServerRuntimeException => "java/rmi/ServerRuntimeException",
    StubNotFoundException => "java/rmi/StubNotFoundException",
    UnexpectedException => "java/rmi/UnexpectedException",
    UnknownHostException => "java/rmi/UnknownHostException",
    UnmarshalException => "java/rmi/UnmarshalException",
    ExportException => "java/rmi/server/ExportException",
    ServerCloneException => "java/rmi/server/ServerCloneException",
    ServerNotActiveException => "java/rmi/server/ServerNotActiveException",
    SkeletonMismatchException => "java/rmi/server/SkeletonMismatchException",
    SkeletonNotFoundException => "java/rmi/server/SkeletonNotFoundException",
    SocketSecurityException => "java/rmi/server/SocketSecurityException",
}
use Class::*;
pub(in crate::wasm::bytecode) const fn builtin(class: Class) -> Builtin {
    Builtin::Language(super::LanguageClass::Management(super::Class::Rmi(class)))
}
impl Class {
    pub(super) fn flags(self) -> u16 {
        (if matches!(self, TcpSockets | LocalLoader | LocalRegistry | LocalRef | NetworkRef | LocalCall | CallInput | CallOutput | NetworkOutput | NetworkInput | CallToken) {
            0
        } else {
            PUBLIC
        }) | match self {
            Remote | Dgc | Registry | Handler | Unreferenced | ClientSockets | ServerSockets
            | RemoteRef | RemoteCall | Skeleton | FailureHandler | ServerRef | LoaderHandler => {
                INTERFACE | ABSTRACT
            }
            RemoteObject | RemoteStub | RemoteServer | SocketFactory | LoaderSpi => ABSTRACT,
            TcpSockets | LocalLoader | CallLog | CallHandler | CallInput | CallOutput | NetworkOutput | NetworkInput | CallToken => FINAL,
            Naming | Locate | LocalRegistry | LocalRef | NetworkRef | LocalCall | Marshalled | Uid | ObjId | Vmid | Lease => FINAL,
            _ => 0,
        }
    }
    pub(super) fn parent(self) -> Builtin {
        match self {
            Remote | Dgc | Registry | Handler | Unreferenced | ClientSockets | ServerSockets
            | Uid | ObjId | Vmid | Lease | Operation | RemoteObject | RemoteRef | RemoteCall
            | Skeleton | Marshalled | FailureHandler | ServerRef | SocketFactory
            | LoaderHandler | LoaderSpi | RmiLoader | Naming | Locate | LocalRegistry | LocalRef | NetworkRef | LocalCall => Builtin::Object,
            RmiSecurityManager => Builtin::SecurityDomain(
                crate::wasm::bytecode::security_domain::Class::SecurityManager,
            ),
            CallInput | NetworkInput => Builtin::ObjectInputStream,
            CallOutput | NetworkOutput => Builtin::ObjectOutputStream,
            CallToken => Builtin::Object,
            LogStream | CallLog => Builtin::PrintStream,
            CallHandler => server::HANDLER,
            LocalLoader => builtin(LoaderSpi),
            TcpSockets => builtin(SocketFactory),
            RegistryStub => builtin(RemoteStub),
            Invocation | RemoteStub | RemoteServer => builtin(RemoteObject),
            Unicast => builtin(RemoteServer),
            RemoteException => Builtin::IOException,
            AlreadyBoundException | NotBoundException | ServerNotActiveException => {
                Builtin::Exception
            }
            RMISecurityException => Builtin::SecurityException,
            ServerCloneException => Builtin::CloneNotSupportedException,
            SocketSecurityException => builtin(ExportException),
            _ => builtin(RemoteException),
        }
    }
    pub(super) fn interfaces(self) -> &'static [Builtin] {
        match self {
            CallToken | Marshalled | Uid | ObjId | Vmid | Lease => &[Builtin::Serializable],
            Invocation => &[crate::wasm::bytecode::proxy::HANDLER],
            RemoteObject => const { &[builtin(Remote), Builtin::Serializable] },
            SocketFactory => const { &[builtin(ClientSockets), builtin(ServerSockets)] },
            LocalCall => const { &[builtin(RemoteCall)] },
            LocalRef | NetworkRef | ServerRef => const { &[builtin(RemoteRef)] },
            RemoteRef => &[Builtin::Document(documents::Class::Externalizable)],
            LocalRegistry | RegistryStub => const { &[builtin(Registry)] },
            Registry | Dgc => const { &[builtin(Remote)] },
            _ => &[],
        }
    }
    pub(super) fn fields(self) -> &'static [ValType] {
        match self {
            CallInput | CallOutput => &[PAYLOAD],
            NetworkInput => &[PAYLOAD, I32],
            CallToken => &[I32],
            LocalRegistry => &[I32, PAYLOAD, PAYLOAD, I32, PAYLOAD],
            NetworkRef => &[PAYLOAD, PAYLOAD, ValType::EXTERNREF, I32],
            LocalRef => &[PAYLOAD, PAYLOAD, I32, PAYLOAD, PAYLOAD, PAYLOAD],
            LocalCall => legacy::FIELDS,
            CallLog => &[PAYLOAD, I32],
            LogStream => &[PAYLOAD, PAYLOAD, PAYLOAD],
            Marshalled => &[I32, PAYLOAD, PAYLOAD, PAYLOAD],
            Uid => &[I32, I64, I32],
            ObjId | Vmid => &[I32, I64, I32, I64],
            Lease => &[PAYLOAD, I64],
            RemoteObject | Operation | RemoteException | ServerCloneException => &[PAYLOAD],
            _ => &[],
        }
    }
    pub(super) fn instance_fields(self) -> &'static [(u32, u16, &'static str, &'static str)] {
        match self {
            CallToken => &[(0, crate::java::classfile::PRIVATE, "slot", "I")],
            RemoteObject => &[(
                0,
                PROTECTED | TRANSIENT,
                "ref",
                "Ljava/rmi/server/RemoteRef;",
            )],
            RemoteException => &[(DETAIL, PUBLIC, "detail", "Ljava/lang/Throwable;")],
            ServerCloneException => &[(DETAIL, PUBLIC, "detail", "Ljava/lang/Exception;")],
            _ => &[],
        }
    }
    fn kind(self) -> i32 {
        match self {
            ObjId => 1,
            Vmid => 2,
            _ => 0,
        }
    }
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    RegistryOp(registry::Op),
    UnicastOp(unicast::Op),
    Local(local_ref::Op),
    Network(network::Op),
    Legacy(legacy::Op),
    AnnotateNetwork,
    ReplaceStub,
    ResolveStub,
    ResolveTokenClass,
    Server(server::Op),
    Log(log::Op),
    Loader(loader::Op),
    Socket(sockets::Op),
    Marshal,
    Unmarshal,
    BytesEqual,
    Abstract,
    HandlerInit,
    SecurityInit,
    Handle,
    RefInit(bool),
    RefStream(bool),
    RefHash,
    RefEquals,
    RefText,
    ToStub,
    SetRef,
    Exception(Class, &'static str),
    Cause,
    Message,
    OperationInit,
    New(Class),
    Fixed(Class),
    Equal(Class),
    Hash(Class),
    Text(Class),
    Read(Class),
    Write(Class),
    Unique,
    LeaseInit,
    Get(u32),
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (RmiSecurityManager, "<init>", EMPTY) => Self::SecurityInit,
        (Unicast, "<init>", EMPTY) => Self::UnicastOp(unicast::Op::Init(1)),
        (Unicast, "<init>", "(I)V") => Self::UnicastOp(unicast::Op::Init(2)),
        (Unicast, "<init>", "(ILjava/rmi/server/RMIClientSocketFactory;Ljava/rmi/server/RMIServerSocketFactory;)V") => Self::UnicastOp(unicast::Op::Init(4)),
        (Unicast, "clone", "()Ljava/lang/Object;") => Self::UnicastOp(unicast::Op::Clone),
        (Unicast, "exportObject", "(Ljava/rmi/Remote;)Ljava/rmi/server/RemoteStub;") => Self::UnicastOp(unicast::Op::Legacy),
        (Unicast, "exportObject", "(Ljava/rmi/Remote;I)Ljava/rmi/Remote;") => Self::UnicastOp(unicast::Op::Export(2)),
        (Unicast, "exportObject", "(Ljava/rmi/Remote;ILjava/rmi/server/RMIClientSocketFactory;Ljava/rmi/server/RMIServerSocketFactory;)Ljava/rmi/Remote;") => Self::UnicastOp(unicast::Op::Export(4)),
        (Unicast, "exportObject", "(Ljava/rmi/Remote;ILjava/io/ObjectInputFilter;)Ljava/rmi/Remote;") => Self::UnicastOp(unicast::Op::Export(3)),
        (Unicast, "exportObject", "(Ljava/rmi/Remote;ILjava/rmi/server/RMIClientSocketFactory;Ljava/rmi/server/RMIServerSocketFactory;Ljava/io/ObjectInputFilter;)Ljava/rmi/Remote;") => Self::UnicastOp(unicast::Op::Export(5)),
        (Unicast, "unexportObject", "(Ljava/rmi/Remote;Z)Z") => Self::UnicastOp(unicast::Op::Unexport),
        (RemoteServer, "getClientHost", STR) => Self::Server(server::Op::Client),
        (RemoteServer, "getLog", "()Ljava/io/PrintStream;") => Self::Server(server::Op::Log(false)),
        (RemoteServer, "setLog", "(Ljava/io/OutputStream;)V") => Self::Server(server::Op::Log(true)),
        (CallLog, "write", "(I)V") => Self::Server(server::Op::Byte),
        (CallLog, "write", "([BII)V") => Self::Server(server::Op::Range),
        (CallLog, "toString", STR) => Self::Server(server::Op::Name),
        (CallHandler, "publish", "(Ljava/util/logging/LogRecord;)V") => Self::Server(server::Op::Publish),
        (CallHandler, "close", EMPTY) => Self::Server(server::Op::Close),
        (LogStream,"log","(Ljava/lang/String;)Ljava/rmi/server/LogStream;") => Self::Log(log::Op::Named),
        (LogStream,"getDefaultStream","()Ljava/io/PrintStream;") => Self::Log(log::Op::Default(false)),
        (LogStream,"setDefaultStream","(Ljava/io/PrintStream;)V") => Self::Log(log::Op::Default(true)),
        (LogStream,"getOutputStream","()Ljava/io/OutputStream;") => Self::Log(log::Op::Output(false)),
        (LogStream,"setOutputStream","(Ljava/io/OutputStream;)V") => Self::Log(log::Op::Output(true)),
        (LogStream,"parseLevel","(Ljava/lang/String;)I") => Self::Log(log::Op::Parse),
        (LogStream,"toString",STR) => Self::Get(log::NAME),
        (LogStream,"write","(I)V") => Self::Log(log::Op::Byte),
        (LogStream,"write","([BII)V") => Self::Log(log::Op::Range),
        (LoaderHandler, "loadClass", NAME | URL_NAME) => Self::Abstract,
        (LoaderHandler, "getSecurityContext", SECURITY) => Self::Abstract,
        (LoaderSpi, "<init>", EMPTY) => Self::Loader(loader::Op::Init),
        (LoaderSpi, "loadClass", LOAD) => Self::Abstract,
        (LoaderSpi, "loadProxyClass", PROXY) => Self::Abstract,
        (LoaderSpi, "getClassLoader", LOADER) => Self::Abstract,
        (LoaderSpi, "getClassAnnotation", ANNOTATION) => Self::Abstract,
        (RmiLoader, "getDefaultProviderInstance", "()Ljava/rmi/server/RMIClassLoaderSpi;") => Self::Loader(loader::Op::Provider),
        (RmiLoader, "getSecurityContext", SECURITY) => Self::Loader(loader::Op::Security),
        (RmiLoader, "loadClass", NAME | URL_NAME | PAIR | LOAD) => Self::Loader(loader::Op::Delegate(match descriptor { NAME => NAME, URL_NAME => URL_NAME, PAIR => PAIR, _ => LOAD })),
        (RmiLoader, "loadProxyClass", PROXY) => Self::Loader(loader::Op::Delegate(PROXY)),
        (RmiLoader, "getClassLoader", LOADER) => Self::Loader(loader::Op::Delegate(LOADER)),
        (RmiLoader, "getClassAnnotation", ANNOTATION) => Self::Loader(loader::Op::Delegate(ANNOTATION)),
        (LocalLoader, "loadClass", LOAD) => Self::Loader(loader::Op::Load(false)),
        (LocalLoader, "loadProxyClass", PROXY) => Self::Loader(loader::Op::Load(true)),
        (LocalLoader, "getClassLoader", LOADER) => Self::Loader(loader::Op::Context),
        (LocalLoader, "getClassAnnotation", ANNOTATION) => Self::Loader(loader::Op::Annotation),
        (Marshalled, "<init>", "(Ljava/lang/Object;)V") => Self::Marshal,
        (Marshalled, "get", "()Ljava/lang/Object;") => Self::Unmarshal,
        (Marshalled, "hashCode", "()I") => Self::Get(0),
        (Marshalled, "equals", "(Ljava/lang/Object;)Z") => Self::BytesEqual,
        (Invocation,"<init>","(Ljava/rmi/server/RemoteRef;)V")=>Self::HandlerInit,
        (Invocation,"invoke","(Ljava/lang/Object;Ljava/lang/reflect/Method;[Ljava/lang/Object;)Ljava/lang/Object;")=>Self::Handle,
        (RemoteObject | RemoteStub | RemoteServer,"<init>",EMPTY | "(Ljava/rmi/server/RemoteRef;)V")=>Self::RefInit(descriptor!=EMPTY),
        (RemoteObject,"writeObject","(Ljava/io/ObjectOutputStream;)V")=>Self::RefStream(true),
        (RemoteObject,"readObject","(Ljava/io/ObjectInputStream;)V")=>Self::RefStream(false),
        (RemoteObject,"getRef","()Ljava/rmi/server/RemoteRef;")=>Self::Get(0),
        (RemoteObject,"toStub","(Ljava/rmi/Remote;)Ljava/rmi/Remote;")=>Self::ToStub,
        (RemoteObject,"hashCode","()I")=>Self::RefHash,
        (RemoteObject,"equals","(Ljava/lang/Object;)Z")=>Self::RefEquals,
        (RemoteObject,"toString",STR)=>Self::RefText,
        (RemoteStub,"setRef","(Ljava/rmi/server/RemoteStub;Ljava/rmi/server/RemoteRef;)V")=>Self::SetRef,
        (NetworkRef,"invoke","(Ljava/rmi/Remote;Ljava/lang/reflect/Method;[Ljava/lang/Object;J)Ljava/lang/Object;")=>Self::Network(network::Op::Invoke),
        (LocalRef,"invoke","(Ljava/rmi/Remote;Ljava/lang/reflect/Method;[Ljava/lang/Object;J)Ljava/lang/Object;")=>Self::Local(local_ref::Op::Invoke),
        (NetworkOutput,"annotateClass"|"annotateProxyClass","(Ljava/lang/Class;)V")=>Self::AnnotateNetwork,
        (CallOutput,"replaceObject","(Ljava/lang/Object;)Ljava/lang/Object;")=>Self::ReplaceStub,
        (CallInput,"resolveObject","(Ljava/lang/Object;)Ljava/lang/Object;")=>Self::ResolveStub,
        (CallInput,"resolveClass","(Ljava/io/ObjectStreamClass;)Ljava/lang/Class;")=>Self::ResolveTokenClass,
        (NetworkRef,"remoteHashCode","()I")=>Self::Network(network::Op::Hash),
        (LocalRef,"remoteHashCode","()I")=>Self::Local(local_ref::Op::Hash),
        (NetworkRef,"remoteEquals","(Ljava/rmi/server/RemoteRef;)Z")=>Self::Network(network::Op::Equal),
        (LocalRef,"remoteEquals","(Ljava/rmi/server/RemoteRef;)Z")=>Self::Local(local_ref::Op::Equal),
        (NetworkRef,"remoteToString",STR)=>Self::Network(network::Op::Text),
        (LocalRef,"remoteToString",STR)=>Self::Local(local_ref::Op::Text),
        (NetworkRef,"getRefClass","(Ljava/io/ObjectOutput;)Ljava/lang/String;")=>Self::Network(network::Op::RefClass),
        (LocalRef,"getRefClass","(Ljava/io/ObjectOutput;)Ljava/lang/String;")=>Self::Local(local_ref::Op::RefClass),
        (NetworkRef,"newCall","(Ljava/rmi/server/RemoteObject;[Ljava/rmi/server/Operation;IJ)Ljava/rmi/server/RemoteCall;")=>Self::Network(network::Op::Unsupported),
        (LocalRef,"newCall","(Ljava/rmi/server/RemoteObject;[Ljava/rmi/server/Operation;IJ)Ljava/rmi/server/RemoteCall;")=>Self::Legacy(legacy::Op::New),
        (LocalRef,"dispatchSkeleton","(Ljava/rmi/server/Skeleton;Ljava/rmi/Remote;Ljava/rmi/server/RemoteCall;IJ)V")=>Self::Legacy(legacy::Op::Dispatch),
        (NetworkRef,"invoke","(Ljava/rmi/server/RemoteCall;)V")=>Self::Network(network::Op::Unsupported),
        (LocalRef,"invoke","(Ljava/rmi/server/RemoteCall;)V")=>Self::Legacy(legacy::Op::Invoke),
        (NetworkRef,"done","(Ljava/rmi/server/RemoteCall;)V")=>Self::Network(network::Op::Unsupported),
        (LocalRef,"done","(Ljava/rmi/server/RemoteCall;)V")=>Self::Legacy(legacy::Op::Release),
        (LocalCall,"getOutputStream","()Ljava/io/ObjectOutput;")=>Self::Legacy(legacy::Op::Output),
        (LocalCall,"getInputStream","()Ljava/io/ObjectInput;")=>Self::Legacy(legacy::Op::Input),
        (LocalCall,"getResultStream","(Z)Ljava/io/ObjectOutput;")=>Self::Legacy(legacy::Op::Result),
        (LocalCall,"releaseOutputStream",EMPTY)=>Self::Legacy(legacy::Op::Flush),
        (LocalCall,"releaseInputStream"|"done",EMPTY)=>Self::Legacy(legacy::Op::Done),
        (LocalCall,"executeCall",EMPTY)=>Self::Legacy(legacy::Op::Execute),
        (NetworkRef,"writeExternal","(Ljava/io/ObjectOutput;)V")=>Self::Network(network::Op::Unsupported),
        (LocalRef,"writeExternal","(Ljava/io/ObjectOutput;)V")=>Self::Local(local_ref::Op::Write),
        (NetworkRef,"readExternal","(Ljava/io/ObjectInput;)V")=>Self::Network(network::Op::Unsupported),
        (LocalRef,"readExternal","(Ljava/io/ObjectInput;)V")=>Self::Local(local_ref::Op::Read),
        (RemoteRef,"invoke","(Ljava/rmi/Remote;Ljava/lang/reflect/Method;[Ljava/lang/Object;J)Ljava/lang/Object;")=>Self::Abstract,
        (RemoteRef,"newCall","(Ljava/rmi/server/RemoteObject;[Ljava/rmi/server/Operation;IJ)Ljava/rmi/server/RemoteCall;")=>Self::Abstract,
        (RemoteRef,"invoke"|"done","(Ljava/rmi/server/RemoteCall;)V")=>Self::Abstract,
        (RemoteRef,"getRefClass","(Ljava/io/ObjectOutput;)Ljava/lang/String;")=>Self::Abstract,
        (RemoteRef,"remoteHashCode","()I")=>Self::Abstract,
        (RemoteRef,"remoteEquals","(Ljava/rmi/server/RemoteRef;)Z")=>Self::Abstract,
        (RemoteRef,"remoteToString",STR)=>Self::Abstract,
        (RemoteCall,"getOutputStream","()Ljava/io/ObjectOutput;")=>Self::Abstract,
        (RemoteCall,"getInputStream","()Ljava/io/ObjectInput;")=>Self::Abstract,
        (RemoteCall,"getResultStream","(Z)Ljava/io/ObjectOutput;")=>Self::Abstract,
        (RemoteCall,"releaseOutputStream"|"releaseInputStream"|"executeCall"|"done",EMPTY)=>Self::Abstract,
        (Skeleton,"dispatch","(Ljava/rmi/Remote;Ljava/rmi/server/RemoteCall;IJ)V")=>Self::Abstract,
        (Skeleton,"getOperations","()[Ljava/rmi/server/Operation;")=>Self::Abstract,
        (Dgc,"dirty","([Ljava/rmi/server/ObjID;JLjava/rmi/dgc/Lease;)Ljava/rmi/dgc/Lease;")=>Self::Abstract,
        (Dgc,"clean","([Ljava/rmi/server/ObjID;JLjava/rmi/dgc/VMID;Z)V")=>Self::Abstract,
        (Unreferenced,"unreferenced",EMPTY)=>Self::Abstract,
        (Locate,"getRegistry","()Ljava/rmi/registry/Registry;")=>Self::RegistryOp(registry::Op::Get(0,false)),
        (Locate,"getRegistry","(I)Ljava/rmi/registry/Registry;")=>Self::RegistryOp(registry::Op::Get(1,false)),
        (Locate,"getRegistry","(Ljava/lang/String;)Ljava/rmi/registry/Registry;")=>Self::RegistryOp(registry::Op::Get(1,true)),
        (Locate,"getRegistry","(Ljava/lang/String;I)Ljava/rmi/registry/Registry;")=>Self::RegistryOp(registry::Op::Get(2,true)),
        (Locate,"getRegistry","(Ljava/lang/String;ILjava/rmi/server/RMIClientSocketFactory;)Ljava/rmi/registry/Registry;")=>Self::RegistryOp(registry::Op::Get(3,true)),
        (Locate,"createRegistry","(I)Ljava/rmi/registry/Registry;")=>Self::RegistryOp(registry::Op::Create(1)),
        (Locate,"createRegistry","(ILjava/rmi/server/RMIClientSocketFactory;Ljava/rmi/server/RMIServerSocketFactory;)Ljava/rmi/registry/Registry;")=>Self::RegistryOp(registry::Op::Create(3)),
        (Naming | LocalRegistry | RegistryStub,"bind"|"rebind","(Ljava/lang/String;Ljava/rmi/Remote;)V")=>Self::RegistryOp(registry::Op::Action(class==Naming,if name=="bind"{registry::Action::Bind}else{registry::Action::Rebind})),
        (Naming | LocalRegistry | RegistryStub,"lookup","(Ljava/lang/String;)Ljava/rmi/Remote;")=>Self::RegistryOp(registry::Op::Action(class==Naming,registry::Action::Lookup)),
        (Naming | LocalRegistry | RegistryStub,"unbind",MESSAGE)=>Self::RegistryOp(registry::Op::Action(class==Naming,registry::Action::Unbind)),
        (Naming,"list","(Ljava/lang/String;)[Ljava/lang/String;")=>Self::RegistryOp(registry::Op::Action(true,registry::Action::List)),
        (LocalRegistry | RegistryStub,"list","()[Ljava/lang/String;")=>Self::RegistryOp(registry::Op::Action(false,registry::Action::List)),
        (Registry,"bind"|"rebind","(Ljava/lang/String;Ljava/rmi/Remote;)V")=>Self::Abstract,
        (Registry,"lookup","(Ljava/lang/String;)Ljava/rmi/Remote;")=>Self::Abstract,
        (Registry,"list","()[Ljava/lang/String;")=>Self::Abstract,
        (Registry,"unbind",MESSAGE)=>Self::Abstract,
        (Handler,"registryStub","(Ljava/lang/String;I)Ljava/rmi/registry/Registry;")=>Self::Abstract,
        (Handler,"registryImpl","(I)Ljava/rmi/registry/Registry;")=>Self::Abstract,
        (FailureHandler, "failure", "(Ljava/lang/Exception;)Z") => Self::Abstract,
        (ServerRef, "getClientHost", STR) => Self::Abstract,
        (ServerRef, "exportObject", "(Ljava/rmi/Remote;Ljava/lang/Object;)Ljava/rmi/server/RemoteStub;") => Self::Abstract,
        (SocketFactory, "<init>", EMPTY) => Self::Socket(sockets::Op::Init),
        (SocketFactory, "getDefaultSocketFactory", "()Ljava/rmi/server/RMISocketFactory;") => Self::Socket(sockets::Op::Default),
        (SocketFactory, "getSocketFactory", "()Ljava/rmi/server/RMISocketFactory;") => Self::Socket(sockets::Op::GetFactory),
        (SocketFactory, "setSocketFactory", "(Ljava/rmi/server/RMISocketFactory;)V") => Self::Socket(sockets::Op::SetFactory),
        (SocketFactory, "getFailureHandler", "()Ljava/rmi/server/RMIFailureHandler;") => Self::Socket(sockets::Op::GetHandler),
        (SocketFactory, "setFailureHandler", "(Ljava/rmi/server/RMIFailureHandler;)V") => Self::Socket(sockets::Op::SetHandler),
        (TcpSockets, "createSocket", "(Ljava/lang/String;I)Ljava/net/Socket;") => Self::Socket(sockets::Op::Connect),
        (TcpSockets, "createServerSocket", "(I)Ljava/net/ServerSocket;") => Self::Socket(sockets::Op::Listen),
        (ClientSockets | SocketFactory,"createSocket","(Ljava/lang/String;I)Ljava/net/Socket;")=>Self::Abstract,
        (ServerSockets | SocketFactory,"createServerSocket","(I)Ljava/net/ServerSocket;")=>Self::Abstract,
        (Operation,"<init>",MESSAGE)=>Self::OperationInit,
        (Operation,"getOperation"|"toString",STR)=>Self::Get(0),
        (RemoteException|AlreadyBoundException|NotBoundException|ServerNotActiveException,"<init>",EMPTY)=>Self::Exception(class,EMPTY),
        (AlreadyBoundException|NotBoundException|ServerNotActiveException|RemoteException|RMISecurityException
            |NoSuchObjectException|SkeletonMismatchException,"<init>",MESSAGE)=>Self::Exception(class,MESSAGE),
        (RMISecurityException,"<init>","(Ljava/lang/String;Ljava/lang/String;)V")=>Self::Exception(class,MESSAGE),
        (AccessException|ConnectException|ConnectIOException|MarshalException|ServerException|StubNotFoundException
            |UnexpectedException|UnknownHostException|UnmarshalException|ExportException|ServerCloneException
            |SkeletonNotFoundException|SocketSecurityException,"<init>",MESSAGE|NESTED)=>
            Self::Exception(class,if descriptor==MESSAGE{MESSAGE}else{NESTED}),
        (ServerRuntimeException,"<init>",NESTED)=>Self::Exception(class,NESTED),
        (RemoteException,"<init>",CAUSE)=>Self::Exception(class,CAUSE),
        (ServerError,"<init>",ERROR)=>Self::Exception(class,ERROR),
        (RemoteException|ServerCloneException,"getCause","()Ljava/lang/Throwable;")=>Self::Cause,
        (RemoteException|ServerCloneException,"getMessage",STR)=>Self::Message,
        (Uid | ObjId | Vmid, "<init>", "()V") => Self::New(class),
        (Uid, "<init>", "(S)V") => Self::Fixed(class),
        (ObjId, "<init>", "(I)V") => Self::Fixed(class),
        (Uid | ObjId | Vmid, "hashCode", "()I") => Self::Hash(class),
        (Uid | ObjId | Vmid, "equals", "(Ljava/lang/Object;)Z") => Self::Equal(class),
        (Uid | ObjId | Vmid, "toString", "()Ljava/lang/String;") => Self::Text(class),
        (Uid, "read", "(Ljava/io/DataInput;)Ljava/rmi/server/UID;") => Self::Read(class),
        (ObjId, "read", "(Ljava/io/ObjectInput;)Ljava/rmi/server/ObjID;") => Self::Read(class),
        (Uid, "write", "(Ljava/io/DataOutput;)V") => Self::Write(class),
        (ObjId, "write", "(Ljava/io/ObjectOutput;)V") => Self::Write(class),
        (Vmid, "isUnique", "()Z") => Self::Unique,
        (Lease, "<init>", "(Ljava/rmi/dgc/VMID;J)V") => Self::LeaseInit,
        (Lease, "getVMID", "()Ljava/rmi/dgc/VMID;") => Self::Get(0),
        (Lease, "getValue", "()J") => Self::Get(1),
    }
    pub(super) fn since(self) -> u16 {
        match self {
            Self::UnicastOp(unicast::Op::Export(3 | 5)) => 9,
            _ => 8,
        }
    }
    pub(super) fn flags(self) -> u16 {
        match self {
            Self::RegistryOp(op) => op.flags(),
            Self::UnicastOp(op) => op.flags(),
            Self::Server(op) => op.flags(),
            Self::Log(op) => op.flags(),
            Self::Loader(op) => op.flags(),
            Self::Socket(op) => op.flags(),
            Self::RefInit(_) | Self::AnnotateNetwork | Self::ReplaceStub | Self::ResolveStub | Self::ResolveTokenClass => PROTECTED,
            Self::RefStream(_) => crate::java::classfile::PRIVATE,
            Self::SetRef => PROTECTED | STATIC,
            Self::Legacy(legacy::Op::Dispatch) => crate::java::classfile::PRIVATE | STATIC,
            Self::Abstract => PUBLIC | ABSTRACT,
            Self::Read(_) | Self::Unique | Self::ToStub => PUBLIC | STATIC,
            _ => PUBLIC,
        }
    }
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let store = |i| W::StructSet {
            struct_type_index: class,
            field_index: i,
        };
        let mut locals = vec![];
        match self {
            Self::RegistryOp(op) => return op.emit(class, l, c),
            Self::RefStream(write) => return ref_stream::emit(class,write,l,c),
            Self::Network(op) => return op.emit(class,l,c),
            Self::Local(op) => return op.emit(class,l,c),
            Self::Legacy(op) => return op.emit(class,l,c),
            // MarshalInputStream consumes one codebase object per descriptor.
            // Classes come from the deployment, so use a null location.
            Self::AnnotateNetwork => c.extend([
                W::LocalGet(0), W::RefNull(super::NULL_REF),
                W::Call(virtual_call(Builtin::ObjectOutputStream,"writeObject","(Ljava/lang/Object;)V",l)?),
            ]),
            Self::ReplaceStub => return streams::replace(class,l,c),
            Self::ResolveTokenClass => return streams::resolve_class(l,c),
            Self::ResolveStub => return streams::resolve(class,l,c),
            Self::UnicastOp(op) => return op.emit(class, l, c),
            Self::Server(op) => return op.emit(class, l, c),
            Self::Log(op) => return op.emit(class, l, c),
            Self::Loader(op) => return op.emit(class, l, c),
            Self::Socket(op) => return op.emit(class, l, c),
            Self::Marshal => return marshalled::write(class, l, c),
            Self::Unmarshal => return marshalled::read(class, l, c),
            Self::BytesEqual => marshalled::equals(class, l, c)?,
            Self::Handle => return invocation::emit(class, l, c),
            Self::SecurityInit => {
                let parent = l.classes.load_builtin(RmiSecurityManager.parent());
                let init = l
                    .construct(
                        class,
                        &MethodRef {
                            class: RmiSecurityManager.parent().name().into(),
                            name: "<init>".into(),
                            descriptor: EMPTY.into(),
                        },
                        parent,
                        class,
                    )?
                    .context("SecurityManager initializer")?;
                c.extend([W::LocalGet(0), W::Call(init)]);
            }
            Self::HandlerInit => {
                nonnull(1, l, c);
                c.extend([W::LocalGet(0), cast(class), W::LocalGet(1), store(0)]);
            }
            Self::RefInit(has_ref) => {
                c.extend([
                    W::LocalGet(0),
                    cast(class),
                    if has_ref {
                        W::LocalGet(1)
                    } else {
                        W::RefNull(super::NULL_REF)
                    },
                    store(0),
                ]);
            }
            Self::SetRef => c.extend(exceptions::throw_new(
                l.exception(Builtin::UnsupportedOperationException),
            )),
            Self::RefHash | Self::RefEquals | Self::RefText | Self::ToStub => {
                return references::emit(self, class, l, c);
            }
            Self::Abstract => c.push(W::Unreachable),
            Self::OperationInit => {
                c.extend([W::LocalGet(0), cast(class), W::LocalGet(1), store(0)])
            }
            Self::Exception(k, desc) => exception(class, k, desc, l, c)?,
            Self::Cause => field(class, DETAIL, 0, c),
            Self::Message => {
                // The public detail field is mutable. Recompute the nested text
                // on each call, including Java's "null" for an absent message.
                field(class, DETAIL, 0, c);
                c.extend([W::LocalTee(1), W::RefIsNull, W::If(BlockType::Empty)]);
                field(class, exceptions::DETAIL_FIELD, 0, c);
                c.extend([W::Return, W::End]);
                field(class, exceptions::DETAIL_FIELD, 0, c);
                c.extend([
                    W::LocalTee(2),
                    W::RefIsNull,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::Call(word("null", l)),
                    W::Else,
                    W::LocalGet(2),
                    W::End,
                    W::Call(word("; nested exception is: \n\t", l)),
                    W::LocalGet(1),
                    W::Call(virtual_call(Builtin::Throwable, "toString", STR, l)?),
                    W::Call(l.concatenate_strings(3)),
                ]);
                locals.extend([PAYLOAD; 2]);
            }
            Self::New(k) => {
                c.extend([
                    W::I32Const(k.kind()),
                    W::Call(l.import(Import::RmiIdentity)),
                ]);
                if k == Uid {
                    c.push(W::Drop);
                }
                locals.extend_from_slice(k.fields());
                for i in (1..=locals.len() as u32).rev() {
                    c.push(W::LocalSet(i));
                }
                for i in 0..locals.len() as u32 {
                    c.extend([W::LocalGet(0), cast(class), W::LocalGet(i + 1), store(i)]);
                }
            }
            Self::Fixed(k) => {
                c.extend([W::LocalGet(0), cast(class), W::LocalGet(1)]);
                if k == Uid {
                    c.extend([W::I32Extend16S, store(2)])
                } else {
                    c.extend([W::I64ExtendI32S, store(3)])
                }
            }
            Self::Hash(k) => {
                if k == ObjId {
                    field(class, 3, 0, c);
                    c.push(W::I32WrapI64);
                } else {
                    field(class, 1, 0, c);
                    c.push(W::I32WrapI64);
                    field(class, 2, 0, c);
                    c.push(W::I32Add);
                }
            }
            Self::Equal(k) => {
                c.extend([
                    W::LocalGet(1),
                    W::RefTestNonNull(wasm_encoder::HeapType::Concrete(class)),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::I32Const(0),
                    W::Return,
                    W::End,
                ]);
                for (i, ty) in k.fields().iter().enumerate() {
                    field(class, i as u32, 0, c);
                    field(class, i as u32, 1, c);
                    c.push(if *ty == I64 { W::I64Eq } else { W::I32Eq });
                    if i > 0 {
                        c.push(W::I32And);
                    }
                }
            }
            Self::Text(k) => {
                for i in 0..k.fields().len() as u32 {
                    field(class, i, 0, c);
                }
                if k == Uid {
                    c.push(W::I64Const(0));
                }
                let chars = l.classes.load("[C")?;
                c.extend([
                    W::I32Const(k.kind()),
                    W::I32Const(0),
                    W::ArrayNewDefault(chars),
                    W::Call(l.import(Import::RmiIdentityText)),
                    cast(chars),
                    W::StructNew(l.runtime_string()),
                ]);
            }
            Self::Read(k) | Self::Write(k) => {
                let read = matches!(self, Self::Read(_));
                let stream = u32::from(!read);
                nonnull(stream, l, c);
                let owner = Builtin::Document(if read {
                    documents::Class::DataInput
                } else {
                    documents::Class::DataOutput
                });
                // ObjectOutput writes the object number first, followed by the UID.
                let fields = if k == Uid {
                    &[0, 1, 2][..]
                } else {
                    &[3, 0, 1, 2][..]
                };
                for &i in fields {
                    c.push(W::LocalGet(stream));
                    if !read {
                        field(class, i, 0, c);
                    }
                    let (name, desc) = match (read, i) {
                        (true, 0) => ("readInt", "()I"),
                        (true, 2) => ("readShort", "()S"),
                        (true, _) => ("readLong", "()J"),
                        (false, 0) => ("writeInt", "(I)V"),
                        (false, 2) => ("writeShort", "(I)V"),
                        (false, _) => ("writeLong", "(J)V"),
                    };
                    c.push(W::Call(virtual_call(owner, name, desc, l)?));
                    if read && i == 3 {
                        locals.push(I64);
                        c.push(W::LocalSet(1));
                    }
                }
                if read {
                    if k == ObjId {
                        c.push(W::LocalGet(1));
                    }
                    c.push(W::StructNew(class));
                }
            }
            Self::Unique => c.push(W::I32Const(1)),
            Self::LeaseInit => {
                for i in 0..2 {
                    c.extend([W::LocalGet(0), cast(class), W::LocalGet(i + 1), store(i)]);
                }
            }
            Self::Get(i) => field(class, i, 0, c),
        }
        Ok(locals)
    }
}

// Both legacy wrappers lock Throwable's cause to null and expose the
// independently writable detail field as their actual cause.
fn exception<R: Read + Seek>(
    class: u32,
    k: Class,
    desc: &str,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let parent = l
        .classes
        .parent(class)
        .context("RMI exception superclass")?;
    let wrapper = matches!(k, RemoteException | ServerCloneException);
    let parent_desc = match desc {
        EMPTY | MESSAGE => desc,
        _ if wrapper => MESSAGE,
        _ if k == SocketSecurityException => NESTED,
        _ => CAUSE,
    };
    let target = MethodRef {
        class: l.classes.name(parent).to_owned(),
        name: "<init>".into(),
        descriptor: parent_desc.into(),
    };
    let ctor = l
        .construct(class, &target, parent, class)?
        .context("RMI parent constructor")?;
    c.push(W::LocalGet(0));
    if parent_desc != EMPTY {
        c.push(W::LocalGet(1));
    }
    if matches!(parent_desc, CAUSE | NESTED) {
        c.push(W::LocalGet(2));
    }
    c.push(W::Call(ctor));
    if wrapper {
        c.extend([
            W::LocalGet(0),
            W::RefNull(super::NULL_REF),
            W::Call(virtual_call(
                Builtin::Throwable,
                "initCause",
                "(Ljava/lang/Throwable;)Ljava/lang/Throwable;",
                l,
            )?),
            W::Drop,
        ]);
        if matches!(desc, CAUSE | NESTED) {
            c.extend([
                W::LocalGet(0),
                cast(class),
                W::LocalGet(2),
                W::StructSet {
                    struct_type_index: class,
                    field_index: DETAIL,
                },
            ]);
        }
    }
    Ok(())
}
