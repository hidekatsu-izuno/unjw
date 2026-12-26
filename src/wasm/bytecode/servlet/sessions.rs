//! Guest HttpSession wrappers and the archive host's session tracking primitives.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::java::classfile::MethodRef;
use crate::wasm::{
    archive_runtime::{self as abi, Import},
    bytecode::{
        Body, Signature, Value,
        classes::OBJECT,
        exceptions::{self, Builtin, PAYLOAD},
        link::{Linker, NULL_REF},
        standard,
    },
};

use super::{
    Class, REQUEST_CONTEXT_FIELD, SESSION_BINDING_EVENT, Scope, attributes,
    deployment::{FatalListenerError, Phase, remember_failure, run_and_catch, throw_failure},
    emit::{cast, get, virtual_method},
};

#[derive(Clone, Copy)]
pub(super) enum Operation {
    Get,
    Id,
    Accessor,
    Access,
    Text(i32),
    State(i32),
    EncodeUrl,
}

impl Operation {
    pub fn emit<R: Read + Seek>(
        self,
        class: u32,
        signature: &Signature,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let scratch = signature.params.len() as u32;
        let id_listener = match self {
            Self::Text(abi::SESSION_ROTATE_ID) => linker.session_event(Phase::SessionIdChange),
            _ => None,
        };
        let store = linker.session_store_removal();
        let rotate = matches!(self, Self::Text(abi::SESSION_ROTATE_ID))
            && (store.is_some() || id_listener.is_some());
        let locals = match self {
            Self::Get => {
                get_or_create(
                    linker,
                    &mut code,
                    scratch,
                    get(class, 0, 0),
                    get(class, REQUEST_CONTEXT_FIELD, 0),
                    signature.params.len() == 2,
                )?;
                Some(PAYLOAD)
            }
            Self::Id => {
                code.extend(get(class, abi::SESSION_ID_FIELD, 0));
                code.push(W::StructNew(linker.runtime_string()));
                None
            }
            Self::Accessor => {
                let accessor =
                    linker.builtin_instance(Builtin::Servlet(Class::SessionAccessorImpl));
                state(
                    class,
                    abi::SESSION_ACCESSIBLE,
                    W::I32Const(0),
                    linker,
                    &mut code,
                );
                code.extend([W::I64Eqz, W::If(BlockType::Empty)]);
                code.extend(illegal_state(linker));
                code.push(W::End);
                code.extend(get(class, abi::SESSION_HANDLE_FIELD, 0));
                code.extend(get(class, abi::SESSION_ID_FIELD, 0));
                code.push(W::StructNew(accessor));
                None
            }
            Self::Access => {
                linker.session_event(Phase::SessionExpire);
                linker.servlet_phase(Phase::SessionConsume);
                let chars = linker.classes.load("[C")?;
                code.extend(get(class, 0, 0));
                code.extend(get(class, 1, 0));
                code.extend([
                    cast(chars),
                    W::LocalGet(1),
                    W::Call(linker.import(Import::ServletAccessSession)),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                ]);
                code.extend(illegal_state(linker));
                code.push(W::End);
                None
            }
            Self::Text(operation) => {
                let string = linker.runtime_string();
                let chars = linker.classes.load("[C")?;
                let current = scratch + 1;
                let old_id = scratch + 2;
                if rotate {
                    let session = linker
                        .classes
                        .load_builtin(Builtin::Servlet(Class::SessionImpl));
                    code.extend(get(class, 0, 0));
                    code.extend([
                        W::Call(linker.import(Import::ServletGetSession)),
                        W::LocalTee(current),
                        W::RefIsNull,
                        W::If(BlockType::Empty),
                    ]);
                    code.extend(illegal_state(linker));
                    code.push(W::End);
                    if let Some(adapter) = store {
                        remove_saved(adapter, session, current, false, linker, &mut code);
                    }
                    if id_listener.is_some() {
                        code.extend(get(session, abi::SESSION_ID_FIELD, current));
                        code.extend([W::StructNew(string), W::LocalSet(old_id)]);
                    }
                }
                code.extend(get(class, 0, 0));
                code.extend([
                    W::I32Const(operation),
                    empty(chars),
                    W::Call(linker.import(Import::ServletSessionText)),
                    W::LocalTee(scratch),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                ]);
                if operation == abi::SESSION_ROTATE_ID {
                    code.extend(illegal_state(linker));
                } else {
                    code.extend([W::RefNull(NULL_REF), W::Return]);
                }
                code.push(W::End);
                if rotate {
                    let session = linker.classes.load_builtin(Builtin::Servlet(Class::SessionImpl));
                    save(session, current, linker, &mut code);
                }
                if let Some(listener) = id_listener {
                    code.extend([W::LocalGet(current), W::LocalGet(old_id), W::Call(listener)]);
                }
                code.extend([W::LocalGet(scratch), W::StructNew(string)]);
                Some(PAYLOAD)
            }
            Self::State(abi::SESSION_INVALIDATE)
                if let Some(expire) = linker.session_event(Phase::SessionExpire) =>
            {
                if let Some(adapter) = store {
                    remove_saved(adapter, class, 0, true, linker, &mut code);
                }
                code.extend([W::LocalGet(0), W::Call(expire)]);
                None
            }
            Self::EncodeUrl => {
                let string = linker.runtime_string();
                let chars = linker.classes.load("[C")?;
                code.extend([
                    W::LocalGet(1),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    W::Return,
                    W::End,
                ]);
                code.extend(get(class, 0, 0));
                code.extend(standard::text(1, string, chars));
                code.extend([
                    W::Call(linker.import(Import::ServletEncodeSessionUrl)),
                    W::LocalTee(scratch),
                    W::RefIsNull,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::LocalGet(1),
                    W::Else,
                    W::LocalGet(scratch),
                    W::StructNew(string),
                    W::End,
                ]);
                Some(PAYLOAD)
            }
            Self::State(operation) => {
                let argument = if signature.params.len() == 2 {
                    W::LocalGet(1)
                } else {
                    W::I32Const(0)
                };
                state(class, operation, argument, linker, &mut code);
                if matches!(
                    operation,
                    abi::SESSION_REQUESTED_VALID
                        | abi::SESSION_REQUESTED_COOKIE
                        | abi::SESSION_REQUESTED_URL
                ) {
                    code.push(W::I32WrapI64);
                    None
                } else {
                    code.extend([
                        W::LocalTee(scratch),
                        W::I64Const(abi::SESSION_INVALID),
                        W::I64Eq,
                        W::If(BlockType::Empty),
                    ]);
                    code.extend(illegal_state(linker));
                    code.push(W::End);
                    if operation == abi::SESSION_SET_INTERVAL {
                        save(class, 0, linker, &mut code);
                    }
                    if let Some(result) = signature.result {
                        code.push(W::LocalGet(scratch));
                        if result == Value::Int {
                            code.push(W::I32WrapI64);
                        }
                    }
                    Some(ValType::I64)
                }
            }
        };
        code.push(W::End);
        Ok(Body::new(
            locals
                .into_iter()
                .chain(rotate.then_some(PAYLOAD))
                .chain(id_listener.map(|_| PAYLOAD)),
            code,
        ))
    }
}

// During restoration setAttribute populates a partial snapshot. Only live
// application mutations may write the entire record back to the provider.
pub(super) fn save<R: Read + Seek>(
    class: u32,
    current: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let Some((listener, writer)) = linker.session_store_writer() else { return };
    let state = linker.import(Import::ServletSessionState);
    let handle = || get(class, abi::SESSION_HANDLE_FIELD, current);
    code.extend(handle());
    code.extend([
        W::I32Const(abi::SESSION_STORE_READY),
        W::I32Const(0),
        W::Call(state),
        W::I32WrapI64,
        W::If(BlockType::Empty),
    ]);
    run_and_catch(
        [W::GlobalGet(listener), W::LocalGet(current), W::Call(writer)],
        handle().into_iter().chain([
            W::I32Const(abi::SESSION_STORE_FAILED),
            W::I32Const(0),
            W::Call(state),
            W::Drop,
            W::Throw(exceptions::TAG),
        ]),
        code,
    );
    code.push(W::End);
}

// Delete before changing the local identity. A failed store operation may
// have reached the server, so discard the cached copy without another DEL
// or a request-end save. The next request must resolve its cookie afresh.
fn remove_saved<R: Read + Seek>(
    (listener, remove): (u32, u32),
    class: u32,
    current: u32,
    invalidating: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let state = linker.import(Import::ServletSessionState);
    let handle = || get(class, abi::SESSION_HANDLE_FIELD, current);
    code.extend(handle());
    code.extend([
        W::I32Const(abi::SESSION_ACCESSIBLE),
        W::I32Const(0),
        W::Call(state),
        W::I64Eqz,
        W::If(BlockType::Empty),
    ]);
    code.extend(illegal_state(linker));
    code.push(W::End);
    run_and_catch(
        [
            W::GlobalGet(listener),
            W::LocalGet(current),
            W::I32Const(i32::from(invalidating)),
            W::Call(remove),
        ],
        handle().into_iter().chain([
            W::I32Const(abi::SESSION_STORE_FAILED),
            W::I32Const(0),
            W::Call(state),
            W::Drop,
            W::Throw(exceptions::TAG),
        ]),
        code,
    );
}

pub(in crate::wasm::bytecode) fn consume<R: Read + Seek>(
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let accept = MethodRef {
        class: "java/util/function/Consumer".into(),
        name: "accept".into(),
        descriptor: "(Ljava/lang/Object;)V".into(),
    };
    let (callback, _) = linker.virtual_call(OBJECT, &accept, true)?;
    Ok((
        Signature {
            params: vec![Value::Ref(OBJECT); 2],
            result: None,
        },
        Body::new(
            [],
            vec![W::LocalGet(0), W::LocalGet(1), W::Call(callback), W::End],
        ),
    ))
}

pub(in crate::wasm::bytecode) fn expiry<R: Read + Seek>(
    linker: &mut Linker<R>,
) -> (Signature, Body) {
    const STARTED: u32 = 4;
    let session = linker.builtin_instance(Builtin::Servlet(Class::SessionImpl));
    let entry = linker
        .classes
        .load_builtin(Builtin::Servlet(Class::AttributeEntry));
    let unbound = linker.servlet_phase(Phase::SessionBinding { bound: false });
    let removed = linker.notify_servlet_attribute(Scope::Session);
    linker.import(Import::ServletCloseSessions);

    let mut code = Vec::new();
    state(
        session,
        abi::SESSION_BEGIN_INVALIDATE,
        W::I32Const(0),
        linker,
        &mut code,
    );
    code.extend([
        W::LocalTee(STARTED),
        W::I64Const(abi::SESSION_INVALID),
        W::I64Eq,
        W::If(BlockType::Empty),
    ]);
    code.extend(illegal_state(linker));
    code.extend([
        W::End,
        W::LocalGet(STARTED),
        W::I64Eqz,
        W::If(BlockType::Empty),
        W::Return,
        W::End,
    ]);
    if let Some(destroy) = linker.session_event(Phase::SessionDestroy) {
        remember_failure([W::LocalGet(0), W::Call(destroy)], &mut code);
    }
    state(
        session,
        abi::SESSION_FINISH_INVALIDATE,
        W::I32Const(0),
        linker,
        &mut code,
    );
    code.push(W::Drop);
    attributes::drain_session(session, entry, unbound, removed, &mut code);
    throw_failure(&mut code);
    code.push(W::End);
    (
        Signature {
            params: vec![Value::Ref(OBJECT)],
            result: None,
        },
        Body::new([PAYLOAD, PAYLOAD, PAYLOAD, ValType::I64], code),
    )
}

pub(in crate::wasm::bytecode) fn binding<R: Read + Seek>(
    bound: bool,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    const SESSION: u32 = 0;
    const NAME: u32 = 1;
    const VALUE: u32 = 2;
    const REPLACEMENT: u32 = 3;
    let listener = Class::SessionBindingListener;
    let interface = linker.classes.load_builtin(Builtin::Servlet(listener));
    let method = if bound { "valueBound" } else { "valueUnbound" };
    let callback = virtual_method(OBJECT, listener, method, SESSION_BINDING_EVENT, linker)?;
    let event = linker.builtin_instance(Builtin::Servlet(Class::SessionBindingEvent));
    let mut code = vec![W::LocalGet(VALUE)];
    linker.type_test(interface, &mut code);
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    let failure = if bound { 3 } else { 4 };
    let saved = failure + 1;
    code.extend([
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
        W::LocalGet(SESSION),
        W::LocalGet(NAME),
    ]);
    if bound {
        code.push(W::LocalGet(VALUE));
    } else {
        // Tomcat uses the two-argument event constructor for replacement.
        // Explicit removal and invalidation expose the departing value.
        code.extend([
            W::RefNull(NULL_REF),
            W::LocalGet(VALUE),
            W::LocalGet(REPLACEMENT),
            W::TypedSelect(PAYLOAD),
        ]);
    }
    code.extend([W::StructNew(event), W::LocalSet(saved)]);
    let invoke = [W::LocalGet(VALUE), W::LocalGet(saved), W::Call(callback)];
    let session = linker
        .classes
        .load_builtin(Builtin::Servlet(Class::SessionImpl));
    let log = virtual_method(OBJECT, Class::Context, "log", super::LOG_THROWABLE, linker)?;
    let mut report = vec![W::LocalSet(failure)];
    if !bound {
        FatalListenerError::new(linker).rethrow(failure, &mut report);
    }
    let mut log_failure = get(session, abi::SESSION_CONTEXT_FIELD, SESSION).to_vec();
    log_failure.extend([
        W::Call(super::super::concat::word(
            "HTTP session binding listener failed",
            linker,
        )),
        W::LocalGet(failure),
        W::Call(log),
    ]);
    run_and_catch(log_failure, [W::Drop], &mut report);
    if !bound {
        code.extend([W::LocalGet(REPLACEMENT), W::If(BlockType::Empty)]);
    }
    run_and_catch(invoke.clone(), report, &mut code);
    if !bound {
        code.push(W::Else);
        code.extend(invoke);
        code.push(W::End);
    }
    code.extend([W::LocalGet(saved), W::End]);
    let mut params = vec![Value::Ref(OBJECT); 3];
    if !bound {
        params.push(Value::Int);
    }
    Ok((
        Signature {
            params,
            result: Some(Value::Ref(OBJECT)),
        },
        Body::new([PAYLOAD; 2], code),
    ))
}

pub(super) fn require_live<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    is_live(class, linker, code);
    code.extend([W::I64Eqz, W::If(BlockType::Empty)]);
    code.extend(illegal_state(linker));
    code.push(W::End);
}

pub(super) fn is_live<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    state(class, abi::SESSION_VALID, W::I32Const(0), linker, code);
}

fn state<R: Read + Seek>(
    class: u32,
    operation: i32,
    argument: W<'static>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend(get(class, abi::SESSION_HANDLE_FIELD, 0));
    code.extend([
        W::I32Const(operation),
        argument,
        W::Call(linker.import(Import::ServletSessionState)),
    ]);
}

fn illegal_state<R: Read + Seek>(linker: &mut Linker<R>) -> [W<'static>; 2] {
    exceptions::throw_new(linker.exception(Builtin::IllegalStateException))
}

fn empty(chars: u32) -> W<'static> {
    W::ArrayNewFixed {
        array_type_index: chars,
        array_size: 0,
    }
}

fn get_or_create<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
    scratch: u32,
    token: impl IntoIterator<Item = W<'static>> + Clone,
    context: impl IntoIterator<Item = W<'static>>,
    optional: bool,
) -> Result<u32> {
    linker.session_event(Phase::SessionExpire);
    let session = linker.builtin_instance(Builtin::Servlet(Class::SessionImpl));
    let chars = linker.classes.load("[C")?;
    code.extend(token.clone());
    code.extend([
        W::Call(linker.import(Import::ServletGetSession)),
        W::LocalTee(scratch),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    if optional {
        code.extend([
            W::LocalGet(1),
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::RefNull(NULL_REF),
            W::Return,
            W::End,
        ]);
    }
    code.extend(token.clone());
    code.push(W::I64Const(0));
    code.extend(context);
    code.extend([
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::StructNew(session),
        W::LocalTee(scratch),
        cast(session),
        empty(chars),
        W::Call(linker.import(Import::ServletNewSession)),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    code.extend(illegal_state(linker));
    code.push(W::End);
    save(session, scratch, linker, code);
    if let Some(created) = linker.session_event(Phase::SessionCreate) {
        code.extend([W::LocalGet(scratch), W::Call(created)]);
    }
    code.extend([W::LocalGet(scratch), W::Else, W::LocalGet(scratch), W::End]);

    Ok(session)
}

/// Resolve the same session as HttpServletRequest.getSession(), even for a
/// proxy invoked from a component that has no reference to the request.
pub(in crate::wasm::bytecode) fn bean_session<R: Read + Seek>(
    context: u32,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let mut code = Vec::new();
    let token = linker.import(Import::ServletCurrentToken);
    let session = get_or_create(
        linker,
        &mut code,
        0,
        [W::Call(token)],
        [W::GlobalGet(context)],
        false,
    )?;
    code.push(W::LocalSet(0));
    code.extend(get(session, abi::SESSION_HANDLE_FIELD, 0));
    code.push(W::End);
    Ok((
        Signature {
            params: vec![],
            result: Some(Value::Long),
        },
        Body::new([PAYLOAD], code),
    ))
}
