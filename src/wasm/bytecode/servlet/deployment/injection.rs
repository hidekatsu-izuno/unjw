//! Link injection points once per deployment. Generated factories use the
//! application's actual WasmGC classes, constructors and field layout.
use super::*;
use crate::java::classfile::signatures::{self, Argument, Type};
use crate::java::classfile::{
    ABSTRACT, AnnotationValue, FINAL, INTERFACE, PRIVATE, RuntimeAnnotation, STATIC, TRANSIENT,
};
use crate::wasm::bytecode::{
    boxing::{self, Primitive},
    read_value,
};
use anyhow::{Context, bail};
use wasm_encoder::HeapType;

pub(super) fn is_interceptor<R: Read + Seek>(class: u32, linker: &Linker<R>) -> bool {
    linker
        .bean_discovery
        .interceptors
        .iter()
        .any(|n| n == linker.classes.name(class))
}

const REPEATABLE: &str = "Ljava/lang/annotation/Repeatable;";

// Other annotations can also declare a value() array of annotations.
// Expand only the container named by the component's @Repeatable.
fn expand_repeatable<R: Read + Seek>(
    annotations: &[RuntimeAnnotation],
    linker: &mut Linker<R>,
) -> Result<Vec<RuntimeAnnotation>> {
    let mut result = Vec::with_capacity(annotations.len());
    for container in annotations {
        if let Some(AnnotationValue::Array(values)) = container.elements.get("value")
            && let Some(AnnotationValue::Annotation(first)) = values.first()
            && let Some(name) = first
                .descriptor
                .strip_prefix('L')
                .and_then(|s| s.strip_suffix(';'))
            && values.iter().all(
                |v| matches!(v, AnnotationValue::Annotation(a) if a.descriptor == first.descriptor),
            )
            && linker.classes.classpath_annotations(name)?.iter().any(|a| {
                a.descriptor == REPEATABLE
                    && matches!(a.elements.get("value"),
                    Some(AnnotationValue::Class(d)) if d == &container.descriptor)
            })
        {
            for v in values {
                if let AnnotationValue::Annotation(a) = v {
                    result.push(a.clone());
                }
            }
        } else {
            result.push(container.clone());
        }
    }
    Ok(result)
}

fn injected(annotations: &[RuntimeAnnotation]) -> bool {
    annotations
        .iter()
        .any(|a| a.descriptor == "Ljakarta/inject/Inject;")
}

pub(in crate::wasm::bytecode) mod decorator;
mod disposer;
pub(in crate::wasm::bytecode) mod event;
pub(in crate::wasm::bytecode) use disposer::dispose;
pub(in crate::wasm::bytecode) use event::registration_observers;
mod discovery;
pub(in crate::wasm::bytecode) use discovery::Discovery;
mod dependents;
pub(in crate::wasm::bytecode) mod resource;
pub(in crate::wasm::bytecode) use dependents::Dependents;
mod generics;
pub(in crate::wasm::bytecode) mod interceptor;
pub(in crate::wasm::bytecode) use interceptor::{Lifecycle, Stage, registration_interceptors};
mod instance_types;
mod matching_types;
pub(in crate::wasm::bytecode) use matching_types::MatchingTypes;
mod typed_references;
pub(in crate::wasm::bytecode) use instance_types::InstanceTypes;
pub(in crate::wasm::bytecode) use typed_references::TypedReferences;
mod metadata;
mod points;
pub(in crate::wasm::bytecode) use points::{AnnotatedTypes, EventPoints, Points};
mod producer;
mod registration;
mod targets;
pub(in crate::wasm::bytecode) use registration::{RegistrationBean, registration_beans};
pub(in crate::wasm::bytecode) use targets::override_injection;
mod storage;
pub(in crate::wasm::bytecode) use storage::custom::access as custom_context;
pub(in crate::wasm::bytecode) mod synthetic;
use storage::Storage;
pub(in crate::wasm::bytecode) mod kinds;
pub(in crate::wasm::bytecode) mod lookup;
mod qualifiers;
mod selection;
mod validation;
use qualifiers::Qualifiers;

#[derive(Clone, Eq, Hash, PartialEq)]
pub(in crate::wasm::bytecode) struct Bean {
    pub(in crate::wasm::bytecode) class: u32,
    arguments: std::rc::Rc<[Argument]>,
    producer: Option<MethodRef>,
    synthetic: Option<usize>,
    // Only dependent factories consuming InjectionPoint need a site-specific
    // body. Cache ordinary beans independently of their callers.
    origin: Option<Origin>,
    delegate: Option<Box<Bean>>,
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum Origin {
    Linked(i32),
    Caller,
}

#[derive(Eq, Hash, PartialEq)]
pub(in crate::wasm::bytecode) struct Request {
    // Zero selects the default Lite view, positive keys identify XML archives.
    archive: i32,
    ty: u32,
    qualifiers: Qualifiers,
    arguments: Vec<Argument>,
}

// A bridge can suppress an inherited initializer even though the bridge
// itself is synthetic and is never an injection site.
pub(super) fn overridden<R: Read + Seek>(
    class: u32,
    owner: u32,
    name: &str,
    descriptor: &str,
    access: u16,
    l: &Linker<R>,
) -> bool {
    use crate::java::classfile::{PROTECTED, PUBLIC};
    use crate::wasm::bytecode::classes::package;
    if access & (PRIVATE | STATIC) != 0 || name == CONSTRUCTOR {
        return false;
    }
    let mut current = Some(class);
    while let Some(child) = current {
        if child == owner {
            break;
        }
        if let Some(file) = l.classes.file(child)
            && (access & (PUBLIC | PROTECTED) != 0
                || package(&file.name) == package(l.classes.name(owner)))
            && file.methods.iter().any(|m| {
                m.name == name && m.descriptor == descriptor && m.access & (PRIVATE | STATIC) == 0
            })
        {
            return true;
        }
        current = l.classes.parent(child);
    }
    false
}

pub(super) fn members<R: Read + Seek>(
    class: u32,
    actual: &[Argument],
    linker: &mut Linker<R>,
) -> Result<Vec<Vec<W<'static>>>> {
    let passivating = if let Some(bean) = linker
        .bean_path
        .last()
        .filter(|b| b.class == class)
        .cloned()
    {
        bean.passivating_dependency(linker)?
    } else {
        None
    };
    let mut hierarchy = Vec::new();
    let mut current = Some(class);
    while let Some(owner) = current {
        current = linker.classes.parent(owner);
        if let Some(file) = linker.classes.file(owner) {
            hierarchy.push((owner, file));
        }
    }
    let mut operations = Vec::new();
    for (owner, file) in hierarchy.iter().rev() {
        let owner = *owner;
        let name = linker.classes.name(owner).to_owned();
        let bindings = generics::Bindings::for_owner(class, actual, owner, linker)?;
        for field in &file.fields {
            let annotations = linker.bean_discovery.member_annotations(
                class,
                &file,
                &field.name,
                &field.descriptor,
            )?;
            let resource = resource::binding(
                owner,
                file,
                &field.name,
                &field.descriptor,
                &annotations,
                linker,
            )?;
            if resource.is_none() && !injected(&annotations) {
                continue;
            }
            ensure!(
                field.access & (FINAL | STATIC) == 0,
                "invalid injectable field {name}.{}",
                field.name
            );
            let target = MethodRef {
                class: name.clone(),
                name: field.name.clone(),
                descriptor: field.descriptor.clone(),
            };
            let slot = linker.constant_field(owner, &target, false)?;
            let value = if let Some(value) = resource {
                value
            } else {
                let mut descriptor = field.descriptor.as_str();
                let ty = InjectionType::read(&mut descriptor, linker)?;
                ensure!(descriptor.is_empty(), "invalid injectable field descriptor");
                let mut generic = field.signature.as_deref().and_then(signatures::field);
                if let Some(t) = &mut generic {
                    bindings.apply(t)?;
                }
                injection_value(
                    0,
                    InjectionSite {
                        class,
                        member: &target,
                        position: None,
                        transient: field.access & TRANSIENT != 0,
                    },
                    ty,
                    generic.as_ref(),
                    &annotations,
                    passivating.filter(|_| field.access & TRANSIENT == 0),
                    linker,
                )
                .with_context(|| format!("injecting {name}.{}", field.name))?
            };
            let mut code = vec![W::RefCastNonNull(HeapType::Concrete(slot.owner))];
            code.extend(value);
            code.push(W::StructSet {
                struct_type_index: slot.owner,
                field_index: slot.index,
            });
            operations.push(code);
        }
        for method in &file.methods {
            if method.name == CONSTRUCTOR {
                continue;
            }
            let annotations = linker.bean_discovery.member_annotations(
                class,
                file,
                &method.name,
                &method.descriptor,
            )?;
            let resource = resource::binding(
                owner,
                file,
                &method.name,
                &method.descriptor,
                &annotations,
                linker,
            )?;
            if resource.is_none() && !injected(&annotations) {
                continue;
            }
            ensure!(
                method.access & (STATIC | ABSTRACT) == 0,
                "invalid injection method {name}.{}",
                method.name
            );
            if method.access & crate::java::classfile::SYNTHETIC != 0
                || overridden(
                    class,
                    owner,
                    &method.name,
                    &method.descriptor,
                    method.access,
                    linker,
                )
            {
                continue;
            }
            let target = MethodRef {
                class: name.clone(),
                name: method.name.clone(),
                descriptor: method.descriptor.clone(),
            };
            let call = if method.access & PRIVATE != 0 {
                linker.special_call(owner, &target, false)?
            } else {
                linker.virtual_call(owner, &target, false)?
            };
            if let Some(mut value) = resource {
                value.push(W::Call(call.0));
                operations.push(value);
                continue;
            }
            operations.push(injection_call(
                class,
                &target,
                method.signature.as_deref(),
                &bindings,
                call.0,
                passivating,
                linker,
            )?);
        }
    }
    Ok(operations)
}

fn injection_call<R: Read + Seek>(
    class: u32,
    method: &MethodRef,
    generic: Option<&str>,
    bindings: &generics::Bindings,
    call: u32,
    passivating: Option<&'static str>,
    linker: &mut Linker<R>,
) -> Result<Vec<W<'static>>> {
    let (mut code, temporary, result) =
        injection_arguments(
            class, method, generic, ArgumentScope::Injection(bindings), passivating, &[], linker,
        )?;
    code.push(W::Call(call));
    if result {
        code.push(W::Drop);
    }
    if !temporary {
        return Ok(code);
    }

    // The transient dependencies belong to this invocation, even when a
    // constructor or initializer throws. Keep the other arguments with the
    // original owner. remember_failure reserves locals 1 and 2.
    let release = linker.dependents()?.release;
    let mut wrapper = vec![
        W::LocalGet(2),
        W::LocalSet(5),
        W::LocalGet(1),
        W::LocalSet(3),
        W::RefNull(NULL_REF),
        W::LocalSet(1),
        linker.new_object(OBJECT),
        W::LocalSet(4),
    ];
    remember_failure(
        std::iter::once(W::LocalGet(0)).chain(bind_owner(&code, 3).map(|op| match op {
            W::LocalGet(1) => W::LocalGet(5),
            _ => op,
        })),
        &mut wrapper,
    );
    remember_failure([W::LocalGet(4), W::Call(release)], &mut wrapper);
    throw_failure(&mut wrapper);
    wrapper.push(W::End);
    let invoke = linker.transient_injection(Body::new([PAYLOAD; 3], wrapper));
    let lookup = if linker.bean_path.last().is_some_and(|b| b.origin.is_some()) {
        W::LocalGet(1)
    } else {
        W::RefNull(NULL_REF)
    };
    Ok(vec![W::LocalGet(0), lookup, W::Call(invoke)])
}

enum ArgumentScope<'a> {
    Injection(&'a generics::Bindings),
    Producer,
}

fn injection_arguments<R: Read + Seek>(
    class: u32,
    method: &MethodRef,
    generic: Option<&str>,
    scope: ArgumentScope<'_>,
    passivating: Option<&'static str>,
    metadata_positions: &[usize],
    linker: &mut Linker<R>,
) -> Result<(Vec<W<'static>>, bool, bool)> {
    let mut code = Vec::new();
    let mut temporary = false;
    let mut generics = generic.and_then(signatures::method);
    if let Some(sig) = &mut generics {
        match scope {
            ArgumentScope::Producer => {
                // A producer's own type variables may occur only in its
                // result. Do not erase unresolved injection point types.
                ensure!(
                    sig.parameters.is_empty() || sig.formals.iter().all(generics::concrete),
                    "unresolved generic producer parameter"
                );
            }
            ArgumentScope::Injection(bindings) => {
                ensure!(
                    sig.parameters.is_empty(),
                    "generic injection methods are unsupported"
                );
                for ty in &mut sig.formals {
                    bindings.apply(ty)?;
                }
            }
        }
    }
    let (mut parameters, result) = method
        .descriptor
        .strip_prefix('(')
        .and_then(|d| d.split_once(')'))
        .context("invalid injection method descriptor")?;
    let owner = linker.classes.load(&method.class)?;
    let file = linker
        .classes
        .file(owner)
        .context("missing injection metadata")?;
    let annotations = linker.bean_discovery.parameter_annotations(
        class,
        &file,
        &method.name,
        &method.descriptor,
    )?;
    let mut index = 0;
    while !parameters.is_empty() {
        let ty = InjectionType::read(&mut parameters, linker)?;
        let annotations = annotations
            .get(index)
            .map(Vec::as_slice)
            .unwrap_or_default();
        if annotations
            .iter()
            .any(|a| a.descriptor == disposer::DISPOSES || event::observes(a))
        {
            // Disposer and observer wrappers keep their payload in local 3.
            code.push(W::LocalGet(3));
            if let Some(primitive) = ty.unbox {
                code.push(W::Call(linker.unbox_injection(primitive)));
            }
            index += 1;
            continue;
        }
        if metadata_positions.contains(&index) {
            code.push(W::LocalGet(event::METADATA));
            index += 1;
            continue;
        }
        let transient = annotations
            .iter()
            .any(|a| a.descriptor == "Ljakarta/enterprise/inject/TransientReference;");
        temporary |= transient;
        let generic = generics.as_ref().and_then(|sig| sig.formals.get(index));
        code.extend(
            injection_value(
                if transient { 4 } else { 0 },
                InjectionSite {
                    class,
                    member: method,
                    position: Some(index),
                    transient: false,
                },
                ty,
                generic,
                annotations,
                passivating.filter(|_| !transient),
                linker,
            )
            .with_context(|| {
                format!(
                    "injecting {}.{} parameter {}",
                    method.class, method.name, index
                )
            })?,
        );
        index += 1;
    }
    Ok((code, temporary, result != "V"))
}

// Keep the descriptor tag: boolean, byte, char, short and int all lower
// to Wasm i32 but each resolves against a different wrapper class.
struct InjectionType {
    class: u32,
    unbox: Option<Primitive>,
}

impl InjectionType {
    fn read<R: Read + Seek>(descriptor: &mut &str, linker: &mut Linker<R>) -> Result<Self> {
        let tag = descriptor
            .as_bytes()
            .first()
            .copied()
            .context("missing injection type")?;
        match read_value(descriptor, &mut |name| linker.classes.load(name))? {
            Value::Ref(class) => Ok(Self { class, unbox: None }),
            _ => {
                let primitive = Primitive::of(tag).context("invalid primitive injection")?;
                let class = linker.classes.load_builtin(Builtin::Wrapper(primitive));
                Ok(Self {
                    class,
                    unbox: Some(primitive),
                })
            }
        }
    }
}

/// A null dependent product supplies the Java default at primitive sites.
/// Reference sites, including Provider.get(), keep the original null.
pub(in crate::wasm::bytecode) fn unbox(primitive: Primitive, class: u32) -> (Signature, Body) {
    let result = primitive.value().expect("non-void injection");
    let zero = match result {
        Value::Long => W::I64Const(0),
        Value::Float => W::F32Const(0.0f32.into()),
        Value::Double => W::F64Const(0.0f64.into()),
        _ => W::I32Const(0),
    };
    let mut code = vec![
        W::LocalGet(0),
        W::RefIsNull,
        W::If(BlockType::Result(result.wasm())),
        zero,
        W::Else,
    ];
    code.extend(boxing::load_value(class, 0));
    code.extend([W::End, W::End]);
    (
        Signature {
            params: vec![Value::Ref(class)],
            result: Some(result),
        },
        Body::new([], code),
    )
}

struct InjectionSite<'a> {
    class: u32,
    member: &'a MethodRef,
    position: Option<usize>,
    transient: bool,
}

impl InjectionSite<'_> {
    fn declaring_bean<R: Read + Seek>(&self, linker: &Linker<R>) -> Bean {
        linker
            .bean_path
            .last()
            .filter(|bean| bean.class == self.class || bean.producer.as_ref() == Some(self.member))
            .cloned()
            .unwrap_or_else(|| Bean {
                class: self.class,
                arguments: Default::default(),
                producer: None,
                synthetic: None,
                origin: None,
                delegate: None,
            })
    }

    fn register<R: Read + Seek>(
        &self,
        generic: Option<&Type>,
        annotations: &[RuntimeAnnotation],
        linker: &mut Linker<R>,
    ) -> Result<i32> {
        let mut bean = self.declaring_bean(linker);
        // Metadata identifies the declaration, not the path used to reach it.
        bean.origin = None;
        let fallback;
        let ty = if let Some(ty) = generic {
            ty
        } else {
            fallback = match self.position {
                Some(index) => signatures::method(&self.member.descriptor)
                    .and_then(|m| m.formals.into_iter().nth(index)),
                None => signatures::field(&self.member.descriptor),
            }
            .context("missing injection point type")?;
            &fallback
        };
        Ok(linker.event_points.register(
            bean,
            self.member,
            self.position,
            ty,
            annotations,
            self.transient,
        ))
    }
}

const POINT_DESCRIPTOR: &str = "Ljakarta/enterprise/inject/spi/InjectionPoint;";

impl Bean {
    // The caller is fixed at the injection site, even when the provider is
    // invoked later. Specialize the actual dependency behind any decorators.
    fn bind_origin<R: Read + Seek>(
        &mut self,
        site: &InjectionSite<'_>,
        ty: Option<&Type>,
        annotations: &[RuntimeAnnotation],
        linker: &mut Linker<R>,
    ) -> Result<()> {
        let mut bean = self;
        while let Some(ref mut delegate) = bean.delegate {
            bean = delegate;
        }
        if bean.synthetic.is_none()
            && bean.needs_origin(linker)
            && bean.scope(linker)? == BeanScope::Dependent
        {
            bean.origin = Some(Origin::Linked(site.register(ty, annotations, linker)?));
        }
        Ok(())
    }

    fn needs_origin<R: Read + Seek>(&self, l: &Linker<R>) -> bool {
        if let Some(producer) = &self.producer {
            return producer
                .descriptor
                .split_once(')')
                .is_some_and(|(args, _)| args.contains(POINT_DESCRIPTOR));
        }
        let mut current = Some(self.class);
        while let Some(class) = current {
            if let Some(file) = l.classes.file(class)
                && (file.fields.iter().any(|f| f.descriptor == POINT_DESCRIPTOR)
                    || file.methods.iter().any(|m| {
                        m.descriptor
                            .split_once(')')
                            .is_some_and(|(args, _)| args.contains(POINT_DESCRIPTOR))
                    }))
            {
                return true;
            }
            current = l.classes.parent(class);
        }
        false
    }
}

pub(in crate::wasm::bytecode) fn manager_archives<R: Read + Seek>(l: &Linker<R>) -> Vec<i32> {
    let mut archives: Vec<_> = l.bean_discovery.xml_alternatives.keys().copied().collect();
    archives.extend(
        l.bean_discovery
            .xml_decorators
            .keys()
            .map(|unit| (unit + 1) as i32),
    );
    archives.sort_unstable();
    archives.dedup();
    // The default lookup is the unconditional fallback in manager_lookup.
    archives.push(0);
    archives
}

pub(in crate::wasm::bytecode) fn manager_reference<R: Read + Seek>(
    archive: i32,
    linker: &mut Linker<R>,
) -> Vec<W<'static>> {
    let class =
        linker.builtin_instance(Builtin::Cdi(crate::wasm::bytecode::cdi::Class::CdiManager));
    let global = match linker.cdi_managers.get(&archive) {
        Some(slot) => *slot,
        None => {
            let slot = linker.global(Value::Ref(class));
            linker.cdi_managers.insert(archive, slot);
            slot
        }
    };
    vec![
        W::GlobalGet(global),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I32Const(archive),
        W::RefNull(NULL_REF),
        W::StructNew(class),
        W::GlobalSet(global),
        W::End,
        W::GlobalGet(global),
    ]
}

fn injection_value<R: Read + Seek>(
    owner: u32,
    location: InjectionSite<'_>,
    site: InjectionType,
    generic: Option<&Type>,
    annotations: &[RuntimeAnnotation],
    passivating: Option<&'static str>,
    linker: &mut Linker<R>,
) -> Result<Vec<W<'static>>> {
    let slot = points::slot(location.class, location.member, location.position, linker)?;
    let class = location.class;
    let unbox = site.unbox;
    let mut code = vec![];
    let decorator = if decorator::is_delegate(annotations) {
        linker
            .bean_path
            .last()
            .and_then(|bean| linker.decorator_class(bean.class))
    } else {
        None
    };
    if let Some(subclass) = decorator {
        code.extend([
            W::LocalGet(owner),
            W::RefCastNonNull(HeapType::Concrete(subclass)),
        ]);
    }
    if let Some(slot) = slot {
        let binding = linker.builtin_instance(Builtin::Cdi(
            crate::wasm::bytecode::cdi::Class::FactoryBinding,
        ));
        let current = || {
            [
                W::GlobalGet(slot),
                W::RefCastNonNull(HeapType::Concrete(binding)),
                W::StructGet {
                    struct_type_index: binding,
                    field_index: 0,
                },
            ]
        };
        // A declaration may have no matching observer for this particular
        // parameter. Preserve static dispatch unless a replacement was set.
        code.extend([
            W::GlobalGet(slot),
            W::RefIsNull,
            W::If(BlockType::Result(ValType::I32)),
            W::I32Const(0),
            W::Else,
        ]);
        code.extend(current());
        let result = unbox.and_then(|p| p.value()).map_or(PAYLOAD, |v| v.wasm());
        code.extend([
            W::RefIsNull,
            W::I32Eqz,
            W::End,
            W::If(BlockType::Result(result)),
            W::LocalGet(owner),
        ]);
        code.extend(manager_reference(selection::archive(class, linker), linker));
        code.extend(current());
        code.push(W::Call(linker.override_injection()));
        if let Some(primitive) = unbox {
            code.push(W::Call(linker.unbox_injection(primitive)));
        }
        code.push(W::Else);
    }
    code.push(W::LocalGet(owner));
    let linked = linked_value(
        slot.is_some(),
        location,
        site,
        generic,
        annotations,
        passivating,
        linker,
    )?;
    // Lazy CDI descriptors also capture the owner inside their closures.
    // A transient parameter must capture the invocation's lifetime.
    if owner == 0 {
        code.extend(linked);
    } else {
        code.extend(bind_owner(&linked, owner));
    }
    if slot.is_some() {
        code.push(W::End);
    }
    if let Some(subclass) = decorator {
        // Store and return exactly the value selected by this injection,
        // including a replacement supplied by an extension.
        let index = linker.classes.field_index(subclass, 0);
        code.push(W::StructSet {
            struct_type_index: subclass,
            field_index: index,
        });
        crate::wasm::bytecode::documents::field(subclass, index, owner, &mut code);
    }
    Ok(code)
}

fn linked_value<R: Read + Seek>(
    observed: bool,
    location: InjectionSite<'_>,
    site: InjectionType,
    generic: Option<&Type>,
    annotations: &[RuntimeAnnotation],
    passivating: Option<&'static str>,
    linker: &mut Linker<R>,
) -> Result<Vec<W<'static>>> {
    if decorator::is_delegate(annotations) {
        let delegate = linker
            .bean_path
            .last()
            .and_then(|b| b.delegate.as_deref())
            .cloned()
            .context("@Delegate outside a decorator")?;
        if linker.direct_bean(&delegate).is_some() {
            let owner = linker.bean_path.last().context("missing decorator")?.class;
            let subclass = linker
                .decorator_class(owner)
                .context("missing decorator subclass")?;
            // The contextual instance supplies this layer's continuation before
            // construction. Do not recursively construct another target.
            return Ok(vec![
                W::RefCastNonNull(HeapType::Concrete(subclass)),
                W::StructGet {
                    struct_type_index: subclass,
                    field_index: linker.classes.field_index(subclass, 0),
                },
            ]);
        }
        let delegate_type = decorator::reference_type(&delegate, linker)?;
        ensure!(
            linker.classes.is_assignable(delegate_type, site.class),
            "incompatible decorator delegate"
        );
        return Ok(vec![
            W::RefNull(NULL_REF),
            W::Call(build(delegate, linker)?),
        ]);
    }
    let archive = selection::archive(location.class, linker);
    let qualifier = Qualifiers::read(annotations, linker)?;
    let ty = site.class;
    let (ty, arguments) = match generic {
        Some(Type::Primitive(_)) if site.unbox.is_some() => (ty, &[][..]),
        Some(Type::Class {
            name, arguments, ..
        }) => {
            let actual = linker.classes.load(name)?;
            ensure!(
                linker.classes.is_assignable(actual, ty),
                "incompatible generic injection type {name}"
            );
            (actual, arguments.as_slice())
        }
        None => (ty, &[][..]),
        _ => bail!("unresolved injection type {generic:?}"),
    };
    if qualifier
        .event_types()
        .all(|name| name == "jakarta/enterprise/inject/Default")
    {
        use crate::wasm::bytecode::cdi::Class as CdiClass;
        if linker.classes.name(ty) == "jakarta/enterprise/inject/spi/Bean" {
            return self_metadata(&location.declaring_bean(linker), arguments, archive, linker);
        }
        if linker.classes.name(ty) == "jakarta/enterprise/inject/spi/InjectionPoint" {
            let bean = linker
                .bean_path
                .last()
                .cloned()
                .context("InjectionPoint requires a dependent bean")?;
            ensure!(
                bean.scope(linker)? == BeanScope::Dependent,
                "InjectionPoint requires a dependent bean"
            );
            let mut code = vec![W::Drop, W::RefNull(NULL_REF)];
            if let Some(Origin::Linked(id)) = bean.origin {
                code.extend([W::I32Const(id), W::Call(linker.event_point_lookup())]);
            }
            if bean.origin.is_some() {
                code.extend([W::LocalGet(1), W::Call(linker.selected_point())]);
            }
            return Ok(code);
        }
        if matches!(
            linker.classes.name(ty),
            "jakarta/transaction/UserTransaction"
                | "jakarta/transaction/TransactionManager"
                | "jakarta/transaction/TransactionSynchronizationRegistry"
        ) {
            let mut code = vec![W::Drop];
            crate::wasm::bytecode::transaction::manager_reference(linker, &mut code);
            return Ok(code);
        }
        let builtin = match linker.classes.name(ty) {
            "jakarta/enterprise/context/control/RequestContextController" => {
                Some(CdiClass::Controller)
            }
            "jakarta/enterprise/context/Conversation" => Some(CdiClass::ConversationProxy),
            "jakarta/enterprise/inject/spi/BeanContainer"
            | "jakarta/enterprise/inject/spi/BeanManager" => Some(CdiClass::CdiManager),
            _ => None,
        };
        if let Some(proxy) = builtin {
            let class = linker.builtin_instance(Builtin::Cdi(proxy));
            if proxy == CdiClass::CdiManager {
                let mut code = vec![W::Drop];
                code.extend(manager_reference(archive, linker));
                return Ok(code);
            }
            return Ok(vec![W::Drop, W::StructNewDefault(class)]);
        }
    }
    if linker.classes.name(ty) == "jakarta/enterprise/event/Event" {
        let id = location.register(generic, annotations, linker)?;
        return event::inject(arguments, &qualifier, annotations, id, linker);
    }
    if linker.classes.name(ty) == "jakarta/enterprise/inject/Instance" {
        return instance(
            arguments,
            qualifier,
            annotations,
            Some(&location),
            archive,
            linker,
        );
    }
    if linker.classes.name(ty) != "jakarta/inject/Provider" {
        let deferred = observed
            && (location.position.is_none() || {
                let member = location.member;
                let owner = linker.classes.load(&member.class)?;
                let file = linker
                    .classes
                    .file(owner)
                    .context("missing injection metadata")?;
                let markers = linker.bean_discovery.member_annotations(
                    location.class,
                    &file,
                    &member.name,
                    &member.descriptor,
                )?;
                injected(&markers)
                    || markers
                        .iter()
                        .any(|a| a.descriptor == "Ljakarta/enterprise/inject/Produces;")
            });
        let qualifier = if linker.bean_discovery.portable_enabled.keys().any(|&id| linker.classes.is_assignable(id, ty)) {
            let key = Request { archive, ty, qualifiers: qualifier, arguments: arguments.to_vec() };
            let candidates = selection::ranked(&key, linker)?;
            if candidates.iter().any(|(_, (class, producer, synthetic))| producer.is_none()
                && synthetic.is_none() && linker.bean_discovery.portable_enabled.contains_key(class)) {
                let mut code = instance_for(key, candidates, annotations, generic.map(|t| (&location, t)), linker)?;
                code.push(W::Call(crate::wasm::bytecode::documents::virtual_call(
                    Builtin::Cdi(crate::wasm::bytecode::cdi::Class::Instance), "get", "()Ljava/lang/Object;", linker,
                )?));
                if let Some(primitive) = site.unbox {
                    code.push(W::Call(linker.unbox_injection(primitive)));
                }
                return Ok(code);
            }
            key.qualifiers
        } else {
            qualifier
        };
        let Some(mut class) = resolve(ty, arguments, qualifier, archive, deferred, linker)? else {
            // The final point is validated at deployment. An early invocation
            // before replacement must never choose an arbitrary candidate.
            let mut failure = vec![W::Drop];
            failure.extend(exceptions::throw_new(linker.exception(Builtin::CdiSpi(
                crate::wasm::bytecode::cdi::spi::Class::DeploymentException,
            ))));
            return Ok(failure);
        };
        let custom = class.custom_scope(linker)?;
        if let Some(kind) = passivating
            && !custom.is_some_and(|s| s.normal)
            && matches!(
                class.scope(linker)?,
                BeanScope::Dependent | BeanScope::Singleton
            )
        {
            require_serializable(class.class, kind, linker)?;
        }
        if custom.is_some() {
            use crate::wasm::bytecode::cdi::spi::{Class as S, call};
            let id = bean_id(
                class.class,
                class.producer.as_ref(),
                class.synthetic,
                linker,
            );
            let mut code = vec![W::Drop];
            code.extend(manager_reference(archive, linker));
            code.extend([
                W::Call(id),
                call(S::BeanManager, "getPassivationCapableBean", linker)?,
                W::RefNull(NULL_REF),
                W::Call(linker.cdi_lookup()),
            ]);
            if let Some(primitive) = site.unbox {
                code.push(W::Call(linker.unbox_injection(primitive)));
            }
            return Ok(code);
        }
        class.bind_origin(&location, generic, annotations, linker)?;
        let mut code = vec![W::RefNull(NULL_REF), W::Call(build(class, linker)?)];
        if let Some(primitive) = site.unbox {
            code.push(W::Call(linker.unbox_injection(primitive)));
        }
        return Ok(code);
    }
    ensure!(
        !arguments.is_empty(),
        "Provider injection requires a generic signature"
    );
    // CDI supplies Provider through its Instance bean. Keep the candidate
    // set until get(), including empty and tied selections. Standalone
    // servlet injection still requires a unique binding at link time.
    if linker.bean_discovery.active {
        return instance(
            arguments,
            qualifier,
            annotations,
            Some(&location),
            archive,
            linker,
        );
    }
    let [
        Argument::Exact(Type::Class {
            name, arguments, ..
        }),
    ] = arguments
    else {
        bail!("Provider injection requires a concrete class or interface type argument");
    };
    let target = linker.classes.load(name)?;
    let bean = resolve(target, arguments, qualifier, archive, false, linker)?
        .context("missing provider binding")?;
    let function = linker.provider_target(bean.clone());
    let reference = decorator::reference_type(&bean, linker)?;
    let class =
        crate::wasm::bytecode::lambda::bean_provider(ty, reference, function, false, linker);
    let queue = linker.classes.load("[Ljava/lang/Object;")?;
    Ok(vec![
        W::I32Const(2),
        W::ArrayNewDefault(queue),
        W::StructNew(class),
    ])
}

// Each candidate has its own lazy provider and dependent destruction queue.
// Keep the class mirror alongside it so select(Class, ...) never instantiates a bean.
fn instance<R: Read + Seek>(
    args: &[Argument],
    qualifiers: Qualifiers,
    annotations: &[RuntimeAnnotation],
    location: Option<&InjectionSite<'_>>,
    archive: i32,
    l: &mut Linker<R>,
) -> Result<Vec<W<'static>>> {
    let [
        Argument::Exact(
            payload @ Type::Class {
                name, arguments, ..
            },
        ),
    ] = args
    else {
        bail!("Instance injection requires a concrete type argument")
    };
    let ty = l.classes.load(name)?;
    let key = Request {
        archive,
        ty,
        qualifiers,
        arguments: arguments.clone(),
    };
    // getType() is T. The Annotated member still describes the declared
    // Instance<T> or Provider<T> and is loaded separately from the class file.
    let candidates = selection::ranked(&key, l)?;
    instance_for(
        key,
        candidates,
        annotations,
        location.map(|site| (site, payload)),
        l,
    )
}

// Empty injection-site metadata is represented by a null annotation array.
pub(in crate::wasm::bytecode) fn emit_annotations<R: Read + Seek>(
    added: &[RuntimeAnnotation],
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    if added.is_empty() {
        c.push(W::RefNull(NULL_REF));
        return Ok(());
    }
    let row = l.classes.load("[Ljava/lang/annotation/Annotation;")?;
    for marker in added {
        let name = marker
            .descriptor
            .strip_prefix('L')
            .and_then(|s| s.strip_suffix(';'))
            .context("invalid CDI annotation descriptor")?;
        let ty = l.classes.load(name)?;
        let mut instances = std::mem::take(&mut l.annotation_instances);
        let emitted = instances.emit_instance(ty, marker, l, c);
        l.annotation_instances = instances;
        emitted?;
    }
    c.push(W::ArrayNewFixed {
        array_type_index: row,
        array_size: added.len() as u32,
    });
    Ok(())
}

fn bean_id<R: Read + Seek>(
    class: u32,
    producer: Option<&MethodRef>,
    synthetic: Option<usize>,
    l: &mut Linker<R>,
) -> u32 {
    // IDs describe declarations, independent of the injection site's type,
    // decorator chain, and the order in which factories are linked.
    let identifier = if let Some(member) = producer {
        format!(
            "unjw:producer:{}#{}:{}",
            member.class, member.name, member.descriptor
        )
    } else if let Some(index) = synthetic {
        format!("unjw:synthetic:{}:{index}", l.classes.name(class))
    } else {
        format!("unjw:class:{}", l.classes.name(class))
    };
    l.string_literal(&identifier.encode_utf16().collect::<Vec<_>>())
        .1
}

// Bean<T> identifies the declaration currently being constructed. Looking
// up T by type would be ambiguous for qualified producers of the same type.
fn self_metadata<R: Read + Seek>(
    bean: &Bean,
    arguments: &[Argument],
    archive: i32,
    l: &mut Linker<R>,
) -> Result<Vec<W<'static>>> {
    use crate::wasm::bytecode::cdi::spi::{Class as S, call};
    let [Argument::Exact(requested)] = arguments else {
        bail!("Bean injection requires the exact declaring bean type");
    };
    let expected = if let Some(member) = &bean.producer {
        let owner = l.classes.load(&member.class)?;
        let (_, signature) = producer::metadata(owner, member, l)?;
        let signature = signature.as_deref().unwrap_or(&member.descriptor);
        signatures::method(signature)
            .context("invalid CDI producer signature")?
            .result
    } else {
        Type::Class {
            name: l.classes.name(bean.class).to_owned(),
            arguments: bean.arguments.to_vec(),
            owner: None,
        }
    };
    ensure!(
        requested == &expected,
        "Bean injection requires the exact declaring bean type"
    );
    let id = bean_id(bean.class, bean.producer.as_ref(), bean.synthetic, l);
    // Use the manager's canonical descriptor for all instances and sites.
    // Its factory remains lazy, including when T has a Bean<T> constructor.
    let mut code = vec![W::Drop];
    code.extend(manager_reference(archive, l));
    code.extend([
        W::Call(id),
        call(S::BeanManager, "getPassivationCapableBean", l)?,
        W::I32Const(archive),
        W::StructNew(l.builtin_instance(Builtin::Cdi(
            crate::wasm::bytecode::cdi::Class::BeanMetadata,
        ))),
    ]);
    Ok(code)
}

// Both Instance handles and event injection points expose the declaring Bean.
fn bean_descriptor<R: Read + Seek>(
    bean: &Bean,
    request: Option<&Request>,
    rank: selection::Rank,
    interception: Option<(&[RuntimeAnnotation], u32)>,
    l: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<u32> {
    use crate::wasm::bytecode::{cdi::Class as C, lambda};
    let provider = l.classes.load("java/util/function/Function")?;
    let array = l.classes.load("[Ljava/lang/Object;")?;
    let class = bean.class;
    let producer = &bean.producer;
    let synthetic = bean.synthetic;
    let index = l
        .points
        .register(class, producer.clone(), bean.arguments.to_vec());
    let mut attributes = Vec::new();
    let (predicate, types) = qualifiers::predicate(
        class,
        producer.as_ref(),
        synthetic,
        array,
        &mut attributes,
        l,
    )?;
    let identifier = bean_id(class, producer.as_ref(), synthetic, l);
    let declaring_class = match producer {
        Some(member) => l.classes.load(&member.class)?,
        None => class,
    };
    let bean = match request {
        Some(_) => decorator::wrap(bean.clone(), l)?,
        None => bean.clone(),
    };
    let function = l.provider_target(bean.clone());
    let reference = decorator::reference_type(&bean, l)?;
    let closure = lambda::bean_provider(provider, reference, function, true, l);
    let custom = bean.custom_scope(l)?;
    let scope = if let Some(scope) = custom {
        scope.class
    } else {
        let scope_name = bean.scope(l)?.name();
        l.classes.load(scope_name)?
    };
    code.extend([
        W::LocalGet(0),
        W::StructNew(closure),
        W::I32Const(2),
        W::ArrayNewDefault(array),
        W::Call(l.class_mirror(declaring_class).1),
        W::Call(l.class_mirror(scope).1),
    ]);
    code.extend(attributes);
    code.extend([
        W::I32Const(index),
        W::RefNull(NULL_REF),
        W::I32Const(types),
    ]);
    if producer.is_none() && synthetic.is_none()
        && let Some(&slot) = l.bean_discovery.portable_priorities.get(&class)
    {
        code.extend([W::GlobalGet(slot), W::I64ExtendI32S]);
    } else {
        code.push(W::I64Const(match rank {
            selection::Rank::Ordinary => i64::MIN,
            selection::Rank::Xml => i64::MAX,
            selection::Rank::Alternative(priority) => i64::from(priority),
        }));
    }
    code.extend([
        W::I32Const(l.context_id(&bean)),
        W::Call(identifier),
    ]);
    let descriptor = if let Some((bindings, mask)) = interception {
        emit_annotations(bindings, l, code)?;
        crate::wasm::bytecode::cdi::points::set(class, l, code)?;
        code.extend([W::I32Const(mask as i32), W::RefI31]);
        C::InterceptorDescriptor
    } else {
        if synthetic.is_none()
            && event::observes_factory(declaring_class, producer.as_ref().map(|_| class), l)?
        {
            let binding = l.builtin_instance(Builtin::Cdi(C::FactoryBinding));
            let slot = if let Some(&slot) = l.bean_discovery.factory_bindings.get(&identifier) {
                slot
            } else {
                let slot = l.global(Value::Ref(binding));
                l.bean_discovery.factory_bindings.insert(identifier, slot);
                slot
            };
            code.extend([
                W::GlobalGet(slot),
                W::RefIsNull,
                W::If(BlockType::Empty),
                W::StructNewDefault(binding),
                W::GlobalSet(slot),
                W::End,
                W::GlobalGet(slot),
            ]);
        } else {
            code.push(W::RefNull(NULL_REF));
        }
        if bean.origin.is_some() {
            code.extend([W::I32Const(1), W::RefI31]);
        } else {
            code.push(W::RefNull(NULL_REF));
        }
        if let Some(scope) = custom {
            let archive = request.map_or(0, |key| key.archive);
            code.extend(manager_reference(archive, l));
            if scope.normal {
                validate_proxy(&bean, l)?;
                let proxy = l.extension_client(bean.class, identifier, archive, producer.is_some());
                code.extend([W::RefNull(NULL_REF), W::RefNull(NULL_REF), W::Call(proxy)]);
            } else {
                code.push(W::RefNull(NULL_REF));
            }
        } else {
            code.extend([W::RefNull(NULL_REF), W::RefNull(NULL_REF)]);
        }
        C::BeanDescriptor
    };
    code.push(W::StructNew(l.builtin_instance(Builtin::Cdi(descriptor))));
    Ok(predicate)
}

fn event_descriptor<R: Read + Seek>(
    bean: &Bean,
    l: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let rank = selection::rank(bean.class, OBJECT, l)?.unwrap_or(selection::Rank::Ordinary);
    bean_descriptor(bean, None, rank, None, l, code)?;
    Ok(())
}

pub(in crate::wasm::bytecode) fn manager_lookup<R: Read + Seek>(
    event: bool,
    l: &mut Linker<R>,
) -> Result<Vec<W<'static>>> {
    if event {
        let payload = Argument::Exact(Type::Class {
            name: "java/lang/Object".into(),
            arguments: vec![],
            owner: None,
        });
        let site = l.event_points.manager();
        event::inject(&[payload], &Qualifiers::read(&[], l)?, &[], site, l)
    } else {
        selection::discover(l)?;
        let mut code = vec![W::Drop];
        let manager =
            l.builtin_instance(Builtin::Cdi(crate::wasm::bytecode::cdi::Class::CdiManager));
        for archive in manager_archives(l) {
            if archive != 0 {
                crate::wasm::bytecode::documents::field(manager, 0, 0, &mut code);
                code.extend([W::I32Const(archive), W::I32Eq, W::If(BlockType::Empty)]);
            }
            code.push(W::LocalGet(0));
            code.extend(cdi_instance(archive, l)?);
            if archive != 0 {
                code.extend([W::Return, W::End]);
            }
        }
        Ok(code)
    }
}

// BeanManager and synthetic factories enumerate CDI beans only. The
// standalone @Inject fallback would turn every constructible class on the
// classpath into a bean, even for methods linked only by reflection.
fn cdi_instance<R: Read + Seek>(archive: i32, l: &mut Linker<R>) -> Result<Vec<W<'static>>> {
    let key = Request {
        archive,
        ty: OBJECT,
        qualifiers: Qualifiers::any(),
        arguments: vec![],
    };
    let candidates = if l.bean_discovery.active {
        selection::ranked(&key, l)?
    } else {
        Vec::new()
    };
    instance_for(key, candidates, &[], None, l)
}

fn instance_for<R: Read + Seek>(
    key: Request,
    candidates: Vec<(selection::Rank, selection::Candidate)>,
    annotations: &[RuntimeAnnotation],
    origin: Option<(&InjectionSite<'_>, &Type)>,
    l: &mut Linker<R>,
) -> Result<Vec<W<'static>>> {
    use crate::wasm::bytecode::cdi::Class as C;
    let ty = key.ty;
    let arguments = &key.arguments;
    let array = l.classes.load("[Ljava/lang/Object;")?;
    let view = l.builtin_instance(Builtin::Cdi(C::View));
    let mut code = vec![W::Drop];
    let count = candidates.len();
    let mut dynamic = false;
    let mut previous = None;
    let best = candidates.first().map(|(rank, _)| *rank);
    let mut group = 0;
    let mut winners = 0;
    for (rank, (class, producer, synthetic)) in candidates {
        // Dense group numbers preserve ties and the entire signed priority
        // range without storing boxed integers in the candidate array.
        if previous != Some(rank) {
            group += 1;
            previous = Some(rank);
        }
        if best.is_some_and(|top| top.ties(rank)) {
            winners += 1;
        }
        let arguments = if class == ty && producer.is_none() {
            arguments.clone()
        } else {
            vec![]
        };
        let mut bean = Bean {
            class,
            producer,
            synthetic,
            arguments: arguments.into(),
            origin: None,
            delegate: None,
        };
        if let Some((site, payload)) = origin {
            bean.bind_origin(site, Some(payload), annotations, l)?;
        } else if bean.synthetic.is_none()
            && bean.needs_origin(l)
            && bean.scope(l)? == BeanScope::Dependent
        {
            // A manager descriptor can be reused with unrelated caller sites.
            bean.origin = Some(Origin::Caller);
        }
        let gate = linker_gate(&bean, l);
        if let Some(global) = gate {
            dynamic = true;
            code.extend([W::GlobalGet(global), W::If(BlockType::Result(PAYLOAD))]);
        }
        let predicate = bean_descriptor(&bean, Some(&key), rank, None, l, &mut code)?;
        code.extend([
            W::Call(l.class_mirror(class).1),
            W::StructNew(predicate),
            W::I32Const(match rank {
                selection::Rank::Ordinary => 0x3fff_ffff,
                selection::Rank::Xml => 0,
                selection::Rank::Alternative(_) => group,
            }),
            W::RefI31,
            W::ArrayNewFixed {
                array_type_index: array,
                array_size: 4,
            },
        ]);
        if gate.is_some() {
            code.extend([W::Else, W::RefNull(NULL_REF), W::End]);
        }
    }
    code.extend([
        W::ArrayNewFixed {
            array_type_index: array,
            array_size: count as u32,
        },
        W::I32Const(winners),
        W::I32Const(count as i32),
    ]);
    let row = l.classes.load("[Ljava/lang/annotation/Annotation;")?;
    let markers = expand_repeatable(annotations, l)?;
    qualifiers::point_annotations(&key.qualifiers, &markers, false, row, l, &mut code)?;
    code.extend([
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::StructNew(view),
    ]);
    if dynamic {
        let compact = MethodRef {
            class: C::View.name().into(),
            name: "unjwActiveBeans".into(),
            descriptor: "()Ljava/lang/Object;".into(),
        };
        code.push(W::Call(l.special_call(view, &compact, false)?.0));
    }
    Ok(code)
}

fn linker_gate<R: Read + Seek>(bean: &Bean, l: &Linker<R>) -> Option<u32> {
    if bean.producer.is_some() || bean.synthetic.is_some() {
        return None;
    }
    l.bean_discovery.portable_enabled.get(&bean.class).copied()
}

fn resolve<R: Read + Seek>(
    ty: u32,
    arguments: &[Argument],
    qualifier: Qualifiers,
    archive: i32,
    deferred: bool,
    linker: &mut Linker<R>,
) -> Result<Option<Bean>> {
    let key = Request {
        archive,
        ty,
        qualifiers: qualifier,
        arguments: arguments.to_vec(),
    };
    if let Some(bean) = linker.bean_bindings.get(&key) {
        return Ok(Some(bean.clone()));
    }
    let Some((class, producer, synthetic)) = selection::select(&key, deferred, linker)? else {
        return Ok(None);
    };
    let actual = if producer.is_none() && class == ty {
        arguments
    } else {
        &[]
    };
    if !actual.is_empty() {
        let parameters = linker
            .classes
            .file(class)
            .and_then(|f| f.signature.as_deref().and_then(signatures::class))
            .map_or(0, |s| s.parameters.len());
        ensure!(
            parameters == actual.len() && actual.iter().all(|a| matches!(a, Argument::Exact(_))),
            "invalid type arguments for {}",
            linker.classes.name(class)
        );
    }
    let bean = Bean {
        class,
        producer,
        synthetic,
        arguments: actual.into(),
        origin: None,
        delegate: None,
    };
    let bean = decorator::wrap(bean, linker)?;
    linker.bean_bindings.insert(key, bean.clone());
    Ok(Some(bean))
}

pub(in crate::wasm::bytecode) fn build<R: Read + Seek>(
    bean: Bean,
    linker: &mut Linker<R>,
) -> Result<u32> {
    if let Some(factory) = linker.bean_factory(&bean) {
        return Ok(factory);
    }
    ensure!(
        !linker.bean_path.contains(&bean),
        "circular injection for {}",
        linker.classes.name(bean.class)
    );
    linker.bean_path.push(bean.clone());
    let result = if let Some(index) = bean.synthetic {
        synthetic::factory(bean, index, linker)
    } else if let Some(member) = bean.producer.clone() {
        producer::factory(bean, &member, linker)
            .with_context(|| format!("linking producer {}.{}", member.class, member.name))
    } else if validation::supported(bean.class, linker) {
        validation::factory(bean, linker)
    } else {
        factory(bean, linker)
    };
    linker.bean_path.pop();
    result
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::wasm::bytecode) enum BeanScope {
    Dependent,
    Singleton,
    Application,
    Session,
    Conversation,
    Request,
}

impl Bean {
    pub(in crate::wasm::bytecode) fn decoration_key(&self) -> Self {
        let mut key = self.clone();
        key.origin = None;
        key
    }

    // A decorator belongs to the contextual instance of its underlying bean.
    // Keep wrapper state and destruction callbacks in the same context.
    fn scope<R: Read + Seek>(&self, linker: &mut Linker<R>) -> Result<BeanScope> {
        let mut base = self;
        while let Some(delegate) = &base.delegate {
            base = delegate;
        }
        if let Some(index) = base.synthetic {
            return Ok(linker.bean_discovery.synthetic[index].scope);
        }
        match &base.producer {
            Some(member) => producer::scope(member, linker),
            None if validation::supported(base.class, linker) => Ok(BeanScope::Application),
            None => bean_scope(base.class, linker),
        }
    }
}

// Custom scopes delegate storage to the registered Context. A normal scope
// also needs a client proxy, separate from the Contextual.create factory.
#[derive(Clone, Copy)]
struct CustomScope {
    class: u32,
    normal: bool,
    passivating: bool,
}

impl Bean {
    fn passivating_dependency<R: Read + Seek>(
        &self,
        l: &mut Linker<R>,
    ) -> Result<Option<&'static str>> {
        if self.custom_scope(l)?.is_some_and(|scope| scope.passivating) {
            return Ok(Some("passivating dependency"));
        }
        Ok(self.scope(l)?.passivating_dependency())
    }

    pub(in crate::wasm::bytecode) fn passivation_id<R: Read + Seek>(
        &self,
        l: &mut Linker<R>,
    ) -> u32 {
        if let Some(delegate) = &self.delegate {
            return delegate.passivation_id(l);
        }
        bean_id(self.class, self.producer.as_ref(), self.synthetic, l)
    }

    fn custom_scope<R: Read + Seek>(&self, l: &mut Linker<R>) -> Result<Option<CustomScope>> {
        if !l.bean_discovery.active || self.synthetic.is_some() {
            return Ok(None);
        }
        if let Some(delegate) = &self.delegate {
            return delegate.custom_scope(l);
        }
        let annotations = if let Some(member) = &self.producer {
            let class = l.classes.load(&member.class)?;
            let file = l.classes.file(class).context("missing producer class")?;
            l.bean_discovery
                .member_annotations(class, &file, &member.name, &member.descriptor)?
        } else {
            let Some(file) = l.classes.file(self.class) else {
                return Ok(None);
            };
            l.bean_discovery.annotations(self.class, &file, |_| true)?
        };
        let mut scope = None;
        let mut builtin = false;
        for annotation in annotations {
            if BeanScope::from_descriptor(&annotation.descriptor).is_some() {
                builtin = true;
                continue;
            }
            let Some(name) = annotation
                .descriptor
                .strip_prefix('L')
                .and_then(|s| s.strip_suffix(';'))
            else {
                continue;
            };
            if Builtin::by_name(name).is_some() {
                continue;
            }
            if let Some(&(normal, passivating)) =
                l.bean_discovery.portable_scopes.get(&annotation.descriptor)
            {
                ensure!(scope.is_none(), "conflicting custom bean scopes");
                scope = Some(CustomScope {
                    class: l.classes.load(name)?,
                    normal,
                    passivating,
                });
                continue;
            }
            let meta = l.classes.classpath_annotations(name)?;
            for marker in meta.iter().chain(l.bean_discovery.meta(name)) {
                let normal = match marker.descriptor.as_str() {
                    "Ljakarta/inject/Scope;" => false,
                    "Ljakarta/enterprise/context/NormalScope;" => true,
                    _ => continue,
                };
                ensure!(scope.is_none(), "conflicting custom bean scopes");
                scope = Some(CustomScope {
                    class: l.classes.load(name)?,
                    normal,
                    passivating: normal
                        && matches!(
                            marker.elements.get("passivating"),
                            Some(AnnotationValue::Boolean(true))
                        ),
                });
            }
        }
        ensure!(!builtin || scope.is_none(), "conflicting injection scopes");
        Ok(scope)
    }
}

impl BeanScope {
    pub(in crate::wasm::bytecode) fn name(self) -> &'static str {
        match self {
            Self::Dependent => "jakarta/enterprise/context/Dependent",
            Self::Request => "jakarta/enterprise/context/RequestScoped",
            Self::Session => "jakarta/enterprise/context/SessionScoped",
            Self::Conversation => "jakarta/enterprise/context/ConversationScoped",
            Self::Application => "jakarta/enterprise/context/ApplicationScoped",
            Self::Singleton => "jakarta/inject/Singleton",
        }
    }

    fn passivating_dependency(self) -> Option<&'static str> {
        match self {
            Self::Session => Some("session dependency"),
            Self::Conversation => Some("conversation dependency"),
            _ => None,
        }
    }

    fn from_descriptor(descriptor: &str) -> Option<Self> {
        Some(match descriptor {
            "Ljakarta/inject/Singleton;" => Self::Singleton,
            "Ljakarta/enterprise/context/Dependent;" => Self::Dependent,
            "Ljakarta/enterprise/context/ApplicationScoped;" => Self::Application,
            "Ljakarta/enterprise/context/SessionScoped;" => Self::Session,
            "Ljakarta/enterprise/context/ConversationScoped;" => Self::Conversation,
            "Ljakarta/enterprise/context/RequestScoped;" => Self::Request,
            _ => return None,
        })
    }
}

// The nearest explicit scope replaces all superclass scopes. Of the
// supported scopes, only jakarta.inject.Singleton lacks @Inherited.
fn bean_scope<R: Read + Seek>(class: u32, linker: &mut Linker<R>) -> Result<BeanScope> {
    let mut current = Some(class);
    while let Some(owner) = current {
        let Some(file) = linker.classes.file(owner) else {
            break;
        };
        let annotations = linker
            .bean_discovery
            .annotations(owner, &file, |d| BeanScope::from_descriptor(d).is_some())?;
        ensure!(
            annotations.len() <= 1,
            "conflicting injection scopes on {}",
            linker.classes.name(owner)
        );
        if let Some(scope) = annotations
            .first()
            .and_then(|a| BeanScope::from_descriptor(&a.descriptor))
        {
            return Ok(if scope == BeanScope::Singleton && owner != class {
                BeanScope::Dependent
            } else {
                scope
            });
        }
        current = linker.classes.parent(owner);
    }
    selection::default_scope(class, linker)
}

fn require_serializable<R: Read + Seek>(
    class: u32,
    kind: &str,
    linker: &mut Linker<R>,
) -> Result<()> {
    let serializable = linker.classes.load_builtin(Builtin::Serializable);
    ensure!(
        linker.classes.is_assignable(class, serializable),
        "{kind} {} must implement java.io.Serializable",
        linker.classes.name(class)
    );
    Ok(())
}

fn client_proxy<R: Read + Seek>(
    bean: &Bean,
    scope: BeanScope,
    linker: &mut Linker<R>,
) -> Result<Option<(u32, u32, u32)>> {
    if matches!(scope, BeanScope::Dependent | BeanScope::Singleton) {
        return Ok(None);
    }
    validate_proxy(bean, linker)?;
    Ok(Some(
        linker.client_proxy(bean, decorator::client_type(bean, scope)),
    ))
}

fn validate_proxy<R: Read + Seek>(bean: &Bean, linker: &Linker<R>) -> Result<()> {
    let name = linker.classes.name(bean.class);
    ensure!(
        linker.classes.access(bean.class) & FINAL == 0 && !name.starts_with('['),
        "final normal-scoped bean {name}"
    );
    if let Some(file) = linker.classes.file(bean.class) {
        ensure!(
            !file
                .methods
                .iter()
                .any(|m| m.access & (FINAL | STATIC | PRIVATE) == FINAL),
            "final method on normal-scoped bean {name}"
        );
    }
    Ok(())
}

fn factory<R: Read + Seek>(bean: Bean, linker: &mut Linker<R>) -> Result<u32> {
    let class = bean.class;
    let name = linker.classes.name(class).to_owned();
    let file = linker
        .classes
        .file(class)
        .with_context(|| format!("missing injectable class {name}"))?;
    let direct = linker.direct_bean(&bean);
    let continuation = bean
        .delegate
        .as_deref()
        .and_then(|target| linker.direct_bean(target))
        .and_then(|plan| {
            plan.layers
                .iter()
                .find(|layer| layer.decorator == class)
                .map(|layer| layer.forwarder)
        });
    let scope = if continuation.is_some() {
        BeanScope::Dependent
    } else {
        bean.scope(linker)?
    };
    let session = scope == BeanScope::Session;
    let passivating = bean.passivating_dependency(linker)?;
    match scope {
        BeanScope::Session => require_serializable(class, "session bean", linker)?,
        BeanScope::Conversation => require_serializable(class, "conversation bean", linker)?,
        _ if passivating.is_some() => require_serializable(class, "passivating bean", linker)?,
        _ => {}
    }
    let proxy = client_proxy(&bean, scope, linker)?;
    let mut selected = None;
    let mut default = None;
    for m in file.methods.iter().filter(|m| m.name == CONSTRUCTOR) {
        if injected(&linker.bean_discovery.member_annotations(
            class,
            &file,
            &m.name,
            &m.descriptor,
        )?) {
            ensure!(
                selected.is_none(),
                "multiple injectable constructors on {name}"
            );
            selected = Some(m);
        }
        if m.descriptor == "()V" {
            default = Some(m);
        }
    }
    let constructor = selected
        .or(default)
        .with_context(|| format!("missing injectable constructor for {name}"))?;
    let concrete = if let Some(plan) = &direct {
        linker.reflect_allocate(plan.class)?;
        plan.class
    } else if bean.delegate.is_some()
        && let Some(subclass) = linker.decorator_class(class)
    {
        linker.reflect_allocate(subclass)?;
        subclass
    } else {
        linker.allocate(class, &name)?
    };
    let target = MethodRef {
        class: name,
        name: CONSTRUCTOR.into(),
        descriptor: constructor.descriptor.clone(),
    };
    let init = linker
        .construct(class, &target, class, class)?
        .context("missing constructor body")?;
    let interceptors = interceptor::around_invoke(class, &target, linker)?;
    let mut lifecycle = lifecycle::Callbacks::link(class, &bean.arguments, None, linker)?;
    let mut callbacks = lifecycle.destruction_methods();
    // Never attach a partially initialized bean's dependencies to the
    // caller. A failed Provider.get() must leave earlier results intact.
    let owns_dependencies = direct.is_some()
        || !interceptors.is_empty()
        || constructor.descriptor != "()V"
        || lifecycle.has_pre_destroy();
    let (implementation, attach, constructor_wrapper) = linker.intercepted_bean(
        concrete,
        proxy.map(|p| p.0),
        interceptors,
        (&target, init),
        &mut lifecycle.post,
        &mut callbacks,
    )?;
    let mut code = Vec::new();
    let params = injection_call(
        class,
        &target,
        constructor.signature.as_deref(),
        &generics::Bindings::for_owner(class, &bean.arguments, class, linker)?,
        constructor_wrapper.unwrap_or(init),
        passivating,
        linker,
    )?;
    let storage = Storage::new(scope, class, 2, 4, linker)?;
    if let Some(test) = event::presence(&storage) {
        linker.bean_discovery.observer_presence.insert(class, test);
    }
    storage.lookup(&mut code, &[]);
    let replaced = event::observes_factory(class, None, linker)?;
    if replaced {
        let slot = targets::slot(class, linker);
        callbacks = targets::dispatch(class, slot, callbacks, linker, &mut code)?;
    }
    code.extend([
        W::Call(linker.initialize(class)),
        linker.new_object(implementation),
        W::LocalSet(2),
    ]);
    if let Some(forwarder) = continuation {
        code.extend([
            W::LocalGet(2),
            W::RefCastNonNull(HeapType::Concrete(concrete)),
            W::LocalGet(0),
            W::StructNew(forwarder),
            W::StructSet {
                struct_type_index: concrete,
                field_index: linker.classes.field_index(concrete, 0),
            },
        ]);
    }
    let mut decorate = Vec::new();
    if let Some(plan) = direct {
        linker.direct_implementation(implementation, &plan);
        // An initializer can already invoke its delegate. Construct the
        // innermost layer first and keep every layer owned by the real bean.
        for (index, layer) in plan.layers.iter().enumerate().rev() {
            let wrapper = Bean {
                class: layer.decorator,
                arguments: Default::default(),
                producer: None,
                synthetic: None,
                origin: None,
                delegate: Some(Box::new(bean.clone())),
            };
            decorate.extend([
                W::LocalGet(2),
                W::RefCastNonNull(HeapType::Concrete(concrete)),
                W::LocalGet(2),
                W::RefNull(NULL_REF),
                W::Call(build(wrapper, linker)?),
                W::StructSet {
                    struct_type_index: concrete,
                    field_index: linker.classes.field_index(concrete, index),
                },
            ]);
        }
    }
    // A constructor interceptor needs its instance before the chain starts.
    // Ordinary interceptors keep their existing post-construction timing.
    let (before, after) = if constructor_wrapper.is_some() {
        (attach, Vec::new())
    } else {
        (Vec::new(), attach)
    };
    let init = before
        .into_iter()
        .chain(std::iter::once(W::LocalGet(2)))
        .chain(bind_owner(&params, 2))
        .chain(after)
        .chain(decorate)
        .chain(lifecycle.post_construct(2));
    if owns_dependencies {
        let mut rollback = vec![W::LocalSet(3)];
        preserve_failure(
            [W::LocalGet(2), W::Call(linker.dependents()?.release)],
            &mut rollback,
        );
        rollback.extend([W::LocalGet(3), W::Throw(TAG)]);
        run_and_catch(init, rollback, &mut code);
    } else {
        code.extend(init);
    }
    if replaced {
        code.push(W::End);
    }
    if scope == BeanScope::Dependent && (owns_dependencies || replaced) {
        if bean.origin.is_some() {
            lookup::restore_queue(linker, &mut code);
        }
        linker
            .dependents()?
            .register(class, callbacks, 2, &mut code);
    } else {
        storage.publish(
            &bean,
            &[],
            callbacks,
            proxy.map(|(_, _, global)| global),
            linker,
            &mut code,
        )?;
    }
    code.extend([W::LocalGet(2), W::End]);
    let locals = [PAYLOAD; 2]
        .into_iter()
        .chain(session.then_some(ValType::I64));
    if let Some((proxy_class, _, _)) = proxy
        && decorator::client_type(&bean, scope) != class
    {
        let (site, _) = decorator::delegate(class, linker)?;
        let next = bean
            .delegate
            .as_deref()
            .context("missing decorator delegate")?;
        let factory = linker
            .bean_factory(next)
            .context("missing delegate factory")?;
        linker.register_decorated_client(proxy_class, site.ty, factory);
    }
    let actual = linker.register_bean_factory(bean, Body::new(locals, code));
    if let Some((proxy_class, get_proxy, _)) = proxy {
        // Abstract decorator methods live on the generated contextual
        // instance, not on the declared parent of the normal-scope proxy.
        linker
            .client_factories
            .insert(proxy_class, (actual, concrete != class));
        Ok(get_proxy)
    } else {
        Ok(actual)
    }
}

/// Injection snippets refer to the lifetime owner as local zero.
pub(super) fn bind_owner(ops: &[W<'static>], owner: u32) -> impl Iterator<Item = W<'static>> {
    ops.iter().map(move |op| match op {
        W::LocalGet(0) => W::LocalGet(owner),
        _ => op.clone(),
    })
}

pub(in crate::wasm::bytecode) fn release_request(
    callbacks: &[Vec<u32>],
    dependents: Option<&Dependents>,
) -> (Signature, Body) {
    let mut code = Vec::new();
    for (slot, methods) in callbacks.iter().enumerate() {
        if methods.is_empty() {
            continue;
        }
        code.extend([
            W::LocalGet(1),
            W::I32Const(slot as i32),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        for &method in methods {
            remember_failure_at([W::LocalGet(0), W::Call(method)], 2, 3, &mut code);
        }
        code.push(W::End);
    }
    if !callbacks.is_empty()
        && let Some(dependents) = dependents
    {
        remember_failure_at(
            [W::LocalGet(0), W::Call(dependents.release)],
            2,
            3,
            &mut code,
        );
    }
    code.extend([
        W::LocalGet(2),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(2),
        W::Throw(TAG),
        W::End,
        W::End,
    ]);
    (
        Signature {
            params: vec![Value::Ref(OBJECT), Value::Int],
            result: None,
        },
        Body::new([PAYLOAD; 2], code),
    )
}
