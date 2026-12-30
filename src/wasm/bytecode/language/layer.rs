//! The boot and empty views of the linked module graph.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::java::classfile::MethodRef;
use crate::wasm::bytecode::{
    Body, Signature, Value,
    classes::OBJECT,
    collections, concat,
    documents::{field, nonnull},
    exceptions::{self, Builtin, PAYLOAD},
    http,
    link::{Linker, NULL_REF},
};

use super::Class;
mod controller;
mod finder;
mod install;
mod loader;
mod path;
mod readability;
mod resolution;

pub(in crate::wasm::bytecode) const BOOT: u32 = 0;
const MODULES: u32 = 1;
const PARENTS: u32 = 2;

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(in crate::wasm::bytecode) enum View {
    Layer,
    Configuration,
}

impl View {
    pub fn class(self) -> Class {
        match self {
            Self::Layer => Class::ModuleLayer,
            Self::Configuration => Class::Configuration,
        }
    }

    fn member<R: Read + Seek>(self, name: &str, linker: &mut Linker<R>) -> u32 {
        match self {
            Self::Layer => linker.boot_module(name),
            Self::Configuration => linker.resolved_module(name),
        }
    }
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Abstract,
    Define {
        associated: bool,
        mapping: bool,
        many: bool,
    },
    Resolve(bool, bool),
    Compose,
    FindComposed,
    AllComposed,
    Finder,
    FindPath,
    AllPath,
    Controlled,
    Change(super::module::Update),
    EnableNative,
    SystemFinder,
    FindSystem,
    AllSystem,
    Instance(bool),
    GetLayer,
    Configuration,
    Modules,
    Parents,
    FindModule,
    FindLoader,
    ToString,
}

impl Method {
    pub fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let view = if linker.classes.builtin(class) == Some(Builtin::Language(Class::Configuration))
        {
            View::Configuration
        } else {
            View::Layer
        };
        if let Self::Instance(boot) = self {
            code.push(W::Call(linker.module_graph(view, boot)));
            return Ok(Vec::new());
        }
        if matches!(self, Self::SystemFinder) {
            let finder = linker.builtin_instance(Builtin::Language(Class::SystemModuleFinder));
            let cache = linker.builtin_global(
                "java/lang/module/ModuleFinder/system",
                Value::Ref(finder),
            );
            code.extend([
                W::GlobalGet(cache),
                W::RefIsNull,
                W::If(BlockType::Empty),
                W::StructNewDefault(finder),
                W::GlobalSet(cache),
                W::End,
                W::GlobalGet(cache),
            ]);
            return Ok(Vec::new());
        }
        nonnull(0, linker, code);
        match self {
            Self::Abstract => code.push(W::Unreachable),
            Self::Define {
                associated,
                mapping,
                many,
            } => return controller::define(associated, mapping, many, linker, code),
            Self::Resolve(associated, bind) => {
                return resolution::emit(associated, bind, class, linker, code);
            }
            Self::Controlled => field(class, 0, 0, code),
            Self::Change(_) | Self::EnableNative => {
                controller::change(self, class, linker, code)?;
                return Ok(vec![PAYLOAD; 2]);
            }
            Self::Compose => return finder::compose(class, linker, code),
            Self::FindComposed => return finder::find(class, linker, code),
            Self::AllComposed => return finder::all(class, linker, code),
            Self::Finder | Self::FindPath | Self::AllPath => {
                return path::emit(self, class, linker, code);
            }
            Self::SystemFinder => unreachable!(),
            Self::FindSystem | Self::AllSystem => {
                // System discovery includes observable modules outside the boot layer
                // and excludes all modules supplied by application archives.
                let names = linker
                    .classes
                    .system_module_names()
                    .map(str::to_owned)
                    .collect::<Vec<_>>();
                let refs = names
                    .iter()
                    .map(|name| {
                        linker.module_metadata_for(super::module_metadata::Kind::Reference, name)
                    })
                    .collect::<Vec<_>>();
                if matches!(self, Self::AllSystem) {
                    return cached(class, 0, code, |code| {
                        set_of(refs.into_iter().map(W::Call), linker, code)
                    });
                }
                nonnull(1, linker, code);
                let equals = linker.string_equals();
                code.push(W::Block(BlockType::Result(PAYLOAD)));
                for (name, reference) in names.iter().zip(refs) {
                    code.extend([
                        W::LocalGet(1),
                        W::Call(concat::word(name, linker)),
                        W::Call(equals),
                        W::If(BlockType::Empty),
                        W::Call(reference),
                        W::Br(1),
                        W::End,
                    ]);
                }
                code.extend([
                    W::RefNull(NULL_REF),
                    W::End,
                    W::Call(factory(
                        Builtin::Http(http::Class::Optional),
                        "ofNullable",
                        "(Ljava/lang/Object;)Ljava/util/Optional;",
                        linker,
                    )?),
                ]);
            }
            Self::Instance(_) => unreachable!("static layer operation"),
            Self::GetLayer => {
                field(class, super::module::ID, 0, code);
                code.extend([
                    W::I32Const(0),
                    W::I32GtS,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::Call(linker.module_graph(View::Layer, true)),
                    W::Else,
                ]);
                field(class, super::module::LAYER, 0, code);
                code.push(W::End);
            }
            Self::Configuration => {
                field(class, 3, 0, code);
                code.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
                field(class, 3, 0, code);
                code.extend([W::Return, W::End]);
                field(class, BOOT, 0, code);
                code.extend([
                    W::If(BlockType::Result(PAYLOAD)),
                    W::Call(linker.module_graph(View::Configuration, true)),
                    W::Else,
                    W::Call(linker.module_graph(View::Configuration, false)),
                    W::End,
                ]);
            }
            Self::Modules | Self::Parents => {
                let modules = matches!(self, Self::Modules);
                let slot = if modules { MODULES } else { PARENTS };
                return cached(class, slot, code, |code| {
                    field(class, BOOT, 0, code);
                    code.push(W::If(BlockType::Result(PAYLOAD)));
                    if modules {
                        let names: Vec<_> = linker
                            .classes
                            .boot_module_names()
                            .map(str::to_owned)
                            .collect();
                        let members = names
                            .iter()
                            .map(|name| view.member(name, linker))
                            .collect::<Vec<_>>();
                        set_of(members.into_iter().map(W::Call), linker, code)?;
                    } else {
                        code.push(W::Call(linker.module_graph(view, false)));
                        code.push(W::Call(factory(
                            Builtin::Collections(collections::Class::List),
                            "of",
                            "(Ljava/lang/Object;)Ljava/util/List;",
                            linker,
                        )?));
                    }
                    code.push(W::Else);
                    let (collection, descriptor) = if modules {
                        (collections::Class::Set, "()Ljava/util/Set;")
                    } else {
                        (collections::Class::List, "()Ljava/util/List;")
                    };
                    code.push(W::Call(factory(
                        Builtin::Collections(collection),
                        "of",
                        descriptor,
                        linker,
                    )?));
                    code.push(W::End);
                    Ok(())
                });
            }
            Self::FindModule | Self::FindLoader => {
                controller::inherited(view, matches!(self, Self::FindLoader), class, linker, code)?;
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(linker.module_graph_lookup(view)),
                ]);
                if matches!(self, Self::FindModule) {
                    code.push(W::Call(factory(
                        Builtin::Http(http::Class::Optional),
                        "ofNullable",
                        "(Ljava/lang/Object;)Ljava/util/Optional;",
                        linker,
                    )?));
                } else {
                    code.extend([W::LocalTee(2), W::RefIsNull, W::If(BlockType::Empty)]);
                    let prefix = concat::word("Module ", linker);
                    let suffix = concat::word(" not known to this layer", linker);
                    let exception = linker.exception(Builtin::IllegalArgumentException);
                    code.extend([
                        W::Call(prefix),
                        W::LocalGet(1),
                        W::Call(suffix),
                        W::Call(linker.concatenate_strings(3)),
                        W::LocalSet(2),
                    ]);
                    exceptions::throw_new_with_message(exception, W::LocalGet(2), code);
                    code.push(W::End);
                    let module = linker
                        .classes
                        .load_builtin(Builtin::Language(Class::Module));
                    field(module, super::module::LOADER, 2, code);
                }
                return Ok(vec![PAYLOAD, ValType::I32, PAYLOAD]);
            }
            Self::ToString => {
                let names = linker
                    .classes
                    .boot_module_names()
                    .collect::<Vec<_>>()
                    .join(", ");
                field(class, BOOT, 0, code);
                code.extend([
                    W::If(BlockType::Result(PAYLOAD)),
                    W::Call(concat::word(&names, linker)),
                    W::Else,
                ]);
                install::text(view, linker, code)?;
                code.push(W::End);
                return Ok(vec![PAYLOAD; 3]);
            }
        }
        Ok(Vec::new())
    }
}

pub(super) fn cached(
    class: u32,
    slot: u32,
    code: &mut Vec<W<'static>>,
    emit_value: impl FnOnce(&mut Vec<W<'static>>) -> Result<()>,
) -> Result<Vec<ValType>> {
    field(class, slot, 0, code);
    code.extend([
        W::LocalTee(1),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::RefCastNonNull(HeapType::Concrete(class)),
    ]);
    emit_value(code)?;
    code.extend([
        W::LocalTee(1),
        W::StructSet {
            struct_type_index: class,
            field_index: slot,
        },
        W::End,
        W::LocalGet(1),
    ]);
    Ok(vec![PAYLOAD])
}

pub(super) fn set_of<R: Read + Seek>(
    elements: impl ExactSizeIterator<Item = W<'static>>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let set = Builtin::Collections(collections::Class::Set);
    let count = elements.len();
    let descriptor = if count == 0 {
        "()Ljava/util/Set;"
    } else {
        linker.classes.load("[Ljava/lang/Object;")?;
        let array = linker
            .classes
            .reference_array()
            .expect("Object array was loaded");
        code.extend(elements);
        code.push(W::ArrayNewFixed {
            array_type_index: array,
            array_size: count as u32,
        });
        "([Ljava/lang/Object;)Ljava/util/Set;"
    };
    code.push(W::Call(factory(set, "of", descriptor, linker)?));
    Ok(())
}

pub(super) fn factory<R: Read + Seek>(
    owner: Builtin,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    linker.call(
        OBJECT,
        &MethodRef {
            class: owner.name().into(),
            name: name.into(),
            descriptor: descriptor.into(),
        },
        owner.is_interface(),
    )
}

pub(in crate::wasm::bytecode) fn lookup<R: Read + Seek>(
    view: View,
    linker: &mut Linker<R>,
) -> (Signature, Body) {
    let graph = linker.classes.load_builtin(Builtin::Language(view.class()));
    let module = linker.classes.load_builtin(Builtin::Language(match view {
        View::Layer => Class::Module,
        View::Configuration => Class::ResolvedModule,
    }));
    let mut code = Vec::new();
    nonnull(1, linker, &mut code);
    field(graph, BOOT, 0, &mut code);
    code.push(W::If(BlockType::Empty));
    let equals = linker.string_equals();
    let names: Vec<_> = linker
        .classes
        .boot_module_names()
        .map(str::to_owned)
        .collect();
    for name in names {
        code.extend([
            W::LocalGet(1),
            W::Call(concat::word(&name, linker)),
            W::Call(equals),
            W::If(BlockType::Empty),
            W::Call(view.member(&name, linker)),
            W::Return,
            W::End,
        ]);
    }
    code.extend([W::End, W::RefNull(NULL_REF), W::End]);
    (
        Signature {
            params: vec![Value::Ref(graph), Value::Ref(OBJECT)],
            result: Some(Value::Ref(module)),
        },
        Body::new([], code),
    )
}
