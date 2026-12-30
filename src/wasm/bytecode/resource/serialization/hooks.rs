//! Dispatch linked serialization substitution hooks with their declared access rules.

use std::io::{Read, Seek};

use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::java::classfile::{ABSTRACT, BRIDGE, MethodRef, PRIVATE, PROTECTED, PUBLIC, STATIC};
use crate::wasm::bytecode::{
    Body, Signature, Value,
    arrays::Helper as ArrayHelper,
    cdi::Class::{BeanMetadata, CdiManager, SerializedBean, SerializedManager},
    classes::OBJECT,
    collections::{Class as Collection, enum_set::wire as enum_set},
    concat,
    concurrent::Class as Atomic,
    crypto::Class as Crypto,
    documents::field,
    exceptions::{self, Builtin, PAYLOAD},
    language::lambda_metafactory,
    language::management::rmi::wire::REMOTE_OBJECT,
    language::{comparator::order, management::jmx::openmbean::wire as open_wire},
    link::Linker,
    reflection::CLASS_ID,
};

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(in crate::wasm::bytecode) enum Kind {
    WriteReplace,
    ReadResolve,
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Callback {
    Read,
    Write,
}

impl Callback {
    pub fn method<R: Read + Seek>(self, class: u32, linker: &Linker<R>) -> Option<MethodRef> {
        let (name, descriptor) = match self {
            Self::Read => ("readObject", "(Ljava/io/ObjectInputStream;)V"),
            Self::Write => ("writeObject", "(Ljava/io/ObjectOutputStream;)V"),
        };
        if linker.classes.builtin(class) == Some(REMOTE_OBJECT) {
            return Some(MethodRef {
                class: linker.classes.name(class).into(),
                name: name.into(),
                descriptor: descriptor.into(),
            });
        }
        let file = linker.classes.file(class)?;
        if file.record_components().is_some()
            || file.access & crate::java::classfile::ENUM != 0
            || !file.methods.iter().any(|method| {
                (method.name.as_str(), method.descriptor.as_str()) == (name, descriptor)
                    && method.access & (PRIVATE | STATIC | ABSTRACT) == PRIVATE
            })
        {
            return None;
        }
        Some(MethodRef {
            class: file.name.clone(),
            name: name.into(),
            descriptor: descriptor.into(),
        })
    }
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Self::WriteReplace => "writeReplace",
            Self::ReadResolve => "readResolve",
        }
    }

    pub fn method<R: Read + Seek>(self, class: u32, linker: &Linker<R>) -> Option<MethodRef> {
        for owner in linker.classes.ancestors(class) {
            let Some(file) = linker.classes.file(owner) else {
                let builtin = linker.classes.builtin(owner);
                let enum_set_replacement = self == Self::WriteReplace
                    && builtin == Some(Builtin::Collections(Collection::EnumSet))
                    && (owner == class || linker.same_runtime_package(class, owner));
                let resolve = self == Self::ReadResolve
                    && owner == class
                    && matches!(
                        builtin,
                        Some(
                            Builtin::Collections(
                                Collection::EmptyList
                                    | Collection::SynchronizedList
                                    | Collection::UnmodifiableList
                                    | Collection::CollSer
                                    | Collection::EmptyNavigableMap
                                    | Collection::EmptyNavigableSet
                            ) | Builtin::Cdi(SerializedBean | SerializedManager)
                                | Builtin::Concurrent(Atomic::ThreadLocalRandom)
                                | open_wire::SIMPLE
                                | open_wire::ATTRIBUTE_INFO
                                | open_wire::PARAMETER_INFO
                                | open_wire::OPERATION_INFO
                                | super::lambda::PROXY
                                | Builtin::WeekFields
                                | Builtin::Serialization(super::Class::TimeProxy | super::Class::ChronoProxy | super::Class::ZoneProxy)
                                | enum_set::PROXY
                                | order::REVERSE_NATURAL
                                | order::CASE_INSENSITIVE
                        )
                    );
                let certificate_hook = matches!(
                    (self, builtin),
                    (
                        Self::WriteReplace,
                        Some(Builtin::Crypto(Crypto::Certificate | Crypto::CertPath))
                    ) | (
                        Self::ReadResolve,
                        Some(Builtin::Crypto(
                            Crypto::KeyRep | Crypto::CertificateRep | Crypto::CertPathRep
                        ))
                    )
                );
                let accumulator_hook = owner == class
                    && matches!(
                        (self, builtin),
                        (
                            Self::WriteReplace,
                            Some(Builtin::Concurrent(
                                Atomic::LongAdder | Atomic::DoubleAdder
                                    | Atomic::LongAccumulator | Atomic::DoubleAccumulator
                            ))
                        ) | (
                            Self::ReadResolve,
                            Some(Builtin::Concurrent(
                                Atomic::LongAdderProxy | Atomic::DoubleAdderProxy
                                    | Atomic::LongAccumulatorProxy | Atomic::DoubleAccumulatorProxy
                            ))
                        )
                    );
                use crate::wasm::bytecode::zoned_date_time::Class::{ZoneRegion, ZoneOffset};
                let time_replacement = self == Self::WriteReplace
                    && owner == class
                    && matches!(builtin, Some(Builtin::ZonedDateTime(ZoneRegion | ZoneOffset)));
                let collection_replacement = self == Self::WriteReplace
                    && owner == class
                    && matches!(
                        builtin,
                        Some(Builtin::Collections(
                            Collection::ImmutableMap1
                                | Collection::ImmutableMapN
                                | Collection::SynchronizedRandomAccessList
                                | Collection::UnmodifiableRandomAccessList
                        ))
                    );
                let bean_replacement = self == Self::WriteReplace
                    && owner == class
                    && matches!(builtin, Some(Builtin::Cdi(BeanMetadata | CdiManager)));
                if (owner == class && builtin == Some(open_wire::ARRAY_TYPE))
                    || (owner == class && builtin == Some(crate::wasm::bytecode::desktop::color::SYSTEM))
                    || (self == Self::ReadResolve
                        && matches!(
                            builtin,
                            Some(
                                super::platform::ICC_PROFILE
                                    | super::platform::TRANSFORM_ATTRIBUTE
                                    | super::platform::CHARACTER_ATTRIBUTE
                                    | super::platform::TEXT_ATTRIBUTE
                            )
                        ))
                    || time_replacement
                    || enum_set_replacement
                    || resolve
                    || certificate_hook
                    || accumulator_hook
                    || collection_replacement
                    || bean_replacement
                {
                    return Some(MethodRef {
                        class: linker.classes.name(owner).into(),
                        name: self.name().into(),
                        descriptor: "()Ljava/lang/Object;".into(),
                    });
                }
                continue;
            };
            let Some(method) = file
                .methods
                .iter()
                .filter(|method| method.name == self.name() && method.descriptor.starts_with("()"))
                .min_by_key(|method| method.access & BRIDGE != 0)
            else {
                continue;
            };
            // The first declaration blocks lookup of a method in an ancestor.
            if method.descriptor != "()Ljava/lang/Object;"
                || method.access & (STATIC | ABSTRACT) != 0
            {
                return None;
            }
            let accessible = owner == class
                || method.access & (PUBLIC | PROTECTED) != 0
                || (method.access & PRIVATE == 0 && linker.same_runtime_package(class, owner));
            return accessible.then(|| MethodRef {
                class: file.name.clone(),
                name: method.name.clone(),
                descriptor: method.descriptor.clone(),
            });
        }
        None
    }
}

// The wire form carries the declaration ID and archive selection only.
// Wasm globals and function indices never leave this deployment.
pub(in crate::wasm::bytecode) struct Client {
    pub identifier: u32,
    pub archive: i32,
    pub global: u32,
    pub factory: u32,
}

enum Clients {
    Write {
        wire: u32,
    },
    Read {
        wire: u32,
        equals: u32,
        invalid: u32,
    },
}

impl Clients {
    fn emit(&self, clients: &[Client], code: &mut Vec<W<'static>>) {
        match *self {
            Self::Write { wire } => {
                for client in clients {
                    code.extend([
                        W::LocalGet(0),
                        W::GlobalGet(client.global),
                        W::RefEq,
                        W::If(BlockType::Empty),
                        W::I32Const(client.archive),
                        W::Call(client.identifier),
                        W::StructNew(wire),
                        W::Return,
                        W::End,
                    ]);
                }
            }
            Self::Read {
                wire,
                equals,
                invalid,
            } => {
                code.extend([
                    W::LocalGet(0),
                    W::RefTestNonNull(wasm_encoder::HeapType::Concrete(wire)),
                    W::If(BlockType::Empty),
                ]);
                for client in clients {
                    field(wire, 0, 0, code);
                    code.extend([
                        W::I32Const(client.archive),
                        W::I32Eq,
                        W::If(BlockType::Empty),
                        W::Call(client.identifier),
                    ]);
                    field(wire, 1, 0, code);
                    code.extend([
                        W::Call(equals),
                        W::If(BlockType::Empty),
                        W::RefNull(crate::wasm::bytecode::link::NULL_REF),
                        W::RefNull(crate::wasm::bytecode::link::NULL_REF),
                        W::Call(client.factory),
                        W::Return,
                        W::End,
                        W::End,
                    ]);
                }
                code.extend(exceptions::throw_new(invalid));
                code.push(W::End);
            }
        }
    }
}

pub(in crate::wasm::bytecode) struct Dispatch {
    time_replacements: Vec<W<'static>>,
    lambda: Option<(u32, u32, u32)>,
    clients: Option<Clients>,
    class: u32,
    object_class: u32,
    passthrough: [u32; 3],
    io: u32,
    unexpected: u32,
}

impl Dispatch {
    pub fn new<R: Read + Seek>(linker: &mut Linker<R>, kind: Kind) -> Self {
        let clients = linker.servlet_deployment().is_some().then(|| {
            let wire = linker.builtin_instance(Builtin::Serialization(super::Class::CdiClient));
            match kind {
                Kind::WriteReplace => Clients::Write { wire },
                Kind::ReadResolve => Clients::Read {
                    wire,
                    equals: linker.string_equals(),
                    invalid: linker
                        .exception(Builtin::IoException(exceptions::io::Class::InvalidObject)),
                },
            }
        });
        let passthrough = [
            Builtin::RuntimeException,
            Builtin::Error,
            Builtin::IoException(exceptions::io::Class::ObjectStream),
        ]
        .map(|class| {
            let target = linker.classes.load_builtin(class);
            linker.array_helper(ArrayHelper::Test(target))
        });
        Self {
            time_replacements: if kind == Kind::WriteReplace {
                let mut code = super::time::replacements(linker);
                super::chrono_time::replacements(linker, &mut code);
                super::zone_time::replacements(linker, &mut code);
                code
            } else {
                Vec::new()
            },
            lambda: (kind == Kind::WriteReplace).then(|| (
                linker.classes.load_builtin(Builtin::Proxy),
                linker.classes.load_builtin(lambda_metafactory::HANDLER),
                linker.exception(Builtin::IoException(exceptions::io::Class::NotSerializable)),
            )),
            class: linker.builtin_instance(Builtin::Class),
            object_class: linker.object_class_function(),
            clients,
            passthrough,
            io: linker.exception(Builtin::IOException),
            unexpected: concat::word("unexpected exception type", linker),
        }
    }

    pub fn emit(self, targets: &[(u32, u32)], clients: &[Client]) -> (Signature, Body) {
        let mut code = self.time_replacements;
        if let Some(wire) = self.clients {
            wire.emit(clients, &mut code);
        }
        let state = 1;
        // Runtime-defined lambda classes do not have a linked hook target.
        // Apply the replacement before ObjectOutputStream records the handle.
        if let Some((proxy, handler, not_serializable)) = self.lambda {
            code.extend([
                W::LocalGet(0), W::RefTestNonNull(HeapType::Concrete(proxy)), W::If(BlockType::Empty),
            ]);
            field(proxy, 0, 0, &mut code);
            code.extend([
                W::LocalTee(state), W::RefTestNonNull(HeapType::Concrete(handler)), W::If(BlockType::Empty),
            ]);
            field(handler, lambda_metafactory::SERIALIZED, state, &mut code);
            code.extend([
                W::LocalTee(state), W::RefIsNull, W::If(BlockType::Empty),
            ]);
            code.extend(exceptions::throw_new(not_serializable));
            code.extend([W::End, W::LocalGet(state), W::Return, W::End, W::End]);
        }
        if targets.is_empty() {
            code.extend([W::LocalGet(0), W::End]);
            return (signature(), Body::new([PAYLOAD], code));
        }
        code.extend([
            W::LocalGet(0),
            W::Call(self.object_class),
            W::LocalSet(state),
        ]);
        field(self.class, CLASS_ID, state, &mut code);
        code.push(W::LocalSet(2));
        exceptions::open_catch(&mut code);
        for &(class, hook) in targets {
            code.extend([
                W::LocalGet(2),
                W::I32Const(class as i32),
                W::I32Eq,
                W::If(BlockType::Empty),
                W::LocalGet(0),
                W::Call(hook),
                W::Return,
                W::End,
            ]);
        }
        code.extend([W::LocalGet(0), W::Return]);
        exceptions::close_catch(&mut code);
        code.push(W::LocalSet(state));
        for test in self.passthrough {
            code.extend([
                W::LocalGet(state),
                W::Call(test),
                W::If(BlockType::Empty),
                W::LocalGet(state),
                W::Throw(exceptions::TAG),
                W::End,
            ]);
        }
        code.extend(exceptions::new_throwable(
            self.io,
            W::LocalGet(state),
            W::Call(self.unexpected),
            true,
        ));
        code.extend([W::Throw(exceptions::TAG), W::End]);
        (signature(), Body::new([PAYLOAD, ValType::I32], code))
    }
}

pub(in crate::wasm::bytecode) fn signature() -> Signature {
    Signature {
        params: vec![Value::Ref(OBJECT)],
        result: Some(Value::Ref(OBJECT)),
    }
}
