//! Allocation of ordinary serializable archive classes.

use super::*;
use crate::java::classfile::{ABSTRACT, INTERFACE, PRIVATE, PUBLIC, STATIC};
use crate::wasm::bytecode::resource::serialization::{self, Target};

pub(in crate::wasm::bytecode) struct Dispatch {
    wire: u32,
    equals: u32,
    missing: u32,
    proxy: Vec<W<'static>>,
}

impl Dispatch {
    pub fn new<R: Read + Seek>(linker: &mut Linker<R>, allocate: u32) -> Result<Self> {
        let wire = linker.builtin_instance(WIRE_CLASS);
        let mirror = linker.classes.load_builtin(Builtin::Class);
        let mut proxy = Vec::new();
        // Use the resolved class's loader and direct interfaces. This works
        // even when the proxy was generated in a different Wasm image.
        field(wire, wire_values::MIRROR, 0, &mut proxy);
        proxy.extend([
            W::LocalTee(2),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        field(
            mirror,
            crate::wasm::bytecode::resource::class_type::CLASS_KIND,
            2,
            &mut proxy,
        );
        proxy.extend([
            W::I32Const(crate::wasm::dynamic_class::PROXY_CLASS_KIND),
            W::I32And,
            W::If(BlockType::Empty),
            W::LocalGet(1),
            W::If(BlockType::Result(PAYLOAD)),
            W::LocalGet(2),
            W::Call(virtual_call(
                Builtin::Class,
                "getClassLoader",
                "()Ljava/lang/ClassLoader;",
                linker,
            )?),
            W::LocalGet(2),
            W::Call(virtual_call(
                Builtin::Class,
                "getInterfaces",
                "()[Ljava/lang/Class;",
                linker,
            )?),
            // Assign a stream handle before reading Proxy.h so nested
            // references from the handler can point back to this proxy.
            null(),
            W::Call(allocate),
            W::Else,
            null(),
            W::End,
            W::Return,
            W::End,
            W::End,
        ]);
        Ok(Self {
            wire,
            proxy,
            equals: linker.string_equals(),
            missing: linker.exception(Builtin::ClassNotFoundException),
        })
    }

    pub fn emit(self, targets: &[(u32, u32, u32)]) -> (Signature, Body) {
        let mut code = self.proxy;
        field(self.wire, NAME, 0, &mut code);
        code.push(W::LocalSet(2));
        for &(_, name, factory) in targets {
            code.extend([W::LocalGet(2), W::Call(name), W::Call(self.equals)]);
            code.extend([
                W::If(BlockType::Empty),
                W::LocalGet(0),
                W::LocalGet(1),
                W::Call(factory),
                W::Return,
                W::End,
            ]);
        }
        exceptions::throw_new_with_message(self.missing, W::LocalGet(2), &mut code);
        code.push(W::End);
        (signature(self.wire), Body::new([PAYLOAD], code))
    }
}

pub(in crate::wasm::bytecode) fn factory<R: Read + Seek>(
    target: u32,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let wire = linker.builtin_instance(WIRE_CLASS);
    let stream = linker.classes.load_builtin(STREAM);
    let class = linker.class_mirror(target).1;
    let metadata = linker.serialization_factory(Target::Linked(target));
    if linker.classes.target_release() >= 16
        && linker
            .classes
            .file(target)
            .is_some_and(|file| file.record_components().is_some())
    {
        // Binding a local descriptor observes the declared UID and its class
        // initialization, but stream UIDs are not compared for records.
        let code = vec![W::Call(class), W::Call(metadata), W::Drop, null(), W::End];
        return Ok((signature(wire), Body::new([], code)));
    }
    let uid = virtual_call(
        Builtin::Serialization(serialization::Class::Descriptor),
        "getSerialVersionUID",
        "()J",
        linker,
    )?;
    let (stream_uid, local_uid, instance, message) = (2, 3, 4, 5);
    let external = linker.classes.load_builtin(serialization::EXTERNALIZABLE);
    let custom = !linker.classes.is_assignable(target, external)
        && linker
            .classes
            .file(target)
            .is_some_and(|file| serialization::persistent::declaration(&file).is_some());
    let mut code = Vec::new();
    if custom {
        code.extend([W::Call(class), W::Call(metadata), W::LocalSet(instance)]);
        put(
            wire,
            LOCAL_DESCRIPTOR,
            0,
            [W::LocalGet(instance)],
            &mut code,
        );
    }
    field(wire, UID, 0, &mut code);
    code.extend([
        W::LocalTee(stream_uid),
        W::Call(class),
        W::Call(metadata),
        W::Call(uid),
        W::LocalTee(local_uid),
        W::I64Ne,
        W::If(BlockType::Empty),
    ]);
    incompatible_uid(
        stream,
        wire,
        [W::LocalGet(stream_uid)],
        W::LocalGet(local_uid),
        message,
        linker,
        &mut code,
    )?;
    code.extend([
        W::End,
        W::LocalGet(1),
        W::I32Eqz,
        W::If(BlockType::Empty),
        null(),
        W::Return,
        W::End,
    ]);

    if custom {
        let descriptor = linker.builtin_instance(serialization::DESCRIPTOR);
        serialization::persistent::check(descriptor, instance, message, linker, &mut code);
    }
    match constructor(target, linker)? {
        Constructor::Valid(parent) => {
            linker.reflect_allocate(target)?;
            code.push(W::Call(linker.initialize(target)));
            if linker.classes.builtin(target)
                == Some(Builtin::Collections(
                    crate::wasm::bytecode::collections::Class::SingletonList,
                ))
            {
                crate::wasm::bytecode::collections::singleton_list(linker, &mut code, |code| {
                    code.push(null())
                })?;
            } else {
                code.push(W::StructNewDefault(target));
            }
            code.push(W::LocalSet(instance));
            // StampedLock.readObject resets all transient lock state to the
            // unlocked origin. Reuse its initializer for the private monitor.
            let stamped = Builtin::Concurrent(crate::wasm::bytecode::concurrent::Class::StampedLock);
            let lock = linker.classes.load_builtin(stamped);
            if linker.classes.is_assignable(target, lock) {
                let (_, init) = crate::wasm::bytecode::collections::constructor(
                    lock, stamped, "()V", linker,
                )?;
                code.extend([W::LocalGet(instance), W::Call(init)]);
            }
            // JMXServiceURL.readObject uses -1 for a missing port. An explicit
            // zero in the stream is valid and overwrites this sentinel.
            if linker.classes.builtin(target)
                == Some(crate::wasm::bytecode::language::management::jmx::metadata::SERVICE_URL)
            {
                put(target, 4, instance, [W::I32Const(-1)], &mut code);
            }
            if let Some(parent) = parent {
                invoke_parent(wire, parent, instance, linker, &mut code);
            } else {
                code.push(W::LocalGet(instance));
            }
        }
        Constructor::Invalid(reason) => {
            invalid_class(
                wire,
                0,
                null(),
                W::Call(concat::word(reason, linker)),
                linker,
                &mut code,
            );
        }
        Constructor::Custom => fail(
            Builtin::UnsupportedOperationException,
            "Custom object deserialization is not supported",
            linker,
            &mut code,
        ),
    }
    code.push(W::End);
    Ok((
        signature(wire),
        Body::new([ValType::I64, ValType::I64, PAYLOAD, PAYLOAD], code),
    ))
}

fn signature(wire: u32) -> Signature {
    Signature {
        params: vec![Value::Ref(wire), Value::Int],
        result: Some(Value::Ref(OBJECT_TYPE)),
    }
}

enum Constructor {
    Valid(Option<u32>),
    Invalid(&'static str),
    Custom,
}

fn constructor<R: Read + Seek>(target: u32, linker: &mut Linker<R>) -> Result<Constructor> {
    if linker.classes.access(target) & (ABSTRACT | INTERFACE) != 0 {
        return Ok(Constructor::Invalid("unable to create instance"));
    }
    let serializable = linker.classes.load_builtin(Builtin::Serializable);
    let externalizable = linker
        .classes
        .load_builtin(Builtin::Document(documents::Class::Externalizable));
    let external = linker.classes.is_assignable(target, externalizable);
    // Time delegates have public no-arg constructors with no side effects.
    if matches!(
        linker.classes.builtin(target),
        Some(Builtin::Serialization(serialization::Class::TimeProxy | serialization::Class::ChronoProxy | serialization::Class::ZoneProxy))
    ) {
        return Ok(Constructor::Valid(None));
    }
    let mut child = target;
    let parent = loop {
        if external {
            break target;
        }
        if serialization::platform::linked(child, linker).is_some() {
            return Ok(Constructor::Valid(None));
        }
        let Some(file) = linker.classes.file(child) else {
            return Ok(Constructor::Custom);
        };
        if file.record_components().is_some()
            || file.methods.iter().any(|method| {
                matches!(
                    (method.name.as_str(), method.descriptor.as_str()),
                    ("readObjectNoData", "()V")
                ) && method.access & (PRIVATE | STATIC) == PRIVATE
            })
        {
            return Ok(Constructor::Custom);
        }
        let Some(parent) = linker.classes.parent(child) else {
            return Ok(Constructor::Invalid("no valid constructor"));
        };
        if !linker.classes.is_assignable(parent, serializable) {
            break parent;
        }
        child = parent;
    };
    if parent == OBJECT_TYPE {
        return Ok(Constructor::Valid(None));
    }

    let Some(file) = linker.classes.file(parent) else {
        return Ok(Constructor::Custom);
    };
    if !file.methods.iter().any(|method| {
        method.name == "<init>"
            && method.descriptor == "()V"
            && if external {
                method.access & PUBLIC != 0
            } else {
                method.access & PRIVATE == 0
            }
    }) {
        return Ok(Constructor::Invalid("no valid constructor"));
    }
    let constructor = MethodRef {
        class: file.name.clone(),
        name: "<init>".into(),
        descriptor: VOID.into(),
    };
    match linker.construct(child, &constructor, parent, target) {
        Ok(function) => Ok(Constructor::Valid(function)),
        Err(error) if error.is::<exceptions::LinkageFailure>() => {
            Ok(Constructor::Invalid("no valid constructor"))
        }
        Err(error) => Err(error),
    }
}

fn invoke_parent<R: Read + Seek>(
    wire: u32,
    parent: u32,
    instance: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    exceptions::open_catch(code);
    code.extend([
        W::LocalGet(instance),
        W::Call(parent),
        W::LocalGet(instance),
        W::Return,
    ]);
    exceptions::close_catch(code);
    code.push(W::LocalSet(instance));
    code.extend(exceptions::new_throwable(
        linker.exception(Builtin::InvocationTargetException),
        W::LocalGet(instance),
        null(),
        true,
    ));
    code.push(W::LocalSet(instance));
    invalid_class(
        wire,
        0,
        W::LocalGet(instance),
        W::Call(concat::word("unable to create instance", linker)),
        linker,
        code,
    );
}

pub(super) fn invalid_class<R: Read + Seek>(
    wire: u32,
    descriptor: u32,
    cause: W<'static>,
    reason: W<'static>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    exceptions::throw_with_field(
        linker.exception(INVALID_CLASS),
        cause,
        reason,
        |c| field(wire, NAME, descriptor, c),
        code,
    );
}

pub(super) fn incompatible_uid<R: Read + Seek>(
    stream: u32,
    wire: u32,
    expected: impl IntoIterator<Item = W<'static>>,
    actual: W<'static>,
    message: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let number = linker.call(
        stream,
        &MethodRef {
            class: Builtin::String.name().into(),
            name: "valueOf".into(),
            descriptor: "(J)Ljava/lang/String;".into(),
        },
        false,
    )?;
    code.push(W::Call(concat::word(
        "local class incompatible: stream classdesc serialVersionUID = ",
        linker,
    )));
    code.extend(expected);
    code.extend([
        W::Call(number),
        W::Call(concat::word(", local class serialVersionUID = ", linker)),
        actual,
        W::Call(number),
        W::Call(linker.concatenate_strings(4)),
        W::LocalSet(message),
    ]);
    invalid_class(wire, 0, null(), W::LocalGet(message), linker, code);
    Ok(())
}
