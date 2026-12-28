//! Servlet attributes retained in the guest with their Java object identity.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::wasm::bytecode::{
    Body,
    arrays::ARRAY_HEAP,
    collections,
    concat::word,
    exceptions::{self, Builtin, PAYLOAD},
    link::{Linker, NULL_REF},
};
use crate::{
    java::classfile::MethodRef,
    wasm::archive_runtime::{self as abi, Import, servlet_request_tls},
};

use super::{
    Class, Scope,
    deployment::{Phase, remember_failure},
    dispatch,
    emit::{cast, get, set},
    listeners::AttributeChange,
    parameters::empty_array,
    sessions,
};

const RECEIVER: u32 = 0;
const NAME: u32 = 1;
const NEW_VALUE: u32 = 2;
const KEY: u32 = 0;
const VALUE: u32 = 1;
const NEXT: u32 = 2;
const REQUEST_ATTRIBUTES: u32 = 2;

pub(super) fn transport<R: Read + Seek>(
    class: u32,
    request: u32,
    key_size: u32,
    text: u32,
    client_cert: bool,
    linker: &mut Linker<R>,
) -> Result<Vec<W<'static>>> {
    let entry = linker.builtin_instance(Builtin::Servlet(Class::AttributeEntry));
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    let box_number = linker.call(
        class,
        &MethodRef {
            class: "java/lang/Integer".into(),
            name: "valueOf".into(),
            descriptor: "(I)Ljava/lang/Integer;".into(),
        },
        false,
    )?;
    let key_name = word(servlet_request_tls::KEY_SIZE_ATTRIBUTE, linker);
    let mut code = get(class, 0, request).to_vec();
    code.extend([
        W::I32Const(servlet_request_tls::KEY_SIZE),
        W::Call(linker.import(Import::ServletRequestPort)),
        W::LocalTee(key_size),
        W::If(BlockType::Empty),
    ]);
    // Initial container attributes use the same storage as request attributes,
    // without firing application attribute events during request construction.
    let append = |name, value: &[W<'static>], code: &mut Vec<W<'static>>| {
        code.extend([W::LocalGet(request), cast(class), W::Call(name)]);
        code.extend_from_slice(value);
        code.extend(get(class, REQUEST_ATTRIBUTES, request));
        code.extend([W::StructNew(entry), set(class, REQUEST_ATTRIBUTES)]);
    };
    append(
        key_name,
        &[W::LocalGet(key_size), W::Call(box_number)],
        &mut code,
    );
    let servlet_text = linker.import(Import::ServletText);
    for (field, name) in servlet_request_tls::TEXT_ATTRIBUTES {
        code.extend(get(class, 0, request));
        code.extend([
            W::I32Const(field),
            W::RefNull(ARRAY_HEAP),
            linker.array_template(chars),
            W::Call(servlet_text),
            W::LocalTee(text),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        append(
            word(name, linker),
            &[
                W::LocalGet(text),
                W::RefCastNonNull(ARRAY_HEAP),
                W::StructNew(string),
            ],
            &mut code,
        );
        code.push(W::End);
    }
    if client_cert {
        use crate::wasm::bytecode::crypto;
        let array = linker.classes.load("[Ljava/security/cert/X509Certificate;")?;
        let certificate = linker.builtin_instance(Builtin::Crypto(crypto::Class::CertificateImpl));
        code.extend(get(class, 0, request));
        code.extend([
            empty_array(array),
            W::StructNewDefault(certificate),
            W::Call(linker.import(Import::ServletClientCertificates)),
            W::LocalTee(text),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        append(
            word("jakarta.servlet.request.X509Certificate", linker),
            &[W::LocalGet(text), W::RefCastNonNull(ARRAY_HEAP)],
            &mut code,
        );
        code.push(W::End);
    }
    code.push(W::End);
    Ok(code)
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Operation {
    Get,
    Set,
    Remove,
    Names,
    NamesArray,
}

// Keep a single attribute entry so both APIs see the same Java object and
// each mutation produces only one listener notification.
fn namespace_aliases<R: Read + Seek>(owner: u32, linker: &mut Linker<R>) -> Vec<(u32, u32)> {
    if !linker.classes.servlet_namespace_remapped() {
        return Vec::new();
    }
    let names: &[&str] = match linker.classes.builtin(owner) {
        Some(Builtin::Servlet(Class::ContextImpl)) => {
            &["servlet.context.orderedLibs", "servlet.context.tempdir"]
        }
        Some(Builtin::Servlet(Class::RequestImpl)) => &[
            "servlet.request.X509Certificate",
            "servlet.request.cipher_suite",
            "servlet.request.key_size",
            "servlet.request.ssl_session_id",
        ],
        _ => &[],
    };
    let mut aliases: Vec<_> = names
        .iter()
        .map(|field| {
            (
                word(&format!("javax.{field}"), linker),
                word(&format!("jakarta.{field}"), linker),
            )
        })
        .collect();
    if linker.classes.builtin(owner) == Some(Builtin::Servlet(Class::RequestImpl)) {
        let fields: &[&str] = if linker.has_servlet_error_pages() {
            &abi::SERVLET_ERROR_ATTRIBUTES
        } else {
            &["exception"]
        };
        for field in fields {
            aliases.push((
                word(&format!("javax.servlet.error.{field}"), linker),
                word(&format!("jakarta.servlet.error.{field}"), linker),
            ));
        }
    }
    aliases
}

impl Operation {
    pub fn emit<R: Read + Seek>(
        self,
        owner: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let entry = linker
            .classes
            .load_builtin(Builtin::Servlet(Class::AttributeEntry));
        let session = linker.classes.builtin(owner) == Some(Builtin::Servlet(Class::SessionImpl));
        let (head, null_key, scope) = match linker.classes.builtin(owner) {
            Some(Builtin::Servlet(Class::ContextImpl)) => {
                (4, Builtin::NullPointerException, Some(Scope::Context))
            }
            _ if session => (
                abi::SESSION_ATTRIBUTES_FIELD,
                Builtin::IllegalArgumentException,
                Some(Scope::Session),
            ),
            _ => (
                REQUEST_ATTRIBUTES,
                Builtin::IllegalArgumentException,
                Some(Scope::Request),
            ),
        };
        if session && self == Self::Set {
            code.extend([W::LocalGet(NAME), W::RefIsNull, W::If(BlockType::Empty)]);
            exceptions::throw_new_with_message(
                linker.exception(Builtin::IllegalArgumentException),
                W::Call(word("setAttribute: name parameter cannot be null", linker)),
                &mut code,
            );
            code.push(W::End);
        }
        if session {
            sessions::require_live(owner, linker, &mut code);
        }
        if matches!(self, Self::Names | Self::NamesArray) {
            return names(owner, head, entry, self == Self::Names, linker, code);
        }

        let current = if self == Self::Set { 3 } else { 2 };
        let previous = current + 1;
        let old_value = previous + 1;
        if session && self != Self::Set {
            code.extend([W::LocalGet(NAME), W::RefIsNull, W::If(BlockType::Empty)]);
            if self == Self::Get {
                code.push(W::RefNull(NULL_REF));
            }
            code.extend([W::Return, W::End]);
        }
        code.push(W::LocalGet(NAME));
        exceptions::check_nonnull(&mut code, NAME, linker.exception(null_key));
        code.push(W::Drop);
        for (legacy, current) in namespace_aliases(owner, linker) {
            code.extend([
                W::LocalGet(NAME),
                W::Call(legacy),
                W::Call(linker.string_equals()),
                W::If(BlockType::Empty),
                W::Call(current),
                W::LocalSet(NAME),
                W::End,
            ]);
        }
        if scope == Some(Scope::Context) && self != Self::Get {
            // Tomcat protects the context binding, not the files beneath it.
            code.extend([
                W::LocalGet(NAME),
                W::Call(word(abi::SERVLET_TEMP_ATTRIBUTE, linker)),
                W::Call(linker.string_equals()),
                W::If(BlockType::Empty),
                W::Return,
                W::End,
            ]);
        }
        if linker.classes.builtin(owner) == Some(Builtin::Servlet(Class::RequestImpl)) {
            if self == Self::Get {
                dispatch::get_attribute(owner, current, linker, &mut code)?;
            }
        }
        if session && self == Self::Set && linker.distributable_sessions() {
            // Check the incoming value before any listener observes a replacement.
            // A null value still removes the attribute. Like Tomcat, test the
            // marker interface only, without traversing the object graph.
            let serializable = linker.classes.load_builtin(Builtin::Serializable);
            code.extend([
                W::LocalGet(NEW_VALUE),
                W::RefIsNull,
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::LocalGet(NEW_VALUE),
            ]);
            linker.type_test(serializable, &mut code);
            code.extend([
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::LocalGet(NAME),
                W::Call(word(
                    "org.apache.catalina.valves.CrawlerSessionManagerValve",
                    linker,
                )),
                W::Call(linker.string_equals()),
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::Call(word("setAttribute: Non-serializable attribute [", linker)),
                W::LocalGet(NAME),
                W::Call(word("]", linker)),
                W::Call(linker.concatenate_strings(3)),
                W::LocalSet(current),
            ]);
            exceptions::throw_new_with_message(
                linker.exception(Builtin::IllegalArgumentException),
                W::LocalGet(current),
                &mut code,
            );
            code.extend([W::End, W::End, W::End]);
        }
        let lookup = Lookup {
            owner,
            head,
            entry,
            key: NAME,
            current,
            previous: (self != Self::Get).then_some(previous),
            equals: linker.string_equals(),
        };
        lookup.emit(&mut code);

        if self == Self::Get {
            lookup.value(&mut code);
            code.push(W::End);
            return Ok(Body::new([PAYLOAD], code));
        }

        let notification = scope.and_then(|scope| linker.notify_servlet_attribute(scope));
        let unbound = session
            .then(|| linker.session_event(Phase::SessionBinding { bound: false }))
            .flatten();
        let saves_old_value = self == Self::Set && (notification.is_some() || unbound.is_some());
        let binding_event = session.then_some(old_value + u32::from(saves_old_value));
        if self == Self::Set {
            code.extend([
                W::LocalGet(NEW_VALUE),
                W::RefIsNull,
                W::I32Eqz,
                W::If(BlockType::Empty),
            ]);
            if let Some(unbound) = unbound {
                // The incoming object sees the old mapping until valueBound returns.
                let bound = linker.servlet_phase(Phase::SessionBinding { bound: true });
                lookup.value(&mut code);
                code.extend([
                    W::LocalGet(NEW_VALUE),
                    W::RefEq,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                ]);
                binding(bound, [W::LocalGet(NEW_VALUE)], &mut code);
                code.extend([
                    W::LocalTee(binding_event.expect("session binding event")),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                ]);
                sessions::is_live(owner, linker, &mut code);
                code.extend([W::I64Eqz, W::If(BlockType::Empty)]);
                unbinding(unbound, [W::LocalGet(NEW_VALUE)], true, &mut code);
                code.extend([W::Return, W::End]);
                // The callback can change this or another mapping in the session.
                lookup.emit(&mut code);
                code.extend([W::End, W::End]);
            }
            code.extend([
                W::LocalGet(current),
                W::RefIsNull,
                W::If(BlockType::Empty),
                W::LocalGet(RECEIVER),
                cast(owner),
                W::LocalGet(NAME),
                W::LocalGet(NEW_VALUE),
            ]);
            code.extend(get(owner, head, RECEIVER));
            code.extend([W::StructNew(entry), set(owner, head)]);
            if session {
                sessions::save(owner, RECEIVER, linker, &mut code);
            }
            if let Some(function) = notification {
                notify(
                    function,
                    AttributeChange::Added,
                    binding_event,
                    [W::LocalGet(NEW_VALUE)],
                    &mut code,
                );
            }
            code.push(W::Else);
            if saves_old_value {
                code.extend(get(entry, VALUE, current));
                code.push(W::LocalSet(old_value));
            }
            code.extend([
                W::LocalGet(current),
                cast(entry),
                W::LocalGet(NEW_VALUE),
                set(entry, VALUE),
            ]);
            if session {
                sessions::save(owner, RECEIVER, linker, &mut code);
            }
            if let Some(unbound) = unbound {
                code.extend([
                    W::LocalGet(old_value),
                    W::LocalGet(NEW_VALUE),
                    W::RefEq,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                ]);
                unbinding(unbound, [W::LocalGet(old_value)], true, &mut code);
                code.push(W::End);
            }
            if let Some(function) = notification {
                notify(
                    function,
                    AttributeChange::Replaced,
                    binding_event,
                    [W::LocalGet(old_value)],
                    &mut code,
                );
            }
            code.extend([W::End, W::Return, W::End]);
        }

        // Setting a null value and removeAttribute both unlink the matching entry.
        code.extend([
            W::LocalGet(current),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::Return,
            W::End,
            W::LocalGet(previous),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::LocalGet(RECEIVER),
            cast(owner),
        ]);
        code.extend(get(entry, NEXT, current));
        code.extend([
            set(owner, head),
            W::Else,
            W::LocalGet(previous),
            cast(entry),
        ]);
        code.extend(get(entry, NEXT, current));
        code.extend([set(entry, NEXT), W::End]);
        if session {
            sessions::save(owner, RECEIVER, linker, &mut code);
        }
        if let Some(unbound) = unbound {
            unbinding(unbound, get(entry, VALUE, current), false, &mut code);
            code.push(W::LocalSet(binding_event.expect("session removal event")));
        }
        if let Some(function) = notification {
            notify(
                function,
                AttributeChange::Removed,
                binding_event,
                get(entry, VALUE, current),
                &mut code,
            );
        }
        code.push(W::End);
        Ok(Body::new(
            std::iter::repeat_n(
                PAYLOAD,
                2 + usize::from(saves_old_value) + usize::from(session),
            ),
            code,
        ))
    }
}

struct Lookup {
    owner: u32,
    head: u32,
    entry: u32,
    key: u32,
    current: u32,
    previous: Option<u32>,
    equals: u32,
}

impl Lookup {
    fn emit(&self, code: &mut Vec<W<'static>>) {
        if let Some(previous) = self.previous {
            code.extend([W::RefNull(NULL_REF), W::LocalSet(previous)]);
        }
        code.extend(get(self.owner, self.head, RECEIVER));
        code.push(W::LocalSet(self.current));
        list_loop(self.current, code);
        code.extend(get(self.entry, KEY, self.current));
        code.extend([W::LocalGet(self.key), W::Call(self.equals), W::BrIf(1)]);
        if let Some(previous) = self.previous {
            code.extend([W::LocalGet(self.current), W::LocalSet(previous)]);
        }
        advance(self.entry, self.current, code);
    }

    fn value(&self, code: &mut Vec<W<'static>>) {
        code.extend([
            W::LocalGet(self.current),
            W::RefIsNull,
            W::If(BlockType::Result(PAYLOAD)),
            W::RefNull(NULL_REF),
            W::Else,
        ]);
        code.extend(get(self.entry, VALUE, self.current));
        code.push(W::End);
    }
}

pub(super) struct RequestAttributeError {
    owner: u32,
    entry: u32,
    equals: u32,
    pub(super) name: u32,
}

impl RequestAttributeError {
    pub(super) fn new<R: Read + Seek>(linker: &mut Linker<R>) -> Self {
        Self {
            owner: linker
                .classes
                .load_builtin(Builtin::Servlet(Class::RequestImpl)),
            entry: linker.builtin_instance(Builtin::Servlet(Class::AttributeEntry)),
            equals: linker.string_equals(),
            name: word("jakarta.servlet.error.exception", linker),
        }
    }

    pub(super) fn store(&self, failure: u32, key: u32, current: u32, code: &mut Vec<W<'static>>) {
        let lookup = Lookup {
            owner: self.owner,
            head: REQUEST_ATTRIBUTES,
            entry: self.entry,
            key,
            current,
            previous: None,
            equals: self.equals,
        };
        code.extend([W::Call(self.name), W::LocalSet(key)]);
        lookup.emit(code);
        code.extend([
            W::LocalGet(current),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::LocalGet(RECEIVER),
            cast(self.owner),
            W::LocalGet(key),
            W::LocalGet(failure),
        ]);
        code.extend(get(self.owner, REQUEST_ATTRIBUTES, RECEIVER));
        code.extend([
            W::StructNew(self.entry),
            set(self.owner, REQUEST_ATTRIBUTES),
            W::Else,
            W::LocalGet(current),
            cast(self.entry),
            W::LocalGet(failure),
            set(self.entry, VALUE),
            W::End,
        ]);
    }
}

/// Unlinks each attribute before reporting its removal from an invalidated session.
pub(super) fn drain_session(
    session: u32,
    entry: u32,
    unbound: u32,
    removed: Option<u32>,
    code: &mut Vec<W<'static>>,
) {
    const CURRENT: u32 = 3;
    code.extend(get(session, abi::SESSION_ATTRIBUTES_FIELD, RECEIVER));
    code.push(W::LocalSet(CURRENT));
    list_loop(CURRENT, code);
    code.extend([W::LocalGet(RECEIVER), cast(session)]);
    code.extend(get(entry, NEXT, CURRENT));
    code.push(set(session, abi::SESSION_ATTRIBUTES_FIELD));
    let arguments = || {
        [W::LocalGet(RECEIVER)]
            .into_iter()
            .chain(get(entry, KEY, CURRENT))
            .chain(get(entry, VALUE, CURRENT))
    };
    let unbind = arguments().chain([W::I32Const(0), W::Call(unbound)]);
    // Leave the event returned by valueUnbound as the final argument.
    // A failed unbind skips this notification but not the remaining entries.
    if let Some(listener) = removed {
        let notify = arguments()
            .chain([W::I32Const(AttributeChange::Removed as i32)])
            .chain(unbind)
            .chain([W::Call(listener)]);
        remember_failure(notify, code);
    } else {
        remember_failure(unbind.chain([W::Drop]), code);
    }
    advance(entry, CURRENT, code);
}

fn binding(function: u32, value: impl IntoIterator<Item = W<'static>>, code: &mut Vec<W<'static>>) {
    code.extend([W::LocalGet(RECEIVER), W::LocalGet(NAME)]);
    code.extend(value);
    code.push(W::Call(function));
}

fn unbinding(
    function: u32,
    value: impl IntoIterator<Item = W<'static>>,
    replacement: bool,
    code: &mut Vec<W<'static>>,
) {
    binding(
        function,
        value
            .into_iter()
            .chain([W::I32Const(i32::from(replacement))]),
        code,
    );
    if replacement {
        code.push(W::Drop);
    }
}

fn notify(
    function: u32,
    change: AttributeChange,
    binding_event: Option<u32>,
    value: impl IntoIterator<Item = W<'static>>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([W::LocalGet(RECEIVER), W::LocalGet(NAME)]);
    code.extend(value);
    code.push(W::I32Const(change as i32));
    code.extend(binding_event.map(W::LocalGet));
    code.push(W::Call(function));
}

fn names<R: Read + Seek>(
    owner: u32,
    head: u32,
    entry: u32,
    enumerate: bool,
    linker: &mut Linker<R>,
    mut code: Vec<W<'static>>,
) -> Result<Body> {
    const CURRENT: u32 = 1;
    const COUNT: u32 = 2;
    const ARRAY: u32 = 3;
    let array = linker.classes.load("[Ljava/lang/String;")?;
    let aliases = namespace_aliases(owner, linker);
    code.extend(get(owner, head, RECEIVER));
    code.push(W::LocalSet(CURRENT));
    list_loop(CURRENT, &mut code);
    code.extend([
        W::LocalGet(COUNT),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(COUNT),
    ]);
    for &(_, current) in &aliases {
        code.push(W::LocalGet(COUNT));
        code.extend(get(entry, KEY, CURRENT));
        code.extend([
            W::Call(current),
            W::Call(linker.string_equals()),
            W::I32Add,
            W::LocalSet(COUNT),
        ]);
    }
    advance(entry, CURRENT, &mut code);

    code.extend([
        W::LocalGet(COUNT),
        W::ArrayNewDefault(array),
        W::LocalSet(ARRAY),
    ]);
    code.extend(get(owner, head, RECEIVER));
    code.push(W::LocalSet(CURRENT));
    list_loop(CURRENT, &mut code);
    // Entries are prepended, so copy backwards to retain insertion order.
    let slot = || {
        [
            W::LocalGet(ARRAY),
            cast(array),
            W::LocalGet(COUNT),
            W::I32Const(1),
            W::I32Sub,
            W::LocalTee(COUNT),
        ]
    };
    for (legacy, current) in aliases {
        code.extend(get(entry, KEY, CURRENT));
        code.extend([
            W::Call(current),
            W::Call(linker.string_equals()),
            W::If(BlockType::Empty),
        ]);
        code.extend(slot());
        code.extend([W::Call(legacy), W::ArraySet(array), W::End]);
    }
    code.extend(slot());
    code.extend(get(entry, KEY, CURRENT));
    code.push(W::ArraySet(array));
    advance(entry, CURRENT, &mut code);
    if linker.classes.builtin(owner) == Some(Builtin::Servlet(Class::RequestImpl)) {
        dispatch::attribute_names(owner, array, ARRAY, linker, &mut code)?;
    } else {
        code.push(W::LocalGet(ARRAY));
    }
    if enumerate {
        collections::enumerate(1, linker, &mut code);
    }
    code.push(W::End);
    Ok(Body::new([PAYLOAD, ValType::I32, PAYLOAD], code))
}

fn list_loop(current: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(current),
        W::RefIsNull,
        W::BrIf(1),
    ]);
}

fn advance(entry: u32, current: u32, code: &mut Vec<W<'static>>) {
    code.extend(get(entry, NEXT, current));
    code.extend([W::LocalSet(current), W::Br(0), W::End, W::End]);
}
