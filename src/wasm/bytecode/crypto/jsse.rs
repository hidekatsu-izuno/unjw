//! JSSE extension contracts and notifications from the OpenSSL socket handshake.
use super::*;
use crate::java::classfile::PROTECTED;
use crate::wasm::bytecode::{
    collections::{self, Class as C},
    instant::static_call,
};
use W::*;
use crate::wasm::bytecode::Code;
const E: BlockType = BlockType::Empty;
use crate::wasm::bytecode::resource::{HTTP_URL_CONNECTION_FIELDS, URL_CONNECTION_FIELDS};
pub(super) const VERIFIER: u32 =
    (URL_CONNECTION_FIELDS.len() + HTTP_URL_CONNECTION_FIELDS.len()) as u32;
const FACTORY: u32 = VERIFIER + 1;
const HTTPS: Builtin = Builtin::Crypto(HttpsConnection);
const SOCKET: Builtin = Builtin::Crypto(SslSocket);
const LIST: Builtin = Builtin::Collections(C::ArrayList);
const LISTENERS: u32 = 16;
const PUBLISHED: u32 = 17;
pub(super) const SERVER_CREATION: u32 = super::SERVER_SECURITY + 3;
const SOCKET_CREATION: u32 = super::SOCKET_SECURITY + 3;
const ENGINE_CREATION: u32 = super::ENGINE_SECURITY + 3;
const PARAMETERS: &str = "()Ljavax/net/ssl/SSLParameters;";
const SOCKET_FACTORY: &str = "()Ljavax/net/ssl/SSLSocketFactory;";
const MANAGER_INIT: &str = "(Ljavax/net/ssl/ManagerFactoryParameters;)V";
const GET_SESSION: &str = "()Ljavax/net/ssl/SSLSession;";
const CERTIFICATES: &str = "()[Ljava/security/cert/Certificate;";
const PRINCIPAL: &str = "()Ljava/security/Principal;";
const LEGACY: &str = "()[Ljavax/security/cert/X509Certificate;";
const COMPLETE: &str = "(Ljavax/net/ssl/HandshakeCompletedEvent;)V";
const LISTENER: &str = "(Ljavax/net/ssl/HandshakeCompletedListener;)V";

#[derive(Clone, Copy)]
pub(super) enum Op {
    Abstract,
    Empty,
    SocketInit(socket::Op),
    SessionCreation(Class, bool),
    Init,
    Read(u32),
    Delegate(&'static str, &'static str),
    Legacy,
    Listener(bool),
    Parameters(bool),
    Builders(bool),
    HttpsInit,
    HttpsSession,
    Verify,
    Principal(bool),
    Default(bool, bool),
    Set(bool),
}
impl Op {
    runtime_methods! {
    [pub(super) fn] class,name,descriptor=>Self;
    (KeyManagerSpi|TrustManagerSpi|SslContextSpi|SslSocketFactory|SslServerSocketFactory,"<init>","()V")=>Self::Empty,
    (SslSocket|SslServerSocket,"<init>","()V")=>Self::SocketInit(socket::Op::Init(class==SslServerSocket,0)),
    (SslServerSocket,"<init>","(I)V")=>Self::SocketInit(socket::Op::Init(true,1)),
    (SslServerSocket,"<init>","(II)V")=>Self::SocketInit(socket::Op::Init(true,2)),
    (SslServerSocket,"<init>","(IILjava/net/InetAddress;)V")=>Self::SocketInit(socket::Op::Init(true,3)),
    (SslSocket,"<init>","(Ljava/lang/String;I)V")=>Self::SocketInit(socket::Op::Init(false,2)),
    (SslSocket,"<init>","(Ljava/net/InetAddress;I)V")=>Self::SocketInit(socket::Op::InitInet { bind:false, resolve:false }),
    (SslSocket,"<init>","(Ljava/lang/String;ILjava/net/InetAddress;I)V"|"(Ljava/net/InetAddress;ILjava/net/InetAddress;I)V")=>Self::SocketInit(socket::Op::InitInet { bind:true, resolve:descriptor.starts_with("(Ljava/lang/String;") }),
    (SslEngine|SslSocket|SslServerSocket,"getEnableSessionCreation","()Z")=>Self::Abstract,
    (SslEngine|SslSocket|SslServerSocket,"setEnableSessionCreation","(Z)V")=>Self::Abstract,
    (SslEngineImpl|SslSocketImpl|SslServerSocketImpl,"getEnableSessionCreation","()Z")=>Self::SessionCreation(class,false),
    (SslEngineImpl|SslSocketImpl|SslServerSocketImpl,"setEnableSessionCreation","(Z)V")=>Self::SessionCreation(class,true),
    (KeyManagerSpi|TrustManagerSpi,"engineInit",MANAGER_INIT)=>Self::Abstract,
    (KeyManagerSpi,"engineInit","(Ljava/security/KeyStore;[C)V")=>Self::Abstract,
    (KeyManagerSpi,"engineGetKeyManagers","()[Ljavax/net/ssl/KeyManager;")=>Self::Abstract,
    (TrustManagerSpi,"engineInit","(Ljava/security/KeyStore;)V")=>Self::Abstract,
    (TrustManagerSpi,"engineGetTrustManagers","()[Ljavax/net/ssl/TrustManager;")=>Self::Abstract,
    (SslContextSpi,"engineInit","([Ljavax/net/ssl/KeyManager;[Ljavax/net/ssl/TrustManager;Ljava/security/SecureRandom;)V")=>Self::Abstract,
    (SslContextSpi,"engineGetSocketFactory",SOCKET_FACTORY)=>Self::Abstract,
    (SslContextSpi,"engineGetServerSocketFactory","()Ljavax/net/ssl/SSLServerSocketFactory;")=>Self::Abstract,
    (SslContextSpi,"engineCreateSSLEngine","()Ljavax/net/ssl/SSLEngine;"|"(Ljava/lang/String;I)Ljavax/net/ssl/SSLEngine;")=>Self::Abstract,
    (SslContextSpi,"engineGetClientSessionContext"|"engineGetServerSessionContext","()Ljavax/net/ssl/SSLSessionContext;")=>Self::Abstract,
    (SslContextSpi,"engineGetDefaultSSLParameters"|"engineGetSupportedSSLParameters",PARAMETERS)=>Self::Parameters(name=="engineGetSupportedSSLParameters"),
    (KeyStoreBuilderParams,"<init>","(Ljava/security/KeyStore$Builder;)V"|"(Ljava/util/List;)V")=>Self::Builders(descriptor=="(Ljava/util/List;)V"),
    (KeyStoreBuilderParams,"getParameters","()Ljava/util/List;")=>Self::Read(0),
    (HttpsConnection,"<init>","(Ljava/net/URL;)V")=>Self::HttpsInit,
    (HttpsConnection,"getSSLSession","()Ljava/util/Optional;")=>Self::HttpsSession,
    (HttpsConnection,"getPeerPrincipal"|"getLocalPrincipal",PRINCIPAL)=>Self::Principal(name=="getPeerPrincipal"),
    (HttpsConnection,"getServerCertificates"|"getLocalCertificates",CERTIFICATES)=>Self::Abstract,
    (HttpsConnection,"getCipherSuite",STRING)=>Self::Abstract,
    (HttpsConnection,"getDefaultHostnameVerifier","()Ljavax/net/ssl/HostnameVerifier;")=>Self::Default(false,false),
    (HttpsConnection,"getDefaultSSLSocketFactory",SOCKET_FACTORY)=>Self::Default(true,false),
    (HttpsConnection,"setDefaultHostnameVerifier","(Ljavax/net/ssl/HostnameVerifier;)V")=>Self::Default(false,true),
    (HttpsConnection,"setDefaultSSLSocketFactory","(Ljavax/net/ssl/SSLSocketFactory;)V")=>Self::Default(true,true),
    (HttpsConnection,"getHostnameVerifier","()Ljavax/net/ssl/HostnameVerifier;")=>Self::Read(VERIFIER),
    (HttpsConnection,"getSSLSocketFactory",SOCKET_FACTORY)=>Self::Read(FACTORY),
    (HttpsConnection,"setHostnameVerifier","(Ljavax/net/ssl/HostnameVerifier;)V")=>Self::Set(false),
    (HttpsConnection,"setSSLSocketFactory","(Ljavax/net/ssl/SSLSocketFactory;)V")=>Self::Set(true),
    (DefaultVerifier,"verify","(Ljava/lang/String;Ljavax/net/ssl/SSLSession;)Z")=>Self::Verify,
    (HostnameVerifier,"verify","(Ljava/lang/String;Ljavax/net/ssl/SSLSession;)Z")=>Self::Abstract,
    (HandshakeListener,"handshakeCompleted",COMPLETE)=>Self::Abstract,
    (HandshakeEvent,"<init>","(Ljavax/net/ssl/SSLSocket;Ljavax/net/ssl/SSLSession;)V")=>Self::Init,
    (HandshakeEvent,"getSocket","()Ljavax/net/ssl/SSLSocket;")=>Self::Read(0),
    (HandshakeEvent,"getSession",GET_SESSION)=>Self::Read(1),
    (HandshakeEvent,"getCipherSuite",STRING)=>Self::Delegate("getCipherSuite",STRING),
    (HandshakeEvent,"getLocalCertificates",CERTIFICATES)=>Self::Delegate("getLocalCertificates",CERTIFICATES),
    (HandshakeEvent,"getPeerCertificates",CERTIFICATES)=>Self::Delegate("getPeerCertificates",CERTIFICATES),
    (HandshakeEvent,"getPeerCertificateChain",LEGACY)=>Self::Delegate("getPeerCertificateChain",LEGACY),
    (HandshakeEvent,"getPeerPrincipal",PRINCIPAL)=>Self::Delegate("getPeerPrincipal",PRINCIPAL),
    (HandshakeEvent,"getLocalPrincipal",PRINCIPAL)=>Self::Delegate("getLocalPrincipal",PRINCIPAL),
    (SslSession,"getPeerCertificateChain",LEGACY)=>Self::Legacy,
    (SslSocket,"addHandshakeCompletedListener"|"removeHandshakeCompletedListener",LISTENER)=>Self::Abstract,
    (SslSocketImpl,"addHandshakeCompletedListener"|"removeHandshakeCompletedListener",LISTENER)=>Self::Listener(name.starts_with("add")),
    }
    pub(super) fn flags(self, owner: Class) -> u16 {
        match self {
            Self::Abstract if matches!(owner, KeyManagerSpi | TrustManagerSpi | SslContextSpi) => {
                PROTECTED | ABSTRACT
            }
            Self::Abstract => PUBLIC | ABSTRACT,
            Self::Default(..) => PUBLIC | STATIC,
            Self::Empty if owner == SslServerSocketFactory => PROTECTED,
            Self::Parameters(_) | Self::HttpsInit | Self::SocketInit(..) => PROTECTED,
            _ => PUBLIC,
        }
    }
    pub(super) fn emit<R: Read + Seek>(
        self,
        id: u32,
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::HttpsInit => {
                let parent = crate::java::classfile::MethodRef {
                    class: Builtin::HttpUrlConnection.name().into(),
                    name: "<init>".into(),
                    descriptor: "(Ljava/net/URL;)V".into(),
                };
                let base = l.classes.load_builtin(Builtin::HttpUrlConnection);
                let ctor = l
                    .construct(id, &parent, base, id)?
                    .expect("HttpURLConnection constructor");
                c.extend([LocalGet(0), LocalGet(1), Call(ctor)]);
                for (slot, name, desc) in [
                    (
                        VERIFIER,
                        "getDefaultHostnameVerifier",
                        "()Ljavax/net/ssl/HostnameVerifier;",
                    ),
                    (FACTORY, "getDefaultSSLSocketFactory", SOCKET_FACTORY),
                ] {
                    set_field(id, slot, [Call(static_call(id, HTTPS, name, desc, l)?)], c);
                }
            }
            Self::Default(factory, false) => {
                let slot = l.https_default(factory);
                c.extend([GlobalGet(slot), RefIsNull, If(E)]);
                if factory {
                    c.push(Call(static_call(
                        id,
                        Builtin::Crypto(SslSocketFactory),
                        "getDefault",
                        "()Ljavax/net/SocketFactory;",
                        l,
                    )?));
                } else {
                    c.push(StructNewDefault(
                        l.builtin_instance(Builtin::Crypto(DefaultVerifier)),
                    ));
                }
                c.extend([GlobalSet(slot), End, GlobalGet(slot)]);
            }
            Self::Default(factory, true) | Self::Set(factory) => {
                let default = matches!(self, Self::Default(..));
                let arg = u32::from(!default);
                let kind = if factory {
                    "SSLSocketFactory"
                } else {
                    "HostnameVerifier"
                };
                let prefix = if default { "no default " } else { "no " };
                c.extend([LocalGet(arg), RefIsNull, If(E)]);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::IllegalArgumentException),
                    Call(crate::wasm::bytecode::concat::word(
                        &format!("{prefix}{kind} specified"),
                        l,
                    )),
                    c,
                );
                c.push(End);
                if default {
                    c.extend([LocalGet(arg), GlobalSet(l.https_default(factory))]);
                } else {
                    if factory {
                        let live = l.classes.load_builtin(Builtin::LiveHttpsUrlConnection);
                        c.extend([LocalGet(0), RefTestNonNull(HeapType::Concrete(live)), If(E)]);
                        let implementation = instance(SslSocketFactoryImpl, l);
                        c.extend([LocalGet(arg), RefTestNonNull(HeapType::Concrete(implementation)), I32Eqz]);
                        fail_if(Builtin::UnsupportedOperationException, l, c);
                        field(live, crate::wasm::bytecode::resource::HTTP_URL_STATE, 0, c);
                        c.push(RefAsNonNull);
                        field(implementation, 0, arg, c);
                        let context = instance(SslContext, l);
                        c.extend([cast(context), StructGet { struct_type_index: context, field_index: 0 },
                            Call(l.import(Import::ConfigureHttpUrlTls)), I32Eqz]);
                        fail_if(Builtin::IllegalStateException, l, c);
                        c.push(End);
                    }
                    set_field(
                        id,
                        if factory { FACTORY } else { VERIFIER },
                        [LocalGet(arg)],
                        c,
                    );
                }
            }
            Self::Verify => c.push(I32Const(0)),
            Self::HttpsSession => c.push(Call(static_call(
                id,
                Builtin::Http(crate::wasm::bytecode::http::Class::Optional),
                "empty",
                "()Ljava/util/Optional;",
                l,
            )?)),
            Self::Principal(peer) => {
                let name = if peer {
                    "getServerCertificates"
                } else {
                    "getLocalCertificates"
                };
                c.extend([
                    LocalGet(0),
                    Call(virtual_call(HTTPS, name, CERTIFICATES, l)?),
                    LocalSet(1),
                ]);
                if !peer {
                    c.extend([
                        LocalGet(1),
                        RefIsNull,
                        If(E),
                        RefNull(crate::wasm::bytecode::link::NULL_REF),
                        Return,
                        End,
                    ]);
                }
                nonnull(1, l, c);
                l.classes.load("[Ljava/security/cert/Certificate;")?;
                let storage = l.classes.reference_array().expect("reference storage");
                c.extend([LocalGet(1), cast(storage), ArrayLen, I32Eqz, If(E)]);
                throw(Builtin::ArrayIndexOutOfBoundsException, l, c);
                c.extend([
                    End,
                    LocalGet(1),
                    cast(storage),
                    I32Const(0),
                    ArrayGet(storage),
                ]);
                let cert = l.classes.load_builtin(Builtin::Crypto(X509Certificate));
                l.checked_cast(cert, 1, c);
                c.push(Call(virtual_call(
                    Builtin::Crypto(X509Certificate),
                    "getSubjectX500Principal",
                    "()Ljavax/security/auth/x500/X500Principal;",
                    l,
                )?));
                return Ok(vec![PAYLOAD]);
            }
            Self::SocketInit(op) => {
                // JSSE subclasses supply TLS themselves. Their base constructors
                // initialize just the transport, including any local bind.
                let owner = if matches!(op, socket::Op::Init(true, _)) { ServerSocket } else { Socket };
                return op.emit(id, owner, l, c);
            }
            Self::SessionCreation(owner, write) => {
                let slot = match owner {
                    SslSocketImpl => SOCKET_CREATION,
                    SslServerSocketImpl => SERVER_CREATION,
                    SslEngineImpl => ENGINE_CREATION,
                    _ => unreachable!(),
                };
                if write {
                    native(id, c);
                    if owner == SslEngineImpl {
                        c.extend([I32Const(jca::ENGINE_SET_SESSION_CREATION), LocalGet(1), I32Add,
                            Call(l.import(Import::TlsEngineControl))]);
                    } else {
                        c.extend([I32Const(crate::wasm::archive_runtime::socket::SET_SESSION_CREATION),
                            LocalGet(1), Call(l.import(Import::SocketControl))]);
                    }
                    c.push(Drop);
                    set_field(id, slot, [LocalGet(1)], c);
                } else {
                    field(id, slot, 0, c);
                }
            }
            Self::Empty => {}
            Self::Abstract => c.push(Unreachable),
            Self::Init => {
                c.extend([LocalGet(1), RefIsNull, If(E)]);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::IllegalArgumentException),
                    literal("null source", l),
                    c,
                );
                c.push(End);
                set_field(id, 0, [LocalGet(1)], c);
                set_field(id, 1, [LocalGet(2)], c);
            }
            Self::Read(i) => field(id, i, 0, c),
            Self::Delegate(name, desc) => {
                field(id, 1, 0, c);
                c.push(Call(virtual_call(
                    Builtin::Crypto(SslSession),
                    name,
                    desc,
                    l,
                )?));
            }
            Self::Legacy => {
                exceptions::throw_new_with_message(
                    l.exception(Builtin::UnsupportedOperationException),
                    literal(
                        "This method is deprecated and marked for removal. Use the getPeerCertificates() method instead.",
                        l,
                    ),
                    c,
                );
            }
            Self::Listener(add) => {
                nonnull_with(1, Builtin::IllegalArgumentException, l, c);
                field(id, LISTENERS, 0, c);
                c.extend([LocalTee(2), RefIsNull]);
                if add {
                    let (ty, ctor) = collections::constructor(id, LIST, "()V", l)?;
                    c.extend([If(E), StructNewDefault(ty), LocalTee(2), Call(ctor)]);
                    set_field(id, LISTENERS, [LocalGet(2)], c);
                    c.extend([
                        End,
                        LocalGet(2),
                        LocalGet(1),
                        Call(virtual_call(LIST, "contains", "(Ljava/lang/Object;)Z", l)?),
                        I32Eqz,
                        If(E),
                        LocalGet(2),
                        LocalGet(1),
                        Call(virtual_call(LIST, "add", "(Ljava/lang/Object;)Z", l)?),
                        Drop,
                        End,
                    ]);
                } else {
                    fail_if(Builtin::IllegalArgumentException, l, c);
                    c.extend([
                        LocalGet(2),
                        LocalGet(1),
                        Call(virtual_call(LIST, "remove", "(Ljava/lang/Object;)Z", l)?),
                        I32Eqz,
                    ]);
                    fail_if(Builtin::IllegalArgumentException, l, c);
                }
                return Ok(vec![PAYLOAD]);
            }
            Self::Builders(many) => {
                nonnull(1, l, c);
                let collections = Builtin::Collections(C::Collections);
                if many {
                    c.extend([
                        LocalGet(1),
                        Call(virtual_call(
                            Builtin::Collections(C::List),
                            "isEmpty",
                            "()Z",
                            l,
                        )?),
                    ]);
                    fail_if(Builtin::IllegalArgumentException, l, c);
                    let (ty, ctor) =
                        collections::constructor(id, LIST, "(Ljava/util/Collection;)V", l)?;
                    c.extend([StructNewDefault(ty), LocalTee(2), LocalGet(1), Call(ctor)]);
                    set_field(
                        id,
                        0,
                        [
                            LocalGet(2),
                            Call(static_call(
                                id,
                                collections,
                                "unmodifiableList",
                                "(Ljava/util/List;)Ljava/util/List;",
                                l,
                            )?),
                        ],
                        c,
                    );
                    return Ok(vec![PAYLOAD]);
                } else {
                    set_field(
                        id,
                        0,
                        [
                            LocalGet(1),
                            Call(static_call(
                                id,
                                collections,
                                "singletonList",
                                "(Ljava/lang/Object;)Ljava/util/List;",
                                l,
                            )?),
                        ],
                        c,
                    );
                }
            }
            Self::Parameters(supported) => {
                let get = crate::wasm::bytecode::documents::virtual_call_from(
                    id, Builtin::Crypto(SslContextSpi),
                    "engineGetSocketFactory",
                    SOCKET_FACTORY,
                    l,
                )?;
                let socket = virtual_call(
                    Builtin::Crypto(SslSocketFactory),
                    "createSocket",
                    "()Ljava/net/Socket;",
                    l,
                )?;
                c.push(Block(E));
                exceptions::open_catch(c);
                c.extend([LocalGet(0), Call(get), Call(socket), LocalSet(1), Br(2)]);
                exceptions::close_catch(c);
                c.extend([
                    LocalTee(1),
                    RefTestNonNull(HeapType::Concrete(l.exception(Builtin::IOException))),
                    I32Eqz,
                    If(E),
                    LocalGet(1),
                    Throw(exceptions::TAG),
                    End,
                ]);
                c.extend(exceptions::new_throwable(
                    l.exception(Builtin::UnsupportedOperationException),
                    LocalGet(1),
                    literal("Could not obtain parameters", l),
                    true,
                ));
                c.extend([
                    Throw(exceptions::TAG),
                    End,
                    LocalGet(1),
                    Call(virtual_call(SOCKET, "getSSLParameters", PARAMETERS, l)?),
                    LocalSet(2),
                ]);
                if supported {
                    for (getter, setter) in [
                        ("getSupportedCipherSuites", "setCipherSuites"),
                        ("getSupportedProtocols", "setProtocols"),
                    ] {
                        c.extend([
                            LocalGet(2),
                            LocalGet(1),
                            Call(virtual_call(SOCKET, getter, PROTOCOLS, l)?),
                            Call(virtual_call(
                                Builtin::Crypto(SslParameters),
                                setter,
                                "([Ljava/lang/String;)V",
                                l,
                            )?),
                        ]);
                    }
                }
                c.push(LocalGet(2));
                return Ok(vec![PAYLOAD; 2]);
            }
        }
        Ok(vec![])
    }
}

// The native handshake may finish in startHandshake, getSession, or the
// first read/write. Publish once before recursive getSession or callbacks.
// The callback list is snapshotted to permit removal from within listeners.
pub(super) fn notify<R: Read + Seek>(
    socket: u32,
    receiver: u32,
    snapshot: u32,
    event: u32,
    index: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let arr = l.classes.load("[Ljava/lang/Object;")?;
    let done = index + 1; // the handshake stage is no longer needed
    c.extend([
        Block(E),
        LocalGet(receiver),
        RefTestNonNull(HeapType::Concrete(socket)),
        I32Eqz,
        BrIf(0),
    ]);
    field(socket, PUBLISHED, receiver, c);
    c.push(BrIf(0));
    field(socket, LISTENERS, receiver, c);
    c.extend([LocalTee(snapshot), RefIsNull, BrIf(0)]);
    field(socket, 0, receiver, c);
    c.extend([
        RefAsNonNull,
        I32Const(0),
        Call(l.import(Import::SocketHandshakeSession)),
        Drop,
        I32Const(jca::SESSION_ESTABLISHED),
        I32Ne,
        BrIf(0),
        LocalGet(receiver),
        cast(socket),
        I32Const(1),
        StructSet {
            struct_type_index: socket,
            field_index: PUBLISHED,
        },
        LocalGet(snapshot),
        Call(virtual_call(LIST, "toArray", "()[Ljava/lang/Object;", l)?),
        LocalSet(snapshot),
        LocalGet(receiver),
        LocalGet(receiver),
        Call(virtual_call(SOCKET, "getSession", GET_SESSION, l)?),
        StructNew(instance(HandshakeEvent, l)),
        LocalSet(event),
        I32Const(0),
        LocalSet(done),
        Loop(E),
        LocalGet(done),
        LocalGet(snapshot),
        cast(arr),
        ArrayLen,
        I32GeU,
        BrIf(1),
    ]);
    c.push(Block(E));
    exceptions::open_catch(c);
    c.extend([
        LocalGet(snapshot),
        cast(arr),
        LocalGet(done),
        ArrayGet(arr),
        LocalGet(event),
        Call(virtual_call(
            Builtin::Crypto(HandshakeListener),
            "handshakeCompleted",
            COMPLETE,
            l,
        )?),
        Br(2),
    ]);
    exceptions::close_catch(c);
    c.extend([
        Drop,
        End,
        LocalGet(done),
        I32Const(1),
        I32Add,
        LocalSet(done),
        Br(0),
        End,
        End,
    ]);
    Ok(())
}
