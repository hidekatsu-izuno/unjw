//! Service-loaded ValueExtractors call back synchronously. A receiver holds
//! the original validation context and dispatches to the linked constraint,
//! so even mutable elements are checked before extractValues resumes.
use super::super::exceptions;
use super::index::{CURRENT, RESULT, ROOT, ROOT_TYPE, TEMP};
use super::*;
use std::cell::RefCell;

pub(super) mod context;
mod projection;
mod selection;
mod unwrapping;
pub(super) use selection::Choice;
pub(super) mod providers;
const RECEIVER: &str = "jakarta/validation/valueextraction/ValueExtractor$ValueReceiver";
const METHOD: &str =
    "(Ljava/lang/Object;Ljakarta/validation/valueextraction/ValueExtractor$ValueReceiver;)V";
const FRAME: u32 = 6;
const ID: u32 = 9;
const FAILED: u32 = 10;
pub(super) const NAME: u32 = 11;
pub(super) const POSITION: u32 = 12;
pub(super) const MODE: u32 = 13;
const VISITS: u32 = 14;
pub(super) const ORDINAL: u32 = 15;
const CAPTURED: [u32; 8] = [
    0,
    1,
    5,
    FRAME,
    RESULT,
    ROOT,
    ROOT_TYPE,
    sequence_default::REQUESTED,
];
pub(super) const FIELDS: &[ValType] = &[
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    ValType::I32,
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    PAYLOAD,
    ValType::I32,
];

#[derive(Default)]
pub(super) struct Extractors {
    pub(super) providers: Vec<providers::Provider>,
    pub(super) services: usize,
    subtypes: std::collections::HashMap<String, Vec<(usize, Option<u8>)>>,
    bindings: std::collections::HashMap<String, Vec<projection::Binding>>,
    standard: RefCell<
        std::collections::HashMap<
            &'static str,
            std::collections::HashMap<String, projection::Standard>,
        >,
    >,
    callbacks: RefCell<Vec<Code>>,
}

pub(super) fn receiver(exec: bool) -> Class {
    if exec {
        ExecutableReceiver
    } else {
        BeanReceiver
    }
}
pub(super) fn interface() -> Builtin {
    Builtin::by_name(RECEIVER).unwrap()
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Mode {
    Value,
    Iterable,
    Indexed,
    Keyed,
}
pub(super) fn receive<R: Read + Seek>(
    mode: Mode,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let exec = l.classes.builtin(class) == Some(B(ExecutableReceiver));
    let store = |field_index| W::StructSet {
        struct_type_index: class,
        field_index,
    };
    c.extend([
        W::LocalGet(0),
        cast(class),
        W::LocalGet(1),
        store(NAME),
        W::LocalGet(0),
        cast(class),
        W::I32Const(mode as i32),
        store(MODE),
        W::LocalGet(0),
        cast(class),
    ]);
    let value = match mode {
        Mode::Indexed => {
            c.extend([
                W::LocalGet(2),
                W::Call(static_call(
                    class,
                    Builtin::Wrapper(Primitive::Int),
                    "valueOf",
                    "(I)Ljava/lang/Integer;",
                    l,
                )?),
            ]);
            3
        }
        Mode::Keyed => {
            c.push(W::LocalGet(2));
            3
        }
        _ => {
            c.push(W::RefNull(NULL_REF));
            2
        }
    };
    c.push(store(POSITION));
    c.extend([W::LocalGet(0), cast(class)]);
    field(class, ORDINAL, 0, c);
    c.extend([W::I32Const(1), W::I32Add, store(ORDINAL)]);
    field(class, 0, 0, c);
    let (name, descriptor) = if exec {
        ("unjwInvoke", INVOKE_SCAN)
    } else {
        ("unjwCheck", SCAN)
    };
    c.extend([
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::LocalGet(value),
        W::RefNull(NULL_REF),
        W::LocalGet(0),
    ]);
    field(class, VISITS, 0, c);
    c.extend([
        W::Call(virtual_call_from(class, B(Engine), name, descriptor, l)?),
        W::Drop,
    ]);
    Ok(())
}

pub(super) struct Resume {
    outer: Code,
    slot: usize,
    receiver: u32,
}
impl Extractors {
    pub(super) fn services<R: Read + Seek>(&mut self, l: &mut Linker<R>) -> Result<()> {
        self.providers = providers::read(l)?.unwrap_or_default();
        self.services = self.providers.len();
        Ok(())
    }

    // A legacy @Valid on a wrapper can select one active
    // extractor. A class present in the archive need not be registered.
    pub(super) fn cascade<R: Read + Seek>(
        &self,
        ty: &str,
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<Vec<Option<u8>>> {
        let Some(name) = ty.strip_prefix('L').and_then(|ty| ty.strip_suffix(';')) else {
            return Ok(Vec::new());
        };
        let mut arguments = Vec::new();
        for b in self.bindings.get(name).into_iter().flatten() {
            if !arguments.contains(&b.argument) {
                arguments.push(b.argument);
            }
        }
        // Multiple active type parameters make legacy @Valid ambiguous.
        // Parent and child extractors for one parameter are alternatives.
        if arguments.len() > 1 {
            c.push(W::I32Const(0));
            for &argument in &arguments {
                c.push(W::I32Const(0));
                for b in self.bindings[name]
                    .iter()
                    .filter(|b| b.argument == argument)
                {
                    if b.slot < self.services {
                        c.extend([W::Drop, W::I32Const(1)]);
                        break;
                    }
                    Self::missing(b.slot, l, c)?;
                    c.extend([W::I32Eqz, W::I32Or]);
                }
                c.push(W::I32Add);
            }
            c.extend([W::I32Const(1), W::I32GtU, W::If(EMPTY)]);
            throw(B(DeclarationException), l, c);
            c.push(W::End);
        }
        Ok(arguments)
    }

    fn missing<R: Read + Seek>(provider: usize, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
        let engine = l.builtin_instance(B(Engine));
        // An implementation merely present in the archive is not active.
        // Earlier snapshots may have no array, fewer service slots or a
        // null registration for the requested container.
        let array = l.classes.load("[Ljava/lang/Object;")?;
        c.extend([W::Block(BlockType::Result(ValType::I32)), W::I32Const(1)]);
        field(engine, 1, 0, c);
        c.extend([
            W::LocalTee(TEMP),
            W::RefIsNull,
            W::BrIf(0),
            W::LocalGet(TEMP),
            cast(array),
            W::ArrayLen,
            W::I32Const(provider as i32),
            W::I32LeU,
            W::BrIf(0),
            W::Drop,
            W::LocalGet(TEMP),
            cast(array),
            W::I32Const(provider as i32),
            W::ArrayGet(array),
            W::RefIsNull,
            W::End,
        ]);
        Ok(())
    }

    pub(super) fn start<R: Read + Seek>(
        &self,
        name: &str,
        choice: &Choice,
        fallback: Option<Code>,
        exec: bool,
        layers: &[container::Layer],
        source: u32,
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<Resume> {
        let receiver = l.builtin_instance(B(receiver(exec)));
        let state = l.builtin_instance(B(ExtractorState));
        let engine = l.builtin_instance(B(Engine));
        let (provider, optional) = self.choose(name, choice, source + 3, false, l, c)?;
        let standard = choice.standard.filter(|_| optional);
        if standard.is_some() {
            // The fallback iterator's index is unused until the branch is taken.
            c.push(W::LocalSet(source + 7));
        } else if optional {
            c.push(W::If(EMPTY));
            if let Some(body) = fallback {
                c.extend(body);
            } else {
                throw(B(DeclarationException), l, c);
            }
            c.push(W::Else);
        }
        let slot = self.callbacks.borrow().len();
        self.callbacks.borrow_mut().push(Vec::new());
        c.extend([W::LocalGet(CURRENT), W::RefIsNull, W::I32Eqz, W::If(EMPTY)]);
        for local in CAPTURED {
            c.push(W::LocalGet(local));
        }
        c.push(W::RefNull(NULL_REF));
        for layer in layers {
            c.extend([
                W::LocalGet(layer.source),
                W::LocalGet(layer.key),
                W::LocalGet(layer.index),
                W::StructNew(state),
            ]);
        }
        c.extend([
            W::I32Const(slot as i32),
            W::I32Const(0),
            W::RefNull(NULL_REF),
            W::RefNull(NULL_REF),
            W::I32Const(0),
            W::LocalGet(visits::CACHE),
            W::I32Const(0),
            W::StructNew(receiver),
            W::LocalSet(source),
        ]);
        if let Some(kind) = standard {
            c.extend([W::LocalGet(source + 7), W::If(EMPTY)]);
            container::forward_standard(kind, layers.len() + 1, source, l, c)?;
            c.push(W::Else);
        }
        c.push(W::Block(EMPTY));
        exceptions::open_catch(c);
        field(engine, 1, 0, c);
        let array = l.classes.load("[Ljava/lang/Object;")?;
        let service = Builtin::by_name(providers::SERVICE).unwrap();
        c.extend([
            cast(array),
            provider,
            W::ArrayGet(array),
            W::LocalGet(CURRENT),
            W::LocalGet(source),
            W::Call(virtual_call(service, "extractValues", METHOD, l)?),
            W::Br(2),
        ]);
        exceptions::close_catch(c);
        c.push(W::LocalTee(TEMP));
        let runtime = l.classes.load_builtin(Builtin::RuntimeException);
        l.type_test(runtime, c);
        c.extend([W::I32Eqz, W::LocalGet(TEMP)]);
        let error = l.classes.load_builtin(ERROR);
        l.type_test(error, c);
        c.extend([
            W::I32Or,
            W::If(EMPTY),
            W::LocalGet(TEMP),
            W::Throw(exceptions::TAG),
            W::End,
        ]);
        c.extend(exceptions::new_throwable(
            l.exception(ERROR),
            W::LocalGet(TEMP),
            W::RefNull(NULL_REF),
            true,
        ));
        c.extend([W::Throw(exceptions::TAG), W::End]);
        if standard.is_some() {
            c.push(W::End);
        }
        c.push(W::LocalGet(sequence_default::FAILED));
        field(receiver, FAILED, source, c);
        c.extend([W::I32Or, W::LocalSet(sequence_default::FAILED), W::End]);
        if optional && standard.is_none() {
            c.push(W::End);
        }
        let outer = std::mem::take(c);
        // Switch to the callback body, restoring only enclosing layer metadata.
        c.extend([W::LocalGet(3), W::LocalSet(source)]);
        if !layers.is_empty() {
            field(receiver, 8, 3, c);
            c.push(W::LocalSet(TEMP));
            for layer in layers.iter().rev() {
                for (i, local) in [
                    (1, layer.source),
                    (2, layer.key),
                    (3, layer.index),
                    (0, TEMP),
                ] {
                    field(state, i, TEMP, c);
                    c.push(W::LocalSet(local));
                }
            }
        }
        Ok(Resume {
            outer,
            slot,
            receiver,
        })
    }

    pub(super) fn finish(&self, resume: Resume, c: &mut Code) {
        let Resume {
            outer,
            slot,
            receiver,
        } = resume;
        c.extend([
            W::LocalGet(3),
            cast(receiver),
            W::LocalGet(sequence_default::FAILED),
            W::StructSet {
                struct_type_index: receiver,
                field_index: FAILED,
            },
            W::LocalGet(RESULT),
            W::Return,
        ]);
        self.callbacks.borrow_mut()[slot] = std::mem::replace(c, outer);
    }

    pub(super) fn dispatch<R: Read + Seek>(&self, exec: bool, l: &mut Linker<R>, c: &mut Code) {
        let callbacks = self.callbacks.take();
        if callbacks.is_empty() {
            return;
        }
        let receiver = l.builtin_instance(B(receiver(exec)));
        let ordinary = std::mem::take(c);
        c.push(W::LocalGet(FRAME));
        l.type_test(receiver, c);
        c.extend([
            W::If(EMPTY),
            W::LocalGet(FRAME),
            W::LocalSet(3),
            W::LocalGet(4),
            W::LocalSet(CURRENT),
        ]);
        for (i, local) in CAPTURED.into_iter().enumerate() {
            field(receiver, i as u32, 3, c);
            c.push(W::LocalSet(local));
        }
        field(receiver, FAILED, 3, c);
        c.push(W::LocalSet(sequence_default::FAILED));
        for (slot, body) in callbacks.into_iter().enumerate() {
            field(receiver, ID, 3, c);
            c.extend([W::I32Const(slot as i32), W::I32Eq, W::If(EMPTY)]);
            c.extend(body);
            c.push(W::End);
        }
        c.extend([W::Unreachable, W::End]);
        c.extend(ordinary);
    }
}

// The path uses the declaring type's parameter name, independently of
// which extractor supplies the value. The second argument of a Map has
// no printable suffix, even when a subclass reverses the argument order.
// This affects neither Node.getName() nor the exposed argument index.
pub(super) fn type_marker<R: Read + Seek>(
    container: u32,
    argument: u8,
    l: &mut Linker<R>,
) -> Option<String> {
    if l.classes.builtin(container) == Some(J(C::Map)) {
        return (argument == 0).then(|| "<K>".to_owned());
    }
    let file = l.classes.file(container);
    let signature = file
        .as_ref()
        .and_then(|f| f.signature.as_deref())
        .or_else(|| {
            crate::wasm::platform_class_signature(
                l.classes.name(container),
                l.classes.target_release(),
            )
        })?;
    let sig = crate::java::classfile::signatures::class(signature)?;
    if sig.parameters.len() < 2 {
        return None;
    }
    if argument == 1 {
        let map = l.classes.load_builtin(J(C::Map));
        if l.classes.is_assignable(container, map) {
            return None;
        }
    }
    let parameter = sig.parameters.get(usize::from(argument))?;
    Some(format!("<{}>", parameter.name))
}

// The parent path node owns the printable suffix. Its child exposes the
// container class, argument, key and index through the public node API.
pub(super) fn location<R: Read + Seek>(
    receiver: u32,
    source: u32,
    container: u32,
    argument: Option<u8>,
    concat: u32,
    boxed: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    if let Some(marker) = argument.and_then(|i| type_marker(container, i, l)) {
        c.extend([W::Call(concat::word(&marker, l)), W::Call(concat)]);
    }
    field(receiver, MODE, source, c);
    c.extend([
        W::If(BlockType::Result(PAYLOAD)),
        W::Call(concat::word("[", l)),
    ]);
    field(receiver, POSITION, source, c);
    c.extend([
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::Call(concat::word("", l)),
        W::Else,
    ]);
    field(receiver, POSITION, source, c);
    c.extend([
        W::Call(virtual_call(Builtin::Object, "toString", STRING, l)?),
        W::End,
        W::Call(concat),
        W::Call(concat::word("]", l)),
        W::Call(concat),
        W::Else,
        W::Call(concat::word("", l)),
        W::End,
        W::Call(concat),
    ]);
    for mode in [Mode::Indexed, Mode::Keyed] {
        field(receiver, MODE, source, c);
        c.extend([
            W::I32Const(mode as i32),
            W::I32Eq,
            W::If(BlockType::Result(PAYLOAD)),
        ]);
        field(receiver, POSITION, source, c);
        c.extend([W::Else, W::RefNull(NULL_REF), W::End]);
    }
    c.push(W::Call(l.class_mirror(container).1));
    if let Some(arg) = argument {
        c.extend([W::I32Const(arg as i32), W::Call(boxed)]);
    } else {
        c.push(W::RefNull(NULL_REF));
    }
    Ok(())
}
