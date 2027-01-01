use std::{
    collections::{BTreeMap, HashSet},
    io::{Read, Seek},
};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W};

use crate::java::{
    classfile::{ABSTRACT, INTERFACE, JakartaAliases, MethodRef, PUBLIC, STATIC},
    services::{CONFIGURATIONS, configuration_lines, provider_name_error},
};

use super::super::{
    Body, Signature, Value,
    classes::OBJECT,
    concat,
    exceptions::{self, Builtin, LinkageFailure, PAYLOAD, TAG},
    link::{CONSTRUCTOR, Linker, NULL_REF},
    platform,
    resource::{APPLICATION, PLATFORM, SYSTEM},
};
use super::{BOOT_LAYER, BOOTSTRAP_MODULES, PLATFORM_MODULES};
use crate::java::classfile::JakartaNamespace;

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(in crate::wasm::bytecode) enum Helper {
    Providers,
    Instantiate,
    Describe,
    Discover,
    Resolve,
    Construct,
}

pub(in crate::wasm::bytecode) struct Catalogue {
    array: u32,
    error: u32,
    routes: BTreeMap<u32, Route>,
    providers: Vec<Provider>,
}

#[derive(Default)]
struct Route {
    named: Vec<u32>,
    platform_modules: Vec<u32>,
    bootstrap_modules: Vec<u32>,
    installed: Vec<u32>,
    system: Vec<u32>,
    application: Option<Vec<u32>>,
}

#[derive(Clone, Copy)]
enum Location {
    ClassPath,
    ArchiveModule(usize),
    SystemModule,
}

struct Provider {
    message: u32,
    action: Action,
    declared_type: Option<u32>,
    mirror: Option<u32>,
}

enum Action {
    Construct {
        class: u32,
        initialize: u32,
        constructor: u32,
    },
    Factory {
        initialize: u32,
        method: u32,
        null_result: u32,
    },
    Fail(Option<Cause>),
}

struct Cause {
    class: u32,
    message: Option<u32>,
}

impl Catalogue {
    // Only a concrete first entry is proof of a provider. A descriptor by
    // itself may be empty, invisible, malformed or refer to a factory method.
    pub fn system_constructor(&self, service: u32) -> bool {
        self.routes
            .get(&service)
            .and_then(|route| route.system.first())
            .and_then(|&id| self.providers.get(id as usize))
            .is_some_and(|provider| matches!(provider.action, Action::Construct { .. }))
    }

    pub fn read<R: Read + Seek>(linker: &mut Linker<R>) -> Result<Self> {
        let mut catalogue = Self {
            array: linker.classes.load("[I")?,
            error: linker.exception(Builtin::ServiceConfigurationError),
            routes: BTreeMap::new(),
            providers: Vec::new(),
        };
        let separate_application = linker.classes.separate_application_loader();
        let modules = linker.classes.archive_modules().clone();
        for (unit, module) in modules {
            for (service_name, implementations) in module.provides {
                let Ok(service) = linker.classes.load(&service_name) else {
                    continue;
                };
                if !linker.classes.reads_type_module(unit, service) {
                    continue;
                }
                let service_name = service_name.replace('/', ".");
                for implementation in implementations {
                    let name = implementation.replace('/', ".");
                    if let Some(provider) = Provider::resolve(
                        service,
                        &service_name,
                        &name,
                        Location::ArchiveModule(unit),
                        linker,
                    ) {
                        catalogue.add_named(service, SYSTEM, provider);
                    }
                }
            }
        }
        catalogue.read_system_modules(linker);
        for route in catalogue.routes.values_mut() {
            route.system.extend_from_slice(&route.installed);
        }
        let prefix: Vec<_> = CONFIGURATIONS.encode_utf16().collect();
        let release = i32::from(linker.classes.target_release());
        let boot_classes = linker.classes.boot_classes_path().map(str::to_owned);
        let mut legacy_ids = BTreeMap::<u32, BTreeMap<String, u32>>::new();
        let mut seen_by_service = BTreeMap::<u32, HashSet<String>>::new();
        for (key, resources) in linker.classes.resource_names() {
            let Some(name) = key.strip_prefix(prefix.as_slice()) else {
                continue;
            };
            let Ok(name) = String::from_utf16(name) else {
                continue;
            };
            let remap = linker.classes.servlet_namespace_remapped();
            let name = service_name(&name, remap, linker.classes.jakarta_aliases.as_ref());
            let Ok(service) = linker.classes.load(&name.replace('.', "/")) else {
                continue;
            };
            let seen = seen_by_service.entry(service).or_default();
            let ids = legacy_ids.entry(service).or_default();
            let route = catalogue.routes.entry(service).or_default();
            let mut full = if separate_application {
                route
                    .application
                    .take()
                    .unwrap_or_else(|| route.system.clone())
            } else {
                std::mem::take(&mut route.system)
            };
            let mut system = Vec::new();
            let mut installed = Vec::new();
            for (index, entry) in resources.entries.into_iter().enumerate() {
                if linker.classes.resource_in_named_module(entry) {
                    continue;
                }
                let from_system = separate_application && index < resources.system_count;
                let extension = index < resources.extension_count;
                let (bytes, location) = match linker.classes.read_resource(entry) {
                    Ok((bytes, _, member, library)) => {
                        let child = boot_classes.as_deref().filter(|_| index >= resources.system_count);
                        let location = super::super::resource::classpath_address(
                            child, child.is_some(), library, &member,
                        )?;
                        (bytes, location)
                    }
                    Err(error) => {
                        let failure = Provider::failure(
                            &name,
                            format_args!("Error accessing configuration file"),
                            Some((Builtin::IOException, Some(error.to_string()))),
                            linker,
                        );
                        let id = catalogue.configuration_failure(failure, release);
                        full.push(id);
                        if extension {
                            installed.push(id);
                        }
                        if from_system {
                            system.push(id);
                        }
                        continue;
                    }
                };
                match parse_configuration(
                    &bytes,
                    seen,
                    release,
                    remap,
                    linker.classes.jakarta_aliases.as_ref(),
                ) {
                    Ok(names) => {
                        for provider_name in names {
                            // Java 8 may encounter the same name again after a
                            // failed construction. Reuse a single ID across files
                            // so each loader can track its own successful calls.
                            let id = if let Some(&id) = ids.get(&provider_name) {
                                id
                            } else {
                                let Some(provider) = Provider::resolve(
                                    service,
                                    &name,
                                    &provider_name,
                                    Location::ClassPath,
                                    linker,
                                ) else {
                                    continue;
                                };
                                let id = catalogue.push(provider);
                                if release < 9 {
                                    ids.insert(provider_name.clone(), id);
                                }
                                id
                            };
                            // A descriptor can be inherited even when its implementation
                            // is only visible to a child. Resolve each parent route using
                            // the provider's defining loader.
                            if extension || from_system {
                                let internal = provider_name.replace('.', "/");
                                let installed_class = linker.classes.extension_class(&internal)
                                    || linker.classes.runtime_class(&internal).is_some();
                                let system_class = installed_class
                                    || linker.classes.launcher_class(&internal);
                                let parent = if (extension && !installed_class)
                                    || (from_system && !system_class)
                                {
                                    catalogue.push(Provider::missing(
                                        &name,
                                        &provider_name,
                                        linker,
                                    ))
                                } else {
                                    id
                                };
                                if extension {
                                    installed.push(parent);
                                }
                                if from_system {
                                    system.push(if system_class { id } else { parent });
                                }
                            }
                            full.push(id);
                        }
                    }
                    Err(error) => {
                        let failure = Provider::failure(
                            &name,
                            format_args!("{location}:{}: {}", error.line, error.message),
                            None,
                            linker,
                        );
                        let id = catalogue.configuration_failure(failure, release);
                        full.push(id);
                        if extension {
                            installed.push(id);
                        }
                        if from_system {
                            system.push(id);
                        }
                    }
                }
            }
            let route = catalogue
                .routes
                .get_mut(&service)
                .expect("known service route");
            route.installed.extend(installed);
            if separate_application {
                route.system.extend(system);
                route.application = Some(full);
            } else {
                route.system = full;
            }
        }
        Ok(catalogue)
    }

    fn read_system_modules<R: Read + Seek>(&mut self, linker: &mut Linker<R>) {
        let release = linker.classes.target_release();
        let mut modules: Vec<_> = linker
            .classes
            .boot_module_names()
            .filter_map(|name| platform::module_named(release, name))
            .collect();
        // Class-loader lookup visits platform providers before bootstrap providers.
        modules.sort_by_key(|module| module.loader == 0);
        for module in modules {
            let declarations = linker
                .classes
                .module_descriptor(module.name)
                .expect("resolved system module")
                .provides
                .clone();
            for (service_name, implementations) in declarations {
                for implementation in implementations {
                    if linker.classes.runtime_class(&implementation).is_none() {
                        continue;
                    }
                    let Ok(service) = linker.classes.load(&service_name) else {
                        continue;
                    };
                    if let Some(provider) = Provider::resolve(
                        service,
                        &service_name.replace('/', "."),
                        &implementation.replace('/', "."),
                        Location::SystemModule,
                        linker,
                    ) {
                        self.add_named(service, module.loader, provider);
                    }
                }
            }
        }
    }

    fn add_named(&mut self, service: u32, scope: u8, provider: Provider) {
        let id = self.push(provider);
        let route = self.routes.entry(service).or_default();
        route.named.push(id);
        if scope == SYSTEM {
            route.system.push(id);
        } else {
            route.platform_modules.push(id);
            if scope == 0 {
                route.bootstrap_modules.push(id);
            }
            route.installed.push(id);
        }
    }

    // Java 8 reads configuration files in hasNext(). Mark just these errors
    // so that type resolution and constructor failures still wait for next().
    fn configuration_failure(&mut self, failure: Provider, release: i32) -> u32 {
        let id = self.push(failure);
        if release < 9 { !id } else { id }
    }

    fn push(&mut self, provider: Provider) -> u32 {
        let id = self.providers.len() as u32;
        self.providers.push(provider);
        id
    }

    pub fn emit(&self, helper: Helper) -> (Signature, Body) {
        match helper {
            Helper::Providers => self.providers(),
            Helper::Instantiate => self.instantiate(),
            Helper::Describe => self.describe(),
            // Images without runtime class definition only use the linked catalogue.
            Helper::Discover => (super::mounted::signature(helper), Body::new([], vec![W::I32Const(0), W::End])),
            Helper::Resolve | Helper::Construct => (super::mounted::signature(helper), Body::new([], vec![W::Unreachable, W::End])),
        }
    }

    pub fn register_types<R: Read + Seek>(&mut self, linker: &mut Linker<R>) {
        for provider in &mut self.providers {
            if provider.mirror.is_none()
                && let Some(class) = provider.declared_type
            {
                provider.mirror = Some(linker.class_mirror(class).1);
            }
        }
    }

    fn describe(&self) -> (Signature, Body) {
        let mut code = Vec::new();
        for (id, provider) in self.providers.iter().enumerate() {
            code.extend([
                W::LocalGet(0),
                W::I32Const(id as i32),
                W::I32Eq,
                W::If(BlockType::Empty),
            ]);
            if let Some(mirror) = provider.mirror {
                code.extend([W::Call(mirror), W::Return]);
            } else if let Action::Fail(cause) = &provider.action {
                let cause = emit_cause(cause.as_ref(), &mut code);
                provider.throw(self.error, cause, &mut code);
            } else {
                unreachable!("registered descriptor type");
            }
            code.push(W::End);
        }
        code.extend([W::Unreachable, W::End]);
        let signature = Signature {
            params: vec![Value::Int],
            result: Some(Value::Ref(OBJECT)),
        };
        (signature, Body::new([PAYLOAD], code))
    }

    fn providers(&self) -> (Signature, Body) {
        let mut code = Vec::new();
        for (&service, route) in &self.routes {
            for (scope, entries) in [
                (BOOT_LAYER, route.named.as_slice()),
                (PLATFORM_MODULES, route.platform_modules.as_slice()),
                (BOOTSTRAP_MODULES, route.bootstrap_modules.as_slice()),
                (PLATFORM, route.installed.as_slice()),
                (SYSTEM, route.system.as_slice()),
                (
                    APPLICATION,
                    route.application.as_deref().unwrap_or(&route.system),
                ),
            ] {
                if entries.is_empty() {
                    continue;
                }
                code.extend([
                    W::LocalGet(0),
                    W::I32Const(service as i32),
                    W::I32Eq,
                    W::LocalGet(1),
                    W::I32Const(i32::from(scope)),
                    W::I32Eq,
                    W::I32And,
                    W::If(BlockType::Empty),
                ]);
                code.extend(entries.iter().map(|&id| W::I32Const(id as i32)));
                code.extend([
                    W::ArrayNewFixed {
                        array_type_index: self.array,
                        array_size: entries.len() as u32,
                    },
                    W::Return,
                    W::End,
                ]);
            }
        }
        code.extend([W::I32Const(0), W::ArrayNewDefault(self.array), W::End]);
        let signature = Signature {
            params: vec![Value::Int, Value::Int],
            result: Some(Value::Ref(self.array)),
        };
        (signature, Body::new([], code))
    }

    fn instantiate(&self) -> (Signature, Body) {
        const PAYLOAD_LOCAL: u32 = 1;

        let mut code = Vec::new();
        for (id, provider) in self.providers.iter().enumerate() {
            code.extend([
                W::LocalGet(0),
                W::I32Const(id as i32),
                W::I32Eq,
                W::If(BlockType::Empty),
            ]);
            let cause = match provider.action {
                Action::Construct {
                    class,
                    initialize,
                    constructor,
                } => {
                    exceptions::open_catch(&mut code);
                    code.extend([
                        W::Call(initialize),
                        W::StructNewDefault(class),
                        W::LocalTee(PAYLOAD_LOCAL),
                        W::Call(constructor),
                        W::LocalGet(PAYLOAD_LOCAL),
                        W::Return,
                    ]);
                    exceptions::close_catch(&mut code);
                    code.push(W::LocalSet(PAYLOAD_LOCAL));
                    W::LocalGet(PAYLOAD_LOCAL)
                }
                Action::Factory {
                    initialize,
                    method,
                    null_result,
                } => {
                    code.push(W::Block(BlockType::Empty));
                    exceptions::open_catch(&mut code);
                    code.extend([
                        W::Call(initialize),
                        W::Call(method),
                        W::LocalTee(PAYLOAD_LOCAL),
                        W::RefIsNull,
                        W::BrIf(2),
                        W::LocalGet(PAYLOAD_LOCAL),
                        W::Return,
                    ]);
                    exceptions::close_catch(&mut code);
                    code.push(W::LocalSet(PAYLOAD_LOCAL));
                    provider.throw(self.error, W::LocalGet(PAYLOAD_LOCAL), &mut code);
                    code.push(W::End);
                    code.extend(exceptions::new_throwable(
                        self.error,
                        W::RefNull(NULL_REF),
                        W::Call(null_result),
                        false,
                    ));
                    code.extend([W::Throw(TAG), W::End]);
                    continue;
                }
                Action::Fail(ref cause) => emit_cause(cause.as_ref(), &mut code),
            };
            provider.throw(self.error, cause, &mut code);
            code.push(W::End);
        }
        code.extend([W::Unreachable, W::End]);
        let signature = Signature {
            params: vec![Value::Int],
            result: Some(Value::Ref(OBJECT)),
        };
        (signature, Body::new([PAYLOAD], code))
    }
}

fn emit_cause(cause: Option<&Cause>, code: &mut Vec<W<'static>>) -> W<'static> {
    if let Some(cause) = cause {
        code.extend(exceptions::new_throwable(
            cause.class,
            W::RefNull(NULL_REF),
            cause.message.map_or(W::RefNull(NULL_REF), W::Call),
            false,
        ));
        code.push(W::LocalSet(1));
        W::LocalGet(1)
    } else {
        W::RefNull(NULL_REF)
    }
}

impl Provider {
    fn throw(&self, error: u32, cause: W<'static>, code: &mut Vec<W<'static>>) {
        let locks_cause = !matches!(cause, W::RefNull(_));
        code.extend(exceptions::new_throwable(
            error,
            cause,
            W::Call(self.message),
            locks_cause,
        ));
        code.push(W::Throw(TAG));
    }

    fn resolve<R: Read + Seek>(
        service: u32,
        service_name: &str,
        name: &str,
        location: Location,
        linker: &mut Linker<R>,
    ) -> Option<Self> {
        let internal = name.replace('.', "/");
        let class = match linker.classes.load(&internal) {
            Ok(class) => class,
            Err(error) => {
                let cause = error.downcast_ref::<LinkageFailure>();
                if cause.is_some_and(|cause| cause.message.as_deref() == Some(internal.as_str())) {
                    return Some(Self::missing(service_name, name, linker));
                }
                return Some(Self::failure(
                    service_name,
                    format_args!("Unable to load {name}"),
                    Some((
                        Builtin::NoClassDefFoundError,
                        cause.and_then(|cause| cause.message.clone()),
                    )),
                    linker,
                ));
            }
        };
        if let Location::ArchiveModule(module) = location {
            if linker.classes.archive_module(class) != Some(module) {
                return Some(Self::missing(service_name, name, linker));
            }
            if linker.classes.access(class) & PUBLIC == 0 {
                return Some(Self::failure(
                    service_name,
                    format_args!("class {name} is not public"),
                    None,
                    linker,
                ));
            }
            if !linker.classes.archive_modules()[&module].automatic
                && let Some(factory) = Self::factory(class, service, service_name, name, linker)
            {
                return Some(factory);
            }
        } else if matches!(location, Location::ClassPath)
            && linker.classes.target_release() >= 9
            && (linker.classes.builtin(class).is_some()
                || linker.classes.archive_module(class).is_some())
        {
            return None;
        }
        if !linker.classes.is_assignable(class, service) {
            let prefix = if linker.classes.target_release() < 9 { "Provider " } else { "" };
            return Some(Self::failure(
                service_name,
                format_args!("{prefix}{name} not a subtype"),
                None,
                linker,
            ));
        }
        let public_no_args = if matches!(location, Location::SystemModule) {
            linker
                .classes
                .builtin_method(class, CONSTRUCTOR, "()V")
                .is_some_and(|method| {
                    method.access(linker.classes.target_release()) & (PUBLIC | STATIC) == PUBLIC
                })
        } else {
            linker.classes.file(class).is_some_and(|file| {
                file.methods.iter().any(|method| {
                    method.name == CONSTRUCTOR
                        && method.descriptor == "()V"
                        && method.access & (PUBLIC | STATIC) == PUBLIC
                })
            })
        };
        if !public_no_args {
            if linker.classes.target_release() < 9 {
                let declared = linker.classes.file(class).is_some_and(|file| {
                    file.methods.iter().any(|method| method.name == CONSTRUCTOR && method.descriptor == "()V")
                });
                let cause = if declared {
                    Builtin::IllegalAccessException
                } else {
                    Builtin::InstantiationException
                };
                return Some(Self::failure(
                    service_name,
                    format_args!("Provider {name} could not be instantiated"),
                    Some((cause, None)),
                    linker,
                ));
            }
            return Some(Self::failure(
                service_name,
                format_args!("{name} Unable to get public no-arg constructor"),
                Some((
                    Builtin::NoSuchMethodException,
                    Some(format!("{name}.<init>()")),
                )),
                linker,
            ));
        }
        let unsupported_constructor = |builtin, linker: &mut Linker<R>| {
            let mut provider = Self::failure(
                service_name,
                format_args!("Provider {name} could not be instantiated"),
                Some((builtin, None)),
                linker,
            );
            provider.declared_type = Some(class);
            provider
        };
        let access = linker.classes.access(class);
        if access & (ABSTRACT | INTERFACE) != 0 {
            return Some(unsupported_constructor(
                Builtin::InstantiationException,
                linker,
            ));
        }
        if access & PUBLIC == 0 {
            return Some(unsupported_constructor(
                Builtin::IllegalAccessException,
                linker,
            ));
        }
        let method = MethodRef {
            class: internal,
            name: CONSTRUCTOR.into(),
            descriptor: "()V".into(),
        };
        let Ok(Some(constructor)) = linker.construct(
            if matches!(location, Location::ClassPath) {
                OBJECT
            } else {
                class
            },
            &method,
            class,
            class,
        ) else {
            return Some(unsupported_constructor(
                Builtin::IllegalAccessException,
                linker,
            ));
        };
        if linker.reflect_allocate(class).is_err() {
            return Some(unsupported_constructor(
                Builtin::InstantiationException,
                linker,
            ));
        }
        let initialize = linker.initialize(class);
        Some(Self {
            message: concat::word(
                &format!("{service_name}: Provider {name} could not be instantiated"),
                linker,
            ),
            action: Action::Construct {
                class,
                initialize,
                constructor,
            },
            declared_type: Some(class),
            mirror: None,
        })
    }

    fn factory<R: Read + Seek>(
        class: u32,
        service: u32,
        service_name: &str,
        name: &str,
        linker: &mut Linker<R>,
    ) -> Option<Self> {
        let file = linker.classes.file(class)?;
        let mut methods = file.methods.iter().filter(|method| {
            method.name == "provider"
                && method.descriptor.starts_with("()")
                && method.access & (PUBLIC | STATIC) == PUBLIC | STATIC
        });
        let method = methods.next()?;
        if methods.next().is_some() {
            return Some(Self::failure(
                service_name,
                format_args!("class {name} declares more than one public static provider() method"),
                None,
                linker,
            ));
        }
        let target = MethodRef {
            class: file.name.clone(),
            name: method.name.clone(),
            descriptor: method.descriptor.clone(),
        };
        let result = &target.descriptor[2..];
        let result_class = result
            .strip_prefix('L')
            .and_then(|name| name.strip_suffix(';'))
            .or_else(|| result.starts_with('[').then_some(result));
        let Some(provided) = result_class
            .and_then(|name| linker.classes.load(name).ok())
            .filter(|&provided| linker.classes.is_assignable(provided, service))
        else {
            return Some(Self::failure(
                service_name,
                format_args!("{name}.provider() return type not a subtype"),
                None,
                linker,
            ));
        };
        let result_name = linker.classes.name(provided).replace('/', ".");
        let declaration = format!("public static {result_name} {name}.provider()");
        let Ok(method) = linker.call(
            class,
            &target,
            linker.classes.access(class) & INTERFACE != 0,
        ) else {
            return Some(Self::failure(
                service_name,
                format_args!("Unable to get public provider() method"),
                None,
                linker,
            ));
        };
        Some(Self {
            message: concat::word(&format!("{service_name}: {declaration} failed"), linker),
            action: Action::Factory {
                initialize: linker.initialize(class),
                method,
                null_result: concat::word(
                    &format!("{service_name}: {declaration} returned null"),
                    linker,
                ),
            },
            declared_type: Some(provided),
            mirror: None,
        })
    }

    fn missing<R: Read + Seek>(service: &str, name: &str, linker: &mut Linker<R>) -> Self {
        Self::failure(
            service,
            format_args!("Provider {name} not found"),
            None,
            linker,
        )
    }

    fn failure<R: Read + Seek>(
        service: &str,
        message: std::fmt::Arguments<'_>,
        cause: Option<(Builtin, Option<String>)>,
        linker: &mut Linker<R>,
    ) -> Self {
        Self {
            message: concat::word(&format!("{service}: {message}"), linker),
            action: Action::Fail(cause.map(|(class, message)| Cause {
                class: linker.exception(class),
                message: message.map(|text| concat::word(&text, linker)),
            })),
            declared_type: None,
            mirror: None,
        }
    }
}

struct SyntaxError {
    line: usize,
    message: String,
}

fn service_name(name: &str, remap: bool, aliases: Option<&JakartaAliases>) -> String {
    JakartaNamespace {
        enabled: remap,
        aliases,
    }
    .binary_name(name)
}

fn parse_configuration(
    bytes: &[u8],
    seen: &mut HashSet<String>,
    release: i32,
    remap: bool,
    aliases: Option<&JakartaAliases>,
) -> std::result::Result<Vec<String>, SyntaxError> {
    // Java 8 removes duplicates within each configuration here and across
    // configurations only after successful instantiation. Later releases
    // remember names even when a subsequent line invalidates the file.
    if release < 9 {
        seen.clear();
    }
    let text = String::from_utf8_lossy(bytes);
    let mut names = Vec::new();
    for (line, name) in configuration_lines(&text).enumerate() {
        if name.is_empty() {
            continue;
        }
        if let Some(message) = provider_name_error(name, release) {
            return Err(SyntaxError {
                line: line + 1,
                message,
            });
        }
        // A provider listed under both namespaces must be instantiated only once.
        let name = service_name(name, remap, aliases);
        if seen.insert(name.clone()) {
            names.push(name);
        }
    }
    Ok(names)
}
