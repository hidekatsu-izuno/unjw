//! Ahead-of-time LambdaMetafactory linkage and WasmGC capture objects.

mod arguments;

use std::io::{Read, Seek};

use anyhow::{Context, Result, bail, ensure};
use wasm_encoder::{BlockType, HeapType, Instruction as W};

use crate::java::classfile::{
    BRIDGE, ClassFile, DynamicCall, Literal, MethodHandle, MethodRef, Number, PUBLIC,
};

use super::{
    Body, Signature, Value,
    boxing::Primitive,
    classes::OBJECT,
    exceptions::{self, Builtin, LinkageFailure, PAYLOAD, TAG},
    link::{CONSTRUCTOR, Linker, NULL_REF, narrow},
    reflection::Type,
};

const FACTORY: &str = "java/lang/invoke/LambdaMetafactory";
const METAFACTORY: &str = "(Ljava/lang/invoke/MethodHandles$Lookup;Ljava/lang/String;Ljava/lang/invoke/MethodType;Ljava/lang/invoke/MethodType;Ljava/lang/invoke/MethodHandle;Ljava/lang/invoke/MethodType;)Ljava/lang/invoke/CallSite;";
const ALT_METAFACTORY: &str = "(Ljava/lang/invoke/MethodHandles$Lookup;Ljava/lang/String;Ljava/lang/invoke/MethodType;[Ljava/lang/Object;)Ljava/lang/invoke/CallSite;";
const SERIALIZABLE: i32 = 1;
const MARKERS: i32 = 2;
const BRIDGES: i32 = 4;
const VOID: Type = Type::Primitive(Primitive::Void);

// OpenJDK 17 and 21 omit ACC_BRIDGE on additional lambda descriptors.
pub(super) fn bridge_flag(release: u16) -> u16 {
    if matches!(release, 17 | 21) {
        0
    } else {
        BRIDGE
    }
}

pub(super) fn is_bootstrap(site: &DynamicCall<'_>) -> bool {
    let bootstrap = &site.bootstrap;
    site.handle_kind == 6
        && !site.interface
        && bootstrap.class == FACTORY
        && matches!(
            (bootstrap.name.as_str(), bootstrap.descriptor.as_str()),
            ("metafactory", METAFACTORY) | ("altMetafactory", ALT_METAFACTORY)
        )
}

pub(super) enum Bootstrap {
    Direct,
    Dynamic,
    WrongArity,
    Invalid(Builtin, Option<String>),
}

pub(super) fn bootstrap(
    file: &ClassFile,
    site: &DynamicCall<'_>,
    release: u16,
) -> Result<Bootstrap> {
    if site.bootstrap.name == "metafactory" && site.arguments.len() != 3 {
        return Ok(Bootstrap::WrongArity);
    }
    for &index in site.arguments {
        if file.dynamic_constant(index)?.is_some() {
            return Ok(Bootstrap::Dynamic);
        }
    }
    if site.bootstrap.name == "altMetafactory" {
        if let Err(error) = arguments::parse(file, site.arguments, release) {
            let (kind, message) = error.cause(release)?;
            return Ok(Bootstrap::Invalid(kind, message));
        }
    } else {
        let [sam, target, instantiated] = site.arguments else {
            unreachable!()
        };
        if file.method_type_constant(*sam)?.is_none()
            || !file.is_method_handle_constant(*target)?
            || file.method_type_constant(*instantiated)?.is_none()
        {
            return Ok(Bootstrap::Dynamic);
        }
    }
    Ok(Bootstrap::Direct)
}

#[derive(Clone)]
struct MethodType {
    params: Vec<Type>,
    result: Type,
}

impl MethodType {
    fn read<R: Read + Seek>(descriptor: &str, linker: &mut Linker<R>) -> Result<Self> {
        let (mut arguments, mut result) = descriptor
            .strip_prefix('(')
            .and_then(|descriptor| descriptor.split_once(')'))
            .context("invalid lambda method descriptor")?;
        let mut params = Vec::new();
        while !arguments.is_empty() {
            let param = Type::parse(&mut arguments, linker)?;
            ensure!(param != VOID, "void lambda parameter");
            params.push(param);
        }
        let result_type = Type::parse(&mut result, linker)?;
        ensure!(result.is_empty(), "trailing lambda method descriptor");
        ensure!(
            params
                .iter()
                .map(|ty| ty.value().unwrap().slots())
                .sum::<usize>()
                <= 255,
            "too many lambda parameter slots"
        );
        Ok(Self {
            params,
            result: result_type,
        })
    }

    fn text<R>(&self, linker: &Linker<R>) -> String {
        let simple = |ty: &Type| match ty {
            Type::Reference(class) => linker.classes.simple_name(*class),
            Type::Primitive(primitive) => primitive.name().to_owned(),
        };
        let args = self.params.iter().map(simple).collect::<Vec<_>>().join(",");
        format!("({args}){}", simple(&self.result))
    }

    fn signature(&self) -> Signature {
        Signature {
            params: self.params.iter().map(|ty| ty.value().unwrap()).collect(),
            result: self.result.value(),
        }
    }
}

#[derive(Clone)]
struct Target {
    method_type: MethodType,
    function: Option<u32>,
    receiver: bool,
    constructor: Option<(u32, u32)>,
}

impl Target {
    fn link<R: Read + Seek>(
        owner: u32,
        handle: &MethodHandle,
        linker: &mut Linker<R>,
    ) -> Result<Self> {
        let (kind, target, interface) = (handle.kind, &handle.target, handle.interface);
        let mut method_type = MethodType::read(&target.descriptor, linker)?;
        let mut constructor = None;
        let function = match kind {
            6 => Some(linker.call(owner, target, interface)?),
            5 | 9 => {
                ensure!(
                    interface == (kind == 9),
                    "lambda method handle has the wrong reference kind"
                );
                let (function, receiver) = linker.virtual_call(owner, target, interface)?;
                let receiver = if interface {
                    linker.classes.load(&target.class)?
                } else {
                    receiver
                };
                method_type.params.insert(0, Type::Reference(receiver));
                Some(function)
            }
            7 => {
                let (function, receiver) = linker.special_call(owner, target, interface)?;
                method_type.params.insert(0, Type::Reference(receiver));
                Some(function)
            }
            8 => {
                ensure!(
                    !interface && target.name == CONSTRUCTOR && method_type.result == VOID,
                    "lambda constructor handle requires an instance constructor"
                );
                let class = linker.allocate(owner, &target.class)?;
                constructor = Some((class, linker.initialize(class)));
                method_type.result = Type::Reference(class);
                linker.construct(owner, target, class, class)?
            }
            _ => bail!("unsupported lambda implementation handle kind {kind}"),
        };
        Ok(Self {
            method_type,
            function,
            receiver: matches!(kind, 5 | 7 | 9),
            constructor,
        })
    }
}

#[derive(Clone)]
pub(super) struct Lambda {
    name: String,
    descriptors: Vec<String>,
    captures: Vec<Type>,
    instantiated: MethodType,
    target: Target,
    serialized: Option<Serialized>,
}

#[derive(Clone)]
struct Serialized {
    owner: u32,
    interface: u32,
    kind: u8,
    implementation: MethodRef,
    instantiated: String,
}

impl Lambda {
    pub fn replacement(&self) -> Option<usize> {
        self.serialized.as_ref().map(|_| self.descriptors.len())
    }

    pub fn method(&self, method: &MethodRef) -> Option<usize> {
        if method.name == "writeReplace"
            && method.descriptor == "()Ljava/lang/Object;"
            && self.serialized.is_some()
        {
            return self.replacement();
        }
        if method.name == self.name {
            return self
                .descriptors
                .iter()
                .position(|descriptor| *descriptor == method.descriptor);
        }
        None
    }

    pub fn declarations(&self, class: &str, release: u16) -> Vec<(u16, MethodRef)> {
        let bridge = bridge_flag(release);
        self.descriptors
            .iter()
            .enumerate()
            .map(|(index, descriptor)| {
                (
                    PUBLIC | if index != 0 { bridge } else { 0 },
                    MethodRef {
                        class: class.into(),
                        name: self.name.clone(),
                        descriptor: descriptor.clone(),
                    },
                )
            })
            .chain(self.serialized.as_ref().map(|_| {
                (
                    crate::java::classfile::PRIVATE,
                    MethodRef {
                        class: class.into(),
                        name: "writeReplace".into(),
                        descriptor: "()Ljava/lang/Object;".into(),
                    },
                )
            }))
            .collect()
    }

    pub fn emit<R: Read + Seek>(
        &self,
        class: u32,
        index: usize,
        linker: &mut Linker<R>,
    ) -> Result<(Signature, Body)> {
        if let Some(metadata) = &self.serialized
            && index == self.descriptors.len()
        {
            let proxy = linker.builtin_instance(Builtin::Serialization(
                super::resource::serialization::Class::Lambda,
            ));
            let array = linker.classes.load("[Ljava/lang/Object;")?;
            let mut code = vec![W::I32Const(metadata.kind.into())];
            for (index, capture) in self.captures.iter().enumerate() {
                super::documents::field(class, index as u32, 0, &mut code);
                if let Type::Primitive(primitive) = capture {
                    code.push(W::Call(linker.wrapper_factory(*primitive)));
                }
            }
            code.extend([
                W::ArrayNewFixed {
                    array_type_index: array,
                    array_size: self.captures.len() as u32,
                },
                W::Call(linker.class_mirror(metadata.owner).1),
            ]);
            let interface = linker.classes.name(metadata.interface).to_owned();
            let target = &metadata.implementation;
            for value in [
                &interface,
                &self.name,
                &self.descriptors[0],
                &target.class,
                &target.name,
                &target.descriptor,
                &metadata.instantiated,
            ] {
                code.push(W::Call(super::concat::word(value, linker)));
            }
            code.extend([W::StructNew(proxy), W::End]);
            return Ok((
                Signature {
                    params: vec![Value::Ref(class)],
                    result: Some(Value::Ref(OBJECT)),
                },
                Body::new([], code),
            ));
        }
        let method_type = MethodType::read(&self.descriptors[index], linker)?;
        let mut signature = method_type.signature();
        signature.params.insert(0, Value::Ref(class));
        let temporary = signature.params.len() as u32;
        let instance = temporary + 1;
        let heap = HeapType::Concrete(class);
        let mut code = Vec::new();

        if let Some((class, initialize)) = self.target.constructor {
            code.extend([
                W::Call(initialize),
                W::StructNewDefault(class),
                W::LocalTee(instance),
            ]);
            if self.target.function.is_none() {
                code.push(W::Drop);
            }
        }
        let mut target_arguments = self.target.method_type.params.iter().copied();
        for (field, &captured) in self.captures.iter().enumerate() {
            code.extend([
                W::LocalGet(0),
                W::RefCastNonNull(heap),
                W::StructGet {
                    struct_type_index: class,
                    field_index: field as u32,
                },
            ]);
            adapt(
                captured,
                target_arguments.next().unwrap(),
                temporary,
                linker,
                &mut code,
            )?;
        }
        for (index, ((&erased, &instantiated), target)) in method_type
            .params
            .iter()
            .zip(&self.instantiated.params)
            .zip(target_arguments)
            .enumerate()
        {
            code.push(W::LocalGet(index as u32 + 1));
            adapt(erased, instantiated, temporary, linker, &mut code)?;
            adapt(instantiated, target, temporary, linker, &mut code)?;
        }
        if let Some(target) = self.target.function {
            code.push(W::Call(target));
        }
        if self.target.constructor.is_some() {
            code.push(W::LocalGet(instance));
        }
        adapt(
            self.target.method_type.result,
            self.instantiated.result,
            temporary,
            linker,
            &mut code,
        )?;
        adapt(
            self.instantiated.result,
            method_type.result,
            temporary,
            linker,
            &mut code,
        )?;
        code.push(W::End);
        let locals = [PAYLOAD]
            .into_iter()
            .chain(self.target.constructor.map(|_| PAYLOAD));
        Ok((signature, Body::new(locals, code)))
    }
}

/// Capture the injection owner and its provider queue so later get() calls share its lifetime.
pub(super) fn qualifier_predicate<R: Read + Seek>(
    bean: u32,
    body: Body,
    linker: &mut Linker<R>,
) -> Result<u32> {
    let interface = linker.classes.load("java/util/function/Predicate")?;
    let function = linker.qualifier_predicate(body);
    let method_type = MethodType {
        params: vec![Type::Reference(OBJECT)],
        result: Type::Primitive(Primitive::Boolean),
    };
    let class = linker.classes.define_lambda(bean, vec![interface], &[]);
    linker.register_lambda(
        class,
        Lambda {
            serialized: None,
            name: "test".into(),
            descriptors: vec!["(Ljava/lang/Object;)Z".into()],
            captures: vec![],
            instantiated: method_type.clone(),
            target: Target {
                method_type,
                function: Some(function),
                receiver: false,
                constructor: None,
            },
        },
    );
    Ok(class)
}

pub(super) fn bean_provider<R: Read + Seek>(
    interface: u32,
    bean: u32,
    function: u32,
    explicit_queue: bool,
    linker: &mut Linker<R>,
) -> u32 {
    // Instance descriptors own their queues so destroy() can unlink a single
    // dependent. Ordinary Provider injections capture the queue directly.
    let captured = if explicit_queue { 1 } else { 2 };
    let method_type = MethodType {
        params: vec![Type::Reference(OBJECT); 2 - captured],
        result: Type::Reference(bean),
    };
    let class =
        linker
            .classes
            .define_lambda(bean, vec![interface], &[Value::Ref(OBJECT); 2][..captured]);
    linker.register_lambda(
        class,
        Lambda {
            serialized: None,
            name: if explicit_queue { "apply" } else { "get" }.into(),
            descriptors: vec![
                if explicit_queue {
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                } else {
                    "()Ljava/lang/Object;"
                }
                .into(),
            ],
            captures: vec![Type::Reference(OBJECT); captured],
            instantiated: method_type.clone(),
            target: Target {
                method_type: MethodType {
                    params: vec![Type::Reference(OBJECT); 2],
                    ..method_type
                },
                function: Some(function),
                receiver: false,
                constructor: None,
            },
        },
    );
    class
}

pub(super) fn identity<R: Read + Seek>(interface: u32, linker: &mut Linker<R>) -> Body {
    let sam = super::sam::FUNCTION;
    let object = Type::Reference(OBJECT);
    let method_type = MethodType {
        params: vec![object],
        result: object,
    };
    let class = linker
        .classes
        .define_lambda(interface, vec![interface], &[]);
    linker.register_lambda(
        class,
        Lambda {
            serialized: None,
            name: sam.method.into(),
            descriptors: vec![sam.descriptor.into()],
            captures: Vec::new(),
            instantiated: method_type.clone(),
            target: Target {
                method_type,
                function: None,
                receiver: false,
                constructor: None,
            },
        },
    );
    let singleton = linker.global(Value::Ref(class));
    super::resource::singleton(class, singleton, [])
}

pub(super) fn compile<R: Read + Seek>(
    owner: u32,
    class: &ClassFile,
    site: &DynamicCall<'_>,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let mut checks = Vec::new();
    let resolved = compile_resolved(owner, class, site, linker, &mut checks);
    let (signature, mut body) = match resolved {
        Ok(compiled) => compiled,
        Err(error) => {
            let Some(failure) = error.downcast_ref::<LinkageFailure>() else {
                return Err(error);
            };
            let kind = failure.class;
            if failure.definitions.direct.is_none()
                && !matches!(
                    kind,
                    Builtin::NoClassDefFoundError | Builtin::IllegalAccessError
                )
            {
                return Err(error);
            }
            let Some(detail) = failure.message.as_deref() else {
                return Err(error);
            };
            let cause = (kind == Builtin::NoClassDefFoundError
                && failure.definitions.direct.is_none())
            .then(|| (Builtin::ClassNotFoundException, detail.replace('/', ".")));
            let signature = linker.signature(&site.descriptor)?;
            let body = linkage_error(signature.params.len() as u32, kind, detail, cause, linker);
            (signature, body)
        }
    };
    if !checks.is_empty() {
        body.prepend(checks.into_iter().map(W::Call));
    }
    Ok((signature, body))
}

fn handle_operation(
    kind: u8,
) -> Result<(crate::wasm::dynamic_class::InvocationKind, &'static str)> {
    use crate::wasm::dynamic_class::InvocationKind;
    Ok(match kind {
        5 => (InvocationKind::Virtual, "invokeVirtual"),
        6 => (InvocationKind::Static, "invokeStatic"),
        7 => (InvocationKind::Special, "invokeSpecial"),
        8 => (InvocationKind::Special, "newInvokeSpecial"),
        9 => (InvocationKind::Interface, "invokeInterface"),
        _ => bail!("invalid lambda implementation kind {kind}"),
    })
}

// Resolve failures of the implementation handle separately from failures
// of its owner, the functional interface, and the instantiated method type.
fn handle_failure<R: Read + Seek>(
    handle: &MethodHandle,
    mut error: anyhow::Error,
    temporary: u32,
    linker: &mut Linker<R>,
) -> Result<Body> {
    let Some(failure) = error.downcast_ref::<LinkageFailure>() else {
        return Err(error);
    };
    let mut kind = failure.class;
    if failure.definitions.direct.is_some()
        || !matches!(
            kind,
            Builtin::NoSuchMethodError | Builtin::IncompatibleClassChangeError
        )
    {
        return Err(error);
    }
    let mut cause = None;
    let (invocation, operation) = handle_operation(handle.kind)?;
    let target = &handle.target;
    linker.invocation_error_message(target, invocation, handle.interface, &mut error);
    let Some(message) = error
        .downcast_ref::<LinkageFailure>()
        .and_then(|f| f.message.as_ref())
    else {
        return Err(error);
    };
    let release = linker.classes.target_release();
    let owner = target.class.replace('/', ".");
    let detail = if handle.kind == 8 && kind == Builtin::NoSuchMethodError {
        let constructor = if release == 8 {
            format!("<init>{}", target.descriptor)
        } else {
            format!(
                "'{}'",
                super::link::method_signature_text(CONSTRUCTOR, &target.descriptor)?
            )
        };
        format!("{owner}: method {constructor} not found")
    } else if release == 8 && kind == Builtin::IncompatibleClassChangeError {
        // Java 8 MethodHandles.Lookup translates the reference-kind
        // mismatch into IllegalAccessError, preserving its cause once.
        cause = Some((kind, message.clone()));
        kind = Builtin::IllegalAccessError;
        let shape = MethodType::read(&target.descriptor, linker)?;
        format!(
            "no such method: {owner}.{}{}/{operation}",
            target.name,
            shape.text(linker)
        )
    } else {
        message.clone()
    };
    Ok(linkage_error(temporary, kind, &detail, cause, linker))
}

fn linkage_error<R: Read + Seek>(
    temporary: u32,
    kind: Builtin,
    message: &str,
    cause: Option<(Builtin, String)>,
    linker: &mut Linker<R>,
) -> Body {
    let mut code = Vec::new();
    let legacy = linker.classes.target_release() == 8;
    let bootstrap = kind == Builtin::BootstrapMethodError;
    let cause = if let Some((cause_kind, message)) = cause {
        // Java 8 retries a failed bootstrap. Resolved method handle failures
        // and later profiles replay only the error type and message.
        // Failure to define a hidden class raises InternalError and retries
        // the definition on each invocation, including on current releases.
        let cached = kind != Builtin::InternalError && !(legacy && bootstrap);
        if cached {
            let seen = linker.global(Value::Int);
            code.extend([
                W::GlobalGet(seen),
                W::If(BlockType::Result(PAYLOAD)),
                W::RefNull(NULL_REF),
                W::Else,
                W::I32Const(1),
                W::GlobalSet(seen),
            ]);
        }
        let name = super::concat::word(&message, linker);
        code.extend(exceptions::new_throwable(
            linker.exception(cause_kind),
            W::RefNull(NULL_REF),
            W::Call(name),
            true,
        ));
        if cached {
            code.push(W::End);
        }
        code.push(W::LocalSet(temporary));
        W::LocalGet(temporary)
    } else {
        W::RefNull(NULL_REF)
    };
    let detail = super::concat::word(message, linker);
    code.extend(exceptions::new_throwable(
        linker.exception(kind),
        cause,
        W::Call(detail),
        true,
    ));
    if legacy && !bootstrap {
        code.push(W::LocalSet(temporary));
        let detail = super::concat::word(
            &format!("{}: {message}", kind.name().replace('/', ".")),
            linker,
        );
        code.extend(exceptions::new_throwable(
            linker.exception(Builtin::BootstrapMethodError),
            W::LocalGet(temporary),
            W::Call(detail),
            true,
        ));
    }
    code.extend([W::Throw(TAG), W::End]);
    Body::new([PAYLOAD], code)
}

fn conversion_failure<R: Read + Seek>(
    factory: &MethodType,
    detail: String,
    linker: &mut Linker<R>,
) -> (Signature, Body) {
    let message = if linker.classes.target_release() == 8 {
        "call site initialization exception"
    } else {
        "bootstrap method initialization exception"
    };
    let body = linkage_error(
        factory.params.len() as u32,
        Builtin::BootstrapMethodError,
        message,
        Some((Builtin::LambdaConversionException, detail)),
        linker,
    );
    (factory.signature(), body)
}

fn type_text<R>(ty: Type, linker: &Linker<R>) -> String {
    match ty {
        Type::Primitive(primitive) => primitive.name().to_owned(),
        Type::Reference(class) => {
            let kind = if linker.classes.is_interface(class) {
                "interface"
            } else {
                "class"
            };
            format!("{kind} {}", linker.classes.binary_name(class))
        }
    }
}

// Only the implementation return permits a downcast or discarding a value.
fn adaptable<R: Read + Seek>(
    actual: Type,
    expected: Type,
    strict: bool,
    linker: &mut Linker<R>,
) -> bool {
    if actual == VOID || expected == VOID {
        return expected == VOID && (!strict || actual == VOID);
    }
    match (actual, expected) {
        (Type::Reference(_), Type::Reference(_)) => {
            !strict || same_or_subtype(actual, expected, linker)
        }
        (Type::Primitive(from), Type::Primitive(to)) => from.widens_to(to),
        (Type::Primitive(from), Type::Reference(to)) => {
            let boxed = linker.classes.load_builtin(Builtin::Wrapper(from));
            linker.classes.is_assignable(boxed, to)
        }
        (Type::Reference(from), Type::Primitive(to)) => {
            Primitive::by_wrapper(linker.classes.name(from))
                .map_or(!strict, |primitive| primitive.widens_to(to))
        }
    }
}

// A dependency can change its supertypes without changing any descriptor.
// Resolve the implementation handle first, then validate the *current* types
// before generating a proxy, even if its body is never called.
fn validate_target<R: Read + Seek>(
    factory: &MethodType,
    instantiated: &MethodType,
    target: &Target,
    linker: &mut Linker<R>,
) -> Option<String> {
    let legacy = linker.classes.target_release() == 8;
    let arguments = factory.params.iter().chain(&instantiated.params);
    for (index, (&actual, &expected)) in arguments.zip(&target.method_type.params).enumerate() {
        if actual == expected {
            continue;
        }
        if index == 0 && target.receiver {
            if !same_or_subtype(actual, expected, linker) {
                return Some(format!(
                    "Invalid receiver type {}; not a subtype of implementation type {}",
                    type_text(actual, linker),
                    type_text(expected, linker)
                ));
            }
            continue;
        }
        if index < factory.params.len() {
            return Some(format!(
                "Type mismatch in captured lambda parameter {index}: expecting {}, found {}",
                type_text(actual, linker),
                type_text(expected, linker)
            ));
        }
        if !adaptable(actual, expected, true, linker) {
            // Java 8 indexes the member descriptor without the receiver.
            let position = index - usize::from(legacy && target.receiver);
            return Some(format!(
                "Type mismatch for lambda argument {position}: {} is not convertible to {}",
                type_text(actual, linker),
                type_text(expected, linker)
            ));
        }
    }
    let result = target.method_type.result;
    if !adaptable(result, instantiated.result, false, linker) {
        return Some(format!(
            "Type mismatch for lambda return: {} is not convertible to {}",
            type_text(result, linker),
            type_text(instantiated.result, linker)
        ));
    }
    None
}

fn compile_resolved<R: Read + Seek>(
    owner: u32,
    class: &ClassFile,
    site: &DynamicCall<'_>,
    linker: &mut Linker<R>,
    checks: &mut Vec<u32>,
) -> Result<(Signature, Body)> {
    debug_assert!(is_bootstrap(site));
    let factory = MethodType::read(&site.descriptor, linker)?;
    let Type::Reference(interface) = factory.result else {
        bail!("lambda factory must return an interface");
    };
    let [sam, target, instantiated, ..] = site.arguments else {
        bail!("missing LambdaMetafactory arguments");
    };
    let sam = class.method_type(*sam)?;
    linker.check_class_access(owner, interface)?;
    let mut descriptors = vec![sam];
    let mut interfaces = vec![interface];
    let alternate = if site.bootstrap.name == "altMetafactory" {
        arguments::parse(class, site.arguments, linker.classes.target_release())
            .expect("only validated arguments are lowered directly")
    } else {
        arguments::Alternate::default()
    };
    for &index in alternate.markers {
        let marker = linker.classes.load(&class.class_ref(index)?)?;
        linker.check_class_access(owner, marker)?;
        if !interfaces.contains(&marker) {
            interfaces.push(marker);
        }
    }
    for &index in alternate.bridges {
        let descriptor = class.method_type(index)?;
        if !descriptors.contains(&descriptor) {
            descriptors.push(descriptor);
        }
    }
    if alternate.serializable {
        let serializable = linker.classes.load_builtin(Builtin::Serializable);
        if !interfaces
            .iter()
            .any(|&id| linker.classes.is_assignable(id, serializable))
        {
            interfaces.push(serializable);
        }
    }
    let instantiated_descriptor = class.method_type(*instantiated)?;
    let instantiated = MethodType::read(&instantiated_descriptor, linker)?;
    let (handle, class_index) = class.method_handle_with_class(*target)?;
    let serialized = alternate.serializable.then(|| Serialized {
        owner,
        interface,
        kind: handle.kind,
        implementation: handle.target.clone(),
        instantiated: instantiated_descriptor,
    });
    // Resolve the implementation handle when the call site is linked,
    // before allocating or initializing its lambda proxy.
    linker.begin_module_reference(owner, class_index);
    let linked = Target::link(owner, &handle, linker);
    *checks = linker.finish_module_operand();
    let target = match linked {
        Ok(target) => target,
        Err(error) => {
            let body = handle_failure(&handle, error, factory.params.len() as u32, linker)?;
            return Ok((factory.signature(), body));
        }
    };
    // The metafactory implements the name and descriptor supplied by the
    // bootstrap. Resolution of an evolved interface member belongs to the
    // eventual invokeinterface instruction, even if that member disappeared.
    for (i, &class) in interfaces.iter().enumerate() {
        if !linker.classes.is_interface(class) {
            let release = linker.classes.target_release();
            let role = if release >= 17 {
                ""
            } else if i == 0 {
                "Functional interface "
            } else {
                "Marker interface "
            };
            let name = linker.classes.binary_name(class);
            return Ok(conversion_failure(
                &factory,
                format!("{role}{name} is not an interface"),
                linker,
            ));
        }
    }
    let release = linker.classes.target_release();
    let shapes = descriptors
        .iter()
        .map(|d| MethodType::read(d, linker))
        .collect::<Result<Vec<_>>>()?;
    let sam = &shapes[0];
    let captures = factory.params.len();
    let parameters = sam.params.len();
    let implementation = target.method_type.params.len();
    let dynamic = instantiated.params.len();
    if implementation != captures + parameters || dynamic != parameters {
        let kind = if target.receiver {
            "instance"
        } else {
            "static"
        };
        let (_, operation) = handle_operation(handle.kind)?;
        let member = &handle.target;
        let owner = member.class.replace('/', ".");
        let name = &member.name;
        let descriptor = MethodType::read(&member.descriptor, linker)?.text(linker);
        let counts = if implementation != captures + parameters {
            // Java 8 reports the member descriptor count, excluding the receiver.
            let implementation = implementation - usize::from(release == 8 && target.receiver);
            format!(
                "{captures} captured parameters, {parameters} functional interface method parameters, {implementation} implementation parameters"
            )
        } else {
            let role = if release <= 11 {
                "instantiated"
            } else {
                "dynamic"
            };
            format!(
                "{dynamic} {role} parameters, {parameters} functional interface method parameters"
            )
        };
        let detail = format!(
            "Incorrect number of parameters for {kind} method {operation} {owner}.{name}:{descriptor}; {counts}"
        );
        return Ok(conversion_failure(&factory, detail, linker));
    }
    for bridge in &shapes[1..] {
        if bridge.params.len() != parameters {
            let detail = format!(
                "Incorrect number of parameters for bridge signature {}; incompatible with {}",
                bridge.text(linker),
                sam.text(linker)
            );
            return Ok(conversion_failure(&factory, detail, linker));
        }
    }
    if let Some(detail) = validate_target(&factory, &instantiated, &target, linker) {
        return Ok(conversion_failure(&factory, detail, linker));
    }
    for shape in &shapes {
        // Java 8 defers erased argument casts to invocation of the proxy.
        if release > 8 {
            for (index, (&erased, &specialized)) in
                shape.params.iter().zip(&instantiated.params).enumerate()
            {
                if !same_or_subtype(specialized, erased, linker) {
                    let role = if release == 11 {
                        "instantiated"
                    } else {
                        "dynamic"
                    };
                    let detail = format!(
                        "Type mismatch for {role} parameter {index}: {} is not a subtype of {}",
                        type_text(specialized, linker),
                        type_text(erased, linker)
                    );
                    return Ok(conversion_failure(&factory, detail, linker));
                }
            }
        }
        if !adaptable(instantiated.result, shape.result, true, linker) {
            let detail = format!(
                "Type mismatch for lambda expected return: {} is not convertible to {}",
                type_text(instantiated.result, linker),
                type_text(shape.result, linker)
            );
            return Ok(conversion_failure(&factory, detail, linker));
        }
    }
    // A hidden lambda proxy cannot be named in a PermittedSubclasses
    // attribute. The failure occurs when defining the proxy, after validating
    // the bootstrap arguments, and applies equally to marker interfaces.
    if release >= 17
        && let Some(&sealed) = interfaces.iter().find(|&&id| linker.classes.is_sealed(id))
    {
        let base = linker.classes.binary_name(sealed);
        let caller = linker.classes.binary_name(owner);
        let id = linker.classes.count();
        let proxy = match release {
            17 => format!("{caller}$$Lambda${id}+0x{id:x}"),
            21 => format!("{caller}$$Lambda+0x{id:x}"),
            _ => format!("{caller}$$Lambda/0x{id:x}"),
        };
        let detail = if release >= 25 {
            format!(
                "Failed listed permitted subclass check: class {proxy} is not a permitted subclass of {base}"
            )
        } else {
            format!("class {proxy} cannot implement sealed interface {base}")
        };
        let body = linkage_error(
            factory.params.len() as u32,
            Builtin::InternalError,
            &format!("java.lang.IncompatibleClassChangeError: {detail}"),
            Some((Builtin::IncompatibleClassChangeError, detail)),
            linker,
        );
        return Ok((factory.signature(), body));
    }
    let signature = factory.signature();
    let implementation = linker
        .classes
        .define_lambda(owner, interfaces, &signature.params);
    let mut code = Vec::new();
    let singleton = factory
        .params
        .is_empty()
        .then(|| linker.global(Value::Ref(implementation)));
    if let Some(singleton) = singleton {
        code.extend([
            W::GlobalGet(singleton),
            W::RefIsNull,
            W::If(BlockType::Empty),
        ]);
    }
    let initialize = linker.lambda_initializer(implementation);
    if let Some(initialize) = initialize {
        initialize_proxy(initialize, factory.params.len() as u32, linker, &mut code)?;
    }
    if target.receiver && !factory.params.is_empty() {
        code.push(W::LocalGet(0));
        exceptions::check_nonnull(
            &mut code,
            0,
            linker.exception(Builtin::NullPointerException),
        );
        code.push(W::Drop);
    }
    for (index, capture) in factory.params.iter().enumerate() {
        code.push(W::LocalGet(index as u32));
        if let Type::Primitive(primitive) = capture {
            code.extend(narrow(primitive.descriptor()));
        }
    }
    code.push(W::StructNew(implementation));
    // A lambda defined in a separate image may escape inside an Object[].
    // Publish its origin once at allocation, without traversing shared arrays.
    let publish = linker.classes.has_defined_types()
        && linker.classes.defined_identity(owner).is_some()
        && linker.classes.shared_builtin_state();
    if publish {
        let local = factory.params.len() as u32;
        code.push(W::LocalTee(local));
        linker.publish_shared_object(local, &mut code);
    }
    if let Some(singleton) = singleton {
        code.extend([W::GlobalSet(singleton), W::End, W::GlobalGet(singleton)]);
    }
    code.push(W::End);
    linker.register_lambda(
        implementation,
        Lambda {
            serialized,
            name: site.name.clone(),
            descriptors,
            captures: factory.params,
            instantiated,
            target,
        },
    );
    Ok((
        signature,
        Body::new((initialize.is_some() || publish).then_some(PAYLOAD), code),
    ))
}

fn initialize_proxy<R: Read + Seek>(
    initialize: u32,
    cause: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let internal = linker.exception(Builtin::InternalError);
    code.push(W::Block(BlockType::Empty));
    exceptions::open_catch(code);
    code.extend([W::Call(initialize), W::Br(2)]);
    exceptions::close_catch(code);
    code.push(W::LocalSet(cause));
    exceptions::wrap_cause(internal, cause, linker, code)?;
    code.extend([W::Throw(TAG), W::End]);
    Ok(())
}

fn same_or_subtype<R>(actual: Type, expected: Type, linker: &Linker<R>) -> bool {
    actual == expected
        || matches!(
            (actual, expected), (Type::Reference(actual), Type::Reference(expected))
            if linker.classes.is_assignable(actual, expected)
        )
}

fn adapt<R: Read + Seek>(
    from: Type,
    to: Type,
    temporary: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if from == to {
        return Ok(());
    }
    if to == VOID {
        code.push(W::Drop);
        return Ok(());
    }
    ensure!(
        from != VOID,
        "a void lambda implementation cannot provide a value"
    );
    match (from, to) {
        (Type::Reference(from), Type::Reference(to)) => {
            if !linker.classes.is_assignable(from, to) {
                linker.checked_cast(to, temporary, code);
            }
        }
        (Type::Primitive(from), Type::Primitive(to)) => {
            ensure!(
                from.widens_to(to),
                "cannot widen lambda value from {} to {}",
                from.name(),
                to.name()
            );
            from.convert(to, code);
        }
        (Type::Primitive(from), Type::Reference(to)) => {
            let primitive = Primitive::by_wrapper(linker.classes.name(to)).unwrap_or(from);
            ensure!(
                from.widens_to(primitive),
                "invalid lambda boxing conversion"
            );
            from.convert(primitive, code);
            code.push(W::Call(linker.wrapper_factory(primitive)));
            let wrapper = linker.classes.load_builtin(Builtin::Wrapper(primitive));
            if !linker.classes.is_assignable(wrapper, to) {
                linker.checked_cast(to, temporary, code);
            }
        }
        (Type::Reference(from), Type::Primitive(to)) => unbox(from, to, temporary, linker, code)?,
    }
    Ok(())
}

fn unbox<R: Read + Seek>(
    from: u32,
    to: Primitive,
    temporary: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let wrapper = Primitive::by_wrapper(linker.classes.name(from));
    let (owner, result) = if let Some(primitive) = wrapper {
        ensure!(
            primitive.widens_to(to),
            "invalid lambda unboxing conversion"
        );
        (Builtin::Wrapper(primitive), primitive)
    } else if to.number() {
        (Builtin::Number, to)
    } else {
        (Builtin::Wrapper(to), to)
    };
    let class = linker.classes.load_builtin(owner);
    if from != class {
        linker.checked_cast(class, temporary, code);
    }
    let name = match result {
        Primitive::Char => "charValue".into(),
        _ => format!("{}Value", result.name()),
    };
    let target = MethodRef {
        class: owner.name().into(),
        name,
        descriptor: format!("(){}", result.descriptor()),
    };
    code.push(W::Call(linker.virtual_call(OBJECT, &target, false)?.0));
    result.convert(to, code);
    Ok(())
}
