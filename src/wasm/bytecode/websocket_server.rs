//! Server endpoint metadata and handshaking policies. Endpoint instances,
//! user properties and negotiated extensions remain ordinary guest objects.
mod registration;
use super::{
    Body,
    collections::Class as C,
    concat,
    documents::{field, nonnull, virtual_call},
    exceptions::{self, Builtin, PAYLOAD},
    instant::static_call,
    link::{Linker, NULL_REF},
    websocket,
};
use crate::java::classfile::{ABSTRACT, FINAL, INTERFACE, MethodRef, PUBLIC, STATIC};
use anyhow::Result;
use std::io::{Read, Seek};
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Class {
    HandshakeRequest,
    ServerApplicationConfig,
    Container,
    ServerContainer,
    ServerEndpointConfig,
    Builder,
    Configurator,
    Config,
}
use Class::*;
impl Class {
    pub const ALL: &[Self] = &[
        HandshakeRequest,
        ServerApplicationConfig,
        Container,
        ServerContainer,
        ServerEndpointConfig,
        Builder,
        Configurator,
        Config,
    ];
    pub fn name(self) -> &'static str {
        match self {
            HandshakeRequest => "jakarta/websocket/server/HandshakeRequest",
            ServerApplicationConfig => "jakarta/websocket/server/ServerApplicationConfig",
            Container => "unjw/internal/WebSocketServerContainer",
            ServerContainer => "jakarta/websocket/server/ServerContainer",
            ServerEndpointConfig => "jakarta/websocket/server/ServerEndpointConfig",
            Builder => "jakarta/websocket/server/ServerEndpointConfig$Builder",
            Configurator => "jakarta/websocket/server/ServerEndpointConfig$Configurator",
            Config => "jakarta/websocket/server/DefaultServerEndpointConfig",
        }
    }
    pub fn access(self) -> u16 {
        match self {
            Builder => PUBLIC | FINAL,
            Configurator => PUBLIC,
            Config | Container => FINAL,
            _ => PUBLIC | INTERFACE | ABSTRACT,
        }
    }
    pub fn parent(self) -> Builtin {
        match self {
            Container => Builtin::WebSocket(websocket::Class::ClientContainer),
            _ => Builtin::Object,
        }
    }
    pub fn interfaces(self) -> Vec<Builtin> {
        match self {
            Container => vec![Builtin::WebSocketServer(ServerContainer)],
            ServerContainer => vec![Builtin::WebSocket(websocket::Class::WebSocketContainer)],
            ServerEndpointConfig => vec![Builtin::WebSocket(websocket::Class::EndpointConfig)],
            Config => vec![Builtin::WebSocketServer(ServerEndpointConfig)],
            _ => vec![],
        }
    }
    pub fn fields(self) -> &'static [ValType] {
        match self {
            Container => &[PAYLOAD],
            Builder => &[PAYLOAD; 7],
            Config => &[PAYLOAD; 8],
            _ => &[],
        }
    }
}

const TEXT: &str = "()Ljava/lang/String;";
const LIST: &str = "()Ljava/util/List;";
const MAP: &str = "()Ljava/util/Map;";
const SET: &str = "(Ljava/util/Set;)Ljava/util/Set;";
const GET_CONFIGURATOR: &str = "()Ljakarta/websocket/server/ServerEndpointConfig$Configurator;";
const WITH_LIST: &str = "(Ljava/util/List;)Ljakarta/websocket/server/ServerEndpointConfig$Builder;";
const CONFIGURATOR: Builtin = Builtin::WebSocketServer(Configurator);
const COLLECTIONS: Builtin = Builtin::Collections(C::Collections);
const L: Builtin = Builtin::Collections(C::List);
const EMPTY: BlockType = BlockType::Empty;
use crate::wasm::bytecode::Code;
const ENDPOINT: u32 = 0;
const PATH: u32 = 1;
const ENCODERS: u32 = 2;
const DECODERS: u32 = 3;
const PROTOCOLS: u32 = 4;
const EXTENSIONS: u32 = 5;
const POLICY: u32 = 6;
const PROPERTIES: u32 = 7;

pub(super) fn checked_exceptions(
    owner: &str,
    name: &str,
    _descriptor: &str,
) -> Option<&'static [&'static str]> {
    match (owner, name) {
        ("jakarta/websocket/server/ServerContainer", "addEndpoint") => {
            Some(&["jakarta/websocket/DeploymentException"])
        }
        ("jakarta/websocket/server/ServerContainer", "upgradeHttpToWebSocket") => Some(&[
            "java/io/IOException",
            "jakarta/websocket/DeploymentException",
        ]),
        ("jakarta/websocket/server/ServerEndpointConfig$Configurator", "getEndpointInstance") => {
            Some(&["java/lang/InstantiationException"])
        }
        _ => None,
    }
}

#[derive(Clone, Copy)]
pub(super) enum Method {
    Abstract,
    Add(bool),
    Upgrade,
    Create,
    Build,
    Set(u32),
    Read(u32),
    Empty,
    Default,
    Protocol,
    Extensions,
    Origin,
    Instance,
}
impl Method {
    runtime_methods! {
        [pub(super) fn] class,name,descriptor=>Self;
        (HandshakeRequest,"getHeaders"|"getParameterMap",MAP)=>Self::Abstract,
        (HandshakeRequest,"getUserPrincipal","()Ljava/security/Principal;")=>Self::Abstract,
        (HandshakeRequest,"getRequestURI","()Ljava/net/URI;")=>Self::Abstract,
        (HandshakeRequest,"isUserInRole","(Ljava/lang/String;)Z")=>Self::Abstract,
        (HandshakeRequest,"getHttpSession","()Ljava/lang/Object;")=>Self::Abstract,
        (HandshakeRequest,"getQueryString",TEXT)=>Self::Abstract,
        (ServerApplicationConfig,"getEndpointConfigs"|"getAnnotatedEndpointClasses",SET)=>Self::Abstract,
        (Container,"addEndpoint","(Ljava/lang/Class;)V")=>Self::Add(true),
        (Container,"addEndpoint","(Ljakarta/websocket/server/ServerEndpointConfig;)V")=>Self::Add(false),
        (Container,"upgradeHttpToWebSocket","(Ljava/lang/Object;Ljava/lang/Object;Ljakarta/websocket/server/ServerEndpointConfig;Ljava/util/Map;)V")=>Self::Upgrade,
        (ServerContainer,"addEndpoint","(Ljava/lang/Class;)V"|"(Ljakarta/websocket/server/ServerEndpointConfig;)V")=>Self::Abstract,
        (ServerContainer,"upgradeHttpToWebSocket","(Ljava/lang/Object;Ljava/lang/Object;Ljakarta/websocket/server/ServerEndpointConfig;Ljava/util/Map;)V")=>Self::Abstract,
        (ServerEndpointConfig,"getEndpointClass","()Ljava/lang/Class;")=>Self::Abstract,
        (ServerEndpointConfig,"getPath",TEXT)=>Self::Abstract,
        (ServerEndpointConfig,"getSubprotocols"|"getExtensions",LIST)=>Self::Abstract,
        (ServerEndpointConfig,"getConfigurator",GET_CONFIGURATOR)=>Self::Abstract,
        (Builder,"create","(Ljava/lang/Class;Ljava/lang/String;)Ljakarta/websocket/server/ServerEndpointConfig$Builder;")=>Self::Create,
        (Builder,"build","()Ljakarta/websocket/server/ServerEndpointConfig;")=>Self::Build,
        (Builder,"encoders",WITH_LIST)=>Self::Set(ENCODERS),
        (Builder,"decoders",WITH_LIST)=>Self::Set(DECODERS),
        (Builder,"subprotocols",WITH_LIST)=>Self::Set(PROTOCOLS),
        (Builder,"extensions",WITH_LIST)=>Self::Set(EXTENSIONS),
        (Builder,"configurator","(Ljakarta/websocket/server/ServerEndpointConfig$Configurator;)Ljakarta/websocket/server/ServerEndpointConfig$Builder;")=>Self::Set(POLICY),
        (Config,"getEndpointClass","()Ljava/lang/Class;")=>Self::Read(ENDPOINT),
        (Config,"getPath",TEXT)=>Self::Read(PATH),
        (Config,"getSubprotocols",LIST)=>Self::Read(PROTOCOLS),
        (Config,"getExtensions",LIST)=>Self::Read(EXTENSIONS),
        (Config,"getEncoders",LIST)=>Self::Read(ENCODERS),
        (Config,"getDecoders",LIST)=>Self::Read(DECODERS),
        (Config,"getConfigurator",GET_CONFIGURATOR)=>Self::Read(POLICY),
        (Config,"getUserProperties",MAP)=>Self::Read(PROPERTIES),
        (Configurator,"<init>","()V")=>Self::Empty,
        (Configurator,"getContainerDefaultConfigurator",GET_CONFIGURATOR)=>Self::Default,
        (Configurator,"getNegotiatedSubprotocol","(Ljava/util/List;Ljava/util/List;)Ljava/lang/String;")=>Self::Protocol,
        (Configurator,"getNegotiatedExtensions","(Ljava/util/List;Ljava/util/List;)Ljava/util/List;")=>Self::Extensions,
        (Configurator,"checkOrigin","(Ljava/lang/String;)Z")=>Self::Origin,
        (Configurator,"modifyHandshake","(Ljakarta/websocket/server/ServerEndpointConfig;Ljakarta/websocket/server/HandshakeRequest;Ljakarta/websocket/HandshakeResponse;)V")=>Self::Empty,
        (Configurator,"getEndpointInstance","(Ljava/lang/Class;)Ljava/lang/Object;")=>Self::Instance,
    }
    pub fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(class, name, descriptor)
    }
    pub fn signatures(class: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(class)
    }
    pub fn access(self) -> u16 {
        match self {
            Self::Abstract => PUBLIC | ABSTRACT,
            Self::Create => PUBLIC | STATIC,
            _ => PUBLIC,
        }
    }

    pub fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        mut code: Code,
    ) -> Result<Body> {
        use W::*;
        let c = &mut code;
        let mut locals = vec![];
        match self {
            Self::Abstract => c.push(Unreachable),
            Self::Add(annotated) => locals = registration::add(class, annotated, l, c)?,
            Self::Upgrade => c.extend(exceptions::throw_new(l.exception(Builtin::UnsupportedOperationException))),
            Self::Empty => {}
            Self::Origin => c.push(I32Const(1)),
            Self::Read(slot) => field(class, slot, 0, c),
            Self::Default => default_policy(l, c),
            Self::Create => {
                c.extend([LocalGet(0), RefIsNull, If(EMPTY)]);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::IllegalArgumentException),
                    Call(concat::word("endpointClass cannot be null", l)),
                    c,
                );
                c.extend([
                    End,
                    LocalGet(1),
                    RefIsNull,
                    If(BlockType::Result(ValType::I32)),
                    I32Const(1),
                    Else,
                    LocalGet(1),
                    Call(concat::word("/", l)),
                    Call(virtual_call(
                        Builtin::String,
                        "startsWith",
                        "(Ljava/lang/String;)Z",
                        l,
                    )?),
                    I32Eqz,
                    End,
                    If(EMPTY),
                ]);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::IllegalStateException),
                    Call(concat::word("Path cannot be null and must begin with /", l)),
                    c,
                );
                c.extend([End, LocalGet(0), LocalGet(1)]);
                let empty = static_call(class, COLLECTIONS, "emptyList", LIST, l)?;
                for _ in ENCODERS..=EXTENSIONS {
                    c.push(Call(empty));
                }
                c.extend([
                    RefNull(NULL_REF),
                    StructNew(l.builtin_instance(Builtin::WebSocketServer(Builder))),
                ]);
            }
            Self::Set(slot) => {
                c.extend([LocalGet(0), RefCastNonNull(HeapType::Concrete(class))]);
                if slot == POLICY {
                    c.push(LocalGet(1));
                } else {
                    c.extend([
                        LocalGet(1),
                        RefIsNull,
                        If(BlockType::Result(PAYLOAD)),
                        Call(static_call(class, COLLECTIONS, "emptyList", LIST, l)?),
                        Else,
                        LocalGet(1),
                        End,
                    ]);
                }
                c.extend([
                    StructSet {
                        struct_type_index: class,
                        field_index: slot,
                    },
                    LocalGet(0),
                ]);
            }
            Self::Build => {
                locals.push(PAYLOAD);
                field(class, ENDPOINT, 0, c);
                field(class, PATH, 0, c);
                // The API exposes read-only views of the supplied lists. Reusing
                // the builder must not share the endpoint's mutable property map.
                let readonly = static_call(
                    class,
                    COLLECTIONS,
                    "unmodifiableList",
                    "(Ljava/util/List;)Ljava/util/List;",
                    l,
                )?;
                for i in ENCODERS..=EXTENSIONS {
                    field(class, i, 0, c);
                    c.push(Call(readonly));
                }
                field(class, POLICY, 0, c);
                c.extend([RefIsNull, If(BlockType::Result(PAYLOAD))]);
                default_policy(l, c);
                c.push(Else);
                field(class, POLICY, 0, c);
                c.push(End);
                collection(C::HashMap, class, 1, l, c)?;
                c.extend([
                    LocalGet(1),
                    StructNew(l.builtin_instance(Builtin::WebSocketServer(Config))),
                ]);
            }
            Self::Instance => {
                locals.push(PAYLOAD);
                nonnull(1, l, c);
                exceptions::open_catch(c);
                c.extend([
                    LocalGet(1),
                    Call(virtual_call(
                        Builtin::Class,
                        "newInstance",
                        "()Ljava/lang/Object;",
                        l,
                    )?),
                    Return,
                ]);
                exceptions::close_catch(c);
                c.extend([
                    LocalTee(2),
                    RefTestNonNull(HeapType::Concrete(
                        l.exception(Builtin::IllegalAccessException),
                    )),
                    If(EMPTY),
                ]);
                c.extend(exceptions::new_throwable(
                    l.exception(Builtin::InstantiationException),
                    LocalGet(2),
                    RefNull(NULL_REF),
                    true,
                ));
                c.extend([
                    Throw(exceptions::TAG),
                    End,
                    LocalGet(2),
                    Throw(exceptions::TAG),
                ]);
            }
            Self::Protocol | Self::Extensions => {
                locals = negotiate(matches!(self, Self::Extensions), class, l, c)?;
            }
        }
        c.push(End);
        Ok(Body::new(locals, code))
    }
}

fn default_policy<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) {
    use W::*;
    let id = l.builtin_instance(CONFIGURATOR);
    let global = l.builtin_global(
        "jakarta/websocket/server/defaultConfigurator",
        super::Value::Ref(id),
    );
    c.extend([
        GlobalGet(global),
        RefIsNull,
        If(EMPTY),
        StructNewDefault(id),
        GlobalSet(global),
        End,
        GlobalGet(global),
    ]);
}

fn collection<R: Read + Seek>(
    kind: C,
    class: u32,
    slot: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let owner = Builtin::Collections(kind);
    let id = l.builtin_instance(owner);
    let init = MethodRef {
        class: owner.name().into(),
        name: "<init>".into(),
        descriptor: "()V".into(),
    };
    let ctor = l
        .construct(class, &init, id, id)?
        .expect("collection no-arg constructor");
    c.extend([W::StructNewDefault(id), W::LocalTee(slot), W::Call(ctor)]);
    Ok(())
}

// Select the first supported protocol in client preference order. For
// extensions retain the requested parameter objects when names match.
fn negotiate<R: Read + Seek>(
    extensions: bool,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    use W::*;
    const I: u32 = 3;
    const ITEM: u32 = 4;
    const J: u32 = 5;
    const RESULT: u32 = 6;
    let size = virtual_call(L, "size", "()I", l)?;
    let get = virtual_call(L, "get", "(I)Ljava/lang/Object;", l)?;
    if extensions {
        collection(C::ArrayList, class, RESULT, l, c)?;
    }
    c.extend([
        Block(EMPTY),
        Loop(EMPTY),
        LocalGet(I),
        LocalGet(2),
        Call(size),
        I32GeU,
        BrIf(1),
        LocalGet(2),
        LocalGet(I),
        Call(get),
        LocalSet(ITEM),
    ]);
    if extensions {
        let name = virtual_call(
            Builtin::WebSocket(websocket::Class::Extension),
            "getName",
            TEXT,
            l,
        )?;
        c.extend([
            I32Const(0),
            LocalSet(J),
            Block(EMPTY),
            Loop(EMPTY),
            LocalGet(J),
            LocalGet(1),
            Call(size),
            I32GeU,
            BrIf(1),
            LocalGet(1),
            LocalGet(J),
            Call(get),
            Call(name),
            LocalGet(ITEM),
            Call(name),
            Call(virtual_call(
                Builtin::String,
                "equals",
                "(Ljava/lang/Object;)Z",
                l,
            )?),
            If(EMPTY),
            LocalGet(RESULT),
            LocalGet(ITEM),
            Call(virtual_call(L, "add", "(Ljava/lang/Object;)Z", l)?),
            Drop,
            Br(2),
            End,
            LocalGet(J),
            I32Const(1),
            I32Add,
            LocalSet(J),
            Br(0),
            End,
            End,
        ]);
    } else {
        c.extend([
            LocalGet(1),
            LocalGet(ITEM),
            Call(virtual_call(L, "contains", "(Ljava/lang/Object;)Z", l)?),
            If(EMPTY),
            LocalGet(ITEM),
            Return,
            End,
        ]);
    }
    c.extend([
        LocalGet(I),
        I32Const(1),
        I32Add,
        LocalSet(I),
        Br(0),
        End,
        End,
    ]);
    if extensions {
        c.push(LocalGet(RESULT));
    } else {
        c.push(Call(concat::word("", l)));
    }
    Ok(vec![ValType::I32, PAYLOAD, ValType::I32, PAYLOAD])
}
