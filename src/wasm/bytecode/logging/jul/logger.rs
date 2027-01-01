//! Named loggers, inherited levels, and ordered dispatch to Java handlers.

mod registry_access;
mod reset;
pub(in crate::wasm::bytecode) use registry_access::{lookup_registered, registered_names};
pub(super) use reset::registered as reset_registered;

use super::record::{self, RECORD};
use super::*;
use crate::java::classfile::{FINAL, MethodRef, PROTECTED, STATIC};
use crate::wasm::bytecode::{
    Value, concat,
    documents::{nonnull, virtual_call},
    exceptions::{self, PAYLOAD},
    link::NULL_REF,
};
use wasm_encoder::BlockType;

pub(in crate::wasm::bytecode) const LOGGER: Builtin = Builtin::Logging(Class::Logger);
const HANDLER: Builtin = Builtin::Logging(Class::Handler);
const FILTER_TYPE: Builtin = Builtin::Logging(Class::Filter);
const RESULT: &str = "()Ljava/util/logging/Logger;";
const GET_HANDLERS: &str = "()[Ljava/util/logging/Handler;";
const HANDLERS_ARRAY: &str = "[Ljava/util/logging/Handler;";
const LEVEL_TEST: &str = "(Ljava/util/logging/Level;)Z";
const BUNDLE_RESULT: &str = "(Ljava/lang/String;)Ljava/util/logging/Logger;";
const NAME: u32 = 0;
const LEVEL_FIELD: u32 = 1;
const FILTER_FIELD: u32 = 2;
const HANDLERS: u32 = 3;
const PARENT: u32 = 4;
const USE_PARENT: u32 = 5;
const NEXT: u32 = 6;
const REGISTERED: u32 = 7;
const BUNDLE_NAME: u32 = 8;
const BUNDLE_FIELD: u32 = 9;
pub(super) const FIELDS: &[ValType] = &[
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    PAYLOAD,
    ValType::I32,
    PAYLOAD,
    PAYLOAD,
];

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) struct Registry {
    root: u32,
    head: u32,
}

impl Registry {
    pub(in crate::wasm::bytecode) fn new<R: Read + Seek>(linker: &mut Linker<R>) -> Self {
        let class = linker.classes.load_builtin(LOGGER);
        Self {
            root: linker.builtin_global("java/util/logging/Logger/root", Value::Ref(class)),
            head: linker.builtin_global("java/util/logging/Logger/head", Value::Ref(class)),
        }
    }
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Message {
    Text,
    Supplier,
    Parameter,
    Parameters,
    Thrown,
    ThrownSupplier,
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Init,
    Named(bool),
    Anonymous(bool),
    Global,
    Read(u32),
    Write(u32),
    Parent,
    Bundle,
    Loggable,
    Record,
    Message(Message, bool),
    BundleMessage(Message, bool, bool),
    Trace(&'static str, Message),
    Shortcut(&'static str, bool),
    Handlers,
    UpdateHandlers(bool),
}

use Class::Logger;

impl Method {
    runtime_methods! {
        class, name, descriptor => Self;
        (Logger, "<init>", "(Ljava/lang/String;Ljava/lang/String;)V") => Self::Init,
        (Logger, "getLogger", BUNDLE_RESULT) => Self::Named(false),
        (Logger, "getLogger", "(Ljava/lang/String;Ljava/lang/String;)Ljava/util/logging/Logger;") => Self::Named(true),
        (Logger, "getAnonymousLogger", RESULT) => Self::Anonymous(false),
        (Logger, "getAnonymousLogger", BUNDLE_RESULT) => Self::Anonymous(true),
        (Logger, "getGlobal", RESULT) => Self::Global,
        (Logger, "entering" | "exiting", "(Ljava/lang/String;Ljava/lang/String;)V") => Self::Trace(if name=="entering"{"ENTRY"}else{"RETURN"},Message::Text),
        (Logger, "entering" | "exiting", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/Object;)V") => Self::Trace(if name=="entering"{"ENTRY {0}"}else{"RETURN {0}"},Message::Parameter),
        (Logger, "entering", "(Ljava/lang/String;Ljava/lang/String;[Ljava/lang/Object;)V") => Self::Trace("ENTRY",Message::Parameters),
        (Logger, "throwing", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/Throwable;)V") => Self::Trace("THROW",Message::Thrown),
        (Logger, "logrb", "(Ljava/util/logging/Level;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V") => Self::BundleMessage(Message::Text,true,true),
        (Logger, "logrb", "(Ljava/util/logging/Level;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/Object;)V") => Self::BundleMessage(Message::Parameter,true,true),
        (Logger, "logrb", "(Ljava/util/logging/Level;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/Throwable;)V") => Self::BundleMessage(Message::Thrown,true,true),
        (Logger, "logrb", "(Ljava/util/logging/Level;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;[Ljava/lang/Object;)V") => Self::BundleMessage(Message::Parameters,true,true),
        (Logger, "logrb", "(Ljava/util/logging/Level;Ljava/lang/String;Ljava/lang/String;Ljava/util/ResourceBundle;Ljava/lang/String;Ljava/lang/Throwable;)V") => Self::BundleMessage(Message::Thrown,true,false),
        (Logger, "logrb", "(Ljava/util/logging/Level;Ljava/lang/String;Ljava/lang/String;Ljava/util/ResourceBundle;Ljava/lang/String;[Ljava/lang/Object;)V") => Self::BundleMessage(Message::Parameters,true,false),
        (Logger, "logrb", "(Ljava/util/logging/Level;Ljava/util/ResourceBundle;Ljava/lang/String;Ljava/lang/Throwable;)V") => Self::BundleMessage(Message::Thrown,false,false),
        (Logger, "logrb", "(Ljava/util/logging/Level;Ljava/util/ResourceBundle;Ljava/lang/String;[Ljava/lang/Object;)V") => Self::BundleMessage(Message::Parameters,false,false),
        (Logger, "getName", STRING) => Self::Read(NAME),
        (Logger, "getLevel", LEVEL) => Self::Read(LEVEL_FIELD),
        (Logger, "setLevel", PUT_LEVEL) => Self::Write(LEVEL_FIELD),
        (Logger, "getFilter", FILTER) => Self::Read(FILTER_FIELD),
        (Logger, "setFilter", PUT_FILTER) => Self::Write(FILTER_FIELD),
        (Logger, "getParent", RESULT) => Self::Parent,
        (Logger, "setParent", "(Ljava/util/logging/Logger;)V") => Self::Write(PARENT),
        (Logger, "getUseParentHandlers", "()Z") => Self::Read(USE_PARENT),
        (Logger, "setUseParentHandlers", "(Z)V") => Self::Write(USE_PARENT),
        (Logger, "getResourceBundle", BUNDLE) => Self::Read(BUNDLE_FIELD),
        (Logger, "getResourceBundleName", STRING) => Self::Read(BUNDLE_NAME),
        (Logger, "setResourceBundle", "(Ljava/util/ResourceBundle;)V") => Self::Bundle,
        (Logger, "addHandler", "(Ljava/util/logging/Handler;)V") => Self::UpdateHandlers(true),
        (Logger, "removeHandler", "(Ljava/util/logging/Handler;)V") => Self::UpdateHandlers(false),
        (Logger, "getHandlers", GET_HANDLERS) => Self::Handlers,
        (Logger, "log", PUT_RECORD) => Self::Record,
        (Logger, "log", "(Ljava/util/logging/Level;Ljava/lang/String;)V") => Self::Message(Message::Text, false),
        (Logger, "log", "(Ljava/util/logging/Level;Ljava/lang/String;Ljava/lang/Object;)V") => Self::Message(Message::Parameter, false),
        (Logger, "log", "(Ljava/util/logging/Level;Ljava/lang/String;[Ljava/lang/Object;)V") => Self::Message(Message::Parameters, false),
        (Logger, "log", "(Ljava/util/logging/Level;Ljava/lang/String;Ljava/lang/Throwable;)V") => Self::Message(Message::Thrown, false),
        (Logger, "log", "(Ljava/util/logging/Level;Ljava/util/function/Supplier;)V") => Self::Message(Message::Supplier, false),
        (Logger, "log", "(Ljava/util/logging/Level;Ljava/lang/Throwable;Ljava/util/function/Supplier;)V") => Self::Message(Message::ThrownSupplier, false),
        (Logger, "logp", "(Ljava/util/logging/Level;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V") => Self::Message(Message::Text, true),
        (Logger, "logp", "(Ljava/util/logging/Level;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/Object;)V") => Self::Message(Message::Parameter, true),
        (Logger, "logp", "(Ljava/util/logging/Level;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;[Ljava/lang/Object;)V") => Self::Message(Message::Parameters, true),
        (Logger, "logp", "(Ljava/util/logging/Level;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/Throwable;)V") => Self::Message(Message::Thrown, true),
        (Logger, "logp", "(Ljava/util/logging/Level;Ljava/lang/String;Ljava/lang/String;Ljava/util/function/Supplier;)V") => Self::Message(Message::Supplier, true),
        (Logger, "logp", "(Ljava/util/logging/Level;Ljava/lang/String;Ljava/lang/String;Ljava/lang/Throwable;Ljava/util/function/Supplier;)V") => Self::Message(Message::ThrownSupplier, true),
        (Logger, "isLoggable", LEVEL_TEST) => Self::Loggable,
    }

    const SHORTCUTS: &[(&str, &str)] = &[
        ("severe", "SEVERE"),
        ("warning", "WARNING"),
        ("info", "INFO"),
        ("config", "CONFIG"),
        ("fine", "FINE"),
        ("finer", "FINER"),
        ("finest", "FINEST"),
    ];

    pub(super) fn find(name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(Logger, name, descriptor).or_else(|| {
            let lazy = match descriptor {
                "(Ljava/lang/String;)V" => false,
                "(Ljava/util/function/Supplier;)V" => true,
                _ => return None,
            };
            Self::SHORTCUTS.iter().find_map(|&(method, level)| {
                (name == method).then_some(Self::Shortcut(level, lazy))
            })
        })
    }

    pub(super) fn signatures() -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(Logger).chain(Self::SHORTCUTS.iter().flat_map(|&(name, _)| {
            [
                (name, "(Ljava/lang/String;)V"),
                (name, "(Ljava/util/function/Supplier;)V"),
            ]
        }))
    }

    pub(super) fn since(self) -> u16 {
        if matches!(self, Self::BundleMessage(_, false, _)) {
            9
        } else {
            8
        }
    }
    pub(super) fn access(self) -> u16 {
        match self {
            Self::BundleMessage(Message::Parameters, _, false) => {
                PUBLIC | crate::java::classfile::VARARGS
            }
            Self::Init => PROTECTED,
            Self::Global => PUBLIC | STATIC | FINAL,
            Self::Named(_) | Self::Anonymous(_) => PUBLIC | STATIC,
            _ => PUBLIC,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Init => {
                put(class, 0, NAME, [W::LocalGet(1)], code);
                put(class, 0, USE_PARENT, [W::I32Const(1)], code);
                apply_bundle(class, 0, 2, 3, linker, code);
                return Ok(vec![PAYLOAD]);
            }
            Self::Global => {
                code.extend([
                    W::Call(linker.initialize(class)),
                    W::GlobalGet(linker.object_constant(LOGGER, "global").index),
                ]);
            }
            Self::Named(bundle) => return named(class, bundle, linker, code),
            Self::Anonymous(bundle) => return anonymous(class, bundle, linker, code),
            Self::Read(index) => field(class, index, 0, code),
            Self::Write(index) => {
                if index == PARENT {
                    nonnull(1, linker, code);
                }
                put(class, 0, index, [W::LocalGet(1)], code);
            }
            Self::Parent => return parent(class, linker, code),
            Self::Bundle => return set_bundle(class, linker, code),
            Self::Loggable => return is_loggable(class, linker, code),
            Self::Record => return publish(class, linker, code),
            Self::Message(kind, explicit) => {
                return message(class, kind, explicit, None, linker, code);
            }
            Self::BundleMessage(kind, explicit, named) => {
                return message(class, kind, explicit, Some(named), linker, code);
            }
            Self::Trace(label, kind) => return trace(class, label, kind, linker, code),
            Self::Shortcut(level, lazy) => {
                code.push(W::LocalGet(0));
                level_constant(level, linker, code);
                let descriptor = if lazy {
                    "(Ljava/util/logging/Level;Ljava/util/function/Supplier;)V"
                } else {
                    "(Ljava/util/logging/Level;Ljava/lang/String;)V"
                };
                code.extend([
                    W::LocalGet(1),
                    W::Call(virtual_call(LOGGER, "log", descriptor, linker)?),
                ]);
            }
            Self::Handlers => return handlers(class, linker, code),
            Self::UpdateHandlers(add) => return update_handlers(class, add, linker, code),
        }
        Ok(vec![])
    }
}

pub(in crate::wasm::bytecode) fn global_constant<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let registry = linker.logging_registry();
    code.push(W::Call(concat::word("", linker)));
    level_constant("INFO", linker, code);
    code.extend([
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::I32Const(1),
        W::RefNull(NULL_REF),
        W::I32Const(0),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::StructNew(class),
        W::GlobalSet(registry.root),
        W::Call(concat::word("global", linker)),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::I32Const(1),
        W::GlobalGet(registry.root),
        W::I32Const(1),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::StructNew(class),
        W::LocalTee(0),
        W::GlobalSet(registry.head),
    ]);
    initial_level(class, W::GlobalGet(registry.root), linker, code)?;
    initial_level(class, W::LocalGet(0), linker, code)?;
    code.push(W::LocalGet(0));
    Ok(())
}

// Read configuration only on registration. Looking up an existing logger
// must preserve any subsequent programmatic setLevel call.
fn initial_level<R: Read + Seek>(
    class: u32,
    target: W<'static>,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    use crate::wasm::bytecode::instant::static_call;
    let manager = Builtin::Logging(Class::LogManager);
    c.push(W::Block(BlockType::Empty));
    exceptions::open_catch(c);
    c.extend([
        target.clone(),
        W::RefCastNonNull(HeapType::Concrete(class)),
        W::Call(static_call(
            class,
            manager,
            "getLogManager",
            "()Ljava/util/logging/LogManager;",
            l,
        )?),
        target,
        W::RefCastNonNull(HeapType::Concrete(class)),
        W::StructGet {
            struct_type_index: class,
            field_index: NAME,
        },
        W::Call(concat::word(".level", l)),
        W::Call(l.concatenate_strings(2)),
        W::Call(virtual_call(
            manager,
            "getProperty",
            "(Ljava/lang/String;)Ljava/lang/String;",
            l,
        )?),
        W::BrOnNull(2),
        W::Call(virtual_call(Builtin::String, "trim", STRING, l)?),
        W::Call(static_call(
            class,
            Builtin::LoggingLevel,
            "parse",
            "(Ljava/lang/String;)Ljava/util/logging/Level;",
            l,
        )?),
        W::StructSet {
            struct_type_index: class,
            field_index: LEVEL_FIELD,
        },
        W::Br(2),
    ]);
    exceptions::close_catch(c);
    c.extend([W::Drop, W::End]);
    Ok(())
}

fn apply_bundle<R: Read + Seek>(
    class: u32,
    logger: u32,
    name: u32,
    temporary: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::LocalGet(name),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    field(class, BUNDLE_NAME, logger, code);
    code.extend([
        W::LocalTee(temporary),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(name),
        W::Call(linker.archive_bundle()),
        W::LocalSet(temporary),
    ]);
    put(class, logger, BUNDLE_FIELD, [W::LocalGet(temporary)], code);
    put(class, logger, BUNDLE_NAME, [W::LocalGet(name)], code);
    code.extend([
        W::Else,
        W::LocalGet(temporary),
        W::LocalGet(name),
        W::Call(linker.string_equals()),
        W::I32Eqz,
    ]);
    reject(Builtin::IllegalArgumentException, linker, code);
    code.extend([W::End, W::End]);
}

fn set_bundle<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    code.extend([
        W::LocalGet(1),
        W::Call(virtual_call(
            RESOURCE_BUNDLE,
            "getBaseBundleName",
            STRING,
            linker,
        )?),
        W::LocalTee(2),
        W::RefIsNull,
    ]);
    reject(Builtin::IllegalArgumentException, linker, code);
    code.extend([
        W::LocalGet(2),
        W::Call(virtual_call(Builtin::String, "isEmpty", "()Z", linker)?),
    ]);
    reject(Builtin::IllegalArgumentException, linker, code);
    field(class, BUNDLE_NAME, 0, code);
    code.extend([
        W::LocalTee(3),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(3),
        W::LocalGet(2),
        W::Call(linker.string_equals()),
        W::I32Eqz,
    ]);
    reject(Builtin::IllegalArgumentException, linker, code);
    code.push(W::End);
    put(class, 0, BUNDLE_NAME, [W::LocalGet(2)], code);
    put(class, 0, BUNDLE_FIELD, [W::LocalGet(1)], code);
    Ok(vec![PAYLOAD, PAYLOAD])
}

fn named<R: Read + Seek>(
    class: u32,
    bundle: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    nonnull(0, linker, code);
    let found = if bundle { 2 } else { 1 };
    let registry = linker.logging_registry();
    lookup_registered(0, found, linker, code);
    code.extend([
        W::LocalGet(found),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    if bundle {
        apply_bundle(class, found, 1, found + 1, linker, code);
    }
    code.extend([
        W::LocalGet(found),
        W::Return,
        W::End,
        W::StructNewDefault(class),
        W::LocalSet(found),
    ]);
    put(class, found, NAME, [W::LocalGet(0)], code);
    put(class, found, USE_PARENT, [W::I32Const(1)], code);
    put(class, found, REGISTERED, [W::I32Const(1)], code);
    if bundle {
        apply_bundle(class, found, 1, found + 1, linker, code);
    }
    initial_level(class, W::LocalGet(found), linker, code)?;
    put(class, found, NEXT, [W::GlobalGet(registry.head)], code);
    code.extend([W::LocalGet(found), W::GlobalSet(registry.head)]);
    configuration::handlers(class, found, true, found + 1, found + 2, linker, code)?;
    code.push(W::LocalGet(found));
    Ok(vec![PAYLOAD; 3])
}

fn anonymous<R: Read + Seek>(
    class: u32,
    bundle: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    code.push(W::Call(linker.initialize(class)));
    let output = u32::from(bundle);
    let root = linker.logging_registry().root;
    code.extend([W::StructNewDefault(class), W::LocalSet(output)]);
    put(class, output, USE_PARENT, [W::I32Const(1)], code);
    put(class, output, PARENT, [W::GlobalGet(root)], code);
    if bundle {
        apply_bundle(class, output, 0, output + 1, linker, code);
    }
    code.push(W::LocalGet(output));
    Ok(vec![PAYLOAD; if bundle { 2 } else { 1 }])
}

fn parent<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (best, current, name, candidate_name, length, candidate_length, best_length) =
        (1, 2, 3, 4, 5, 6, 7);
    field(class, PARENT, 0, code);
    code.extend([
        W::LocalTee(best),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(best),
        W::Return,
        W::End,
    ]);
    field(class, REGISTERED, 0, code);
    code.extend([
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
    ]);
    let registry = linker.logging_registry();
    let len = virtual_call(Builtin::String, "length", "()I", linker)?;
    let prefix = virtual_call(
        Builtin::String,
        "startsWith",
        "(Ljava/lang/String;)Z",
        linker,
    )?;
    let char_at = virtual_call(Builtin::String, "charAt", "(I)C", linker)?;
    field(class, NAME, 0, code);
    code.extend([
        W::LocalTee(name),
        W::Call(len),
        W::LocalSet(length),
        W::GlobalGet(registry.root),
        W::LocalSet(best),
        W::GlobalGet(registry.head),
        W::LocalSet(current),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(current),
        W::RefIsNull,
        W::BrIf(1),
    ]);
    field(class, NAME, current, code);
    code.extend([
        W::LocalTee(candidate_name),
        W::Call(len),
        W::LocalTee(candidate_length),
        W::LocalGet(best_length),
        W::I32GtS,
        W::LocalGet(candidate_length),
        W::LocalGet(length),
        W::I32LtS,
        W::I32And,
        W::If(BlockType::Empty),
        W::LocalGet(name),
        W::LocalGet(candidate_length),
        W::Call(char_at),
        W::I32Const(i32::from(b'.')),
        W::I32Eq,
        W::LocalGet(name),
        W::LocalGet(candidate_name),
        W::Call(prefix),
        W::I32And,
        W::If(BlockType::Empty),
        W::LocalGet(current),
        W::LocalSet(best),
        W::LocalGet(candidate_length),
        W::LocalSet(best_length),
        W::End,
        W::End,
    ]);
    field(class, NEXT, current, code);
    code.extend([
        W::LocalSet(current),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(best),
    ]);
    Ok(vec![
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        ValType::I32,
    ])
}

fn reject<R: Read + Seek>(error: Builtin, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.push(W::If(BlockType::Empty));
    code.extend(exceptions::throw_new(linker.exception(error)));
    code.push(W::End);
}

fn is_loggable<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (current, level, requested) = (2, 3, 4);
    nonnull(1, linker, code);
    level_number(1, linker, code);
    code.extend([
        W::LocalSet(requested),
        W::LocalGet(0),
        W::LocalSet(current),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(current),
        W::RefIsNull,
        W::BrIf(1),
    ]);
    field(class, LEVEL_FIELD, current, code);
    code.extend([
        W::LocalTee(level),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    level_number(level, linker, code);
    code.extend([
        W::LocalTee(requested + 1),
        W::I32Const(i32::MAX),
        W::I32Ne,
        W::LocalGet(requested),
        W::LocalGet(requested + 1),
        W::I32GeS,
        W::I32And,
        W::Return,
        W::End,
        W::LocalGet(current),
        W::Call(virtual_call(LOGGER, "getParent", RESULT, linker)?),
        W::LocalSet(current),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(requested),
        W::I32Const(800),
        W::I32GeS,
    ]);
    Ok(vec![PAYLOAD, PAYLOAD, ValType::I32, ValType::I32])
}

fn publish<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (current, handlers, index, count) = (2, 3, 4, 5);
    let array = linker.classes.load(HANDLERS_ARRAY)?;
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(virtual_call(RECORD, "getLevel", LEVEL, linker)?),
        W::Call(virtual_call(LOGGER, "isLoggable", LEVEL_TEST, linker)?),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::Return,
        W::End,
    ]);
    field(class, FILTER_FIELD, 0, code);
    code.extend([
        W::LocalTee(current),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(current),
        W::LocalGet(1),
        W::Call(virtual_call(FILTER_TYPE, "isLoggable", GET_RECORD, linker)?),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::Return,
        W::End,
        W::End,
        W::LocalGet(0),
        W::LocalSet(current),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(current),
        W::RefIsNull,
        W::BrIf(1),
        W::LocalGet(current),
        W::Call(virtual_call(LOGGER, "getHandlers", GET_HANDLERS, linker)?),
        W::LocalSet(handlers),
        W::LocalGet(handlers),
        W::RefCastNonNull(HeapType::Concrete(array)),
        W::ArrayLen,
        W::LocalSet(count),
        W::I32Const(0),
        W::LocalSet(index),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(index),
        W::LocalGet(count),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(handlers),
        W::RefCastNonNull(HeapType::Concrete(array)),
        W::LocalGet(index),
        W::ArrayGet(array),
        W::LocalGet(1),
        W::Call(virtual_call(HANDLER, "publish", PUT_RECORD, linker)?),
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(index),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(current),
        W::Call(virtual_call(LOGGER, "getUseParentHandlers", "()Z", linker)?),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(current),
        W::Call(virtual_call(LOGGER, "getParent", RESULT, linker)?),
        W::LocalSet(current),
        W::Br(0),
        W::End,
        W::End,
    ]);
    Ok(vec![PAYLOAD, PAYLOAD, ValType::I32, ValType::I32])
}

fn message<R: Read + Seek>(
    class: u32,
    kind: Message,
    explicit: bool,
    bundle: Option<bool>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let message = if explicit { 4 } else { 2 } + u32::from(bundle.is_some());
    let extra = message + 1;
    let output = match kind {
        Message::Parameter | Message::Parameters | Message::Thrown | Message::ThrownSupplier => {
            extra + 1
        }
        _ => extra,
    };
    let current = output + 1;
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(virtual_call(LOGGER, "isLoggable", LEVEL_TEST, linker)?),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::Return,
        W::End,
    ]);
    let record = linker.builtin_instance(RECORD);
    let constructor = MethodRef {
        class: RECORD.name().into(),
        name: "<init>".into(),
        descriptor: record::CONSTRUCTOR.into(),
    };
    let init = linker
        .construct(class, &constructor, record, record)?
        .expect("LogRecord constructor");
    code.extend([
        W::StructNewDefault(record),
        W::LocalTee(output),
        W::LocalGet(1),
    ]);
    match kind {
        Message::Supplier | Message::ThrownSupplier => {
            let get = MethodRef {
                class: "java/util/function/Supplier".into(),
                name: "get".into(),
                descriptor: "()Ljava/lang/Object;".into(),
            };
            code.extend([
                W::LocalGet(if matches!(kind, Message::ThrownSupplier) {
                    extra
                } else {
                    message
                }),
                W::Call(linker.virtual_call(class, &get, true)?.0),
            ]);
            let string = linker.classes.load_builtin(Builtin::String);
            linker.checked_cast(string, current, code);
        }
        _ => code.push(W::LocalGet(message)),
    }
    code.push(W::Call(init));
    match kind {
        Message::Parameter => {
            let array = linker.classes.load("[Ljava/lang/Object;")?;
            put(
                record,
                output,
                record::PARAMETERS,
                [
                    W::LocalGet(extra),
                    W::ArrayNewFixed {
                        array_type_index: array,
                        array_size: 1,
                    },
                ],
                code,
            );
        }
        Message::Parameters => put(
            record,
            output,
            record::PARAMETERS,
            [W::LocalGet(extra)],
            code,
        ),
        Message::Thrown => put(record, output, record::THROWN, [W::LocalGet(extra)], code),
        Message::ThrownSupplier => {
            put(record, output, record::THROWN, [W::LocalGet(message)], code)
        }
        _ => {}
    }
    if explicit {
        put(record, output, record::SOURCE_CLASS, [W::LocalGet(2)], code);
        put(
            record,
            output,
            record::SOURCE_METHOD,
            [W::LocalGet(3)],
            code,
        );
    }
    put(
        record,
        output,
        record::LOGGER,
        [
            W::LocalGet(0),
            W::RefCastNonNull(HeapType::Concrete(class)),
            W::StructGet {
                struct_type_index: class,
                field_index: NAME,
            },
        ],
        code,
    );

    if let Some(named) = bundle {
        let arg = message - 1;
        code.extend([
            W::LocalGet(arg),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        if named {
            put(
                record,
                output,
                record::BUNDLE_NAME,
                [W::LocalGet(arg)],
                code,
            );
            // A bundle named by logrb belongs to the application. Resolve it
            // through the thread context loader, falling back to the system loader.
            use crate::wasm::bytecode::instant::static_call;
            let locale = static_call(
                class,
                Builtin::by_name("java/util/Locale").unwrap(),
                "getDefault",
                "()Ljava/util/Locale;",
                linker,
            )?;
            let context = virtual_call(
                Builtin::Thread, "getContextClassLoader", "()Ljava/lang/ClassLoader;", linker,
            )?;
            let system = static_call(
                class, Builtin::ClassLoader, "getSystemClassLoader", "()Ljava/lang/ClassLoader;", linker,
            )?;
            let get = static_call(
                class,
                RESOURCE_BUNDLE,
                "getBundle",
                "(Ljava/lang/String;Ljava/util/Locale;Ljava/lang/ClassLoader;)Ljava/util/ResourceBundle;",
                linker,
            )?;
            code.push(W::Block(BlockType::Empty));
            exceptions::open_catch(code);
            put(
                record,
                output,
                record::BUNDLE_FIELD,
                [
                    W::LocalGet(arg),
                    W::Call(locale),
                    W::Block(BlockType::Result(PAYLOAD)),
                    W::Call(linker.current_thread()),
                    W::Call(context),
                    W::BrOnNonNull(0),
                    W::Call(system),
                    W::End,
                    W::Call(get),
                ],
                code,
            );
            code.push(W::Br(2));
            exceptions::close_catch(code);
            code.extend([W::Drop, W::End]);
        } else {
            put(
                record,
                output,
                record::BUNDLE_FIELD,
                [W::LocalGet(arg)],
                code,
            );
            let get = virtual_call(RESOURCE_BUNDLE, "getBaseBundleName", STRING, linker)?;
            put(
                record,
                output,
                record::BUNDLE_NAME,
                [W::LocalGet(arg), W::Call(get)],
                code,
            );
        }
        code.extend([
            W::End,
            W::LocalGet(0),
            W::LocalGet(output),
            W::Call(virtual_call(LOGGER, "log", PUT_RECORD, linker)?),
        ]);
        return Ok(vec![PAYLOAD, PAYLOAD]);
    }
    // Convenience calls use the closest configured bundle in the parent chain.
    code.extend([
        W::LocalGet(0),
        W::LocalSet(current),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(current),
        W::RefIsNull,
        W::BrIf(1),
    ]);
    field(class, BUNDLE_FIELD, current, code);
    code.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
    for (target, source) in [
        (record::BUNDLE_FIELD, BUNDLE_FIELD),
        (record::BUNDLE_NAME, BUNDLE_NAME),
    ] {
        let mut bundle = Vec::new();
        field(class, source, current, &mut bundle);
        put(record, output, target, bundle, code);
    }
    code.extend([
        W::Br(2),
        W::End,
        W::LocalGet(current),
        W::Call(virtual_call(LOGGER, "getParent", RESULT, linker)?),
        W::LocalSet(current),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(0),
        W::LocalGet(output),
        W::Call(virtual_call(LOGGER, "log", PUT_RECORD, linker)?),
    ]);
    Ok(vec![PAYLOAD, PAYLOAD])
}

fn array_cast(array: u32) -> W<'static> {
    W::RefCastNonNull(HeapType::Concrete(array))
}

fn array_copy(array: u32) -> W<'static> {
    W::ArrayCopy {
        array_type_index_dst: array,
        array_type_index_src: array,
    }
}

fn handlers<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let array = linker.classes.load(HANDLERS_ARRAY)?;
    // A null root array means its handlers haven't been initialized yet.
    // Publish an empty array before invoking constructors, which can log.
    code.extend([
        W::LocalGet(0),
        W::GlobalGet(linker.logging_registry().root),
        W::RefEq,
        W::If(BlockType::Empty),
    ]);
    field(class, HANDLERS, 0, code);
    code.extend([W::RefIsNull, W::If(BlockType::Empty)]);
    put(
        class,
        0,
        HANDLERS,
        [W::I32Const(0), W::ArrayNewDefault(array)],
        code,
    );
    configuration::handlers(class, 0, false, 1, 3, linker, code)?;
    code.extend([W::End, W::End]);
    field(class, HANDLERS, 0, code);
    code.extend([
        W::LocalTee(1),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::ArrayNewDefault(array),
        W::Return,
        W::End,
        W::LocalGet(1),
        array_cast(array),
        W::ArrayLen,
        W::LocalTee(2),
        W::ArrayNewDefault(array),
        W::LocalTee(3),
        array_cast(array),
        W::I32Const(0),
        W::LocalGet(1),
        array_cast(array),
        W::I32Const(0),
        W::LocalGet(2),
        array_copy(array),
        W::LocalGet(3),
    ]);
    Ok(vec![PAYLOAD, ValType::I32, PAYLOAD])
}

fn update_handlers<R: Read + Seek>(
    class: u32,
    add: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let array = linker.classes.load(HANDLERS_ARRAY)?;
    let (previous, length, result, index) = (2, 3, 4, 5);
    if add {
        nonnull(1, linker, code);
    }
    field(class, HANDLERS, 0, code);
    code.extend([
        W::RefIsNull,
        W::LocalGet(0),
        W::GlobalGet(linker.logging_registry().root),
        W::RefEq,
        W::I32And,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Call(virtual_call(LOGGER, "getHandlers", GET_HANDLERS, linker)?),
        W::Drop,
        W::End,
    ]);
    field(class, HANDLERS, 0, code);
    code.extend([W::LocalTee(previous), W::RefIsNull, W::If(BlockType::Empty)]);
    if add {
        code.extend([
            W::LocalGet(1),
            W::ArrayNewFixed {
                array_type_index: array,
                array_size: 1,
            },
            W::LocalSet(result),
        ]);
        put(class, 0, HANDLERS, [W::LocalGet(result)], code);
    }
    code.extend([
        W::Return,
        W::End,
        W::LocalGet(previous),
        array_cast(array),
        W::ArrayLen,
        W::LocalSet(length),
    ]);
    if add {
        code.extend([
            W::LocalGet(length),
            W::I32Const(1),
            W::I32Add,
            W::ArrayNewDefault(array),
            W::LocalTee(result),
            array_cast(array),
            W::I32Const(0),
            W::LocalGet(previous),
            array_cast(array),
            W::I32Const(0),
            W::LocalGet(length),
            array_copy(array),
            W::LocalGet(result),
            array_cast(array),
            W::LocalGet(length),
            W::LocalGet(1),
            W::ArraySet(array),
        ]);
    } else {
        let equals = record::static_call(
            class,
            Builtin::Objects,
            "equals",
            "(Ljava/lang/Object;Ljava/lang/Object;)Z",
            linker,
        )?;
        code.extend([
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(index),
            W::LocalGet(length),
            W::I32GeU,
            W::If(BlockType::Empty),
            W::Return,
            W::End,
            W::LocalGet(1),
            W::LocalGet(previous),
            array_cast(array),
            W::LocalGet(index),
            W::ArrayGet(array),
            W::Call(equals),
            W::BrIf(1),
            W::LocalGet(index),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(index),
            W::Br(0),
            W::End,
            W::End,
            W::LocalGet(length),
            W::I32Const(1),
            W::I32Sub,
            W::ArrayNewDefault(array),
            W::LocalTee(result),
            array_cast(array),
            W::I32Const(0),
            W::LocalGet(previous),
            array_cast(array),
            W::I32Const(0),
            W::LocalGet(index),
            array_copy(array),
            W::LocalGet(result),
            array_cast(array),
            W::LocalGet(index),
            W::LocalGet(previous),
            array_cast(array),
            W::LocalGet(index),
            W::I32Const(1),
            W::I32Add,
            W::LocalGet(length),
            W::LocalGet(index),
            W::I32Sub,
            W::I32Const(1),
            W::I32Sub,
            array_copy(array),
        ]);
    }
    put(class, 0, HANDLERS, [W::LocalGet(result)], code);
    Ok(vec![PAYLOAD, ValType::I32, PAYLOAD, ValType::I32])
}

fn trace<R: Read + Seek>(
    class: u32,
    label: &str,
    kind: Message,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use W::{Call, LocalGet as Get, LocalSet as Set};
    c.push(Get(0));
    level_constant("FINER", l, c);
    c.extend([Get(1), Get(2), Call(concat::word(label, l))]);
    let mut locals = vec![];
    let desc = match kind {
        Message::Text => {
            "(Ljava/util/logging/Level;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V"
        }
        Message::Parameter => {
            c.push(Get(3));
            "(Ljava/util/logging/Level;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/Object;)V"
        }
        Message::Thrown => {
            c.push(Get(3));
            "(Ljava/util/logging/Level;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/Throwable;)V"
        }
        _ => {
            locals.extend([PAYLOAD, ValType::I32]);
            let array = l.classes.load("[Ljava/lang/Object;")?;
            let decimal = crate::wasm::bytecode::instant::static_call(
                class,
                Builtin::Wrapper(crate::wasm::bytecode::boxing::Primitive::Int),
                "toString",
                "(I)Ljava/lang/String;",
                l,
            )?;
            c.extend([
                Set(4),
                Get(3),
                W::RefIsNull,
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::Block(BlockType::Empty),
                W::Loop(BlockType::Empty),
                Get(5),
                Get(3),
                array_cast(array),
                W::ArrayLen,
                W::I32GeU,
                W::BrIf(1),
                Get(4),
                Call(concat::word(" {", l)),
                Get(5),
                Call(decimal),
                Call(concat::word("}", l)),
                Call(l.concatenate_strings(4)),
                Set(4),
                Get(5),
                W::I32Const(1),
                W::I32Add,
                Set(5),
                W::Br(0),
                W::End,
                W::End,
                W::End,
                Get(4),
                Get(3),
            ]);
            "(Ljava/util/logging/Level;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;[Ljava/lang/Object;)V"
        }
    };
    c.push(Call(virtual_call(LOGGER, "logp", desc, l)?));
    Ok(locals)
}
pub(super) fn add_registered<R: Read + Seek>(
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let logger = l.classes.load_builtin(LOGGER);
    let registry = l.logging_registry();
    nonnull(1, l, c);
    c.extend([
        W::LocalGet(1),
        W::Call(virtual_call(LOGGER, "getName", STRING, l)?),
        W::LocalSet(2),
    ]);
    nonnull(2, l, c);
    lookup_registered(2, 3, l, c);
    c.extend([
        W::LocalGet(3),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
    field(logger, LEVEL_FIELD, 1, c);
    c.extend([W::RefIsNull, W::If(BlockType::Empty)]);
    initial_level(logger, W::LocalGet(1), l, c)?;
    c.push(W::End);
    put(logger, 1, NEXT, [W::GlobalGet(registry.head)], c);
    put(logger, 1, REGISTERED, [W::I32Const(1)], c);
    c.extend([W::LocalGet(1), W::GlobalSet(registry.head), W::I32Const(1)]);
    Ok(vec![PAYLOAD; 2])
}
