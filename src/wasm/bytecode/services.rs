//! Service discovery and per-loader provider caches.

mod catalogue;
pub(super) mod shared;
pub(super) mod mounted;

pub(super) use catalogue::{Catalogue, Helper};

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::java::classfile::{ABSTRACT, FINAL, INTERFACE, MethodRef, PUBLIC, STATIC};

use super::{
    Body, Signature, Value,
    classes::{Classes, OBJECT},
    collections, concat,
    documents::{nonnull, virtual_call as invoke_virtual},
    exceptions::{self, Builtin, PAYLOAD},
    http, language,
    link::{Linker, NULL_REF},
    resource::{LOADER_SCOPE, PLATFORM, SYSTEM, lookup::MODULE},
    streams,
};

const SERVICE_NAME: u32 = 0;
const PROVIDERS: u32 = 1;
const CACHE: u32 = 2;
const POSITION: u32 = 3;
const GENERATION: u32 = 4;
// Java 8 has no descriptor stream. Its loader uses this slot for the set
// of linked providers whose constructors have returned successfully.
const DESCRIPTORS: u32 = 5;
const LEGACY_SUCCESSES: u32 = DESCRIPTORS;
const SUCCESS_BITS: Builtin = Builtin::Collections(collections::Class::BitSet);
const DESCRIPTOR_POSITION: u32 = 6;
const SERVICE: u32 = 7;
const SOURCE: u32 = 8;
const NAMES: u32 = 9;
const CONFIGS: u32 = 10;
const SEEN: u32 = 11;
// Immutable provider names bound from external descriptors, retained on reload.
const MODULE_NAMES: u32 = 12;
const EXPLICIT_PROVIDERS: u32 = 13;

const OWNER: u32 = 0;
const CURSOR: u32 = 1;
const EXPECTED_GENERATION: u32 = 2;

const PROVIDER_ID: u32 = 0;
const PROVIDER_SERVICE: u32 = 1;
const PROVIDER_TYPE: u32 = 2;
const PROVIDER_TARGET: u32 = 3;

const CLASS_NAME: u32 = 2;
const CLASS_ID: u32 = 3;

const ITERATOR: &str = "()Ljava/util/Iterator;";
const ELEMENT: &str = "()Ljava/lang/Object;";
const BOOT_LAYER: u8 = 4;
const PLATFORM_MODULES: u8 = 5;
const BOOTSTRAP_MODULES: u8 = 6;

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Class {
    Loader,
    Iterator,
    ProviderIterator,
    ProviderInterface,
    Provider,
}

impl Class {
    pub const ALL: [Self; 5] = [
        Self::Loader,
        Self::Iterator,
        Self::ProviderIterator,
        Self::ProviderInterface,
        Self::Provider,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Loader => "java/util/ServiceLoader",
            Self::Iterator => "unjw/internal/ServiceIterator",
            Self::ProviderIterator => "unjw/internal/ServiceProviderIterator",
            Self::ProviderInterface => "java/util/ServiceLoader$Provider",
            Self::Provider => "java/util/ServiceLoader$ProviderImpl",
        }
    }

    pub fn fields(self) -> &'static [ValType] {
        match self {
            Self::Loader => &[
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
            ],
            Self::Iterator | Self::ProviderIterator => &[PAYLOAD, ValType::I32, ValType::I32],
            Self::ProviderInterface => &[],
            Self::Provider => &[ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD],
        }
    }

    pub fn access(self) -> u16 {
        match self {
            Self::Loader => PUBLIC | FINAL,
            Self::Iterator | Self::ProviderIterator => FINAL,
            Self::ProviderInterface => PUBLIC | ABSTRACT | INTERFACE,
            Self::Provider => 0,
        }
    }

    pub fn interface(self) -> Builtin {
        match self {
            Self::Loader => Builtin::Collections(collections::Class::Iterable),
            Self::Iterator | Self::ProviderIterator => {
                Builtin::Collections(collections::Class::Iterator)
            }
            Self::ProviderInterface => {
                Builtin::Sam(super::sam::Sam::by_name("java/util/function/Supplier").unwrap())
            }
            Self::Provider => Builtin::Services(Self::ProviderInterface),
        }
    }

    pub fn since(self) -> u16 {
        match self {
            Self::Loader | Self::Iterator => 8,
            _ => 9,
        }
    }
}

use Class::{Iterator, Loader, Provider, ProviderInterface, ProviderIterator};

#[derive(Clone, Copy)]
pub(super) enum Method {
    Load(LoaderChoice),
    Iterator,
    Reload,
    FindFirst,
    Stream,
    ToString,
    HasNext,
    Next,
    ProviderDeclaration,
    ProviderType,
    ProviderGet,
    ProviderEquals,
    ProviderHash,
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(super) enum LoaderChoice {
    Context,
    Explicit,
    Installed,
    Layer,
}

impl LoaderChoice {
    fn parameters(self) -> u32 {
        match self {
            Self::Context | Self::Installed => 1,
            Self::Explicit | Self::Layer => 2,
        }
    }
}

impl Method {
    runtime_methods! {
        class, name, descriptor => Self;
        (Loader, "load", "(Ljava/lang/Class;)Ljava/util/ServiceLoader;") => Self::Load(LoaderChoice::Context),
        (Loader, "load", "(Ljava/lang/Class;Ljava/lang/ClassLoader;)Ljava/util/ServiceLoader;") => Self::Load(LoaderChoice::Explicit),
        (Loader, "load", "(Ljava/lang/ModuleLayer;Ljava/lang/Class;)Ljava/util/ServiceLoader;") => Self::Load(LoaderChoice::Layer),
        (Loader, "loadInstalled", "(Ljava/lang/Class;)Ljava/util/ServiceLoader;") => Self::Load(LoaderChoice::Installed),
        (Loader, "iterator", ITERATOR) => Self::Iterator,
        (Loader, "reload", "()V") => Self::Reload,
        (Loader, "findFirst", "()Ljava/util/Optional;") => Self::FindFirst,
        (Loader, "stream", "()Ljava/util/stream/Stream;") => Self::Stream,
        (Loader, "toString", "()Ljava/lang/String;") => Self::ToString,
        (Iterator | ProviderIterator, "hasNext", "()Z") => Self::HasNext,
        (Iterator | ProviderIterator, "next", ELEMENT) => Self::Next,
        (ProviderInterface, "type", "()Ljava/lang/Class;") => Self::ProviderDeclaration,
        (ProviderInterface, "get", ELEMENT) => Self::ProviderDeclaration,
        (Provider, "type", "()Ljava/lang/Class;") => Self::ProviderType,
        (Provider, "get", ELEMENT) => Self::ProviderGet,
        (Provider, "equals", "(Ljava/lang/Object;)Z") => Self::ProviderEquals,
        (Provider, "hashCode", "()I") => Self::ProviderHash,
    }

    pub fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(class, name, descriptor)
    }

    pub fn access(self) -> u16 {
        PUBLIC
            | match self {
                Self::Load(_) => STATIC,
                Self::ProviderDeclaration => ABSTRACT,
                _ => 0,
            }
    }

    pub fn since(self) -> u16 {
        if matches!(
            self,
            Self::FindFirst | Self::Stream | Self::Load(LoaderChoice::Layer)
        ) {
            9
        } else {
            8
        }
    }

    pub fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let locals = match self {
            Self::Load(choice) => load(choice, class, None, linker, &mut code)?,
            Self::Iterator => {
                new_iterator(class, Iterator, linker, &mut code);
                Vec::new()
            }
            Self::Reload => {
                let modern = linker.classes.target_release() >= 9;
                code.extend(get(class, CACHE, 0));
                code.push(W::Call(cache_method(linker, "clear", "()V")?));
                if modern {
                    code.extend(get(class, DESCRIPTORS, 0));
                    code.push(W::Call(cache_method(linker, "clear", "()V")?));
                    code.extend([
                        W::LocalGet(0),
                        cast(class),
                        W::I32Const(0),
                        set(class, DESCRIPTOR_POSITION),
                    ]);
                } else {
                    code.extend([W::LocalGet(0), cast(class), W::RefNull(NULL_REF), set(class, LEGACY_SUCCESSES)]);
                }
                for slot in [NAMES, CONFIGS, SEEN] {
                    code.extend([W::LocalGet(0), cast(class), W::RefNull(NULL_REF), set(class, slot)]);
                }
                for field in [POSITION, GENERATION] {
                    code.extend([W::LocalGet(0), cast(class)]);
                    if field == POSITION {
                        code.push(W::I32Const(0));
                    } else {
                        code.extend(get(class, GENERATION, 0));
                        code.extend([W::I32Const(1), W::I32Add]);
                    }
                    code.push(set(class, field));
                }
                Vec::new()
            }
            Self::FindFirst => {
                let optional = linker.builtin_instance(Builtin::Http(http::Class::Optional));
                let iterator = Iterator.interface();
                new_iterator(class, Iterator, linker, &mut code);
                code.extend([
                    W::LocalTee(1),
                    W::Call(virtual_method(linker, iterator, "hasNext", "()Z", true)?),
                    W::If(BlockType::Result(PAYLOAD)),
                    W::LocalGet(1),
                    W::Call(virtual_method(linker, iterator, "next", ELEMENT, true)?),
                    W::Else,
                    W::RefNull(NULL_REF),
                    W::End,
                    W::StructNew(optional),
                ]);
                vec![PAYLOAD]
            }
            Self::Stream => {
                new_iterator(class, ProviderIterator, linker, &mut code);
                code.push(W::LocalSet(1));
                streams::iterator_stream(1, linker, &mut code);
                vec![PAYLOAD]
            }
            Self::ToString => {
                code.push(W::Call(concat::word("java.util.ServiceLoader[", linker)));
                code.extend(get(class, SERVICE_NAME, 0));
                code.extend([
                    W::Call(concat::word("]", linker)),
                    W::Call(linker.concatenate_strings(3)),
                ]);
                Vec::new()
            }
            Self::HasNext | Self::Next => iterator(self, class, linker, &mut code)?,
            Self::ProviderDeclaration => {
                code.push(W::Unreachable);
                Vec::new()
            }
            Self::ProviderType => {
                code.extend(get(class, PROVIDER_TYPE, 0));
                Vec::new()
            }
            Self::ProviderGet => {
                code.extend(get(class, PROVIDER_ID, 0));
                code.extend([W::I32Const(-1), W::I32Eq, W::If(BlockType::Result(PAYLOAD))]);
                code.extend(get(class, PROVIDER_TARGET, 0));
                code.extend(get(class, PROVIDER_SERVICE, 0));
                code.extend([W::Call(linker.service_helper(Helper::Construct)), W::Else]);
                code.extend(get(class, PROVIDER_ID, 0));
                code.extend([W::Call(linker.service_helper(Helper::Instantiate)), W::End]);
                Vec::new()
            }
            Self::ProviderEquals => {
                code.extend([
                    W::LocalGet(1),
                    W::RefTestNonNull(HeapType::Concrete(class)),
                    W::If(BlockType::Result(ValType::I32)),
                ]);
                for field in [PROVIDER_SERVICE, PROVIDER_TYPE] {
                    code.extend(get(class, field, 0));
                    code.extend(get(class, field, 1));
                    code.push(W::RefEq);
                }
                code.extend([W::I32And, W::Else, W::I32Const(0), W::End]);
                Vec::new()
            }
            Self::ProviderHash => {
                let hash = virtual_method(linker, Builtin::Object, "hashCode", "()I", false)?;
                code.extend(get(class, PROVIDER_SERVICE, 0));
                code.extend([
                    W::Call(hash),
                    W::I32Const(31),
                    W::I32Add,
                    W::I32Const(31),
                    W::I32Mul,
                ]);
                code.extend(get(class, PROVIDER_TYPE, 0));
                code.extend([W::Call(hash), W::I32Add]);
                Vec::new()
            }
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

pub(super) fn caller_load<R: Read + Seek>(
    caller: u32,
    choice: LoaderChoice,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let class = linker.classes.load_builtin(Builtin::Services(Loader));
    let mut code = Vec::new();
    let locals = load(choice, class, Some(caller), linker, &mut code)?;
    code.push(W::End);
    let signature = Signature {
        params: vec![Value::Ref(OBJECT); choice.parameters() as usize],
        result: Some(Value::Ref(class)),
    };
    Ok((signature, Body::new(locals, code)))
}

pub(super) fn access<R: Read + Seek>(caller: u32, classes: &Classes<R>) -> (Signature, Body) {
    // The linker emits this check after it has discovered all linked class mirrors.
    let mut code = Vec::new();
    for service in 0..classes.count() {
        if !classes.can_access_service(caller, service) {
            code.extend([
                W::LocalGet(0),
                W::I32Const(service as i32),
                W::I32Eq,
                W::If(BlockType::Empty),
                W::I32Const(0),
                W::Return,
                W::End,
            ]);
        }
    }
    code.extend([W::I32Const(1), W::End]);
    let signature = Signature {
        params: vec![Value::Int],
        result: Some(Value::Int),
    };
    (signature, Body::new([], code))
}

// For a service already checked against the deployment's module descriptors.
pub(super) fn module_loader<R: Read + Seek>(
    service: u32,
    scratch: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let class = linker.builtin_instance(Builtin::Services(Loader));
    let mirror = linker.classes.load_builtin(Builtin::Class);
    code.extend([
        W::Call(linker.class_mirror(service).1),
        W::LocalSet(scratch),
    ]);
    code.extend(get(mirror, CLASS_NAME, scratch));
    code.extend(get(mirror, CLASS_ID, scratch));
    code.push(W::I32Const(i32::from(SYSTEM)));
    finish_loader(scratch, class, None, linker, code);
}

pub(super) fn compiler_module_loader<R: Read + Seek>(
    service: u32, source: u32, names: u32, explicit: u32, scratch: u32,
    linker: &mut Linker<R>, code: &mut Vec<W<'static>>,
) {
    let class = linker.builtin_instance(Builtin::Services(Loader));
    let mirror = linker.classes.load_builtin(Builtin::Class);
    code.extend(get(mirror, CLASS_NAME, service));
    code.extend(get(mirror, CLASS_ID, service));
    code.push(W::I32Const(i32::from(BOOT_LAYER)));
    finish_loader(service, class, Some(source), linker, code);
    code.extend([
        W::LocalTee(scratch), cast(class), W::LocalGet(names), set(class, MODULE_NAMES),
        W::LocalGet(scratch), cast(class), W::LocalGet(explicit), set(class, EXPLICIT_PROVIDERS),
        W::LocalGet(scratch),
    ]);
}

fn finish_loader<R: Read + Seek>(
    service: u32,
    class: u32,
    source: Option<u32>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let cache = linker.builtin_instance(Builtin::Collections(collections::Class::ArrayList));
    code.extend([
        W::Call(linker.service_helper(Helper::Providers)),
        W::StructNewDefault(cache),
        W::I32Const(0),
        W::I32Const(0),
        if linker.classes.target_release() >= 9 {
            W::StructNewDefault(cache)
        } else {
            W::RefNull(NULL_REF)
        },
        W::I32Const(0),
        W::LocalGet(service),
        source.map_or(W::RefNull(NULL_REF), W::LocalGet),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::StructNew(class),
    ]);
}

fn load<R: Read + Seek>(
    choice: LoaderChoice,
    class: u32,
    caller: Option<u32>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    linker.builtin_instance(Builtin::Services(Loader));
    let scratch = choice.parameters();
    let service = u32::from(choice == LoaderChoice::Layer);
    let mirror = linker.classes.load_builtin(Builtin::Class);
    if choice == LoaderChoice::Layer {
        nonnull(0, linker, code);
    }
    nonnull(service, linker, code);
    if let Some(caller) = caller {
        let module = Builtin::Language(language::Class::Module);
        let to_string = invoke_virtual(module, "toString", "()Ljava/lang/String;", linker)?;
        let visible = linker.service_access(caller);
        code.extend(get(mirror, CLASS_ID, service));
        code.extend([W::Call(visible), W::I32Eqz, W::If(BlockType::Empty)]);
        // A qualified export can be added after linking. It can only make
        // a public service in the newly exported package accessible.
        if linker.classes.shared_builtin_state() {
            let exported = invoke_virtual(
                module,
                "isExported",
                "(Ljava/lang/String;Ljava/lang/Module;)Z",
                linker,
            )?;
            code.extend(get(mirror, super::resource::class_type::MODIFIERS, service));
            code.extend([W::I32Const(i32::from(PUBLIC)), W::I32And]);
            code.extend(get(mirror, MODULE, service));
            code.extend(get(mirror, super::resource::lookup::PACKAGE_NAME, service));
            code.extend([
                W::Call(linker.class_mirror(caller).1),
                cast(mirror),
                field(mirror, MODULE),
                W::Call(exported),
                W::I32And,
                W::I32Eqz,
                W::If(BlockType::Empty),
            ]);
        }
        code.extend(get(mirror, CLASS_NAME, service));
        code.extend([
            W::Call(concat::word(": service type not accessible to ", linker)),
            W::Call(linker.class_mirror(caller).1),
            cast(mirror),
            field(mirror, MODULE),
            W::Call(to_string),
            W::Call(linker.concatenate_strings(3)),
            W::LocalSet(scratch),
        ]);
        throw_service_error(scratch, linker, code);
        code.push(W::End);
        if linker.classes.shared_builtin_state() {
            code.push(W::End);
        }
    }
    if let Some(caller) = caller
        && let Some(module) = linker.classes.archive_module(caller)
        && !linker.classes.archive_modules()[&module].automatic
    {
        let descriptor = linker.classes.archive_modules()[&module].clone();
        let suffix = concat::word(
            &format!(": module {} does not declare `uses`", descriptor.name),
            linker,
        );
        let concatenate = linker.concatenate_strings(2);
        let module_type = Builtin::Language(language::Class::Module);
        let can_use = invoke_virtual(module_type, "canUse", "(Ljava/lang/Class;)Z", linker)?;
        code.extend([
            W::Call(linker.class_mirror(caller).1),
            cast(mirror),
            field(mirror, MODULE),
            W::LocalGet(service),
            W::Call(can_use),
        ]);
        code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
        code.extend(get(mirror, CLASS_NAME, service));
        code.extend([W::Call(suffix), W::Call(concatenate), W::LocalSet(scratch)]);
        throw_service_error(scratch, linker, code);
        code.push(W::End);
    }
    code.extend(get(mirror, CLASS_NAME, service));
    code.extend(get(mirror, CLASS_ID, service));
    match choice {
        LoaderChoice::Installed => code.push(W::I32Const(i32::from(PLATFORM))),
        LoaderChoice::Layer => {
            let layer = linker
                .classes
                .load_builtin(Builtin::Language(language::Class::ModuleLayer));
            code.extend(get(layer, language::layer::BOOT, 0));
            code.extend([
                W::If(BlockType::Result(ValType::I32)),
                W::I32Const(i32::from(BOOT_LAYER)),
                W::Else,
                W::I32Const(0),
                W::End,
            ]);
        }
        LoaderChoice::Context | LoaderChoice::Explicit => {
            if matches!(choice, LoaderChoice::Context) {
                let thread = linker.classes.load_builtin(Builtin::Thread);
                code.extend([
                    W::Call(linker.current_thread()),
                    cast(thread),
                    field(thread, 0),
                ]);
            } else {
                code.push(W::LocalGet(1));
            }
            let loader = linker.classes.load_builtin(Builtin::ClassLoader);
            code.extend([
                W::LocalTee(scratch),
                W::RefIsNull,
                W::If(BlockType::Result(ValType::I32)),
                W::I32Const(i32::from(SYSTEM)),
                W::Else,
            ]);
            if linker.classes.target_release() >= 9 {
                code.extend(get(loader, LOADER_SCOPE, scratch));
                code.extend([
                    W::I32Eqz,
                    W::If(BlockType::Result(ValType::I32)),
                ]);
                module_scope(loader, scratch, scratch + 1, code);
                code.push(W::Else);
            }
            code.extend(get(loader, LOADER_SCOPE, scratch));
            if linker.classes.target_release() >= 9 {
                code.push(W::End);
            }
            code.push(W::End);
        }
    }
    let source = matches!(choice, LoaderChoice::Context | LoaderChoice::Explicit).then_some(scratch);
    finish_loader(service, class, source, linker, code);
    if source.is_some() && linker.classes.target_release() >= 9 {
        Ok(vec![PAYLOAD; 2])
    } else if caller.is_some() || source.is_some() {
        Ok(vec![PAYLOAD])
    } else {
        Ok(vec![])
    }
}

// A custom loader obtains classpath resources through getResources, including
// parent resources. Only prepend providers declared in visible named modules.
fn module_scope(loader: u32, source: u32, parent: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(source),
        W::LocalSet(parent),
        W::Block(BlockType::Result(ValType::I32)),
        W::Loop(BlockType::Empty),
    ]);
    code.extend(get(loader, super::resource::LOADER_PARENT, parent));
    code.extend([
        W::LocalSet(parent),
        W::I32Const(i32::from(BOOTSTRAP_MODULES)),
        W::LocalGet(parent),
        W::RefIsNull,
        W::BrIf(1),
        W::Drop,
    ]);
    code.extend(get(loader, LOADER_SCOPE, parent));
    code.extend([
        W::I32Eqz,
        W::BrIf(0),
        W::I32Const(i32::from(PLATFORM_MODULES)),
        W::I32Const(i32::from(BOOT_LAYER)),
    ]);
    code.extend(get(loader, LOADER_SCOPE, parent));
    code.extend([
        W::I32Const(i32::from(PLATFORM)),
        W::I32Eq,
        W::Select,
        W::Br(1),
        W::End,
        W::Unreachable,
        W::End,
    ]);
}

/// JavacFileManager adds a uses edge dynamically, but ServiceLoader still
/// checks the caller's access to the service type after module resolution.
pub(super) fn check_compiler_access<R: Read + Seek>(
    service: u32,
    scratch: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if linker.classes.target_release() < 9 {
        return Ok(());
    }
    let mirror = linker.classes.load_builtin(Builtin::Class);
    let exported = invoke_virtual(
        Builtin::Language(language::Class::Module),
        "isExported",
        "(Ljava/lang/String;Ljava/lang/Module;)Z",
        linker,
    )?;
    code.extend(get(mirror, super::resource::class_type::MODIFIERS, service));
    code.extend([W::I32Const(i32::from(PUBLIC)), W::I32And]);
    code.extend(get(mirror, MODULE, service));
    code.extend(get(mirror, super::resource::lookup::PACKAGE_NAME, service));
    code.extend([
        W::Call(linker.boot_module("jdk.compiler")),
        W::Call(exported),
        W::I32And,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    code.extend(get(mirror, CLASS_NAME, service));
    code.extend([
        W::Call(concat::word(": service type not accessible to module jdk.compiler", linker)),
        W::Call(linker.concatenate_strings(2)),
        W::LocalSet(scratch),
    ]);
    throw_service_error(scratch, linker, code);
    code.push(W::End);
    Ok(())
}

fn throw_service_error<R: Read + Seek>(
    message: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend(exceptions::new_throwable(
        linker.exception(Builtin::ServiceConfigurationError),
        W::RefNull(NULL_REF),
        W::LocalGet(message),
        false,
    ));
    code.push(W::Throw(exceptions::TAG));
}

fn new_iterator<R: Read + Seek>(
    loader: u32,
    kind: Class,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let iterator = linker.builtin_instance(Builtin::Services(kind));
    code.extend([W::LocalGet(0), W::I32Const(0)]);
    code.extend(get(loader, GENERATION, 0));
    code.push(W::StructNew(iterator));
}

const ITERATOR_ENTRY: u32 = 4;

fn iterator<R: Read + Seek>(
    method: Method,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const LOADER: u32 = 1;
    const INDEX: u32 = 2;
    const RESULT: u32 = 3;
    const LINKED_COUNT: u32 = 5;

    let descriptors = linker.classes.builtin(class) == Some(Builtin::Services(ProviderIterator));
    let (cache, position) = if descriptors {
        (DESCRIPTORS, DESCRIPTOR_POSITION)
    } else {
        (CACHE, POSITION)
    };
    let loader = linker.classes.load_builtin(Builtin::Services(Loader));
    let array = linker.classes.load("[I")?;
    code.extend(get(class, OWNER, 0));
    code.push(W::LocalSet(LOADER));
    code.extend(get(loader, GENERATION, LOADER));
    code.extend(get(class, EXPECTED_GENERATION, 0));
    code.extend([W::I32Ne, W::If(BlockType::Empty)]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::ConcurrentModificationException),
    ));
    code.push(W::End);
    code.extend(get(class, CURSOR, 0));
    code.push(W::LocalTee(INDEX));
    code.extend(get(loader, cache, LOADER));
    code.push(W::Call(cache_method(linker, "size", "()I")?));
    code.push(W::I32LtU);

    if matches!(method, Method::HasNext) {
        code.extend([
            W::If(BlockType::Result(ValType::I32)),
            W::I32Const(1),
            W::Else,
        ]);
        pending(loader, position, array, LOADER, LINKED_COUNT, linker, code)?;
        code.push(W::End);
        return Ok(vec![PAYLOAD, ValType::I32, PAYLOAD, ValType::I32, ValType::I32]);
    }

    code.push(W::If(BlockType::Result(PAYLOAD)));
    code.extend(get(loader, cache, LOADER));
    code.extend([
        W::LocalGet(INDEX),
        W::Call(cache_method(linker, "get", "(I)Ljava/lang/Object;")?),
    ]);
    code.push(W::Else);
    pending(loader, position, array, LOADER, LINKED_COUNT, linker, code)?;
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::NoSuchElementException),
    ));
    code.extend([W::End, W::LocalGet(LOADER), cast(loader)]);
    code.extend(get(loader, position, LOADER));
    code.extend([W::I32Const(1), W::I32Add, set(loader, position)]);
    // Descriptor and instance iterators can be in different parts of the
    // sequence. Each uses its own position, independent of discovery state.
    code.extend(get(loader, position, LOADER));
    code.extend([W::LocalGet(LINKED_COUNT), W::I32LeU, W::If(BlockType::Result(PAYLOAD))]);
    code.extend(get(loader, PROVIDERS, LOADER));
    code.push(cast(array));
    code.extend(get(loader, position, LOADER));
    code.extend([W::I32Const(1), W::I32Sub, W::ArrayGet(array)]);
    if descriptors {
        let provider = linker.builtin_instance(Builtin::Services(Provider));
        code.push(W::LocalTee(ITERATOR_ENTRY));
        code.extend(get(loader, SERVICE, LOADER));
        code.extend([
            W::LocalGet(ITERATOR_ENTRY),
            W::Call(linker.service_helper(Helper::Describe)),
            W::RefNull(NULL_REF),
            W::StructNew(provider),
        ]);
    } else {
        code.push(W::Call(linker.service_helper(Helper::Instantiate)));
        if linker.classes.target_release() < 9 {
            // Leave the instance on the stack. Exceptions above do not
            // update the set, so a later file can retry this provider.
            let bits = linker.builtin_instance(SUCCESS_BITS);
            let ctor = MethodRef {
                class: SUCCESS_BITS.name().into(),
                name: "<init>".into(),
                descriptor: "()V".into(),
            };
            let new = linker.construct(loader, &ctor, bits, bits)?.expect("BitSet()");
            code.extend(get(loader, LEGACY_SUCCESSES, LOADER));
            code.extend([
                W::RefIsNull,
                W::If(BlockType::Empty),
                W::LocalGet(LOADER),
                cast(loader),
                W::StructNewDefault(bits),
                set(loader, LEGACY_SUCCESSES),
            ]);
            code.extend(get(loader, LEGACY_SUCCESSES, LOADER));
            code.extend([W::Call(new), W::End]);
            code.extend(get(loader, LEGACY_SUCCESSES, LOADER));
            code.extend([
                W::LocalGet(ITERATOR_ENTRY),
                W::Call(virtual_method(linker, SUCCESS_BITS, "set", "(I)V", false)?),
            ]);
        }
    }
    code.push(W::Else);
    if descriptors {
        code.push(W::I32Const(-1));
        code.extend(get(loader, SERVICE, LOADER));
    }
    code.push(W::LocalGet(LOADER));
    code.extend(get(loader, position, LOADER));
    code.extend([
        W::I32Const(1),
        W::I32Sub,
        W::LocalGet(LINKED_COUNT),
        W::I32Sub,
        W::Call(linker.service_helper(Helper::Resolve)),
        W::LocalTee(RESULT),
        W::RefTestNonNull(HeapType::Concrete(linker.exception(Builtin::ServiceConfigurationError))),
        W::If(BlockType::Empty),
        W::LocalGet(RESULT),
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(RESULT),
    ]);
    if descriptors {
        let method = linker.classes.load_builtin(Builtin::Method);
        code.extend([
            W::RefTestNonNull(HeapType::Concrete(method)),
            W::If(BlockType::Result(PAYLOAD)),
            W::LocalGet(RESULT),
            W::Call(invoke_virtual(Builtin::Method, "getReturnType", "()Ljava/lang/Class;", linker)?),
            W::Else,
            W::LocalGet(RESULT),
            W::End,
            W::LocalGet(RESULT),
            W::StructNew(linker.builtin_instance(Builtin::Services(Provider))),
        ]);
    } else {
        code.extend(get(loader, SERVICE, LOADER));
        code.push(W::Call(linker.service_helper(Helper::Construct)));
        if linker.classes.target_release() < 9 {
            // Keep the instance on the stack and remember its binary name
            // only after the constructor returned successfully.
            let mirror = linker.classes.load_builtin(Builtin::Class);
            code.extend(get(loader, SEEN, LOADER));
            code.extend(get(mirror, CLASS_NAME, RESULT));
            code.extend([
                W::Call(cache_method(linker, "add", "(Ljava/lang/Object;)Z")?),
                W::Drop,
            ]);
        }
    }
    code.push(W::End);
    code.push(W::LocalSet(RESULT));
    code.extend(get(loader, cache, LOADER));
    code.extend([
        W::LocalGet(RESULT),
        W::Call(cache_method(linker, "add", "(Ljava/lang/Object;)Z")?),
        W::Drop,
        W::LocalGet(RESULT),
        W::End,
        W::LocalGet(0),
        cast(class),
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        set(class, CURSOR),
    ]);
    Ok(vec![PAYLOAD, ValType::I32, PAYLOAD, ValType::I32, ValType::I32])
}

fn pending<R: Read + Seek>(
    loader: u32,
    position: u32,
    array: u32,
    local: u32,
    count: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let legacy = linker.classes.target_release() < 9;
    if legacy {
        code.push(W::Loop(BlockType::Result(ValType::I32)));
    }
    code.extend(get(loader, position, local));
    code.extend(get(loader, PROVIDERS, local));
    code.extend([
        cast(array),
        W::ArrayLen,
        W::LocalTee(count),
        W::I32LtU,
        W::If(BlockType::Result(ValType::I32)),
    ]);
    if legacy {
        // Consume a failed configuration once, even if hasNext() is called
        // repeatedly. Calling next() directly follows the same path.
        code.extend(get(loader, PROVIDERS, local));
        code.push(cast(array));
        code.extend(get(loader, position, local));
        code.extend([
            W::ArrayGet(array),
            W::LocalTee(ITERATOR_ENTRY),
            W::I32Const(0),
            W::I32LtS,
            W::If(BlockType::Empty),
            W::LocalGet(local),
            cast(loader),
        ]);
        code.extend(get(loader, position, local));
        code.extend([
            W::I32Const(1),
            W::I32Add,
            set(loader, position),
            W::LocalGet(ITERATOR_ENTRY),
            W::I32Const(-1),
            W::I32Xor,
            W::Call(linker.service_helper(Helper::Instantiate)),
            W::Unreachable,
            W::End,
        ]);
        code.extend(get(loader, LEGACY_SUCCESSES, local));
        code.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
        code.extend(get(loader, LEGACY_SUCCESSES, local));
        code.extend([
            W::LocalGet(ITERATOR_ENTRY),
            W::Call(virtual_method(linker, SUCCESS_BITS, "get", "(I)Z", false)?),
            W::If(BlockType::Empty),
            W::LocalGet(local),
            cast(loader),
        ]);
        code.extend(get(loader, position, local));
        code.extend([
            W::I32Const(1),
            W::I32Add,
            set(loader, position),
            W::Br(3),
            W::End,
            W::End,
        ]);
    }
    code.extend([
        W::I32Const(1),
        W::Else,
        W::LocalGet(local),
    ]);
    code.extend(get(loader, position, local));
    code.extend([
        W::LocalGet(count),
        W::I32Sub,
        W::Call(linker.service_helper(Helper::Discover)),
        W::End,
    ]);
    if legacy {
        code.push(W::End);
    }
    Ok(())
}

fn cache_method<R: Read + Seek>(
    linker: &mut Linker<R>,
    name: &str,
    descriptor: &str,
) -> Result<u32> {
    virtual_method(
        linker,
        Builtin::Collections(collections::Class::ArrayList),
        name,
        descriptor,
        false,
    )
}

fn virtual_method<R: Read + Seek>(
    linker: &mut Linker<R>,
    class: Builtin,
    name: &str,
    descriptor: &str,
    interface: bool,
) -> Result<u32> {
    let reference = MethodRef {
        class: class.name().into(),
        name: name.into(),
        descriptor: descriptor.into(),
    };
    Ok(linker.virtual_call(OBJECT, &reference, interface)?.0)
}

fn cast(class: u32) -> W<'static> {
    W::RefCastNonNull(HeapType::Concrete(class))
}

fn field(class: u32, field: u32) -> W<'static> {
    W::StructGet {
        struct_type_index: class,
        field_index: field,
    }
}

fn get(class: u32, field_index: u32, local: u32) -> [W<'static>; 3] {
    [W::LocalGet(local), cast(class), field(class, field_index)]
}

fn set(class: u32, field: u32) -> W<'static> {
    W::StructSet {
        struct_type_index: class,
        field_index: field,
    }
}

/// Iterate service providers visible to the system loader, independently of the thread context loader.
pub(super) fn system_providers<R: Read + Seek>(
    caller: u32,
    provider: Builtin,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let loader = Builtin::Services(Class::Loader);
    let service = linker.classes.load_builtin(provider);
    code.extend([
        W::Call(linker.class_mirror(service).1),
        W::Call(super::resource::system::getter(caller, linker)?),
        W::Call(super::instant::static_call(
            caller,
            loader,
            "load",
            "(Ljava/lang/Class;Ljava/lang/ClassLoader;)Ljava/util/ServiceLoader;",
            linker,
        )?),
        W::Call(invoke_virtual(loader, "iterator", "()Ljava/util/Iterator;", linker)?),
    ]);
    Ok(())
}
