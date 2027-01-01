use std::io::{Read, Seek};

mod address;
mod custom;
mod endpoint;
mod generic;

use generic::{GET as GET_OPTION, SET as SET_OPTION, SET_SERVER, SUPPORTED as SUPPORTED_OPTIONS};

use anyhow::Result;
use wasm_encoder::{AbstractHeapType, BlockType, HeapType, Instruction as W, RefType, ValType};

use super::super::documents::{read_stream, virtual_call};
use super::matcher::{GET_SELECTOR, SELECTOR};
use super::session::handshake::{Connection, Locals as HandshakeLocals};
use super::{
    Builtin, Class, Class::*, EXTERN, Linker, PAYLOAD, PROTOCOLS, STRING, array_length, cast,
    engine, fail_if, field, instance, literal, native, nonnull, set_field, throw,
};
use crate::{
    java::classfile::{ABSTRACT, FINAL, MethodRef, PUBLIC, STATIC},
    wasm::{
        archive_runtime::{Import, crypto as jca, socket as op},
        bytecode::exceptions,
    },
};

const ARRAY: HeapType = HeapType::Abstract {
    shared: false,
    ty: AbstractHeapType::Array,
};
const NULL: W<'static> = W::RefNull(RefType::EQREF.heap_type);
const NULL_CHARS: W<'static> = W::RefNull(ARRAY);
const NULL_HANDLE: W<'static> = W::RefNull(RefType::EXTERNREF.heap_type);
const SOCKET: &str = "()Ljava/net/Socket;";
const CLIENT_HOST: &str = "(Ljava/lang/String;I)Ljava/net/Socket;";
const CLIENT_INET: &str = "(Ljava/net/InetAddress;I)Ljava/net/Socket;";
const CLIENT_HOST_BIND: &str = "(Ljava/lang/String;ILjava/net/InetAddress;I)Ljava/net/Socket;";
const CLIENT_INET_BIND: &str = "(Ljava/net/InetAddress;ILjava/net/InetAddress;I)Ljava/net/Socket;";
const LISTENER: &str = "()Ljava/net/ServerSocket;";
const LISTENER_ADDRESS: &str = "(IILjava/net/InetAddress;)Ljava/net/ServerSocket;";
const PARAMETERS: &str = "()Ljavax/net/ssl/SSLParameters;";
const CLIENT_LAYER: &str = "(Ljava/net/Socket;Ljava/lang/String;IZ)Ljava/net/Socket;";
const SERVER_LAYER: &str = "(Ljava/net/Socket;Ljava/io/InputStream;Z)Ljava/net/Socket;";

#[derive(Clone, Copy)]
pub(super) enum Op {
    Abstract,
    UnsupportedLayer,
    AdapterParameters(bool),
    InitAddress,
    Channel,
    Address(address::Source),
    AddressField(u32),
    AddressName,
    AddressUnresolved,
    AddressEquals,
    AddressHash,
    AddressText,
    UnresolvedAddress,
    Init(bool, u8),
    CustomInit(bool),
    SetFactory(bool),
    ImplAccept,
    InitProxy,
    InitLegacy(bool),
    InitInet { bind: bool, resolve: bool },
    Create(bool, u8),
    CreateInet { bind: bool, resolve: bool },
    PlainFactory(bool),
    FactoryInit,
    UnsupportedCreate(bool),
    PlainCreate(bool, &'static str, u32),
    Layer(bool),
    DefaultFactory(bool),
    ContextFactory(bool),
    FactoryCiphers(bool),
    Bind,
    Connect(bool, bool),
    Accept,
    Endpoint { peer: bool, wrapped: bool },
    Control(i32, bool, bool),
    Linger,
    GenericOption(bool),
    Describe,
    SupportedOptions,
    PerformancePreferences,
    Stream(bool),
    Read(bool),
    Write(bool),
    Available,
    Flush,
    Protocols(bool, bool),
    Ciphers(bool),
    Configure(u8),
    ClientAuth(i32, bool),
    Session,
    HandshakeSession,
    ApplicationProtocol(bool),
    Selector(bool),
}

impl Op {
    runtime_methods! {
        class, name, descriptor => Self;
        (SocketOptions, "setOption", "(ILjava/lang/Object;)V") => Self::Abstract,
        (SocketOptions, "getOption", "(I)Ljava/lang/Object;") => Self::Abstract,
        (SocketAddress, "<init>", "()V") => Self::InitAddress,
        (Socket, "getChannel", "()Ljava/nio/channels/SocketChannel;") => Self::Channel,
        (ServerSocket, "getChannel", "()Ljava/nio/channels/ServerSocketChannel;") => Self::Channel,
        (InetSocketAddress, "<init>", "(Ljava/lang/String;I)V") => Self::Address(address::Source::Host),
        (InetSocketAddress, "<init>", "(Ljava/net/InetAddress;I)V") => Self::Address(address::Source::Inet),
        (InetSocketAddress, "<init>", "(I)V") => Self::Address(address::Source::Wildcard),
        (InetSocketAddress, "getHostName" | "getHostString", STRING) => Self::AddressName,
        (InetSocketAddress, "getPort", "()I") => Self::AddressField(1),
        (InetSocketAddress, "getAddress", "()Ljava/net/InetAddress;") => Self::AddressField(address::INET_ADDRESS),
        (InetSocketAddress, "equals", "(Ljava/lang/Object;)Z") => Self::AddressEquals,
        (InetSocketAddress, "hashCode", "()I") => Self::AddressHash,
        (InetSocketAddress, "toString", STRING) => Self::AddressText,
        (InetSocketAddress, "isUnresolved", "()Z") => Self::AddressUnresolved,
        (InetSocketAddress, "createUnresolved", "(Ljava/lang/String;I)Ljava/net/InetSocketAddress;") => Self::UnresolvedAddress,
        (Socket, "<init>", "(Ljava/lang/String;IZ)V") => Self::InitLegacy(true),
        (Socket, "<init>", "(Ljava/net/InetAddress;IZ)V") => Self::InitLegacy(false),
        (Socket | ServerSocket, "<init>", "(Ljava/net/SocketImpl;)V") => Self::CustomInit(class == ServerSocket),
        (ServerSocket, "implAccept", "(Ljava/net/Socket;)V") => Self::ImplAccept,
        (Socket, "setSocketImplFactory", "(Ljava/net/SocketImplFactory;)V") => Self::SetFactory(false),
        (ServerSocket, "setSocketFactory", "(Ljava/net/SocketImplFactory;)V") => Self::SetFactory(true),
        (Socket, "<init>", "(Ljava/net/Proxy;)V") => Self::InitProxy,
        (Socket, "<init>", "()V") => Self::Init(false, 0),
        (Socket, "<init>", "(Ljava/lang/String;I)V") => Self::Init(false, 2),
        (Socket, "<init>", "(Ljava/net/InetAddress;I)V") => Self::InitInet { bind:false, resolve:false },
        (Socket, "<init>", "(Ljava/net/InetAddress;ILjava/net/InetAddress;I)V") => Self::InitInet { bind:true, resolve:false },
        (Socket, "<init>", "(Ljava/lang/String;ILjava/net/InetAddress;I)V") => Self::InitInet { bind:true, resolve:true },
        (ServerSocket, "<init>", "()V") => Self::Init(true, 0),
        (ServerSocket, "<init>", "(I)V") => Self::Init(true, 1),
        (ServerSocket, "<init>", "(II)V") => Self::Init(true, 2),
        (ServerSocket, "<init>", "(IILjava/net/InetAddress;)V") => Self::Init(true, 3),
        (Socket, "connect", "(Ljava/net/SocketAddress;)V") => Self::Connect(false, false),
        (Socket, "connect", "(Ljava/net/SocketAddress;I)V") => Self::Connect(false, true),
        (Socket, "bind", "(Ljava/net/SocketAddress;)V") => Self::Bind,
        (ServerSocket, "bind", "(Ljava/net/SocketAddress;)V") => Self::Connect(true, false),
        (ServerSocket, "bind", "(Ljava/net/SocketAddress;I)V") => Self::Connect(true, true),
        (Socket | ServerSocket, "close", "()V") => Self::Control(op::CLOSE, false, false),
        (Socket | ServerSocket, "isClosed", "()Z") => Self::Control(op::IS_CLOSED, false, true),
        (Socket | ServerSocket, "isBound", "()Z") => Self::Control(op::IS_BOUND, false, true),
        (Socket, "isConnected", "()Z") => Self::Control(op::IS_CONNECTED, false, true),
        (Socket, "shutdownInput", "()V") => Self::Control(op::SHUTDOWN_INPUT, false, false),
        (Socket, "shutdownOutput", "()V") => Self::Control(op::SHUTDOWN_OUTPUT, false, false),
        (Socket, "isInputShutdown", "()Z") => Self::Control(op::IS_INPUT_SHUTDOWN, false, true),
        (Socket, "isOutputShutdown", "()Z") => Self::Control(op::IS_OUTPUT_SHUTDOWN, false, true),
        (Socket, "getPort", "()I") => Self::Control(op::PEER_PORT, false, true),
        (Socket, "getInetAddress", "()Ljava/net/InetAddress;") => Self::Endpoint { peer: true, wrapped: false },
        (Socket, "getRemoteSocketAddress", "()Ljava/net/SocketAddress;") => Self::Endpoint { peer: true, wrapped: true },
        (Socket, "getLocalAddress", "()Ljava/net/InetAddress;") => Self::Endpoint { peer: false, wrapped: false },
        (ServerSocket, "getInetAddress", "()Ljava/net/InetAddress;") => Self::Endpoint { peer: false, wrapped: false },
        (Socket | ServerSocket, "getLocalSocketAddress", "()Ljava/net/SocketAddress;") => Self::Endpoint { peer: false, wrapped: true },
        (Socket | ServerSocket, "getLocalPort", "()I") => Self::Control(op::LOCAL_PORT, false, true),
        (Socket | ServerSocket, "getSoTimeout", "()I") => Self::Control(op::GET_TIMEOUT, false, true),
        (Socket | ServerSocket, "setSoTimeout", "(I)V") => Self::Control(op::SET_TIMEOUT, true, false),
        (Socket | ServerSocket, "getReceiveBufferSize", "()I") => Self::Control(op::option_control(op::RECEIVE_BUFFER, false), false, true),
        (Socket | ServerSocket, "setReceiveBufferSize", "(I)V") => Self::Control(op::option_control(op::RECEIVE_BUFFER, true), true, false),
        (Socket, "getSendBufferSize", "()I") => Self::Control(op::option_control(op::SEND_BUFFER, false), false, true),
        (Socket, "setSendBufferSize", "(I)V") => Self::Control(op::option_control(op::SEND_BUFFER, true), true, false),
        (Socket, "getKeepAlive", "()Z") => Self::Control(op::option_control(op::KEEP_ALIVE, false), false, true),
        (Socket, "setKeepAlive", "(Z)V") => Self::Control(op::option_control(op::KEEP_ALIVE, true), true, false),
        (Socket | ServerSocket, "getReuseAddress", "()Z") => Self::Control(op::option_control(op::REUSE_ADDRESS, false), false, true),
        (Socket | ServerSocket, "setReuseAddress", "(Z)V") => Self::Control(op::option_control(op::REUSE_ADDRESS, true), true, false),
        (Socket, "getTcpNoDelay", "()Z") => Self::Control(op::option_control(op::NO_DELAY, false), false, true),
        (Socket, "setTcpNoDelay", "(Z)V") => Self::Control(op::option_control(op::NO_DELAY, true), true, false),
        (Socket, "sendUrgentData", "(I)V") => Self::Control(op::SEND_URGENT, true, false),
        (Socket, "getOOBInline", "()Z") => Self::Control(op::option_control(op::OOB_INLINE, false), false, true),
        (Socket, "setOOBInline", "(Z)V") => Self::Control(op::option_control(op::OOB_INLINE, true), true, false),
        (Socket, "getSoLinger", "()I") => Self::Control(op::option_control(op::LINGER, false), false, true),
        (Socket, "setSoLinger", "(ZI)V") => Self::Linger,
        (Socket | ServerSocket, "toString", STRING) => Self::Describe,
        (Socket, "getTrafficClass", "()I") => Self::Control(op::option_control(op::TRAFFIC_CLASS, false), false, true),
        (Socket, "setTrafficClass", "(I)V") => Self::Control(op::option_control(op::TRAFFIC_CLASS, true), true, false),
        (ServerSocket, "setOption", SET_SERVER) => Self::GenericOption(true),
        (Socket, "setOption", SET_OPTION) => Self::GenericOption(true),
        (Socket | ServerSocket, "getOption", GET_OPTION) => Self::GenericOption(false),
        (Socket | ServerSocket, "supportedOptions", SUPPORTED_OPTIONS) => Self::SupportedOptions,
        (Socket | ServerSocket, "setPerformancePreferences", "(III)V") => Self::PerformancePreferences,
        (Socket, "getInputStream", "()Ljava/io/InputStream;") => Self::Stream(false),
        (Socket, "getOutputStream", "()Ljava/io/OutputStream;") => Self::Stream(true),
        (SocketInput, "available", "()I") => Self::Available,
        (SocketInput, "read", "()I") => Self::Read(false),
        (SocketInput, "read", "([BII)I") => Self::Read(true),
        (SocketOutput, "write", "(I)V") => Self::Write(false),
        (SocketOutput, "write", "([BII)V") => Self::Write(true),
        (SocketOutput, "flush", "()V") => Self::Flush,
        (SocketInput | SocketOutput, "close", "()V") => Self::Control(op::CLOSE, false, false),
        (ServerSocket | SslServerSocket | SslServerSocketImpl, "accept", SOCKET) => Self::Accept,
        (SslContext, "getSocketFactory", "()Ljavax/net/ssl/SSLSocketFactory;") => Self::ContextFactory(false),
        (SslContext, "getServerSocketFactory", "()Ljavax/net/ssl/SSLServerSocketFactory;") => Self::ContextFactory(true),
        (SslSocketFactory, "getDefault", "()Ljavax/net/SocketFactory;") => Self::DefaultFactory(false),
        (SslServerSocketFactory, "getDefault", "()Ljavax/net/ServerSocketFactory;") => Self::DefaultFactory(true),
        (SocketFactory | ServerSocketFactory, "<init>", "()V") => Self::FactoryInit,
        (SocketFactory, "getDefault", "()Ljavax/net/SocketFactory;") => Self::PlainFactory(false),
        (ServerSocketFactory, "getDefault", "()Ljavax/net/ServerSocketFactory;") => Self::PlainFactory(true),
        (SocketFactory, "createSocket", SOCKET) => Self::UnsupportedCreate(false),
        (ServerSocketFactory, "createServerSocket", LISTENER) => Self::UnsupportedCreate(true),
        (SocketFactory, "createSocket", CLIENT_HOST | CLIENT_INET | CLIENT_HOST_BIND | CLIENT_INET_BIND) => Self::Abstract,
        (PlainSocketFactory, "createSocket", SOCKET) => Self::PlainCreate(false, "()V", 0),
        (PlainSocketFactory, "createSocket", CLIENT_HOST) => Self::PlainCreate(false, "(Ljava/lang/String;I)V", 2),
        (PlainSocketFactory, "createSocket", CLIENT_INET) => Self::PlainCreate(false, "(Ljava/net/InetAddress;I)V", 2),
        (PlainSocketFactory, "createSocket", CLIENT_HOST_BIND) => Self::PlainCreate(false, "(Ljava/lang/String;ILjava/net/InetAddress;I)V", 4),
        (PlainSocketFactory, "createSocket", CLIENT_INET_BIND) => Self::PlainCreate(false, "(Ljava/net/InetAddress;ILjava/net/InetAddress;I)V", 4),
        (PlainServerSocketFactory, "createServerSocket", LISTENER) => Self::PlainCreate(true, "()V", 0),
        (PlainServerSocketFactory, "createServerSocket", "(I)Ljava/net/ServerSocket;") => Self::PlainCreate(true, "(I)V", 1),
        (PlainServerSocketFactory, "createServerSocket", "(II)Ljava/net/ServerSocket;") => Self::PlainCreate(true, "(II)V", 2),
        (PlainServerSocketFactory, "createServerSocket", LISTENER_ADDRESS) => Self::PlainCreate(true, "(IILjava/net/InetAddress;)V", 3),
        (SslSocketFactoryImpl, "createSocket", CLIENT_INET) => Self::CreateInet { bind:false, resolve:false },
        (SslSocketFactoryImpl, "createSocket", CLIENT_INET_BIND) => Self::CreateInet { bind:true, resolve:false },
        (SslSocketFactoryImpl, "createSocket", CLIENT_HOST_BIND) => Self::CreateInet { bind:true, resolve:true },
        (SslSocketFactoryImpl, "createSocket", SOCKET) => Self::Create(false, 0),
        (SslSocketFactoryImpl, "createSocket", CLIENT_HOST) => Self::Create(false, 2),
        (SslSocketFactory, "createSocket", CLIENT_LAYER) => Self::Abstract,
        (SslSocketFactory, "createSocket", SERVER_LAYER) => Self::UnsupportedLayer,
        (SslSocketFactoryImpl, "createSocket", CLIENT_LAYER) => Self::Layer(false),
        (SslSocketFactoryImpl, "createSocket", SERVER_LAYER) => Self::Layer(true),
        (ServerSocketFactory, "createServerSocket", "(I)Ljava/net/ServerSocket;" | "(II)Ljava/net/ServerSocket;" | LISTENER_ADDRESS) => Self::Abstract,
        (SslServerSocketFactoryImpl, "createServerSocket", LISTENER) => Self::Create(true, 0),
        (SslServerSocketFactoryImpl, "createServerSocket", "(I)Ljava/net/ServerSocket;") => Self::Create(true, 1),
        (SslServerSocketFactoryImpl, "createServerSocket", "(II)Ljava/net/ServerSocket;") => Self::Create(true, 2),
        (SslServerSocketFactoryImpl, "createServerSocket", LISTENER_ADDRESS) => Self::Create(true, 3),
        (SslSocketFactory | SslServerSocketFactory, "getDefaultCipherSuites" | "getSupportedCipherSuites", PROTOCOLS) => Self::Abstract,
        (SslSocketFactoryImpl | SslServerSocketFactoryImpl, "getDefaultCipherSuites", PROTOCOLS) => Self::FactoryCiphers(false),
        (SslSocketFactoryImpl | SslServerSocketFactoryImpl, "getSupportedCipherSuites", PROTOCOLS) => Self::FactoryCiphers(true),
        (SslSocket | SslSocketImpl, "startHandshake", "()V") => Self::Control(op::HANDSHAKE_START, false, false),
        (SslSocket | SslSocketImpl | SslServerSocket | SslServerSocketImpl, "getUseClientMode", "()Z") => Self::Control(op::GET_CLIENT_MODE, false, true),
        (SslSocket | SslSocketImpl | SslServerSocket | SslServerSocketImpl, "setUseClientMode", "(Z)V") => Self::Control(op::SET_CLIENT_MODE, true, false),
        (SslSocket | SslSocketImpl | SslServerSocket | SslServerSocketImpl, "getEnabledProtocols", PROTOCOLS) => Self::Protocols(false, false),
        (SslSocket | SslSocketImpl | SslServerSocket | SslServerSocketImpl, "getSupportedProtocols", PROTOCOLS) => Self::Protocols(true, false),
        (SslSocket | SslServerSocket, "getSSLParameters", PARAMETERS) => Self::AdapterParameters(false),
        (SslSocketImpl | SslServerSocketImpl, "getSSLParameters", PARAMETERS) => Self::Protocols(false, true),
        (SslSocket | SslSocketImpl | SslServerSocket | SslServerSocketImpl, "setEnabledProtocols", "([Ljava/lang/String;)V") => Self::Configure(0),
        (SslSocket | SslSocketImpl | SslServerSocket | SslServerSocketImpl, "getEnabledCipherSuites", PROTOCOLS) => Self::Ciphers(false),
        (SslSocket | SslSocketImpl | SslServerSocket | SslServerSocketImpl, "getSupportedCipherSuites", PROTOCOLS) => Self::Ciphers(true),
        (SslSocket | SslSocketImpl | SslServerSocket | SslServerSocketImpl, "setEnabledCipherSuites", "([Ljava/lang/String;)V") => Self::Configure(1),
        (SslSocket | SslServerSocket, "setSSLParameters", "(Ljavax/net/ssl/SSLParameters;)V") => Self::AdapterParameters(true),
        (SslSocketImpl | SslServerSocketImpl, "setSSLParameters", "(Ljavax/net/ssl/SSLParameters;)V") => Self::Configure(2),
        (SslSocket | SslSocketImpl | SslServerSocket | SslServerSocketImpl, "getNeedClientAuth", "()Z") => Self::ClientAuth(jca::CLIENT_AUTH_NEED, false),
        (SslSocket | SslSocketImpl | SslServerSocket | SslServerSocketImpl, "getWantClientAuth", "()Z") => Self::ClientAuth(jca::CLIENT_AUTH_WANT, false),
        (SslSocket | SslSocketImpl | SslServerSocket | SslServerSocketImpl, "setNeedClientAuth", "(Z)V") => Self::ClientAuth(jca::CLIENT_AUTH_NEED, true),
        (SslSocket | SslSocketImpl | SslServerSocket | SslServerSocketImpl, "setWantClientAuth", "(Z)V") => Self::ClientAuth(jca::CLIENT_AUTH_WANT, true),
        (SslSocket | SslSocketImpl, "getSession", "()Ljavax/net/ssl/SSLSession;") => Self::Session,
        (SslSocket | SslSocketImpl, "getHandshakeSession", "()Ljavax/net/ssl/SSLSession;") => Self::HandshakeSession,
        (SslSocket | SslSocketImpl, "getApplicationProtocol", STRING) => Self::ApplicationProtocol(false),
        (SslSocket | SslSocketImpl, "getHandshakeApplicationProtocol", STRING) => Self::ApplicationProtocol(true),
        (SslSocket | SslSocketImpl, "setHandshakeApplicationProtocolSelector", SELECTOR) => Self::Selector(true),
        (SslSocket | SslSocketImpl, "getHandshakeApplicationProtocolSelector", GET_SELECTOR) => Self::Selector(false),
    }

    pub(super) fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(class, name, descriptor)
    }

    pub(super) fn flags(self) -> u16 {
        use crate::java::classfile::{PROTECTED, SYNCHRONIZED};
        match self {
            Self::FactoryInit | Self::CustomInit(_) => return PROTECTED,
            Self::PlainFactory(_) => return PUBLIC | STATIC | SYNCHRONIZED,
            Self::ImplAccept => return PROTECTED | FINAL,
            Self::SetFactory(_) => return PUBLIC | STATIC | SYNCHRONIZED,
            _ => {}
        }
        PUBLIC
            | match self {
                Self::Abstract => ABSTRACT,
                Self::DefaultFactory(_) | Self::UnresolvedAddress => STATIC,
                Self::AddressField(_)
                | Self::AddressName
                | Self::AddressUnresolved
                | Self::AddressEquals
                | Self::AddressHash => FINAL,
                _ => 0,
            }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        owner: Class,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let mut locals = Vec::new();
        if matches!(owner, Socket | ServerSocket) {
            custom::dispatch(self, class, owner == ServerSocket, linker, code)?;
        } else if matches!(owner, SocketInput | SocketOutput)
            && linker.classes.target_release() >= 17
        {
            // A stream keeps its parent even if implAccept replaces the handle.
            if matches!(self, Self::Control(op::CLOSE, _, _)) {
                field(class, 1, 0, code);
                code.push(W::Call(virtual_call(
                    Builtin::Crypto(Socket),
                    "close",
                    "()V",
                    linker,
                )?));
                return Ok(locals);
            }
            custom::stream_dispatch(self, class, linker, code)?;
        }
        match self {
            Self::CustomInit(server) => {
                custom::direct(class, server, linker, code);
                if !server {
                    locals.extend([ValType::I32, EXTERN]);
                }
            }
            Self::SetFactory(server) => custom::register(server, linker, code),
            Self::ImplAccept => {
                custom::impl_accept(class, linker, code)?;
                locals.extend([ValType::I32, EXTERN]);
            }
            Self::Abstract => code.push(W::Unreachable),
            Self::UnsupportedLayer => throw(Builtin::UnsupportedOperationException, linker, code),
            Self::AdapterParameters(write) => return adapter_parameters(class, owner, write, linker, code),
            Self::Address(source) => locals = address::construct(source, class, linker, code)?,
            Self::AddressField(index) => field(class, index, 0, code),
            Self::AddressName => locals = address::host(class, linker, code)?,
            Self::AddressEquals => address::equals(class, linker, code)?,
            Self::AddressHash => address::hash(class, linker, code)?,
            Self::AddressText => locals = address::text(class, linker, code)?,
            Self::AddressUnresolved => {
                field(class, address::INET_ADDRESS, 0, code);
                code.push(W::RefIsNull);
            }
            Self::UnresolvedAddress => address::unresolved(linker, code)?,
            Self::InitProxy => {
                use crate::wasm::bytecode::{
                    concat::word,
                    http::Class::{Proxy, ProxyType},
                };
                let proxy = Builtin::Http(Proxy);
                let direct = linker.object_constant(proxy, "NO_PROXY");
                let socks = linker.object_constant(Builtin::Http(ProxyType), "SOCKS");
                let http = linker.object_constant(Builtin::Http(ProxyType), "HTTP");
                locals.extend([ValType::I32, EXTERN, PAYLOAD, PAYLOAD]);
                code.extend([W::LocalGet(1), W::RefIsNull, W::If(BlockType::Empty)]);
                exceptions::throw_new_with_message(
                    linker.exception(Builtin::IllegalArgumentException),
                    W::Call(word("Invalid Proxy", linker)),
                    code,
                );
                code.extend([W::End, NULL_HANDLE.clone()]);
                open(false, 3, 2, linker, code);
                code.extend([
                    W::Call(linker.initialize(direct.owner)),
                    W::LocalGet(1),
                    W::GlobalGet(direct.index),
                    W::RefEq,
                    W::If(BlockType::Empty),
                ]);
                custom::constructor(Self::Init(false, 0), class, false, linker, code)?;
                code.extend([
                    W::Else,
                    W::Call(linker.initialize(socks.owner)),
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        proxy,
                        "type",
                        "()Ljava/net/Proxy$Type;",
                        linker,
                    )?),
                    W::LocalSet(4),
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        proxy,
                        "address",
                        "()Ljava/net/SocketAddress;",
                        linker,
                    )?),
                    W::LocalSet(5),
                    W::LocalGet(4),
                    W::GlobalGet(socks.index),
                    W::RefEq,
                    W::LocalGet(4),
                    W::GlobalGet(http.index),
                    W::RefEq,
                    W::I32Or,
                    W::LocalGet(5),
                    W::RefTestNonNull(HeapType::Concrete(instance(InetSocketAddress, linker))),
                    W::I32And,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                ]);
                exceptions::throw_new_with_message(
                    linker.exception(Builtin::IllegalArgumentException),
                    W::Call(word("incompatible proxy type and address", linker)),
                    code,
                );
                code.extend([
                    W::End,
                    W::LocalGet(3),
                    W::RefAsNonNull,
                    W::LocalGet(4),
                    W::GlobalGet(socks.index),
                    W::RefEq,
                    W::LocalGet(5),
                    cast(instance(InetSocketAddress, linker)),
                    W::Call(linker.import(Import::SocketSetProxy)),
                    W::End,
                ]);
                set_field(class, 0, [W::LocalGet(3)], code);
            }
            Self::FactoryInit => {}
            Self::PlainFactory(server) => {
                let kind = if server {
                    PlainServerSocketFactory
                } else {
                    PlainSocketFactory
                };
                let factory = instance(kind, linker);
                let global =
                    linker.builtin_global(kind.name(), crate::wasm::bytecode::Value::Ref(factory));
                crate::wasm::bytecode::resource::load_or_init_default(factory, global, code);
            }
            Self::PlainCreate(server, desc, count) => {
                let kind = if server { ServerSocket } else { Socket };
                let (socket, init) = crate::wasm::bytecode::collections::constructor(
                    class,
                    Builtin::Crypto(kind),
                    desc,
                    linker,
                )?;
                locals.push(PAYLOAD);
                code.extend([W::StructNewDefault(socket), W::LocalTee(count + 1)]);
                code.extend((1..=count).map(W::LocalGet));
                code.extend([W::Call(init), W::LocalGet(count + 1)]);
            }
            Self::UnsupportedCreate(server) => {
                let message = if server {
                    "Unbound server sockets not implemented"
                } else {
                    "Unconnected sockets not implemented"
                };
                let cause = if server {
                    NULL
                } else {
                    W::StructNewDefault(linker.exception(Builtin::UnsupportedOperationException))
                };
                code.extend(exceptions::new_throwable(
                    linker.exception(Builtin::Crypto(SocketException)),
                    cause,
                    W::Call(crate::wasm::bytecode::concat::word(message, linker)),
                    true,
                ));
                code.push(W::Throw(exceptions::TAG));
            }
            Self::InitLegacy(resolve)
            | Self::InitInet { resolve, .. }
            | Self::CreateInet { resolve, .. } => {
                let factory = matches!(self, Self::CreateInet { .. });
                let bind = matches!(
                    self,
                    Self::InitInet { bind: true, .. } | Self::CreateInet { bind: true, .. }
                );
                let legacy = matches!(self, Self::InitLegacy(_));
                let status = if bind {
                    5
                } else if legacy {
                    4
                } else {
                    3
                };
                let handle = status + 1;
                locals.extend([ValType::I32, EXTERN]);
                if !resolve {
                    nonnull(1, linker, code);
                }
                address::check_port(2, linker, code)?;
                if legacy && linker.classes.target_release() >= 25 {
                    code.extend([W::LocalGet(3), W::I32Eqz, W::If(BlockType::Empty)]);
                    exceptions::throw_new_with_message(
                        linker.exception(Builtin::IllegalArgumentException),
                        W::Call(crate::wasm::bytecode::concat::word(
                            "Socket constructor does not support creation of datagram sockets",
                            linker,
                        )),
                        code,
                    );
                    code.push(W::End);
                }
                if resolve {
                    let lookup = crate::wasm::bytecode::instant::static_call(
                        class,
                        Builtin::Http(crate::wasm::bytecode::http::Class::InetAddress),
                        "getByName",
                        "(Ljava/lang/String;)Ljava/net/InetAddress;",
                        linker,
                    )?;
                    code.extend([W::LocalGet(1), W::Call(lookup), W::LocalSet(1)]);
                }
                if legacy && linker.classes.target_release() < 25 {
                    let inet = linker.classes.load_builtin(Builtin::Http(
                        crate::wasm::bytecode::http::Class::InetAddress,
                    ));
                    code.extend([
                        W::LocalGet(3),
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                        W::LocalGet(1),
                        cast(inet),
                        W::LocalGet(2),
                        W::Call(linker.import(Import::SocketOpenDatagram)),
                        W::LocalSet(handle),
                    ]);
                    check_status(status, 0, linker, code);
                    set_field(class, 0, [W::LocalGet(handle)], code);
                    code.extend([W::Return, W::End]);
                }
                if bind {
                    address::check_port(4, linker, code)?;
                }
                if factory {
                    load_factory_context(class, linker, code);
                } else {
                    code.push(NULL_HANDLE);
                }
                open(false, handle, status, linker, code);
                code.extend([W::LocalGet(handle), W::RefAsNonNull]);
                typed_connect(1, 2, bind.then_some((3, 4)), None, linker, code);
                check_status(status, 0, linker, code);
                if factory {
                    construct(handle, false, Some(class), linker, code);
                } else {
                    set_field(class, 0, [W::LocalGet(handle)], code);
                }
            }
            Self::Init(server, args) | Self::Create(server, args) => {
                let args = u32::from(args);
                let status = args + 1;
                let handle = status + 1;
                let factory = matches!(self, Self::Create(..));
                locals.extend([ValType::I32, EXTERN]);
                if server && args == 3 {
                    locals.push(PAYLOAD);
                }
                if factory {
                    load_factory_context(class, linker, code);
                } else {
                    code.push(NULL_HANDLE.clone());
                }
                open(server, handle, status, linker, code);
                if args != 0 {
                    let port_local = if server { 1 } else { 2 };
                    if server {
                        listener_port(class, port_local, linker, code)?;
                    } else {
                        port(port_local, linker, code);
                    }
                    code.extend([W::LocalGet(handle), W::RefAsNonNull]);
                    if server && args == 3 {
                        listener_address(handle + 1, linker, code)?;
                    } else if server {
                        code.push(NULL_CHARS.clone());
                    } else {
                        engine::optional_text(1, linker, code)?;
                    }
                    code.extend([
                        W::LocalGet(port_local),
                        if server && args >= 2 {
                            W::LocalGet(2)
                        } else {
                            W::I32Const(0)
                        },
                        W::Call(linker.import(Import::SocketConnect)),
                    ]);
                    check_status(status, 0, linker, code);
                }
                if factory {
                    construct(handle, server, Some(class), linker, code);
                } else {
                    set_field(class, 0, [W::LocalGet(handle)], code);
                }
            }
            Self::Layer(server) => {
                // Arguments are receiver, transport, host/prefix, [port], autoClose.
                let auto_close = if server { 3 } else { 4 };
                let status = auto_close + 1;
                let handle = status + 1;
                locals.extend([ValType::I32, EXTERN]);
                nonnull(1, linker, code);
                let socket = linker.classes.load_builtin(Builtin::Crypto(Socket));
                // Host TLS layering requires a native TCP descriptor.
                field(socket, 0, 1, code);
                code.extend([
                    W::AnyConvertExtern,
                    W::RefTestNonNull(HeapType::Concrete(instance(SocketState, linker))),
                ]);
                fail_if(Builtin::Crypto(SocketException), linker, code);
                field(socket, 0, 1, code);
                code.push(W::RefAsNonNull);
                control(op::STREAM, W::I32Const(0), linker, code);
                check_status(status, 0, linker, code);
                load_factory_context(class, linker, code);
                code.push(W::RefAsNonNull);
                field(socket, 0, 1, code);
                code.push(W::RefAsNonNull);
                if server {
                    locals.extend([PAYLOAD, EXTERN, ValType::I32]);
                    code.extend([
                        NULL_CHARS.clone(),
                        W::LocalGet(2),
                        W::RefIsNull,
                        W::If(BlockType::Result(EXTERN)),
                        NULL_HANDLE.clone(),
                        W::Else,
                    ]);
                    read_stream(2, handle + 1, false, linker, code)?;
                    let close = virtual_call(Builtin::InputStream, "close", "()V", linker)?;
                    code.extend([W::LocalGet(2), W::Call(close), W::End]);
                } else {
                    engine::optional_text(2, linker, code)?;
                    code.push(NULL_HANDLE.clone());
                }
                code.extend([
                    W::I32Const(i32::from(!server)),
                    W::LocalGet(auto_close),
                    W::Call(linker.import(Import::SocketLayer)),
                    W::LocalSet(handle),
                ]);
                check_status(status, 0, linker, code);
                construct(handle, false, Some(class), linker, code);
            }
            Self::Bind => locals = endpoint::bind(class, linker, code)?,
            Self::Connect(server, limit) => {
                let status = if limit { 3 } else { 2 };
                let host = status + 1;
                let port = status + 2;
                locals.extend([ValType::I32, PAYLOAD, ValType::I32]);
                let address = instance(InetSocketAddress, linker);
                if server {
                    code.extend([
                        W::LocalGet(1),
                        W::RefIsNull,
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                    ]);
                }
                code.extend([
                    W::LocalGet(1),
                    W::RefTestNonNull(HeapType::Concrete(address)),
                    W::I32Eqz,
                ]);
                fail_if(Builtin::IllegalArgumentException, linker, code);
                field(address, 0, 1, code);
                code.push(W::LocalSet(host));
                field(address, 1, 1, code);
                code.push(W::LocalSet(port));
                if server {
                    code.push(W::End);
                } else {
                    let inet = port + 1;
                    locals.push(PAYLOAD);
                    field(address, address::INET_ADDRESS, 1, code);
                    code.extend([
                        W::LocalTee(inet),
                        W::RefIsNull,
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                    ]);
                    native(class, code);
                    typed_connect(inet, port, None, limit.then_some(2), linker, code);
                    check_status(status, 0, linker, code);
                    code.extend([W::Return, W::End]);
                }
                native(class, code);
                engine::optional_text(host, linker, code)?;
                code.extend([
                    W::LocalGet(port),
                    if limit {
                        W::LocalGet(2)
                    } else {
                        W::I32Const(if server { 50 } else { 0 })
                    },
                    W::Call(linker.import(Import::SocketConnect)),
                ]);
                check_status(status, 0, linker, code);
            }
            Self::Accept => {
                locals.extend([ValType::I32, EXTERN, PAYLOAD]);
                native(class, code);
                code.extend([W::Call(linker.import(Import::SocketAccept)), W::LocalSet(2)]);
                check_status(1, 0, linker, code);
                if is_ssl_server(owner) {
                    code.extend([W::LocalGet(2), NULL.clone(), NULL.clone()]);
                    field(class, op::SERVER_ENDPOINT_FIELD, 0, code);
                    field(class, op::SERVER_ALPN_FIELD, 0, code);
                    code.push(NULL.clone());
                    field(class, op::LISTENER_SERVER_NAMES_FIELD, 0, code);
                    field(class, op::LISTENER_SNI_MATCHERS_FIELD, 0, code);
                    code.extend([NULL.clone(), NULL.clone(), NULL.clone()]);
                    field(class, op::LISTENER_KEYS_FIELD, 0, code);
                    code.push(NULL.clone());
                    field(class, op::LISTENER_TRUST_FIELD, 0, code);
                    // A zero limit selects the record size when TLS is initialized.
                    field(class, packet_field(owner), 0, code);
                    code.extend([
                        W::I32Eqz,
                        W::If(BlockType::Result(ValType::I32)),
                        W::I32Const(super::DEFAULT_TLS_PACKET_SIZE),
                        W::Else,
                    ]);
                    field(class, packet_field(owner), 0, code);
                    code.push(W::End);
                    field(class, packet_field(owner) + 1, 0, code);
                    code.extend([NULL.clone(), W::I32Const(0)]);
                    super::security_fields(class, super::SERVER_SECURITY, code);
                    if owner == SslServerSocketImpl {
                        field(class, super::jsse::SERVER_CREATION, 0, code);
                    } else {
                        code.push(W::I32Const(1));
                    }
                    code.push(W::StructNew(instance(SslSocketImpl, linker)));
                } else {
                    construct(2, false, None, linker, code);
                }
            }
            Self::Endpoint { peer, wrapped } => {
                locals = endpoint::address(class, peer, wrapped, linker, code)?;
            }
            Self::ContextFactory(server) | Self::DefaultFactory(server) => {
                if matches!(self, Self::DefaultFactory(_)) {
                    let call = linker.call(
                        class,
                        &MethodRef {
                            class: SslContext.name().into(),
                            name: "getDefault".into(),
                            descriptor: "()Ljavax/net/ssl/SSLContext;".into(),
                        },
                        false,
                    )?;
                    code.push(W::Call(call));
                } else {
                    native(class, code);
                    code.extend([W::Call(linker.import(Import::TlsProtocols)), W::I32Eqz]);
                    fail_if(Builtin::IllegalStateException, linker, code);
                    code.push(W::LocalGet(0));
                }
                code.push(W::StructNew(instance(
                    if server {
                        SslServerSocketFactoryImpl
                    } else {
                        SslSocketFactoryImpl
                    },
                    linker,
                )));
            }
            Self::FactoryCiphers(supported) => {
                load_factory_context(class, linker, code);
                code.extend([
                    W::RefAsNonNull,
                    W::I32Const(if supported {
                        jca::CIPHERS_CONTEXT_SUPPORTED
                    } else {
                        jca::CIPHERS_CONTEXT_DEFAULT
                    }),
                ]);
                cipher_array(Import::TlsCipherSuites, linker, code)?;
            }
            Self::Control(operation, value, returned) => {
                let status = if value { 2 } else { 1 };
                let can_fail = op::is_tcp_option(operation)
                    || matches!(
                        operation,
                        op::CLOSE
                            | op::GET_TIMEOUT
                            | op::SET_TIMEOUT
                            | op::HANDSHAKE_START
                            | op::SET_CLIENT_MODE
                            | op::SEND_URGENT
                            | op::SHUTDOWN_INPUT
                            | op::SHUTDOWN_OUTPUT
                    );
                if operation == op::option_control(op::TRAFFIC_CLASS, value) {
                    if value {
                        code.extend([
                            W::LocalGet(1),
                            W::I32Const(255),
                            W::I32GtU,
                            W::If(BlockType::Empty),
                        ]);
                        exceptions::throw_new_with_message(
                            linker.exception(Builtin::IllegalArgumentException),
                            W::Call(crate::wasm::bytecode::concat::word(
                                "tc is not in range 0 -- 255",
                                linker,
                            )),
                            code,
                        );
                        code.push(W::End);
                    }
                    code.extend([
                        W::LocalGet(0),
                        W::Call(virtual_call(
                            Builtin::Crypto(Socket),
                            "isClosed",
                            "()Z",
                            linker,
                        )?),
                        W::If(BlockType::Empty),
                    ]);
                    exceptions::throw_new_with_message(
                        linker.exception(Builtin::Crypto(SocketException)),
                        W::Call(crate::wasm::bytecode::concat::word(
                            "Socket is closed",
                            linker,
                        )),
                        code,
                    );
                    code.push(W::End);
                }
                let call = code.len();
                native(class, code);
                control(
                    operation,
                    if value {
                        W::LocalGet(1)
                    } else {
                        W::I32Const(0)
                    },
                    linker,
                    code,
                );
                if can_fail {
                    locals.push(ValType::I32);
                    if !value && (op::is_tcp_option(operation) || operation == op::GET_TIMEOUT) {
                        locals.push(PAYLOAD);
                    }
                    if operation == op::HANDSHAKE_START {
                        locals.extend([EXTERN, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32]);
                        locals.extend(super::constraints::LOCALS);
                        retry_handshake(call, status, 0, true, linker, code)?;
                    }
                    if operation == op::SEND_URGENT {
                        urgent_errors(status, linker, code);
                    } else if operation == op::option_control(op::OOB_INLINE, value) {
                        code.extend([
                            W::LocalTee(status),
                            W::I32Const(op::TLS),
                            W::I32Eq,
                            W::If(BlockType::Empty),
                        ]);
                        exceptions::throw_new_with_message(
                            linker.exception(Builtin::Crypto(SocketException)),
                            W::Call(crate::wasm::bytecode::concat::word(
                                "This method is ineffective, since sending urgent data is not supported by SSLSockets",
                                linker,
                            )),
                            code,
                        );
                        code.extend([W::End, W::LocalGet(status)]);
                    }
                    let floor = if operation == op::option_control(op::LINGER, false) {
                        -1
                    } else {
                        0
                    };
                    check_status(status, floor, linker, code);
                    if returned {
                        code.push(W::LocalGet(status));
                    }
                }
            }
            Self::GenericOption(set) => locals = generic::option(class, set, linker, code)?,
            Self::SupportedOptions => {
                locals = generic::supported(owner == ServerSocket, linker, code)?
            }
            Self::Describe => endpoint::describe(class, owner, linker, code)?,
            Self::Linger => {
                code.extend([
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::I32Const(0),
                    W::I32LtS,
                    W::I32And,
                ]);
                fail_if(Builtin::IllegalArgumentException, linker, code);
                native(class, code);
                code.extend([
                    W::I32Const(op::option_control(op::LINGER, true)),
                    W::LocalGet(1),
                    W::If(BlockType::Result(ValType::I32)),
                    W::LocalGet(2),
                    W::I32Const(65_535),
                    W::LocalGet(2),
                    W::I32Const(65_535),
                    W::I32LtS,
                    W::Select,
                    W::Else,
                    W::I32Const(-1),
                    W::End,
                    W::Call(linker.import(Import::SocketControl)),
                ]);
                check_status(3, 0, linker, code);
                locals.push(ValType::I32);
            }
            Self::PerformancePreferences => {}
            Self::Stream(output) => {
                locals.extend([ValType::I32, PAYLOAD]);
                native(class, code);
                control(
                    op::STREAM,
                    W::I32Const(if output { 1 } else { -1 }),
                    linker,
                    code,
                );
                check_status(1, 0, linker, code);
                let index = if output { 2 } else { 1 };
                field(class, index, 0, code);
                code.extend([W::LocalTee(2), W::RefIsNull, W::If(BlockType::Empty)]);
                field(class, 0, 0, code);
                code.extend([
                    W::LocalGet(0),
                    NULL,
                    W::StructNew(instance(
                        if output { SocketOutput } else { SocketInput },
                        linker,
                    )),
                    W::LocalSet(2),
                ]);
                set_field(class, index, [W::LocalGet(2)], code);
                code.extend([W::End, W::LocalGet(2)]);
            }
            Self::Read(range) | Self::Write(range) => {
                let read = matches!(self, Self::Read(_));
                let status = if range {
                    4
                } else if read {
                    1
                } else {
                    2
                };
                locals.push(ValType::I32);
                let bytes = linker.classes.load("[B")?;
                if range {
                    check_range(bytes, linker, code);
                }
                let socket = status + 1;
                locals.extend([PAYLOAD, EXTERN, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32]);
                field(class, 1, 0, code);
                code.push(W::LocalSet(socket));
                let call = code.len();
                native(class, code);
                if range {
                    code.extend([W::LocalGet(1), cast(bytes), W::LocalGet(2), W::LocalGet(3)]);
                } else {
                    code.extend([
                        NULL_CHARS.clone(),
                        if read { W::I32Const(0) } else { W::LocalGet(1) },
                        W::I32Const(0),
                    ]);
                }
                code.push(W::Call(linker.import(if read {
                    Import::SocketRead
                } else {
                    Import::SocketWrite
                })));
                locals.extend(super::constraints::LOCALS);
                retry_handshake(call, status, socket, true, linker, code)?;
                check_status(status, if read { -1 } else { 0 }, linker, code);
                if read {
                    code.push(W::LocalGet(status));
                }
            }
            Self::Available => {
                locals.push(ValType::I32);
                native(class, code);
                control(op::AVAILABLE, W::I32Const(0), linker, code);
                check_status(1, 0, linker, code);
                code.push(W::LocalGet(1));
            }
            Self::Flush | Self::InitAddress => {}
            Self::Channel => code.push(NULL),
            Self::Protocols(supported, parameters) => {
                locals.push(ValType::I32);
                if supported {
                    code.push(W::I32Const(jca::TLS_1_2 | jca::TLS_1_3));
                } else {
                    native(class, code);
                    control(op::GET_PROTOCOLS, W::I32Const(0), linker, code);
                }
                code.push(W::LocalSet(1));
                engine::protocol_array(1, linker, code)?;
                if parameters {
                    locals.push(PAYLOAD);
                    let (endpoint, alpn) = settings_fields(owner);
                    field(class, endpoint, 0, code);
                    native(class, code);
                    code.push(W::I32Const(0));
                    cipher_array(Import::SocketCiphers, linker, code)?;
                    field(class, alpn, 0, code);
                    native(class, code);
                    control(op::GET_CLIENT_AUTH, W::I32Const(0), linker, code);
                    super::sni::configured_names(
                        class,
                        server_names_field(owner),
                        2,
                        Import::SocketDefaultTlsName,
                        linker,
                        code,
                    )?;
                    field(class, matchers_field(owner), 0, code);
                    native(class, code);
                    control(op::GET_CIPHER_ORDER, W::I32Const(0), linker, code);
                    let packet = packet_field(owner);
                    field(class, packet, 0, code);
                    field(class, packet + 1, 0, code);
                    super::security_fields(class, security_offset(owner), code);
                    code.push(W::StructNew(instance(SslParameters, linker)));
                }
            }
            Self::Ciphers(supported) => {
                native(class, code);
                code.push(W::I32Const(i32::from(supported)));
                cipher_array(Import::SocketCiphers, linker, code)?;
            }
            Self::Configure(kind) => locals.extend(configure(kind, class, owner, linker, code)?),
            Self::ClientAuth(mode, setter) => {
                native(class, code);
                if setter {
                    code.extend([
                        W::I32Const(op::SET_CLIENT_AUTH),
                        W::I32Const(mode),
                        W::I32Const(0),
                        W::LocalGet(1),
                        W::Select,
                        W::Call(linker.import(Import::SocketControl)),
                        W::Drop,
                    ]);
                } else {
                    control(op::GET_CLIENT_AUTH, W::I32Const(0), linker, code);
                    code.extend([W::I32Const(mode), W::I32Eq]);
                }
            }
            Self::Session => {
                locals.extend([
                    PAYLOAD,
                    ValType::I32,
                    EXTERN,
                    PAYLOAD,
                    PAYLOAD,
                    PAYLOAD,
                    ValType::I32,
                ]);
                field(class, op::SESSION_FIELD, 0, code);
                code.extend([
                    W::LocalTee(1),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    W::Return,
                    W::End,
                ]);
                let call = code.len();
                native(class, code);
                control(op::HANDSHAKE_START, W::I32Const(0), linker, code);
                locals.extend(super::constraints::LOCALS);
                retry_handshake(call, 2, 0, false, linker, code)?;
                code.push(W::Drop);
                field(class, op::SESSION_FIELD, 0, code);
                code.extend([
                    W::LocalTee(1),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    W::Return,
                    W::End,
                ]);
                native(class, code);
                code.extend([
                    W::Call(linker.import(Import::SocketSessionCertificates)),
                    W::RefAsNonNull,
                ]);
                super::session::templates(linker, code)?;
                code.extend([
                    W::Call(linker.import(Import::TlsSessionView)),
                    W::LocalSet(1),
                ]);
                field(instance(SessionImpl, linker), 3, 1, code);
                code.extend([W::I32Const(0), W::I32GeS, W::If(BlockType::Empty)]);
                set_field(class, op::SESSION_FIELD, [W::LocalGet(1)], code);
                code.extend([W::End, W::LocalGet(1)]);
            }
            Self::HandshakeSession => return Connection::Socket.getter(class, linker, code),
            Self::ApplicationProtocol(handshake) => {
                locals.push(PAYLOAD);
                native(class, code);
                template("[C", linker, code)?;
                let import = if handshake {
                    Import::SocketHandshakeAlpn
                } else {
                    Import::SocketAlpn
                };
                code.extend([W::Call(linker.import(import)), W::LocalSet(1)]);
                nullable_string(1, linker.runtime_string(), code);
            }
            Self::Selector(set) => {
                if set {
                    native(class, code);
                    code.extend([
                        W::I32Const(op::SET_ALPN_SELECTOR),
                        W::LocalGet(1),
                        W::RefIsNull,
                        W::I32Eqz,
                        W::Call(linker.import(Import::SocketControl)),
                        W::Drop,
                    ]);
                    set_field(class, op::ALPN_SELECTOR_FIELD, [W::LocalGet(1)], code);
                } else {
                    field(class, op::ALPN_SELECTOR_FIELD, 0, code);
                }
            }
        }
        Ok(locals)
    }
}

fn is_ssl_server(class: Class) -> bool {
    matches!(class, SslServerSocket | SslServerSocketImpl)
}

fn settings_fields(class: Class) -> (u32, u32) {
    if is_ssl_server(class) {
        (op::SERVER_ENDPOINT_FIELD, op::SERVER_ALPN_FIELD)
    } else {
        (op::ENDPOINT_FIELD, op::ALPN_FIELD)
    }
}

fn server_names_field(class: Class) -> u32 {
    if is_ssl_server(class) {
        op::LISTENER_SERVER_NAMES_FIELD
    } else {
        op::SERVER_NAMES_FIELD
    }
}

fn security_offset(class: Class) -> u32 {
    if is_ssl_server(class) {
        super::SERVER_SECURITY
    } else {
        super::SOCKET_SECURITY
    }
}

fn packet_field(class: Class) -> u32 {
    if is_ssl_server(class) {
        op::LISTENER_TRUST_FIELD + 1
    } else {
        op::TRUST_MANAGER_FIELD + 1
    }
}

fn matchers_field(class: Class) -> u32 {
    if is_ssl_server(class) {
        op::LISTENER_SNI_MATCHERS_FIELD
    } else {
        op::SNI_MATCHERS_FIELD
    }
}

fn retry_handshake<R: Read + Seek>(
    call: usize,
    status: u32,
    receiver: u32,
    throw: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let socket = instance(SslSocket, linker);
    let ticket = status + 1 + u32::from(receiver != 0);
    let names = ticket + 1;
    let task = names + 1;
    let error = task + 1;
    let operation = code.split_off(call);
    code.extend([
        W::LocalGet(receiver),
        W::RefTestNonNull(HeapType::Concrete(socket)),
        W::If(BlockType::Empty),
    ]);
    super::constraints::check(socket, receiver, false, error + 2, linker, code)?;
    super::matcher::snapshot(
        socket,
        receiver,
        op::SNI_MATCHERS_FIELD,
        op::HANDSHAKE_MATCHERS_FIELD,
        code,
    );
    super::matcher::snapshot(
        socket,
        receiver,
        op::ALPN_SELECTOR_FIELD,
        op::HANDSHAKE_SELECTOR_FIELD,
        code,
    );
    code.extend([W::End, W::Loop(BlockType::Empty)]);
    code.extend(operation);
    code.push(W::LocalSet(status));
    Connection::Socket.refresh(
        receiver,
        HandshakeLocals {
            stage: error + 1,
            handle: ticket,
            view: names,
        },
        linker,
        code,
    );
    code.extend([
        W::LocalGet(status),
        W::I32Const(op::PEER_KEY_TASK),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    super::constraints::decide_peer_key(socket, Some(receiver), ticket, linker, code)?;
    code.extend([W::LocalTee(status), W::I32Eqz, W::BrIf(1), W::End]);
    code.extend([
        W::LocalGet(status),
        W::I32Const(op::HANDSHAKE_TASK),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    super::matcher::task(
        socket,
        receiver,
        op::HANDSHAKE_MATCHERS_FIELD,
        op::HANDSHAKE_SELECTOR_FIELD,
        false,
        ticket,
        names,
        linker,
        code,
    )?;
    code.extend([
        W::LocalTee(task),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I32Const(op::HANDSHAKE),
        W::LocalSet(status),
        W::Else,
        W::LocalGet(task),
        W::Call(super::matcher::run_method(linker)?),
        W::Br(2),
        W::End,
        W::End,
        W::End,
    ]);
    if throw {
        super::matcher::throw_failure(task, error, linker, code);
    }
    super::jsse::notify(socket, receiver, names, task, error, linker, code)?;
    code.push(W::LocalGet(status));
    Ok(())
}

fn open<R: Read + Seek>(
    server: bool,
    handle: u32,
    status: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::I32Const(i32::from(server)),
        W::Call(linker.import(Import::SocketOpen)),
        W::LocalSet(handle),
    ]);
    check_status(status, 0, linker, code);
}

fn typed_connect<R: Read + Seek>(
    peer: u32,
    port: u32,
    binding: Option<(u32, u32)>,
    timeout: Option<u32>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let inet = linker.classes.load_builtin(Builtin::Http(
        crate::wasm::bytecode::http::Class::InetAddress,
    ));
    code.extend([W::LocalGet(peer), cast(inet), W::LocalGet(port)]);
    if let Some((address, port)) = binding {
        code.extend([
            W::LocalGet(address),
            W::RefCastNullable(HeapType::Concrete(inet)),
            W::LocalGet(port),
        ]);
    } else {
        code.extend([W::RefNull(HeapType::Concrete(inet)), W::I32Const(-1)]);
    }
    code.extend([
        timeout.map_or(W::I32Const(0), W::LocalGet),
        W::Call(linker.import(Import::SocketConnectAddress)),
    ]);
}

fn construct<R: Read + Seek>(
    handle: u32,
    server: bool,
    factory: Option<u32>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let class = match (server, factory.is_some()) {
        (false, false) => Socket,
        (false, true) => SslSocketImpl,
        (true, false) => ServerSocket,
        (true, true) => SslServerSocketImpl,
    };
    let fields = match class {
        Socket => 2,
        ServerSocket => 0,
        SslSocketImpl => 10,
        SslServerSocketImpl => 4,
        _ => unreachable!(),
    };
    code.push(W::LocalGet(handle));
    code.extend(std::iter::repeat_n(NULL.clone(), fields));
    if let Some(factory) = factory {
        let context = instance(SslContext, linker);
        field(factory, 0, 0, code);
        code.extend([
            cast(context),
            W::StructGet {
                struct_type_index: context,
                field_index: jca::SSL_CONTEXT_KEYS,
            },
        ]);
        if !server {
            code.push(NULL.clone());
        }
        field(factory, 0, 0, code);
        code.extend([
            cast(context),
            W::StructGet {
                struct_type_index: context,
                field_index: jca::SSL_CONTEXT_TRUST,
            },
        ]);
        // The listener has no TLS record layer until a connection is accepted.
        let packet = if server {
            0
        } else {
            super::DEFAULT_TLS_PACKET_SIZE
        };
        code.extend([W::I32Const(packet), W::I32Const(0)]);
    }
    if class == SslSocketImpl {
        code.extend([NULL.clone(), W::I32Const(0)]);
    }
    if matches!(class, SslSocketImpl | SslServerSocketImpl) {
        code.extend(std::iter::repeat_n(NULL.clone(), 3));
        code.push(W::I32Const(1));
    }
    code.push(W::StructNew(instance(class, linker)));
}

fn load_factory_context<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let context = instance(SslContext, linker);
    field(class, 0, 0, code);
    code.extend([
        cast(context),
        W::StructGet {
            struct_type_index: context,
            field_index: 0,
        },
    ]);
}

fn port<R: Read + Seek>(local: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.extend([W::LocalGet(local), W::I32Const(65535), W::I32GtU]);
    fail_if(Builtin::IllegalArgumentException, linker, code);
}

fn listener_port<R: Read + Seek>(
    class: u32,
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    use crate::wasm::bytecode::{concat::word, instant::static_call};
    let decimal = static_call(
        class,
        Builtin::String,
        "valueOf",
        "(I)Ljava/lang/String;",
        linker,
    )?;
    code.extend([
        W::LocalGet(local),
        W::I32Const(65535),
        W::I32GtU,
        W::If(BlockType::Empty),
        W::Call(word("Port value out of range: ", linker)),
        W::LocalGet(local),
        W::Call(decimal),
    ]);
    let concat = linker.concatenate_strings(2);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::IllegalArgumentException),
        W::Call(concat),
        code,
    );
    code.push(W::End);
    Ok(())
}

fn listener_address<R: Read + Seek>(
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let inet = Builtin::Http(crate::wasm::bytecode::http::Class::InetAddress);
    let address =
        crate::wasm::bytecode::documents::virtual_call(inet, "getHostAddress", STRING, linker)?;
    code.extend([
        W::LocalGet(3),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(3),
        W::Call(address),
        W::LocalSet(local),
        W::End,
    ]);
    engine::optional_text(local, linker, code)
}

fn control<R: Read + Seek>(
    operation: i32,
    value: W<'static>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::I32Const(operation),
        value,
        W::Call(linker.import(Import::SocketControl)),
    ]);
}

fn urgent_errors<R: Read + Seek>(status: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    let release = linker.classes.target_release();
    let socket = Builtin::Crypto(SocketException);
    let pipe = if release == 8 {
        "Broken pipe (Write failed)"
    } else {
        "Broken pipe"
    };
    let legacy = release < 13;
    code.push(W::LocalSet(status));
    for (state, (exception, message)) in [
        (
            op::TLS,
            (socket, "This method is not supported by SSLSockets"),
        ),
        (op::SHUTDOWN, (Builtin::IOException, pipe)),
        (
            op::UNCONNECTED,
            if legacy {
                (Builtin::IOException, pipe)
            } else {
                (socket, "Not connected")
            },
        ),
        (
            op::CLOSED,
            if legacy {
                (Builtin::IOException, "Socket Closed")
            } else {
                (socket, "Socket closed")
            },
        ),
    ] {
        code.extend([
            W::LocalGet(status),
            W::I32Const(state),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        exceptions::throw_new_with_message(
            linker.exception(exception),
            W::Call(crate::wasm::bytecode::concat::word(message, linker)),
            code,
        );
        code.push(W::End);
    }
    code.push(W::LocalGet(status));
}

fn check_status<R: Read + Seek>(
    local: u32,
    floor: i32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::LocalTee(local),
        W::I32Const(floor),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    for (state, exception) in [
        (op::TIMEOUT, Builtin::Crypto(SocketTimeout)),
        (op::CONNECT, Builtin::Crypto(ConnectException)),
        (op::BAD_HOST, Builtin::Crypto(UnknownHostException)),
        (op::HANDSHAKE, Builtin::Crypto(HandshakeException)),
        (op::ARGUMENT, Builtin::IllegalArgumentException),
        (op::BIND, Builtin::Crypto(BindException)),
        (op::TLS, Builtin::Crypto(SslException)),
        (op::TLS_CONTEXT, Builtin::IllegalStateException),
    ] {
        code.extend([W::LocalGet(local), W::I32Const(state), W::I32Eq]);
        fail_if(exception, linker, code);
    }
    for state in [op::CLOSED, op::UNCONNECTED, op::LAYER_BUSY, op::SHUTDOWN] {
        code.extend([W::LocalGet(local), W::I32Const(state), W::I32Eq]);
        fail_if(Builtin::Crypto(SocketException), linker, code);
    }
    throw(Builtin::IOException, linker, code);
    code.push(W::End);
}

fn check_range<R: Read + Seek>(bytes: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    nonnull(1, linker, code);
    code.extend([
        W::LocalGet(2),
        W::LocalGet(3),
        W::I32Or,
        W::I32Const(0),
        W::I32LtS,
    ]);
    fail_if(Builtin::IndexOutOfBoundsException, linker, code);
    code.push(W::LocalGet(2));
    array_length(1, bytes, code);
    code.push(W::I32GtU);
    fail_if(Builtin::IndexOutOfBoundsException, linker, code);
    code.push(W::LocalGet(3));
    array_length(1, bytes, code);
    code.extend([W::LocalGet(2), W::I32Sub, W::I32GtU]);
    fail_if(Builtin::IndexOutOfBoundsException, linker, code);
}

fn template<R: Read + Seek>(
    descriptor: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let array = linker.classes.load(descriptor)?;
    code.extend([W::I32Const(0), W::ArrayNewDefault(array)]);
    Ok(())
}

pub(super) fn cipher_array<R: Read + Seek>(
    import: Import,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    template("[Ljava/lang/String;", linker, code)?;
    code.extend([
        literal("", linker),
        cast(linker.runtime_string()),
        W::Call(linker.import(import)),
    ]);
    Ok(())
}

fn nullable_string(local: u32, class: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(local),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        NULL.clone(),
        W::Else,
        W::LocalGet(local),
        W::StructNew(class),
        W::End,
    ]);
}

// The abstract SSL socket APIs operate through the subclass's accessors.
// Their inherited TCP handle need not carry any TLS configuration.
fn adapter_parameters<R: Read + Seek>(
    class: u32,
    owner: Class,
    write: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let params = Builtin::Crypto(SslParameters);
    let socket = Builtin::Crypto(owner);
    let (from, to, source, destination) = if write {
        (params, socket, 1, 0)
    } else {
        let (ty, init) = crate::wasm::bytecode::collections::constructor(class, params, "()V", linker)?;
        code.extend([W::StructNewDefault(ty), W::LocalTee(1), W::Call(init)]);
        (socket, params, 0, 1)
    };
    for (get, set) in if write {
        [("getCipherSuites", "setEnabledCipherSuites"), ("getProtocols", "setEnabledProtocols")]
    } else {
        [("getEnabledCipherSuites", "setCipherSuites"), ("getEnabledProtocols", "setProtocols")]
    } {
        code.extend([
            W::LocalGet(source),
            W::Call(virtual_call(from, get, PROTOCOLS, linker)?),
            W::LocalSet(2),
        ]);
        if write {
            code.extend([W::LocalGet(2), W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
        }
        code.extend([
            W::LocalGet(destination), W::LocalGet(2),
            W::Call(virtual_call(to, set, "([Ljava/lang/String;)V", linker)?),
        ]);
        if write {
            code.push(W::End);
        }
    }
    code.extend([
        W::LocalGet(source),
        W::Call(virtual_call(from, "getNeedClientAuth", "()Z", linker)?),
        W::If(BlockType::Empty),
        W::LocalGet(destination), W::I32Const(1),
        W::Call(virtual_call(to, "setNeedClientAuth", "(Z)V", linker)?),
        W::Else,
        W::LocalGet(destination), W::LocalGet(source),
        W::Call(virtual_call(from, "getWantClientAuth", "()Z", linker)?),
        W::Call(virtual_call(to, "setWantClientAuth", "(Z)V", linker)?),
        W::End,
    ]);
    if !write {
        code.push(W::LocalGet(1));
    }
    Ok(vec![PAYLOAD; if write { 1 } else { 2 }])
}

fn configure<R: Read + Seek>(
    kind: u8,
    class: u32,
    owner: Class,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const SOURCE: u32 = 2;
    const INDEX: u32 = 3;
    const MASK: u32 = 4;
    const ENDPOINT: u32 = 5;
    let params = instance(SslParameters, linker);
    let mut locals = Vec::new();
    if kind != 1 {
        locals.extend([PAYLOAD, ValType::I32, ValType::I32, PAYLOAD]);
        nonnull(1, linker, code);
        if kind == 2 {
            field(params, jca::PARAMETERS_PROTOCOLS as u32, 1, code);
            code.push(W::LocalSet(SOURCE));
            field(params, jca::PARAMETERS_ENDPOINT as u32, 1, code);
            code.push(W::LocalSet(ENDPOINT));
        } else {
            code.extend([W::LocalGet(1), W::LocalSet(SOURCE)]);
        }
        engine::protocol_mask(SOURCE, INDEX, MASK, linker, code)?;
    } else {
        nonnull(1, linker, code);
    }
    native(class, code);
    code.push(if kind == 1 {
        W::I32Const(-1)
    } else {
        W::LocalGet(MASK)
    });
    let apply = if kind == 2 {
        code.extend([W::LocalGet(1), cast(params)]);
        Import::SocketTlsParameters
    } else {
        code.extend([W::I32Const(0), NULL_CHARS.clone()]);
        if kind == 1 {
            code.extend([W::LocalGet(1), W::RefCastNonNull(ARRAY)]);
        } else {
            code.push(NULL_CHARS.clone());
        }
        code.push(NULL_CHARS.clone());
        Import::SocketOptions
    };
    code.extend([W::Call(linker.import(apply)), W::I32Const(0), W::I32LtS]);
    fail_if(Builtin::IllegalArgumentException, linker, code);
    if kind == 2 {
        let (endpoint, alpn) = settings_fields(owner);
        set_field(
            class,
            alpn,
            [
                W::LocalGet(1),
                cast(params),
                W::StructGet {
                    struct_type_index: params,
                    field_index: jca::PARAMETERS_APPLICATION_PROTOCOLS as u32,
                },
            ],
            code,
        );
        code.extend([
            W::LocalGet(ENDPOINT),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        set_field(class, endpoint, [W::LocalGet(ENDPOINT)], code);
        code.push(W::End);
        super::sni::copy_requested_names(class, server_names_field(owner), params, code);
        super::sni::copy_matchers(class, matchers_field(owner), params, code);
        super::copy_packet_parameters(class, packet_field(owner), params, code);
        super::copy_security_parameters(class, security_offset(owner), params, code);
    }
    Ok(locals)
}
