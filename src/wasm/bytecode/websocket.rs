//! Jakarta WebSocket client contracts and guest-side value objects.
mod api;
mod client;
mod close;
mod config;
pub(super) use client::annotated::{Plan as ClientPlan, validate_server};
pub(super) use client::index::Index as ClientIndex;
pub(super) use client::defaults as container_defaults;
pub(super) fn server_classes<R: Read + Seek>(l: &mut Linker<R>) -> Vec<String> {
    client::index::plans(l).server.clone()
}

use super::{
    Body,
    collections::Class as Collection,
    concat,
    documents::{field, virtual_call},
    exceptions::{self, Builtin, PAYLOAD},
    instant::static_call,
    link::{Linker, NULL_REF},
};
use crate::java::classfile::{ABSTRACT, MethodRef};
use crate::wasm::bytecode::Code;
use Builtin::WebSocket as B;
use Class::*;
use W::*;
use anyhow::Result;
pub(super) use api::{CODES, Class};
use std::io::{Read, Seek};
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};
const E: BlockType = BlockType::Empty;

impl Class {
    pub fn fields(self) -> &'static [ValType] {
        match self {
            ClientSession => client::FIELDS,
            MessageStream | MessageWriter => client::stream::FIELDS,
            AnnotatedEndpoint => &[PAYLOAD, ValType::I32],
            AnnotatedPartial => &[PAYLOAD, ValType::I32, PAYLOAD],
            AnnotatedHandler => &[PAYLOAD, ValType::I32, PAYLOAD, ValType::I32, ValType::I64],
            BasicSender | ClientListener | HandshakeHeaders | PongData => &[PAYLOAD],
            AsyncSender => &[PAYLOAD, ValType::I64],
            SendCompletion => &[PAYLOAD, PAYLOAD],
            ClientContainer => &[
                ValType::I64,
                ValType::I64,
                ValType::I32,
                ValType::I32,
                ValType::I64,
                PAYLOAD,
            ],
            ClientEndpointConfigBuilder => &[PAYLOAD; 6],
            DefaultClientEndpointConfig => &[PAYLOAD; 7],
            SendResult => &[PAYLOAD, PAYLOAD, ValType::I32],
            CloseReason | DecodeException => &[PAYLOAD; 2],
            CustomCode => &[ValType::I32],
            SessionException | EncodeException => &[PAYLOAD],
            _ => &[],
        }
    }
}
#[derive(Clone, Copy)]
pub(super) struct Method(
    Class,
    &'static str,
    &'static str,
    u16,
    &'static [&'static str],
);
pub(super) fn checked_exceptions(
    owner: &str,
    name: &str,
    descriptor: &str,
) -> Option<&'static [&'static str]> {
    if !owner.starts_with("jakarta/websocket/") {
        return None;
    }
    api::METHODS
        .iter()
        .find(|m| m.0.name() == owner && m.1 == name && m.2 == descriptor)
        .map(|m| m.4)
}
impl Method {
    fn implements(class: Class, owner: Class) -> bool {
        match class {
            ClientContainer => owner == WebSocketContainer,
            ClientSession => matches!(owner, Session | ClientSession),
            AsyncSender => matches!(owner, RemoteEndpoint | RemoteEndpointAsync),
            AnnotatedHandler => owner == MessageHandlerWhole,
            AnnotatedPartial => owner == MessageHandlerPartial,
            HandshakeHeaders => owner == HandshakeResponse,
            PongData => owner == PongMessage,
            BasicSender => matches!(owner, RemoteEndpoint | RemoteEndpointBasic),
            _ => class == owner,
        }
    }
    pub fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        api::METHODS
            .iter()
            .find(|m| Self::implements(class, m.0) && m.1 == name && m.2 == descriptor)
            .copied()
            .map(|mut method| {
                if class != method.0 {
                    method.0 = class;
                    method.3 &= !ABSTRACT;
                }
                method
            })
    }
    pub fn signatures(class: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        api::METHODS
            .iter()
            .filter(move |m| Self::implements(class, m.0))
            .map(|m| (m.1, m.2))
    }
    pub fn access(self) -> u16 {
        self.3
    }
    pub fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        mut code: Code,
    ) -> Result<Body> {
        let Self(owner, name, desc, access, _) = self;
        let c = &mut code;
        let mut locals = vec![];
        let extra = exceptions::THROWABLE_FIELDS.len() as u32;
        match (owner, name) {
            _ if access & ABSTRACT != 0 => c.push(Unreachable),
            (ClientEndpointConfigBuilder | DefaultClientEndpointConfig, _) => {
                locals = config::emit(class, name, l, c)?
            }
            (AnnotatedEndpoint | AnnotatedHandler | AnnotatedPartial, _) => {
                locals = client::annotated::callback(class, name, owner == AnnotatedPartial, l, c)?
            }
            (MessageStream | MessageWriter, _) => {
                locals = client::stream::emit(class, owner == MessageWriter, name, desc, l, c)?
            }
            (ClientSession, _) => locals = client::session(class, name, desc, l, c)?,
            (BasicSender | AsyncSender, _) => locals = client::send(class, name, desc, l, c)?,
            (HandshakeHeaders, "getHeaders") | (PongData, "getApplicationData") => field(class, 0, 0, c),
            (VoidResult, "apply") => c.push(RefNull(NULL_REF)),
            (SendCompletion, "accept") => {
                field(class, 1, 0, c);
                field(class, 0, 0, c);
                c.extend([
                    LocalGet(2),
                    LocalGet(2),
                    RefIsNull,
                    StructNew(l.builtin_instance(B(SendResult))),
                    Call(virtual_call(
                        B(SendHandler),
                        "onResult",
                        "(Ljakarta/websocket/SendResult;)V",
                        l,
                    )?),
                ]);
            }
            (ClientListener, _) => locals = client::listen(class, name, l, c)?,
            (ClientContainer, _) => locals = client::container(class, name, desc, l, c)?,
            (ContainerProvider, "getWebSocketContainer") => locals = config::provider(class, l, c)?,
            (CloseReason | CloseReasonCloseCodes | CustomCode, _) => {
                close::emit(owner, class, name, l, c)?
            }
            (SendResult, "<init>") => {
                let session = desc.contains("Ljakarta/websocket/Session;");
                if session {
                    set(class, 0, LocalGet(1), c);
                }
                if desc.contains("Ljava/lang/Throwable;") {
                    set(class, 1, LocalGet(if session { 2 } else { 1 }), c);
                } else {
                    set(class, 2, I32Const(1), c);
                }
            }
            (SendResult, "getSession") => field(class, 0, 0, c),
            (SendResult, "getException") => field(class, 1, 0, c),
            (SendResult, "isOK") => field(class, 2, 0, c),
            (
                DeploymentException | SessionException | DecodeException | EncodeException,
                "<init>",
            ) => {
                let parent = l.classes.load_builtin(Builtin::Exception);
                let message = if matches!(owner, DecodeException | EncodeException) {
                    2
                } else {
                    1
                };
                let cause = desc.contains("Ljava/lang/Throwable;");
                let init = MethodRef {
                    class: Builtin::Exception.name().into(),
                    name: "<init>".into(),
                    descriptor: if cause {
                        "(Ljava/lang/String;Ljava/lang/Throwable;)V"
                    } else {
                        "(Ljava/lang/String;)V"
                    }
                    .into(),
                };
                c.extend([LocalGet(0), LocalGet(message)]);
                if cause {
                    c.push(LocalGet(message + 1));
                }
                c.push(Call(
                    l.construct(class, &init, parent, class)?
                        .expect("Exception constructor"),
                ));
                match owner {
                    SessionException => set(class, extra, LocalGet(3), c),
                    EncodeException => set(class, extra, LocalGet(1), c),
                    DecodeException => set(
                        class,
                        extra + u32::from(desc.starts_with("(Ljava/lang/String;")),
                        LocalGet(1),
                        c,
                    ),
                    _ => {}
                }
            }
            (SessionException, "getSession")
            | (EncodeException, "getObject")
            | (DecodeException, "getBytes") => field(class, extra, 0, c),
            (DecodeException, "getText") => field(class, extra + 1, 0, c),
            (Endpoint, "onError") => diagnostic(2, "Unhandled WebSocket error: ", l, c)?,
            (ContainerProvider | Endpoint | ClientEndpointConfigConfigurator, "<init>")
            | (Endpoint, "onClose")
            | (ClientEndpointConfigConfigurator, "beforeRequest" | "afterResponse")
            | (Encoder | Decoder, "init" | "destroy") => {}
            _ => unreachable!("unhandled WebSocket API {}.{name}", owner.name()),
        }
        c.push(End);
        Ok(Body::new(locals, code))
    }
}
// WSC-5.2.2-3/4. Consume a dead Throwable local. Do not invoke
// application formatting code or include the original message data.
fn diagnostic<R: Read + Seek>(
    failure: u32,
    prefix: &'static str,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    use super::arrays::ARRAY_HEAP;
    use crate::wasm::archive_runtime::{Import, TEXT_LINE};
    c.extend([
        LocalGet(failure),
        RefIsNull,
        If(E),
        Return,
        End,
        I32Const(2),
        Call(concat::word(prefix, l)),
        LocalGet(failure),
        Call(l.object_class_function()),
        Call(virtual_call(
            Builtin::Class,
            "getName",
            "()Ljava/lang/String;",
            l,
        )?),
        Call(l.concatenate_strings(2)),
        LocalSet(failure),
    ]);
    field(l.runtime_string(), 0, failure, c);
    c.extend([
        RefCastNullable(ARRAY_HEAP),
        I32Const(TEXT_LINE),
        Call(l.import(Import::PrintText)),
    ]);
    Ok(())
}

fn set(class: u32, index: u32, value: W<'static>, c: &mut Code) {
    c.extend([
        LocalGet(0),
        RefCastNonNull(HeapType::Concrete(class)),
        value,
        StructSet {
            struct_type_index: class,
            field_index: index,
        },
    ]);
}
