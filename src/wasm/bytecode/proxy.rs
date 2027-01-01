//! Linked Java dynamic proxies and InvocationHandler calls.

mod declarations;
pub(super) use declarations::Declarations;
pub(super) mod defaults;
mod metadata;
mod rejection;
pub(super) use rejection::invalid;
mod type_resolution;

use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    io::{Read, Seek},
};

use anyhow::{Context, Result};
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::{
    java::classfile::{FINAL, MethodRef, PRIVATE, PROTECTED, PUBLIC, STATIC, VARARGS},
    wasm::dynamic_class::{LambdaShape, PROXY_CLASS_KIND, PROXY_ORIGIN},
};

pub(super) use self::type_resolution::MissingType;

use super::{
    Body, Signature, Value,
    boxing::Primitive,
    classes::OBJECT,
    concat,
    documents::{cast, field, nonnull, virtual_call},
    exceptions::{self, Builtin, PAYLOAD, TAG},
    link::{Linker, NULL_REF},
    reflection::{CLASS_ID, Type},
    resource::class_type::CLASS_KIND,
};

pub(super) const FIELDS: &[ValType] = &[PAYLOAD];
pub(super) const HANDLER: Builtin = Builtin::Sam(super::sam::INVOCATION_HANDLER);
pub(super) const INVOKE: &str =
    "(Ljava/lang/Object;Ljava/lang/reflect/Method;[Ljava/lang/Object;)Ljava/lang/Object;";
const OBJECT_METHODS: &[(&str, &str)] = &[
    ("hashCode", "()I"),
    ("equals", "(Ljava/lang/Object;)Z"),
    ("toString", "()Ljava/lang/String;"),
];

// Consume a built-in handler reference and register its invoke entry in
// the weak identity table. A proxy may be compiled in a different image.
pub(super) fn register_handler_origin<R: Read + Seek>(
    handler: Builtin,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let class = linker.classes.load_builtin(handler);
    code.extend([
        cast(class),
        W::Call(linker.class_mirror(class).1),
        cast(linker.classes.load_builtin(Builtin::Class)),
        W::RefFunc(linker.handle_proxy_entry(handler, INVOKE)),
        W::RefFunc(linker.object_class_function()),
        W::Call(linker.import(crate::wasm::archive_runtime::Import::RegisterHandleProxy)),
    ]);
}

// Emit only on the runtime factory path. Registering a local handler as
// transferred can send its getTarget() through a different image, which
// loses the application methods used to resolve nested property names.
pub(super) fn event_handler_registration<R: Read + Seek>(
    linker: &mut Linker<R>,
) -> Vec<W<'static>> {
    let handler = Builtin::Beans(super::beans::Class::EventHandler);
    let class = linker.classes.load_builtin(handler);
    // Both proxy creation methods take the handler as their third argument.
    let mut code = vec![
        W::LocalGet(2),
        W::RefTestNonNull(HeapType::Concrete(class)),
        W::If(BlockType::Empty),
        W::LocalGet(2),
        W::Call(linker.object_class_function()),
        W::Call(linker.class_mirror(class).1),
        W::RefEq,
        W::If(BlockType::Empty),
        W::LocalGet(2),
    ];
    register_handler_origin(handler, linker, &mut code);
    code.extend([W::End, W::End]);
    code
}

pub(super) fn is_object_method(method: &MethodRef) -> bool {
    OBJECT_METHODS.contains(&(method.name.as_str(), method.descriptor.as_str()))
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Method {
    Constructor,
    // Only used by ObjectInputStream before it restores the handler field.
    Allocate,
    New,
    Class,
    IsClass,
    GetHandler,
}

impl Method {
    const METHODS: &[(&str, &str, Self)] = &[
        (
            "<init>",
            "(Ljava/lang/reflect/InvocationHandler;)V",
            Self::Constructor,
        ),
        (
            "newProxyInstance",
            "(Ljava/lang/ClassLoader;[Ljava/lang/Class;Ljava/lang/reflect/InvocationHandler;)Ljava/lang/Object;",
            Self::New,
        ),
        (
            "getProxyClass",
            "(Ljava/lang/ClassLoader;[Ljava/lang/Class;)Ljava/lang/Class;",
            Self::Class,
        ),
        ("isProxyClass", "(Ljava/lang/Class;)Z", Self::IsClass),
        (
            "getInvocationHandler",
            "(Ljava/lang/Object;)Ljava/lang/reflect/InvocationHandler;",
            Self::GetHandler,
        ),
    ];

    pub fn find(name: &str, descriptor: &str) -> Option<Self> {
        Self::METHODS
            .iter()
            .find_map(|&(n, d, method)| ((name, descriptor) == (n, d)).then_some(method))
    }

    pub fn signatures() -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::METHODS
            .iter()
            .map(|&(name, descriptor, _)| (name, descriptor))
    }

    pub fn access(self) -> u16 {
        match self {
            Self::Constructor => PROTECTED,
            Self::Class => PUBLIC | STATIC | VARARGS,
            _ => PUBLIC | STATIC,
        }
    }
}

#[derive(Default)]
pub(super) struct Plan {
    pub needed: bool,
    pub dynamic_interfaces: bool,
    pub event_handler_registration: Vec<W<'static>>,
    pub application_handlers: BTreeSet<u32>,
    pub application_registration: Vec<W<'static>>,
    lists: BTreeSet<Vec<u32>>,
    read_metadata: bool,
    shapes: BTreeMap<(Vec<u32>, u8), Shape>,
    classes: BTreeMap<u32, Definition>,
    interface_failures: BTreeMap<u32, Option<MissingType>>,
}

struct Shape {
    loader: Option<u32>,
    interface_mirrors: Vec<u32>,
    definition: Result<ProxyClass, MissingType>,
}

struct ProxyClass {
    class: u32,
    mirror: u32,
    origin: Option<u32>,
    initialize: Option<u32>,
    private_interface: Option<(u32, u32)>,
}

pub(super) enum RuntimeDefinition {
    Class(u32),
    Missing(MissingType),
    Incompatible(String),
}

struct Definition {
    lambda: Option<LambdaShape>,
    cache: std::cell::OnceCell<Vec<MethodRef>>,
    interfaces: Vec<u32>,
    scope: u8,
}

impl Plan {
    pub fn register(&mut self, interfaces: Vec<u32>) {
        if interfaces.len() <= u16::MAX as usize {
            self.lists.insert(interfaces);
        }
    }

    pub(super) fn define_runtime<R: Read + Seek>(
        &mut self,
        interfaces: Vec<u32>,
        ordinal: usize,
        lambda: Option<&LambdaShape>,
        linker: &mut Linker<R>,
    ) -> Result<RuntimeDefinition> {
        let base = linker.classes.load_builtin(Builtin::Proxy);
        for &interface in &interfaces {
            linker
                .classes
                .set_linkage_requester(Some(linker.classes.name(interface).into()));
            if let Some(failure) = self.interface_failure(interface, linker)? {
                return Ok(RuntimeDefinition::Missing(failure));
            }
        }
        linker.classes.set_linkage_requester(None);
        if let Some(message) = return_conflict(&interfaces, linker) {
            return Ok(RuntimeDefinition::Incompatible(message));
        }
        let package_owner = interfaces
            .iter()
            .copied()
            .find(|&interface| linker.classes.reflected_modifiers(interface) & PUBLIC == 0)
            .unwrap_or(base);
        let class = linker.classes.define_proxy(
            package_owner,
            base,
            &interfaces,
            ordinal,
            lambda.map(|shape| shape.owner.as_str()),
        );
        linker.reflect_allocate(class)?;
        self.classes.insert(
            class,
            Definition {
                lambda: lambda.cloned(),
                cache: Default::default(),
                interfaces,
                scope: 0,
            },
        );
        Ok(RuntimeDefinition::Class(class))
    }

    pub fn expand<R: Read + Seek>(
        &mut self,
        interfaces: &[u32],
        linker: &mut Linker<R>,
    ) -> Result<()> {
        if !self.needed {
            return Ok(());
        }
        if !self.read_metadata {
            for interfaces in metadata::interfaces(linker)? {
                self.register(interfaces);
            }
            self.read_metadata = true;
        }
        let base = linker.classes.load_builtin(Builtin::Proxy);
        // Empty lists seen in the archive are registered like any other
        // literal. Only standalone images need an unconditional fallback.
        if !linker.classes.shared_builtin_state() {
            self.lists.insert(Vec::new());
        }
        self.lists
            .extend(interfaces.iter().map(|&interface| vec![interface]));
        for interfaces in self.lists.clone() {
            let mut distinct = HashSet::new();
            if interfaces.iter().any(|&interface| {
                !distinct.insert(interface)
                    || !linker.classes.is_interface(interface)
                    || linker
                        .classes
                        .builtin(interface)
                        .is_some_and(|builtin| !builtin.available(linker.classes.target_release()))
                    || linker.classes.is_sealed(interface)
            }) {
                continue;
            }
            let loaders: Vec<_> = linker
                .proxy_loaders(&interfaces, base)
                .into_iter()
                .filter(|(scope, _)| !self.shapes.contains_key(&(interfaces.clone(), *scope)))
                .collect();
            if loaders.is_empty() {
                continue;
            }
            let mut failure = None;
            for &interface in &interfaces {
                failure = self.interface_failure(interface, linker)?;
                if failure.is_some() {
                    break;
                }
            }
            if failure.is_none()
                && interfaces.len() > 1
                && return_conflict(&interfaces, linker).is_some()
            {
                continue;
            }
            let interface_mirrors = if linker.classes.shared_builtin_state() {
                interfaces
                    .iter()
                    .map(|&interface| linker.class_mirror(interface).1)
                    .collect::<Vec<_>>()
            } else {
                Vec::new()
            };
            for (scope, owner) in loaders {
                let key = (interfaces.clone(), scope);
                let loader = (scope != 0).then(|| linker.loader(scope));
                let definition = if let Some(failure) = failure {
                    Err(failure)
                } else {
                    let class = linker.classes.define_proxy(
                        owner,
                        base,
                        &interfaces,
                        self.classes.len(),
                        None,
                    );
                    linker.reflect_allocate(class)?;
                    self.classes.insert(
                        class,
                        Definition {
                            lambda: None,
                            cache: Default::default(),
                            interfaces: interfaces.clone(),
                            scope,
                        },
                    );
                    Ok(ProxyClass {
                        class,
                        mirror: linker.class_mirror(class).1,
                        origin: linker.proxy_origin_mirror(class),
                        initialize: linker.proxy_initializer(class),
                        private_interface: (linker.classes.target_release() >= 9
                            && linker.classes.shared_builtin_state()
                            && linker.classes.reflected_modifiers(owner) & PUBLIC == 0)
                            .then(|| (linker.class_mirror(owner).1, linker.global(Value::Int))),
                    })
                };
                self.shapes.insert(
                    key,
                    Shape {
                        loader,
                        interface_mirrors: interface_mirrors.clone(),
                        definition,
                    },
                );
            }
        }
        Ok(())
    }

    fn interface_failure<R: Read + Seek>(
        &mut self,
        interface: u32,
        linker: &mut Linker<R>,
    ) -> Result<Option<MissingType>> {
        if let Some(&failure) = self.interface_failures.get(&interface) {
            return Ok(failure);
        }
        let mut failure = type_resolution::public_methods(interface, linker)?;
        if failure.is_none() {
            for parent in linker.classes.interfaces(interface).to_vec() {
                failure = self.interface_failure(parent, linker)?;
                if failure.is_some() {
                    break;
                }
            }
        }
        self.interface_failures.insert(interface, failure);
        Ok(failure)
    }

    pub fn contains(&self, class: u32) -> bool {
        self.classes.contains_key(&class)
    }

    pub fn lambda(&self, class: u32) -> Option<&LambdaShape> {
        self.classes.get(&class)?.lambda.as_ref()
    }

    pub fn interfaces(&self, class: u32) -> &[u32] {
        self.classes
            .get(&class)
            .map_or(&[], |definition| &definition.interfaces)
    }

    pub fn loader_scope(&self, class: u32) -> Option<u8> {
        self.classes.get(&class).map(|definition| definition.scope)
    }

    pub fn method<R: Read + Seek>(
        &self,
        class: u32,
        name: &str,
        descriptor: &str,
        linker: &Linker<R>,
    ) -> Option<(u32, MethodRef)> {
        let definition = self.classes.get(&class)?;
        let interfaces = &definition.interfaces;
        if OBJECT_METHODS.contains(&(name, descriptor)) {
            return Some((
                OBJECT,
                MethodRef {
                    class: Builtin::Object.name().into(),
                    name: name.into(),
                    descriptor: descriptor.into(),
                },
            ));
        }
        interfaces
            .iter()
            .find_map(|&interface| {
                let mut selected = None;
                for (owner, method) in matching_methods(interface, linker, Some((name, descriptor)))
                {
                    if selected
                        .as_ref()
                        .is_none_or(|(previous, _)| linker.classes.is_assignable(owner, *previous))
                    {
                        selected = Some((owner, method));
                    }
                }
                selected
            })
            .or_else(|| {
                definition
                    .lambda
                    .as_ref()?
                    .bridges
                    .iter()
                    .find_map(|(n, d)| {
                        (n == name && d == descriptor).then(|| {
                            (
                                class,
                                MethodRef {
                                    class: linker.classes.name(class).into(),
                                    name: n.clone(),
                                    descriptor: d.clone(),
                                },
                            )
                        })
                    })
            })
    }

    // ProxyGenerator assigns the field number when it first encounters a
    // signature, before grouping covariant methods for bytecode emission.
    pub fn cached_methods<R: Read + Seek>(&self, class: u32, linker: &Linker<R>) -> &[MethodRef] {
        self.classes[&class].cache.get_or_init(|| {
            self.declarations(class, linker)
                .into_iter()
                .filter(|(flags, _)| flags & (STATIC | PRIVATE) == 0)
                .map(|(_, method)| method)
                .collect()
        })
    }

    pub fn fields<R: Read + Seek>(&self, class: u32, linker: &Linker<R>) -> Vec<(u16, MethodRef)> {
        let flags = PRIVATE
            | STATIC
            | if linker.classes.target_release() >= 16 {
                FINAL
            } else {
                0
            };
        (0..self.cached_methods(class, linker).len())
            .map(|index| {
                (
                    flags,
                    MethodRef {
                        class: linker.classes.name(class).into(),
                        name: format!("m{index}"),
                        descriptor: "Ljava/lang/reflect/Method;".into(),
                    },
                )
            })
            .collect()
    }

    pub fn declarations<R: Read + Seek>(
        &self,
        class: u32,
        linker: &Linker<R>,
    ) -> Vec<(u16, MethodRef)> {
        let Some(definition) = self.classes.get(&class) else {
            return Vec::new();
        };
        let mut signatures: Vec<_> = OBJECT_METHODS
            .iter()
            .map(|&(name, descriptor)| (name.to_owned(), descriptor.to_owned()))
            .collect();
        for &interface in &definition.interfaces {
            signatures.extend(
                interface_methods(interface, linker)
                    .map(|(_, method)| (method.name, method.descriptor)),
            );
        }
        let bridge_flags = PUBLIC | super::lambda::bridge_flag(linker.classes.target_release());
        let lambda = definition.lambda.as_ref();
        let extra = lambda.map_or(&[][..], |shape| shape.bridges.as_slice());
        let bridges: HashSet<_> = extra.iter().collect();
        signatures.extend(extra.iter().cloned());
        let mut unique = HashSet::new();
        let mut methods: Vec<_> = signatures
            .into_iter()
            .filter(|signature| unique.insert(signature.clone()))
            .map(|signature| {
                let flags = if bridges.contains(&signature) {
                    bridge_flags
                } else {
                    PUBLIC | FINAL
                };
                let (name, descriptor) = signature;
                (
                    flags,
                    MethodRef {
                        class: linker.classes.name(class).into(),
                        name,
                        descriptor,
                    },
                )
            })
            .collect();
        if lambda.is_some_and(|shape| shape.serializable) {
            methods.push((
                PRIVATE | FINAL,
                MethodRef {
                    class: linker.classes.name(class).into(),
                    name: "writeReplace".into(),
                    descriptor: "()Ljava/lang/Object;".into(),
                },
            ));
        }
        if linker.classes.target_release() >= 16 {
            methods.push((
                PRIVATE | STATIC,
                MethodRef {
                    class: linker.classes.name(class).into(),
                    name: "proxyClassLookup".into(),
                    descriptor: LOOKUP_DESCRIPTOR.into(),
                },
            ));
        }
        methods
    }
}

pub(super) const LOOKUP_DESCRIPTOR: &str =
    "(Ljava/lang/invoke/MethodHandles$Lookup;)Ljava/lang/invoke/MethodHandles$Lookup;";

pub(super) fn is_lookup(method: &MethodRef) -> bool {
    method.name == "proxyClassLookup" && method.descriptor == LOOKUP_DESCRIPTOR
}

// The generated helper is never dispatched to the application's handler.
// Reflective access to the method alone must not confer proxy privileges.
pub(super) fn class_lookup<R: Read + Seek>(class: u32, linker: &mut Linker<R>) -> Result<Body> {
    use super::language::lookup;
    let mut code = Vec::new();
    // The generated proxy method carries no parameter debug names.
    code.extend([W::LocalGet(0), W::RefIsNull, W::If(BlockType::Empty)]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::NullPointerException),
        W::Call(concat::word(
            r#"Cannot invoke "java.lang.invoke.MethodHandles$Lookup.lookupClass()" because "<parameter1>" is null"#,
            linker,
        )),
        &mut code,
    );
    code.push(W::End);
    let base = linker.classes.load_builtin(Builtin::Proxy);
    code.extend([
        W::LocalGet(0),
        W::Call(virtual_call(
            lookup::BUILTIN,
            "lookupClass",
            "()Ljava/lang/Class;",
            linker,
        )?),
        W::Call(linker.class_mirror(base).1),
        W::RefEq,
        W::LocalGet(0),
        W::Call(virtual_call(
            lookup::BUILTIN,
            "hasFullPrivilegeAccess",
            "()Z",
            linker,
        )?),
        W::I32And,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    exceptions::throw_new_with_detail(
        linker.exception(Builtin::IllegalAccessException),
        [
            W::LocalGet(0),
            W::Call(virtual_call(
                lookup::BUILTIN,
                "toString",
                "()Ljava/lang/String;",
                linker,
            )?),
        ],
        &mut code,
    );
    code.push(W::End);
    lookup::original(class, linker, &mut code);
    code.push(W::End);
    Ok(Body::new([], code))
}

fn interface_methods<'a, R: Read + Seek>(
    interface: u32,
    linker: &'a Linker<R>,
) -> impl Iterator<Item = (u32, MethodRef)> + 'a {
    matching_methods(interface, linker, None)
}

fn matching_methods<'a, R: Read + Seek>(
    interface: u32,
    linker: &'a Linker<R>,
    signature: Option<(&'a str, &'a str)>,
) -> impl Iterator<Item = (u32, MethodRef)> + 'a {
    // Preserve Class.getMethods order and clone only matching declarations.
    let legacy = linker.classes.target_release() == 8;
    std::iter::once(interface)
        .chain(
            linker
                .classes
                .superinterfaces(interface)
                .iter()
                .rev()
                .copied(),
        )
        .flat_map(move |owner| {
            let declarations = linker.proxy_declarations(owner);
            declarations.positions(signature).filter_map(move |index| {
                let (flags, method) = &declarations.methods[index];
                // Java 8 caches public static methods of the direct interface.
                if flags & (PUBLIC | PRIVATE) != PUBLIC
                    || (flags & STATIC != 0 && !(legacy && owner == interface))
                {
                    return None;
                }
                Some((owner, method.clone()))
            })
        })
}

// Proxies visit one group per name and parameter descriptor. The same
// order determines class initialization and which conflicting method is
// reported first. Values store the direct interface, owner and return type.
type MethodGroups = indexmap::IndexMap<String, Vec<(u32, u32, String)>>;

fn method_groups<R: Read + Seek>(interfaces: &[u32], linker: &Linker<R>) -> MethodGroups {
    let mut groups = MethodGroups::new();
    for &(name, descriptor) in OBJECT_METHODS {
        let (params, result) = descriptor
            .split_once(')')
            .expect("Object method descriptor");
        groups.insert(
            format!("{name}{params})"),
            vec![(OBJECT, OBJECT, result.into())],
        );
    }
    for &interface in interfaces {
        for (owner, method) in interface_methods(interface, linker) {
            let (params, result) = method
                .descriptor
                .split_once(')')
                .expect("proxy method descriptor");
            let implementations = groups
                .entry(format!("{}{params})", method.name))
                .or_default();
            if implementations.iter().all(|(_, _, known)| known != result) {
                implementations.push((interface, owner, result.into()));
            }
        }
    }
    if linker.classes.target_release() <= 11 {
        // The older generators iterate a default Java HashMap of method signatures.
        let capacity = 16.max(
            groups
                .len()
                .saturating_mul(4)
                .div_ceil(3)
                .next_power_of_two(),
        );
        groups.sort_by_cached_key(|signature, _| {
            let hash = signature.encode_utf16().fold(0_u32, |hash, unit| {
                hash.wrapping_mul(31).wrapping_add(u32::from(unit))
            });
            (hash ^ (hash >> 16)) as usize & (capacity - 1)
        });
    }
    groups
}

// Java 8 through 17 initialize classes while caching the proxy Method objects.
pub(super) fn legacy_initializer_types<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
) -> Result<Vec<u32>> {
    let groups = method_groups(linker.proxy_interfaces(class), linker);
    let mut types = Vec::new();
    let mut seen = HashSet::from([OBJECT]);
    for (signature, implementations) in groups {
        let parameters = &signature[signature.find('(').expect("proxy method parameters")..];
        let descriptor = format!("{parameters}V");
        for (interface, owner, _) in implementations {
            if interface == OBJECT {
                continue;
            }
            if seen.insert(interface) {
                types.push(interface);
            }
            linker
                .classes
                .set_linkage_requester(Some(linker.classes.name(owner).into()));
            Signature::parse(&descriptor, |name| {
                if !name.starts_with('[')
                    && !Builtin::by_name(name)
                        .is_some_and(|builtin| !builtin.available(linker.classes.target_release()))
                {
                    match linker.classes.load(name) {
                        Ok(class) if seen.insert(class) => types.push(class),
                        Ok(_) => {}
                        Err(error) if error.is::<super::classes::MissingRuntimeClass>() => {}
                        Err(error) => return Err(error),
                    }
                }
                Ok(OBJECT)
            })?;
        }
    }
    linker.classes.set_linkage_requester(None);
    Ok(types)
}

// Preparing a name table must not eagerly resolve optional dependencies of
// unrelated APIs. Actual proxy construction still checks every signature.
pub(super) fn load_builtin_signatures<R: Read + Seek>(interfaces: &[u32], linker: &mut Linker<R>) {
    let release = linker.classes.target_release();
    let mut types = BTreeSet::new();
    for &id in interfaces {
        for (_, method) in interface_methods(id, linker) {
            for name in crate::wasm::dynamic_class::descriptor_classes(&method.descriptor) {
                if let Some(ty) = Builtin::by_name(name)
                    && ty.available(release)
                    && !name.starts_with("unjw/internal/")
                {
                    types.insert(ty.name());
                }
            }
        }
    }
    for name in types {
        // The archive may disable an otherwise available built-in provider.
        let _ = linker.classes.load(name);
    }
}

pub(super) fn signature_types<R: Read + Seek>(
    interfaces: &[u32],
    prelinked: bool,
    linker: &mut Linker<R>,
) -> Result<Vec<u32>> {
    let methods: Vec<_> = interfaces
        .iter()
        .flat_map(|&id| interface_methods(id, linker))
        .collect();
    let mut referenced = BTreeSet::new();
    for (owner, method) in methods {
        linker
            .classes
            .set_linkage_requester(Some(linker.classes.name(owner).into()));
        let exceptions = linker
            .classes
            .file(owner)
            .and_then(|file| {
                file.methods
                    .iter()
                    .find(|entry| {
                        entry.name == method.name && entry.descriptor == method.descriptor
                    })
                    .map(|entry| entry.exceptions.clone())
            })
            .unwrap_or_default();
        for name in crate::wasm::dynamic_class::descriptor_classes(&method.descriptor)
            .chain(exceptions.iter().map(String::as_str))
        {
            match linker.classes.load(name) {
                Ok(class) => {
                    referenced.insert(class);
                }
                Err(error) if prelinked && error.is::<super::classes::MissingRuntimeClass>() => {}
                Err(error) => return Err(error),
            }
        }
    }
    linker.classes.set_linkage_requester(None);
    Ok(referenced.into_iter().collect())
}

// Preserve encounter order within each signature. The first primitive
// return and the order of unrelated reference types are observable.
fn return_conflict<R: Read + Seek>(interfaces: &[u32], linker: &mut Linker<R>) -> Option<String> {
    for (signature, results) in method_groups(interfaces, linker) {
        if results.len() < 2 {
            continue;
        }
        let detail = if let Some(primitive) = results
            .iter()
            .find_map(|(_, _, r)| Primitive::of(r.as_bytes()[0]))
        {
            format!("{} and others", primitive.name())
        } else {
            // Only the most specific return types are reported. A single
            // surviving type can implement every declaration in the group.
            let mut candidates = Vec::new();
            for (_, _, result) in &results {
                let ty = if result.starts_with('[') {
                    result
                } else {
                    &result[1..result.len() - 1]
                };
                let Ok(id) = linker.classes.load(ty) else {
                    return Some(format!("unresolved proxy return type: {ty}"));
                };
                if candidates
                    .iter()
                    .any(|&old| linker.classes.is_assignable(old, id))
                {
                    continue;
                }
                let slot = candidates
                    .iter()
                    .position(|&old| linker.classes.is_assignable(id, old));
                if let Some(slot) = slot {
                    candidates.retain(|&old| !linker.classes.is_assignable(id, old));
                    candidates.insert(slot, id);
                } else {
                    candidates.push(id);
                }
            }
            if candidates.len() == 1 {
                continue;
            }
            let names = candidates
                .into_iter()
                .map(|id| {
                    let prefix = if linker.classes.is_interface(id) {
                        "interface"
                    } else {
                        "class"
                    };
                    format!("{prefix} {}", linker.classes.binary_name(id))
                })
                .collect::<Vec<_>>();
            format!("[{}]", names.join(", "))
        };
        let (name, parameters) = signature.split_once('(').expect("proxy signature");
        let descriptor = linker
            .classes
            .original_descriptor(parameters.strip_suffix(')').expect("proxy parameters"));
        let mut rest = descriptor.as_ref();
        let mut types = Vec::new();
        while !rest.is_empty() {
            types.push(
                super::link::native_type_name(&mut rest).expect("method parameter descriptor"),
            );
        }
        return Some(format!(
            "methods with same signature {name}({}) but incompatible return types: {detail}",
            types.join(",")
        ));
    }
    None
}

#[derive(Clone, Copy)]
pub(super) struct Layout {
    class: u32,
    proxy: u32,
    array: u32,
    object_class: Option<u32>,
    null: u32,
    argument_detail: Option<u32>,
    element_detail: Option<u32>,
    invalid: u32,
    unknown: u32,
    not_proxy: u32,
    limit: Option<InterfaceLimit>,
    runtime: Option<RuntimeFactory>,
    check_interfaces_access: Option<u32>,
}

#[derive(Clone, Copy)]
enum InterfaceLimit {
    Legacy(u32),
    WithCount { prefix: u32, number: u32, join: u32 },
}

#[derive(Clone, Copy)]
pub(super) struct RuntimeFactory {
    import: u32,
    visible: u32,
    module: u32,
    invalid: u32,
    release: u16,
}

impl RuntimeFactory {
    /// The stack holds the loader, Class[] and registered lambda handler.
    pub(super) fn create_lambda(self, code: &mut Vec<W<'static>>) {
        code.extend([
            W::I32Const(2),
            W::I32Const(i32::from(self.release)),
            W::RefFunc(self.visible),
            W::RefFunc(self.module),
            W::RefFunc(self.invalid),
            W::Call(self.import),
        ]);
    }
}

impl Layout {
    pub fn new<R: Read + Seek>(linker: &mut Linker<R>, method: Method) -> Result<Self> {
        linker.classes.load("[Ljava/lang/Class;")?;
        let runtime = if matches!(method, Method::Class | Method::New | Method::Allocate)
            && linker.classes.shared_builtin_state()
        {
            linker.enable_runtime_class_definition()?;
            Some(linker.runtime_proxy_factory())
        } else {
            None
        };
        let check_interfaces_access =
            runtime
                .is_some_and(|factory| factory.release >= 9)
                .then(|| {
                    linker.import(crate::wasm::archive_runtime::Import::CheckProxyInterfacesAccess)
                });
        let limit = if matches!(method, Method::Class | Method::New | Method::Allocate) {
            if linker.classes.target_release() == 8 {
                Some(InterfaceLimit::Legacy(concat::word(
                    "interface limit exceeded",
                    linker,
                )))
            } else {
                let number = super::instant::static_call(
                    0,
                    Builtin::String,
                    "valueOf",
                    "(I)Ljava/lang/String;",
                    linker,
                )?;
                Some(InterfaceLimit::WithCount {
                    prefix: concat::word("interface limit exceeded: ", linker),
                    number,
                    join: linker.concatenate_strings(2),
                })
            }
        } else {
            None
        };
        // Helpful NPEs use local variable names when the target JDK includes
        // that debug information. Only link strings used by this entry point.
        let release = linker.classes.target_release();
        let named = release >= 21;
        let (argument_detail, element_detail) = match method {
            Method::GetHandler if release >= 15 => (
                Some(concat::word(
                    if named {
                        r#"Cannot invoke "Object.getClass()" because "proxy" is null"#
                    } else {
                        r#"Cannot invoke "Object.getClass()" because "<parameter1>" is null"#
                    },
                    linker,
                )),
                None,
            ),
            Method::New | Method::Class if release >= 15 => (
                Some(concat::word(
                    if named {
                        r#"Cannot read the array length because "interfaces" is null"#
                    } else {
                        r#"Cannot read the array length because "<parameter3>" is null"#
                    },
                    linker,
                )),
                Some(concat::word(
                    if named {
                        r#"Cannot invoke "java.lang.Class.getMethods()" because "intf" is null"#
                    } else {
                        r#"Cannot invoke "java.lang.Class.getMethods()" because "<local4>" is null"#
                    },
                    linker,
                )),
            ),
            _ => (None, None),
        };
        Ok(Self {
            argument_detail,
            element_detail,
            class: linker.classes.load_builtin(Builtin::Class),
            proxy: linker.classes.load_builtin(Builtin::Proxy),
            array: linker
                .classes
                .reference_array()
                .context("proxy interface array storage")?,
            object_class: linker
                .classes
                .shared_builtin_state()
                .then(|| linker.object_class_function()),
            null: linker.exception(Builtin::NullPointerException),
            invalid: linker.exception(Builtin::IllegalArgumentException),
            unknown: concat::word("interface list has no linked proxy class", linker),
            not_proxy: concat::word("not a proxy instance", linker),
            limit,
            runtime,
            check_interfaces_access,
        })
    }

    pub fn emit(self, method: Method, plan: &Plan, mut code: Vec<W<'static>>) -> Body {
        let locals = match method {
            Method::Constructor => unreachable!("Proxy constructor is emitted directly"),
            Method::IsClass => {
                require(0, self.null, self.argument_detail, &mut code);
                field(self.class, CLASS_KIND, 0, &mut code);
                proxy_kind(&mut code);
                Vec::new()
            }
            Method::GetHandler => {
                require(0, self.null, self.argument_detail, &mut code);
                if let Some(classify) = self.object_class {
                    code.extend([
                        W::LocalGet(0),
                        W::Call(classify),
                        cast(self.class),
                        W::StructGet {
                            struct_type_index: self.class,
                            field_index: CLASS_KIND,
                        },
                    ]);
                    proxy_kind(&mut code);
                    code.push(W::If(BlockType::Empty));
                    field(self.proxy, 0, 0, &mut code);
                    code.extend([W::Return, W::End]);
                } else {
                    for &class in plan.classes.keys() {
                        code.extend([
                            W::LocalGet(0),
                            W::RefTestNonNull(HeapType::Concrete(class)),
                            W::If(BlockType::Empty),
                        ]);
                        field(self.proxy, 0, 0, &mut code);
                        code.extend([W::Return, W::End]);
                    }
                }
                exceptions::throw_new_with_message(
                    self.invalid,
                    W::Call(self.not_proxy),
                    &mut code,
                );
                Vec::new()
            }
            Method::New | Method::Class | Method::Allocate => {
                let create = method != Method::Class;
                if method == Method::New {
                    require(2, self.null, None, &mut code);
                }
                require(1, self.null, self.argument_detail, &mut code);
                let length = if create { 3 } else { 2 };
                let index = length + 1;
                let temporary = index + 1;
                code.extend([
                    W::LocalGet(1),
                    cast(self.array),
                    W::ArrayLen,
                    // OpenJDK rejects an oversized list before inspecting any
                    // element, even if the first interface is null.
                    W::LocalTee(length),
                    W::I32Const(i32::from(u16::MAX)),
                    W::I32GtU,
                    W::If(BlockType::Empty),
                ]);
                match self.limit.expect("proxy factory") {
                    InterfaceLimit::WithCount {
                        prefix,
                        number,
                        join,
                    } => {
                        exceptions::throw_new_with_detail(
                            self.invalid,
                            [
                                W::Call(prefix),
                                W::LocalGet(length),
                                W::Call(number),
                                W::Call(join),
                            ],
                            &mut code,
                        );
                    }
                    InterfaceLimit::Legacy(prefix) => {
                        exceptions::throw_new_with_message(self.invalid, W::Call(prefix), &mut code)
                    }
                }
                code.push(W::End);
                code.extend([
                    W::Block(BlockType::Empty),
                    W::Loop(BlockType::Empty),
                    W::LocalGet(index),
                    W::LocalGet(length),
                    W::I32GeU,
                    W::BrIf(1),
                    W::LocalGet(1),
                    cast(self.array),
                    W::LocalGet(index),
                    W::ArrayGet(self.array),
                    W::LocalSet(temporary),
                ]);
                require(temporary, self.null, self.element_detail, &mut code);
                code.extend([
                    W::LocalGet(index),
                    W::I32Const(1),
                    W::I32Add,
                    W::LocalSet(index),
                    W::Br(0),
                    W::End,
                    W::End,
                ]);
                let mut arities = BTreeMap::<_, Vec<_>>::new();
                for ((interfaces, _), shape) in &plan.shapes {
                    arities
                        .entry(interfaces.len())
                        .or_default()
                        .push((interfaces, shape));
                }
                for (arity, shapes) in arities {
                    code.extend([
                        W::LocalGet(length),
                        W::I32Const(arity as i32),
                        W::I32Eq,
                        W::If(BlockType::Empty),
                    ]);
                    for (interfaces, shape) in shapes {
                        if arity == 0 {
                            self.emit_shape(shape, create, temporary, &mut code);
                            continue;
                        }
                        code.push(W::Block(BlockType::Empty));
                        for (index, &interface) in interfaces.iter().enumerate() {
                            code.extend([
                                W::LocalGet(1),
                                cast(self.array),
                                W::I32Const(index as i32),
                                W::ArrayGet(self.array),
                            ]);
                            if let Some(&expected) = shape.interface_mirrors.get(index) {
                                code.extend([W::Call(expected), W::RefEq]);
                            } else {
                                code.extend([
                                    cast(self.class),
                                    W::StructGet {
                                        struct_type_index: self.class,
                                        field_index: CLASS_ID,
                                    },
                                    W::I32Const(interface as i32),
                                    W::I32Eq,
                                ]);
                            }
                            code.extend([W::I32Eqz, W::BrIf(0)]);
                        }
                        self.emit_shape(shape, create, temporary, &mut code);
                        code.push(W::End);
                    }
                    code.push(W::End);
                }
                if let Some(factory) = self.runtime {
                    if create {
                        code.extend_from_slice(&plan.event_handler_registration);
                        code.extend_from_slice(&plan.application_registration);
                    }
                    code.extend([
                        W::LocalGet(0),
                        W::LocalGet(1),
                        W::RefCastNonNull(HeapType::Concrete(self.array)),
                        if create {
                            W::LocalGet(2)
                        } else {
                            W::RefNull(NULL_REF)
                        },
                        W::I32Const(i32::from(create)),
                        W::I32Const(i32::from(factory.release)),
                        W::RefFunc(factory.visible),
                        W::RefFunc(factory.module),
                        W::RefFunc(factory.invalid),
                        W::Call(factory.import),
                    ]);
                } else {
                    exceptions::throw_new_with_message(
                        self.invalid,
                        W::Call(self.unknown),
                        &mut code,
                    );
                }
                vec![ValType::I32, ValType::I32, PAYLOAD]
            }
        };
        code.push(W::End);
        Body::new(locals, code)
    }

    fn emit_shape(&self, shape: &Shape, create: bool, temporary: u32, code: &mut Vec<W<'static>>) {
        code.extend([
            W::LocalGet(0),
            shape.loader.map_or(W::RefNull(NULL_REF), W::Call),
            W::RefEq,
            W::If(BlockType::Empty),
        ]);
        match &shape.definition {
            Ok(class) => {
                if let (Some((owner, checked)), Some(check), Some(runtime)) = (
                    class.private_interface,
                    self.check_interfaces_access,
                    self.runtime,
                ) {
                    code.extend([
                        W::GlobalGet(checked),
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                        W::Call(owner),
                        cast(self.class),
                        W::LocalGet(1),
                        cast(self.array),
                        W::I32Const(i32::from(runtime.release)),
                        W::Call(check),
                        // The interface scan has completed. Reuse its index
                        // local to retrieve the first inaccessible mirror.
                        W::LocalTee(temporary - 1),
                        W::I32Const(0),
                        W::I32GeS,
                        W::If(BlockType::Empty),
                        W::I32Const(
                            crate::wasm::dynamic_class::ProxyRejection::ModuleAccess as i32,
                        ),
                        W::LocalGet(1),
                        cast(self.array),
                        W::LocalGet(temporary - 1),
                        W::ArrayGet(self.array),
                        W::Call(owner),
                        W::RefNull(NULL_REF),
                        W::Call(runtime.invalid),
                        W::Unreachable,
                    ]);
                    code.extend([W::End, W::I32Const(1), W::GlobalSet(checked), W::End]);
                }
                if create {
                    code.extend(class.initialize.map(W::Call));
                    code.push(W::LocalGet(2));
                    code.extend(class.origin.map(W::Call));
                    code.push(W::StructNew(class.class));
                } else {
                    code.push(W::Call(class.mirror));
                }
                code.push(W::Return);
            }
            Err(failure) => failure.emit(temporary, code),
        }
        code.push(W::End);
    }
}

pub(super) fn runtime_factory<R: Read + Seek>(
    linker: &mut Linker<R>,
    callbacks: [u32; 3],
) -> RuntimeFactory {
    let [visible, module, invalid] = callbacks;
    RuntimeFactory {
        import: linker.import(crate::wasm::archive_runtime::Import::CreateRuntimeProxy),
        visible,
        module,
        invalid,
        release: linker.classes.target_release(),
    }
}

pub(super) fn visible<R: Read + Seek>(linker: &mut Linker<R>) -> (Signature, Body) {
    let loader = linker.builtin_instance(Builtin::ClassLoader);
    let class = linker.builtin_instance(Builtin::Class);
    let load = linker.for_name_without_initialization();
    let missing = linker.exception(Builtin::ClassNotFoundException);
    let mut code = Vec::new();
    exceptions::open_catch(&mut code);
    field(class, crate::wasm::dynamic_class::MIRROR_NAME, 1, &mut code);
    code.extend([
        W::I32Const(0),
        W::LocalGet(0),
        W::Call(load),
        W::LocalGet(1),
        W::RefEq,
        W::Return,
    ]);
    exceptions::close_catch(&mut code);
    code.push(W::LocalTee(2));
    linker.type_test(missing, &mut code);
    code.extend([
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
        W::LocalGet(2),
        W::Throw(TAG),
        W::End,
    ]);
    (
        Signature {
            params: vec![Value::Ref(loader), Value::Ref(class)],
            result: Some(Value::Int),
        },
        Body::new([PAYLOAD], code),
    )
}

pub(super) fn unnamed_module<R: Read + Seek>(linker: &mut Linker<R>) -> Result<(Signature, Body)> {
    let loader = linker.builtin_instance(Builtin::ClassLoader);
    let mut code = Vec::new();
    if linker.classes.target_release() >= 9 {
        let get = virtual_call(
            Builtin::ClassLoader,
            "getUnnamedModule",
            "()Ljava/lang/Module;",
            linker,
        )?;
        code.extend([
            W::LocalGet(0),
            W::RefIsNull,
            W::If(BlockType::Result(PAYLOAD)),
            W::RefNull(NULL_REF),
            W::Else,
            W::LocalGet(0),
            W::Call(get),
            W::End,
        ]);
    } else {
        code.push(W::RefNull(NULL_REF));
    }
    code.push(W::End);
    Ok((
        Signature {
            params: vec![Value::Ref(loader)],
            result: Some(Value::Ref(OBJECT)),
        },
        Body::new([], code),
    ))
}

fn proxy_kind(code: &mut Vec<W<'static>>) {
    code.extend([
        W::I32Const(PROXY_CLASS_KIND | crate::wasm::dynamic_class::LAMBDA_CLASS_KIND),
        W::I32And,
        W::I32Const(PROXY_CLASS_KIND),
        W::I32Eq,
    ]);
}

fn require(local: u32, null: u32, detail: Option<u32>, code: &mut Vec<W<'static>>) {
    code.extend([W::LocalGet(local), W::RefIsNull, W::If(BlockType::Empty)]);
    if let Some(message) = detail {
        exceptions::throw_new_with_message(null, W::Call(message), code);
    } else {
        code.extend(exceptions::throw_new(null));
    }
    code.push(W::End);
}

pub(super) fn constructor<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    mut code: Vec<W<'static>>,
) -> Body {
    nonnull(1, linker, &mut code);
    code.extend([
        W::LocalGet(0),
        cast(class),
        W::LocalGet(1),
        W::StructSet {
            struct_type_index: class,
            field_index: 0,
        },
    ]);
    if let Some(origin) = linker.proxy_origin_mirror(class) {
        code.extend([
            W::LocalGet(0),
            cast(class),
            W::Call(origin),
            W::StructSet {
                struct_type_index: class,
                field_index: PROXY_ORIGIN,
            },
        ]);
    }
    code.push(W::End);
    Body::new([], code)
}

pub(super) fn forward<R: Read + Seek>(
    class: u32,
    owner: u32,
    method: MethodRef,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let get_method = linker.proxy_method_object(class, owner, &method)?;
    let (mut params, mut output) = method
        .descriptor
        .strip_prefix('(')
        .and_then(|descriptor| descriptor.split_once(')'))
        .context("proxy method descriptor")?;
    let mut types = Vec::new();
    while !params.is_empty() {
        types.push(Type::parse(&mut params, linker)?);
    }
    let output = Type::parse(&mut output, linker)?;
    let signature = Signature {
        params: std::iter::once(Value::Ref(class))
            .chain(
                types
                    .iter()
                    .map(|parameter| parameter.value().expect("proxy parameter type")),
            )
            .collect(),
        result: output.value(),
    };
    let temporary = signature.params.len() as u32;
    let proxy = linker.classes.load_builtin(Builtin::Proxy);
    let invoke = virtual_call(HANDLER, "invoke", INVOKE, linker)?;
    let mut code = Vec::new();
    exceptions::open_catch(&mut code);
    field(proxy, 0, 0, &mut code);
    code.extend([W::LocalGet(0), W::Call(get_method)]);
    if types.is_empty() {
        code.push(W::RefNull(NULL_REF));
    } else {
        let args = linker.classes.load("[Ljava/lang/Object;")?;
        for (index, ty) in types.iter().enumerate() {
            code.push(W::LocalGet(index as u32 + 1));
            if let Type::Primitive(primitive) = ty {
                code.push(W::Call(linker.wrapper_factory(*primitive)));
            }
        }
        code.push(W::ArrayNewFixed {
            array_type_index: args,
            array_size: types.len() as u32,
        });
    }
    code.push(W::Call(invoke));
    match output {
        Type::Reference(target) => linker.bytecode_cast(target, temporary, &mut code),
        Type::Primitive(Primitive::Void) => code.push(W::Drop),
        Type::Primitive(primitive) => {
            let wrapper = linker.classes.load_builtin(Builtin::Wrapper(primitive));
            // The generated Java method does checkcast followed by xxxValue().
            // A single type test covers both failures on the normal path.
            code.extend([
                W::LocalTee(temporary),
                W::RefTestNonNull(HeapType::Concrete(wrapper)),
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::LocalGet(temporary),
                W::RefIsNull,
                W::If(BlockType::Empty),
            ]);
            let npe = linker.exception(Builtin::NullPointerException);
            if linker.classes.target_release() >= 15 {
                let detail = format!(
                    r#"Cannot invoke "{}.{}Value()" because the return value of "java.lang.reflect.InvocationHandler.invoke(Object, java.lang.reflect.Method, Object[])" is null"#,
                    primitive.wrapper().replace('/', "."),
                    primitive.name(),
                );
                exceptions::throw_new_with_message(
                    npe,
                    W::Call(concat::word(&detail, linker)),
                    &mut code,
                );
            } else {
                code.extend(exceptions::throw_new(npe));
            }
            code.push(W::End);
            let mirror = linker.class_mirror(wrapper).1;
            linker.cast_failure(temporary, W::Call(mirror), &mut code);
            code.extend([
                W::End,
                W::LocalGet(temporary),
                W::RefCastNonNull(HeapType::Concrete(wrapper)),
                W::StructGet {
                    struct_type_index: wrapper,
                    field_index: 0,
                },
            ]);
        }
    }
    code.push(W::Return);
    exceptions::close_catch(&mut code);
    rethrow(class, owner, &method, temporary, linker, &mut code);
    code.push(W::End);
    Ok((signature, Body::new([PAYLOAD], code)))
}

fn rethrow<R: Read + Seek>(
    proxy: u32,
    owner: u32,
    method: &MethodRef,
    temporary: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.push(W::LocalSet(temporary));
    let mut allowed = vec![
        linker.classes.load_builtin(Builtin::RuntimeException),
        linker.classes.load_builtin(Builtin::Error),
    ];
    allowed.extend(checked_exceptions(proxy, owner, method, linker));
    for class in allowed {
        code.push(W::LocalGet(temporary));
        linker.type_test(class, code);
        code.extend([
            W::If(BlockType::Empty),
            W::LocalGet(temporary),
            W::Throw(TAG),
            W::End,
        ]);
    }
    code.extend(exceptions::new_throwable(
        linker.exception(Builtin::UndeclaredThrowableException),
        W::LocalGet(temporary),
        W::RefNull(NULL_REF),
        true,
    ));
    code.push(W::Throw(TAG));
}

pub(super) fn checked_exceptions<R: Read + Seek>(
    proxy: u32,
    owner: u32,
    method: &MethodRef,
    linker: &mut Linker<R>,
) -> BTreeSet<u32> {
    if owner == OBJECT {
        return BTreeSet::new();
    }
    let mut owners = BTreeSet::from([owner]);
    for &interface in linker.proxy_interfaces(proxy) {
        owners.extend(
            matching_methods(interface, linker, Some((&method.name, &method.descriptor)))
                .map(|(owner, _)| owner),
        );
    }
    let groups: Vec<Vec<_>> = owners
        .into_iter()
        .map(|owner| {
            let names = if let Some(class) = linker.classes.file(owner) {
                class
                    .methods
                    .iter()
                    .find(|candidate| {
                        candidate.name == method.name && candidate.descriptor == method.descriptor
                    })
                    .map(|method| method.exceptions.clone())
                    .unwrap_or_default()
            } else {
                super::declarations::platform_method_exceptions(
                    linker.classes.name(owner),
                    &method.name,
                    &method.descriptor,
                    linker.classes.target_release(),
                )
                .iter()
                .map(|name| (*name).to_owned())
                .collect()
            };
            names
                .iter()
                .filter_map(|name| linker.classes.load(name).ok())
                .collect()
        })
        .collect();
    groups
        .iter()
        .flatten()
        .copied()
        .filter(|&candidate| {
            groups.iter().all(|group| {
                group
                    .iter()
                    .any(|&allowed| linker.classes.is_assignable(candidate, allowed))
            })
        })
        .collect()
}
