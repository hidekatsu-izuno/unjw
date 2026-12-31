//! Caller-scoped resource bundle factories over the linked deployment.

mod controlled;
mod default_control;
pub(super) mod loader;

use anyhow::Context;

use super::*;
use crate::java::binary_archive::ResourceEntry;
use crate::wasm::{
    archive_runtime::Import,
    bytecode::{
        Signature, Value,
        collections::{list, locale::LOCALE_DESCRIPTOR},
        documents::nonnull,
        link::NULL_REF,
        platform::NamedModule,
        standard,
    },
};

const BUNDLE: Builtin = Builtin::Collections(ResourceBundle);
const LOCALE: Builtin = Builtin::Collections(Locale);
const LOCALE_EQUALS: &str = "(Ljava/lang/Object;)Z";
const BASE: u32 = 0;
const FAILURE: Builtin = Builtin::Collections(BundleSearchFailure);

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(in crate::wasm::bytecode) enum Source {
    Class(u32),
    Properties(ResourceEntry),
}

#[derive(Clone)]
pub(in crate::wasm::bytecode) struct Entry {
    pub name: String,
    pub source: Source,
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(in crate::wasm::bytecode) enum Scope {
    Archive,
    Defined(u32),
    Controlled(Option<u32>),
    Explicit(Option<usize>),
    Module {
        target: usize,
        caller: Option<usize>,
    },
    Named(NamedModule),
}

impl Scope {
    fn defined(self) -> Option<u32> {
        match self {
            Self::Defined(class) => Some(class),
            Self::Controlled(class) => class,
            _ => None,
        }
    }

    fn caller_loader<R: Read + Seek>(self, linker: &mut Linker<R>) -> Result<Vec<W<'static>>> {
        if let Some(class) = self.defined() {
            let mirror = linker.class_mirror(class).1;
            let loader = virtual_call(
                Builtin::Class,
                "getClassLoader",
                "()Ljava/lang/ClassLoader;",
                linker,
            )?;
            return Ok(vec![W::Call(mirror), W::Call(loader)]);
        }
        let app = linker.application_loader();
        Ok(vec![W::Call(linker.loader(app))])
    }

    pub fn caller(self) -> Option<usize> {
        match self {
            Self::Module { caller, .. } | Self::Explicit(caller) => caller,
            _ => None,
        }
    }

    pub fn caller_name<R: Read + Seek>(self, linker: &Linker<R>) -> String {
        match self {
            Self::Named(module) => module.name.to_owned(),
            _ => self
                .caller()
                .map(|id| linker.classes.archive_modules()[&id].name.clone())
                .unwrap_or_default(),
        }
    }
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(in crate::wasm::bytecode) enum Request {
    Default,
    DefaultControl,
    Explicit,
    ExplicitLoader,
    Module,
    LocaleModule,
    Control,
    LocaleControl,
    LoaderControl,
    Clear,
    ClearLoader,
}

impl Request {
    pub fn emit<R: Read + Seek>(
        self,
        scope: Scope,
        linker: &mut Linker<R>,
    ) -> Result<(Signature, Body)> {
        if self == Self::DefaultControl {
            return default_control::select(linker);
        }
        if matches!(self, Self::Clear | Self::ClearLoader) {
            return loader::clear(scope, self == Self::ClearLoader, linker);
        }

        if matches!(
            self,
            Self::Control | Self::LocaleControl | Self::LoaderControl
        ) {
            return controlled::request(self, scope, linker);
        }
        if matches!(self, Self::Module | Self::LocaleModule) {
            return module_request(scope, self == Self::LocaleModule, linker);
        }

        const REQUESTED: u32 = 1;
        const LOADER: u32 = 2;
        const FALLBACK: u32 = 3;
        const FOUND: u32 = 4;
        const CANDIDATE: u32 = 5;
        const FAILURE_STATE: u32 = 7;
        const CAUSE: u32 = 8;
        let bundle = linker.classes.load_builtin(BUNDLE);
        let locale = linker.classes.load_builtin(LOCALE);
        let string = linker.runtime_string();
        let explicit = matches!(self, Self::Explicit | Self::ExplicitLoader);
        let mut params = vec![Value::Ref(string)];
        let mut code = Vec::new();
        nonnull(BASE, linker, &mut code);
        if explicit {
            params.push(Value::Ref(locale));
            nonnull(REQUESTED, linker, &mut code);
        }
        let scope = if matches!(self, Self::ExplicitLoader) {
            params.push(Value::Ref(
                linker.classes.load_builtin(Builtin::ClassLoader),
            ));
            nonnull(LOADER, linker, &mut code);
            if scope.defined().is_some() {
                scope
            } else {
                Scope::Explicit(scope.caller())
            }
        } else {
            scope
        };
        let default = linker.call(
            bundle,
            &MethodRef {
                class: LOCALE.name().into(),
                name: "getDefault".into(),
                descriptor: LOCALE_DESCRIPTOR.into(),
            },
            false,
        )?;
        let path = linker.bundle_path(scope);
        let root = linker.object_constant(LOCALE, "ROOT").index;
        let equals = virtual_call(LOCALE, "equals", LOCALE_EQUALS, linker)?;
        let failure = linker.builtin_instance(FAILURE);
        code.extend([W::Call(default), W::LocalSet(FALLBACK)]);
        if !explicit {
            code.extend([W::LocalGet(FALLBACK), W::LocalSet(REQUESTED)]);
        }
        if matches!(
            scope,
            Scope::Archive | Scope::Explicit(None) | Scope::Defined(_)
        ) {
            if self != Self::ExplicitLoader {
                code.extend(scope.caller_loader(linker)?);
                code.push(W::LocalSet(LOADER));
            }
            // Java 8 limits discovery to installed extensions. Later releases
            // use the system loader for unnamed modules. Explicit controls
            // bypass this path, even when the provider cache is still empty.
            if crate::wasm::bytecode::services::shared::has_bundle_control(linker) {
                let select = linker.bundle_request(Scope::Archive, Request::DefaultControl);
                let load = linker.bundle_request(
                    scope.defined().map_or(Scope::Archive, Scope::Defined),
                    Request::LoaderControl,
                );
                code.extend([
                    W::LocalGet(BASE),
                    W::Call(select),
                    W::LocalTee(CANDIDATE),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(BASE),
                    W::LocalGet(REQUESTED),
                    W::LocalGet(LOADER),
                    W::LocalGet(CANDIDATE),
                    W::Call(load),
                    W::Return,
                    W::End,
                ]);
            }
            loader::exact_hit(scope, linker, &mut code)?;
        }
        code.extend([
            W::StructNewDefault(failure),
            W::LocalSet(FAILURE_STATE),
            W::LocalGet(BASE),
            W::LocalGet(REQUESTED),
            W::LocalGet(FAILURE_STATE),
            W::LocalGet(LOADER),
            W::Call(path),
            W::LocalSet(FOUND),
        ]);
        if explicit {
            code.extend([
                W::LocalGet(REQUESTED),
                W::LocalGet(FALLBACK),
                W::Call(equals),
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::LocalGet(FOUND),
                W::RefIsNull,
                W::If(BlockType::Result(ValType::I32)),
                W::I32Const(1),
                W::Else,
                W::Call(linker.initialize(locale)),
                W::LocalGet(REQUESTED),
                W::GlobalGet(root),
                W::Call(equals),
                W::I32Eqz,
            ]);
            code.extend(get(bundle, BUNDLE_LOCALE, FOUND));
            code.extend([
                W::GlobalGet(root),
                W::Call(equals),
                W::I32And,
                W::End,
                W::If(BlockType::Empty),
                W::LocalGet(BASE),
                W::LocalGet(FALLBACK),
                W::LocalGet(FAILURE_STATE),
                W::LocalGet(LOADER),
                W::Call(path),
                W::LocalTee(CANDIDATE),
                W::RefIsNull,
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::LocalGet(CANDIDATE),
                W::LocalSet(FOUND),
                W::End,
                W::End,
                W::End,
            ]);
        }
        finish(linker, &mut code)?;
        let locals = vec![PAYLOAD; CAUSE as usize + 1 - params.len()];
        Ok((
            Signature {
                params,
                result: Some(Value::Ref(bundle)),
            },
            Body::new(locals, code),
        ))
    }
}

// Both lookup strategies retain the originally requested locale for diagnostics.
fn finish<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) -> Result<()> {
    const REQUESTED: u32 = 1;
    const FOUND: u32 = 4;
    const TEXT: u32 = 6;
    const FAILURE_STATE: u32 = 7;
    const CAUSE: u32 = 8;
    let bundle = linker.classes.load_builtin(BUNDLE);
    let failure = linker.builtin_instance(FAILURE);
    code.extend([
        W::LocalGet(FOUND),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(REQUESTED),
        W::Call(virtual_call(
            LOCALE,
            "toString",
            "()Ljava/lang/String;",
            linker,
        )?),
        W::LocalSet(TEXT),
    ]);
    let (exception, init) = constructor(
        bundle,
        Builtin::MissingResourceException,
        "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/Throwable;)V",
        linker,
    )?;
    code.extend(get(failure, 0, FAILURE_STATE));
    code.push(W::LocalTee(CAUSE));
    linker.type_test(exception, code);
    code.extend([
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::LocalSet(CAUSE),
        W::End,
    ]);
    code.extend([
        W::StructNewDefault(exception),
        W::LocalTee(FOUND),
        W::Call(concat::word("Can't find bundle for base name ", linker)),
        W::LocalGet(BASE),
        W::Call(concat::word(", locale ", linker)),
        W::LocalGet(TEXT),
        W::Call(linker.concatenate_strings(4)),
        W::LocalGet(BASE),
        W::Call(concat::word("_", linker)),
        W::LocalGet(TEXT),
        W::Call(linker.concatenate_strings(3)),
        W::Call(concat::word("", linker)),
        W::LocalGet(CAUSE),
        W::Call(init),
        W::LocalGet(FOUND),
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(FOUND),
        W::End,
    ]);
    Ok(())
}

fn module_request<R: Read + Seek>(
    scope: Scope,
    explicit: bool,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let module = Builtin::Language(crate::wasm::bytecode::language::Class::Module);
    let mut params = vec![Value::Ref(linker.runtime_string())];
    let mut code = Vec::new();
    nonnull(BASE, linker, &mut code);
    if explicit {
        params.push(Value::Ref(linker.classes.load_builtin(LOCALE)));
        nonnull(1, linker, &mut code);
    }
    let target = params.len() as u32;
    params.push(Value::Ref(linker.classes.load_builtin(module)));
    nonnull(target, linker, &mut code);
    let bundle = linker.classes.load_builtin(BUNDLE);
    let load = if explicit {
        Request::Explicit
    } else {
        Request::Default
    };
    let modules: Vec<_> = linker
        .classes
        .archive_modules()
        .iter()
        .map(|(&id, m)| (id, m.name.clone()))
        .collect();
    for (unit, name) in modules {
        let selected = Scope::Module {
            target: unit,
            caller: scope.caller(),
        };
        code.extend([
            W::LocalGet(target),
            W::Call(linker.boot_module(&name)),
            W::RefEq,
            W::If(BlockType::Empty),
            W::LocalGet(BASE),
        ]);
        if explicit {
            code.push(W::LocalGet(1));
        }
        code.extend([
            W::Call(linker.bundle_request(selected, load)),
            W::Return,
            W::End,
        ]);
    }
    // Unnamed modules follow their defining loader. A platform module must
    // never fall through to a same-named application resource.
    code.extend([
        W::LocalGet(target),
        W::Call(virtual_call(module, "isNamed", "()Z", linker)?),
        W::If(BlockType::Empty),
        W::LocalGet(BASE),
    ]);
    if explicit {
        code.push(W::LocalGet(1));
    }
    code.extend([
        W::Call(linker.bundle_request(Scope::Named(NamedModule::BASE), load)),
        W::Return,
        W::End,
        W::LocalGet(BASE),
    ]);
    if explicit {
        code.push(W::LocalGet(1));
    } else {
        code.push(W::Call(linker.call(
            bundle,
            &MethodRef {
                class: LOCALE.name().into(),
                name: "getDefault".into(),
                descriptor: LOCALE_DESCRIPTOR.into(),
            },
            false,
        )?));
    }
    code.extend([
        W::LocalGet(target),
        W::Call(virtual_call(
            module,
            "getClassLoader",
            "()Ljava/lang/ClassLoader;",
            linker,
        )?),
        W::Call(linker.bundle_request(Scope::Archive, Request::ExplicitLoader)),
        W::End,
    ]);
    Ok((
        Signature {
            params,
            result: Some(Value::Ref(bundle)),
        },
        Body::new([], code),
    ))
}

pub(in crate::wasm::bytecode) fn path<R: Read + Seek>(
    scope: Scope,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    const REQUESTED: u32 = 1;
    const FAILURE_STATE: u32 = 2;
    const LOADER: u32 = 3;
    const CANDIDATES: u32 = 4;
    const INDEX: u32 = 5;
    const PARENT: u32 = 6;
    const FOUND: u32 = 7;
    const CANDIDATE_LOCALE: u32 = 8;
    let bundle = linker.classes.load_builtin(BUNDLE);
    let failure = linker.classes.load_builtin(FAILURE);
    let locale = linker.classes.load_builtin(LOCALE);
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    let array = list::arrays(linker)?;
    let lookup = linker.bundle_candidate(scope);
    let loader = linker.classes.load_builtin(Builtin::ClassLoader);
    let mut code = Vec::new();
    if matches!(scope, Scope::Explicit(_)) {
        let application = linker.application_loader();
        let application = linker.loader(application);
        let application_scope = match scope.caller() {
            Some(unit) => Scope::Module {
                target: unit,
                caller: Some(unit),
            },
            None => Scope::Archive,
        };
        let archive = linker.bundle_path(application_scope);
        code.extend([
            W::LocalGet(LOADER),
            W::Call(application),
            W::RefEq,
            W::If(BlockType::Empty),
            W::LocalGet(BASE),
            W::LocalGet(REQUESTED),
            W::LocalGet(FAILURE_STATE),
            W::LocalGet(LOADER),
            W::Call(archive),
            W::Return,
            W::End,
        ]);
    }
    code.extend(standard::text(BASE, string, chars));
    code.extend([
        W::LocalGet(REQUESTED),
        cast(locale),
        W::Call(concat::word("", linker)),
        cast(string),
        W::I32Const(0),
        W::ArrayNewDefault(array),
        W::Call(linker.import(if linker.classes.target_release() == 8 {
            Import::BundleCandidates8
        } else {
            Import::BundleCandidates
        })),
        W::LocalSet(CANDIDATES),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(CANDIDATES),
        cast(array),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
    ]);
    let part = |offset| {
        [
            W::LocalGet(CANDIDATES),
            cast(array),
            W::LocalGet(INDEX),
            W::I32Const(offset),
            W::I32Add,
            W::ArrayGet(array),
        ]
    };
    code.extend(part(2));
    code.push(W::LocalSet(CANDIDATE_LOCALE));
    code.extend(part(0));
    // Pre-17 releases normalize the language to its old ISO code and
    // never try the modern spelling as an additional candidate.
    if linker.classes.target_release() >= 17 {
        code.extend(part(1));
    } else {
        code.push(W::RefNull(NULL_REF));
    }
    code.extend([
        W::LocalGet(BASE),
        W::LocalGet(CANDIDATE_LOCALE),
        W::LocalGet(PARENT),
        W::LocalGet(FAILURE_STATE),
    ]);
    if matches!(scope, Scope::Explicit(_) | Scope::Defined(_)) {
        code.push(W::LocalGet(LOADER));
    } else {
        let app = linker.application_loader();
        code.push(W::Call(linker.loader(app)));
    }
    code.extend([
        W::Call(lookup),
        W::LocalTee(FOUND),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(FOUND),
        W::LocalSet(PARENT),
        W::End,
        W::LocalGet(INDEX),
        W::I32Const(3),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(PARENT),
        W::End,
    ]);
    Ok((
        Signature {
            params: vec![
                Value::Ref(string),
                Value::Ref(locale),
                Value::Ref(failure),
                Value::Ref(loader),
            ],
            result: Some(Value::Ref(bundle)),
        },
        Body::new([PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD], code),
    ))
}

pub(in crate::wasm::bytecode) use loader::{bundle_constructor, candidate};

// Cache ownership belongs to the caller/loader pair, not the backing file.
// The same constructor can serve several modules and different locales.
pub(in crate::wasm::bytecode) fn factory<R: Read + Seek>(
    source: Source,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    const ENTRY: u32 = 0;
    const FOUND: u32 = 1;
    let bundle = linker.classes.load_builtin(BUNDLE);
    let mut code = Vec::new();
    match source {
        Source::Class(class) => {
            let class_name = linker.classes.name(class).to_owned();
            linker.allocate(class, &class_name)?;
            let init = linker
                .construct(
                    class,
                    &MethodRef {
                        class: class_name,
                        name: "<init>".into(),
                        descriptor: "()V".into(),
                    },
                    class,
                    class,
                )?
                .context("missing resource bundle constructor")?;
            code.extend([
                W::Call(linker.initialize(class)),
                W::StructNewDefault(class),
                W::LocalTee(FOUND),
                W::Call(init),
            ]);
        }
        Source::Properties(resource) => {
            let (data, _, _, _) = linker.classes.read_resource(resource)?;
            if let Some(packed) =
                crate::java::properties::pack_bundle(&data, linker.classes.target_release())
            {
                let length = i32::try_from(packed.len()).context("oversized property table")?;
                let segment = linker.passive_data(packed);
                let bytes = linker.classes.load("[B")?;
                code.extend([
                    W::I32Const(0),
                    W::I32Const(length),
                    W::ArrayNewData {
                        array_type_index: bytes,
                        array_data_index: segment,
                    },
                    W::Call(linker.packed_bundle()),
                    W::End,
                ]);
                return Ok((
                    Signature {
                        params: vec![],
                        result: Some(Value::Ref(bundle)),
                    },
                    Body::new([], code),
                ));
            }
            let length = i32::try_from(data.len()).context("oversized properties resource")?;
            let data = linker.passive_data(data);
            let bytes = linker.classes.load("[B")?;
            let (stream, stream_init) =
                constructor(bundle, Builtin::ByteArrayInputStream, "([B)V", linker)?;
            let (property, property_init) = constructor(
                bundle,
                Builtin::Collections(PropertyResourceBundle),
                "(Ljava/io/InputStream;)V",
                linker,
            )?;
            code.extend([
                W::StructNewDefault(stream),
                W::LocalTee(ENTRY),
                W::I32Const(0),
                W::I32Const(length),
                W::ArrayNewData {
                    array_type_index: bytes,
                    array_data_index: data,
                },
                W::Call(stream_init),
                W::StructNewDefault(property),
                W::LocalTee(FOUND),
                W::LocalGet(ENTRY),
                W::Call(property_init),
            ]);
        }
    }
    code.extend([W::LocalGet(FOUND), W::End]);
    Ok((
        Signature {
            params: vec![],
            result: Some(Value::Ref(bundle)),
        },
        Body::new([PAYLOAD; 2], code),
    ))
}

// Shared by all pre-parsed bundles. Construct fresh strings and a fresh
// lookup map on each cache miss, just like the stream constructor.
pub(in crate::wasm::bytecode) fn packed<R: Read + Seek>(
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let bytes = linker.classes.load("[B")?;
    let chars = linker.classes.load("[C")?;
    let string = linker.runtime_string();
    let array = list::arrays(linker)?;
    let property = linker.builtin_instance(Builtin::Collections(PropertyResourceBundle));
    let mut code = Vec::new();
    if linker.classes.target_release() >= 9 {
        code.push(W::Call(linker.initialize(property)));
    }
    code.extend([
        W::StructNewDefault(property),
        W::LocalSet(1),
        W::LocalGet(0),
        cast(bytes),
        W::I32Const(0),
        W::ArrayNewDefault(chars),
        W::Call(concat::word("", linker)),
        cast(string),
        W::I32Const(0),
        W::ArrayNewDefault(array),
        W::Call(linker.import(Import::PackedBundleEntries)),
        W::LocalSet(2),
    ]);
    properties::populate(property, 1, 2, 3, 4, linker, &mut code)?;
    code.extend([W::LocalGet(1), W::End]);
    Ok((
        Signature {
            params: vec![Value::Ref(bytes)],
            result: Some(Value::Ref(linker.classes.load_builtin(BUNDLE))),
        },
        Body::new([PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32], code),
    ))
}
