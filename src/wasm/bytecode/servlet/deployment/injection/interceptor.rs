//! Deployment metadata for enabled CDI interceptors.
use super::*;
pub(in crate::wasm::bytecode) mod resolution;
use std::collections::HashSet;
use std::rc::Rc;

pub(super) const INTERCEPTOR: &str = "Ljakarta/interceptor/Interceptor;";
const BINDING: &str = "Ljakarta/interceptor/InterceptorBinding;";

pub(in crate::wasm::bytecode) fn registration_interceptors<R: Read + Seek>(
    linker: &mut Linker<R>,
    types: &[String],
) -> Result<Vec<(RegistrationBean, u32, Vec<String>)>> {
    selection::discover(linker)?;
    let filters = types
        .iter()
        .map(|ty| linker.classes.load(ty))
        .collect::<Result<Vec<_>>>()?;
    Ok(enabled(linker, Some(&filters))?
        .into_iter()
        .map(|entry| {
            let names = entry
                .bindings
                .iter()
                .map(|binding| {
                    binding.descriptor[1..binding.descriptor.len() - 1].replace('/', ".")
                })
                .collect();
            (entry.bean, entry.mask, names)
        })
        .collect())
}

struct Interceptor {
    class: u32,
    bean: RegistrationBean,
    bindings: Vec<RuntimeAnnotation>,
    mask: u32,
    callbacks: Vec<Callback>,
}

// Both registration and invocation use the same enabled classes, bindings
// and callback discovery, including overrides and beans.xml ordering.
fn enabled<R: Read + Seek>(
    linker: &mut Linker<R>,
    filters: Option<&[u32]>,
) -> Result<Vec<Interceptor>> {
    let mut result = Vec::new();
    for name in linker.bean_discovery.interceptors.clone() {
        let class = linker.classes.load(&name)?;
        let unit = linker.classes.archive_unit(class);
        if linker.bean_discovery.excluded(class, unit)
            || linker.classes.access(class) & (ABSTRACT | INTERFACE) != 0
            || filters.is_some_and(|types| {
                !types
                    .iter()
                    .any(|&ty| linker.classes.is_assignable(class, ty))
            })
        {
            continue;
        }
        let file = linker
            .classes
            .file(class)
            .context("missing interceptor class")?;
        let annotations = linker.bean_discovery.annotations(class, &file, |_| true)?;
        if !Qualifiers::included(class, &annotations, linker)? {
            continue;
        }
        let bean = registration::bean(linker, class, selection::Rank::Ordinary, None)?;
        let order = if let Some(priority) = bean.priority {
            (0, i64::from(priority))
        } else if let Some(index) = unit
            .and_then(|u| linker.bean_discovery.xml_interceptors.get(&u))
            .and_then(|list| list.iter().position(|n| *n == name))
        {
            (1, index as i64)
        } else {
            continue;
        };
        let (mask, callbacks) = interception_types(class, linker)?;
        let bindings = bindings(&annotations, linker)?;
        result.push((
            order,
            Interceptor {
                class,
                bean,
                mask,
                callbacks,
                bindings,
            },
        ));
    }
    result.sort_by_key(|entry| entry.0);
    Ok(result.into_iter().map(|(_, item)| item).collect())
}

#[derive(Clone, Copy, Eq, PartialEq, Debug, Hash)]
pub(in crate::wasm::bytecode) enum Lifecycle {
    AroundConstruct,
    PostConstruct,
    PreDestroy,
}

struct Callback {
    bit: u32,
    method: MethodRef,
    lifecycle: Option<Lifecycle>,
}

// The bit positions correspond to the SPI InterceptionType enum constants.
fn interception_types<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
) -> Result<(u32, Vec<Callback>)> {
    let mut callbacks = Vec::new();
    let mut owner = Some(class);
    let mut overridden = HashSet::new();
    let mut mask = 0;
    while let Some(id) = owner {
        owner = linker.classes.parent(id);
        let Some(file) = linker.classes.file(id) else {
            break;
        };
        let mut declared = 0;
        for method in &file.methods {
            if method.name == CONSTRUCTOR {
                continue;
            }
            if method.access & (PRIVATE | STATIC) == 0
                && !overridden.insert((method.name.clone(), method.descriptor.clone()))
            {
                continue;
            }
            for annotation in linker.bean_discovery.member_annotations(
                class,
                &file,
                &method.name,
                &method.descriptor,
            )? {
                let (bit, lifecycle) = match annotation.descriptor.as_str() {
                    // Zero-argument lifecycle callbacks belong to the interceptor
                    // instance itself, not to the target bean's interception chain.
                    "Ljakarta/annotation/PostConstruct;" | "Ljakarta/annotation/PreDestroy;"
                        if method.descriptor == "()V" =>
                    {
                        continue;
                    }
                    "Ljakarta/interceptor/AroundInvoke;" => (1 << 0, None),
                    "Ljakarta/interceptor/AroundConstruct;" => {
                        (1 << 2, Some(Lifecycle::AroundConstruct))
                    }
                    "Ljakarta/annotation/PostConstruct;" => {
                        (1 << 3, Some(Lifecycle::PostConstruct))
                    }
                    "Ljakarta/annotation/PreDestroy;" => (1 << 4, Some(Lifecycle::PreDestroy)),
                    "Ljakarta/interceptor/AroundTimeout;" => (1 << 1, None),
                    "Ljakarta/ejb/PrePassivate;" => (1 << 5, None),
                    "Ljakarta/ejb/PostActivate;" => (1 << 6, None),
                    _ => continue,
                };
                ensure!(
                    method.access & (STATIC | ABSTRACT | FINAL) == 0
                        && (method.descriptor
                            == "(Ljakarta/interceptor/InvocationContext;)Ljava/lang/Object;"
                            || bit >= 1 << 2
                                && method.descriptor
                                    == "(Ljakarta/interceptor/InvocationContext;)V"),
                    "invalid {} interceptor method {}.{}{}",
                    annotation.descriptor,
                    file.name,
                    method.name,
                    method.descriptor
                );
                ensure!(
                    declared & bit == 0,
                    "duplicate {} interceptor method in {}",
                    annotation.descriptor,
                    file.name
                );
                declared |= bit;
                mask |= bit;
                callbacks.push(Callback {
                    bit,
                    method: MethodRef {
                        class: file.name.clone(),
                        name: method.name.clone(),
                        descriptor: method.descriptor.clone(),
                    },
                    lifecycle,
                });
            }
        }
    }
    // Within an interceptor hierarchy, superclass callbacks run first.
    callbacks.reverse();
    Ok((mask, callbacks))
}

// Bindings may be composed from other bindings or supplied by stereotypes
// and build-compatible extensions. Visit each annotation type only once.
fn bindings<R: Read + Seek>(
    annotations: &[RuntimeAnnotation],
    linker: &mut Linker<R>,
) -> Result<Vec<RuntimeAnnotation>> {
    if annotations.is_empty() {
        return Ok(Vec::new());
    }
    let mut pending = selection::stereotypes(annotations, linker)?;
    pending.extend_from_slice(annotations);
    let mut pending = expand_repeatable(&pending, linker)?;
    let mut repeatable = HashSet::new();
    let mut seen = HashSet::new();
    let mut result = Vec::new();
    'next: while let Some(annotation) = pending.pop() {
        let Some(name) = annotation
            .descriptor
            .strip_prefix('L')
            .and_then(|d| d.strip_suffix(';'))
        else {
            continue;
        };
        if seen.insert(name.to_owned()) {
            let mut meta = linker.classes.classpath_annotations(name)?;
            meta.extend_from_slice(linker.bean_discovery.meta(name));
            if !meta.iter().any(|a| a.descriptor == BINDING) {
                continue;
            }
            if meta.iter().any(|a| a.descriptor == REPEATABLE) {
                repeatable.insert(name.to_owned());
            }
            pending.extend(expand_repeatable(&meta, linker)?);
        } else {
            if !repeatable.contains(name) {
                continue;
            }
            // Set equality includes @Nonbinding values even though matching does not.
            for prior in &result {
                if qualifiers::annotation_equals(prior, &annotation, linker)? {
                    continue 'next;
                }
            }
        }
        result.push(annotation);
    }
    Ok(result)
}

// A method or constructor binding replaces the whole class annotation of
// the same type, including nonbinding members. Other class bindings survive.
fn effective_bindings<R: Read + Seek>(
    annotations: &[RuntimeAnnotation],
    common: &Rc<[RuntimeAnnotation]>,
    linker: &mut Linker<R>,
) -> Result<Rc<[RuntimeAnnotation]>> {
    let mut effective = bindings(annotations, linker)?;
    if effective.is_empty() {
        return Ok(common.clone());
    }
    let local_count = effective.len();
    for binding in common.iter() {
        if !effective[..local_count]
            .iter()
            .any(|a| a.descriptor == binding.descriptor)
        {
            effective.push(binding.clone());
        }
    }
    Ok(effective.into())
}

// Bind CDI interceptors once per target bean. Dispatch can then select each
// overload without inspecting annotations or looking up a factory at run time.
#[derive(Clone)]
pub(in crate::wasm::bytecode) struct InterceptedMethod {
    pub key: (String, String),
    pub bindings: Rc<[RuntimeAnnotation]>,
}

pub(in crate::wasm::bytecode) struct Stage {
    pub factory: u32,
    pub callback: MethodRef,
    pub targets: Vec<InterceptedMethod>,
    pub lifecycle: Option<Lifecycle>,
    pub bindings: Rc<[RuntimeAnnotation]>,
}

fn matches_bindings<R: Read + Seek>(
    required: &[RuntimeAnnotation],
    supplied: &[RuntimeAnnotation],
    linker: &mut Linker<R>,
) -> Result<bool> {
    'required: for expected in required {
        for actual in supplied {
            if qualifiers::binding_equals(expected, actual, linker)? {
                continue 'required;
            }
        }
        return Ok(false);
    }
    Ok(true)
}

pub(in crate::wasm::bytecode) fn around_invoke<R: Read + Seek>(
    class: u32,
    constructor: &MethodRef,
    linker: &mut Linker<R>,
) -> Result<Vec<Stage>> {
    selection::discover(linker)?;
    let validation = linker.bean_discovery.active
        && (linker.bean_discovery.constraints || linker.classes.has_validation_xml())
        && linker
            .classes
            .validation_xml()?
            .is_some_and(|settings| settings.enabled);
    if (!validation && linker.bean_discovery.interceptors.is_empty())
        || linker
            .bean_discovery
            .interceptors
            .iter()
            .any(|name| name == linker.classes.name(class))
    {
        return Ok(Vec::new());
    }
    let Some(bean) = linker.classes.file(class) else {
        return Ok(Vec::new());
    };
    let annotations = linker.bean_discovery.annotations(class, &bean, |_| true)?;
    if annotations
        .iter()
        .any(|a| matches!(a.descriptor.as_str(), INTERCEPTOR | decorator::DECORATOR))
    {
        return Ok(Vec::new());
    }
    let checks = if validation {
        if linker.bean_discovery.validation_methods.is_none() {
            let index = crate::wasm::bytecode::bean_validation::MethodChecks::collect(linker)?;
            linker.bean_discovery.validation_methods = Some(Rc::new(index));
        }
        linker
            .bean_discovery
            .validation_methods
            .as_ref()
            .filter(|index| index.applies_to(class, linker))
            .cloned()
    } else {
        None
    };
    let validation_only = linker.bean_discovery.interceptors.is_empty();
    if validation_only && checks.is_none() {
        return Ok(Vec::new());
    }
    let mut validated = [vec![], vec![], vec![], vec![]];
    let class_annotations = &annotations;
    let mut common = bindings(&annotations, linker)?;
    let mut parent = linker.classes.parent(class);
    while let Some(id) = parent {
        parent = linker.classes.parent(id);
        let Some(file) = linker.classes.file(id) else {
            break;
        };
        let annotations = linker.bean_discovery.annotations(id, &file, |_| true)?;
        let overridden = common.len();
        for binding in bindings(&annotations, linker)? {
            let name = &binding.descriptor[1..binding.descriptor.len() - 1];
            if !common[..overridden]
                .iter()
                .any(|a| a.descriptor == binding.descriptor)
                && linker
                    .classes
                    .classpath_annotations(name)?
                    .iter()
                    .any(|a| a.descriptor == "Ljava/lang/annotation/Inherited;")
            {
                common.push(binding);
            }
        }
    }

    // Only the constructor selected by injection participates. An overloaded
    // constructor must not change another constructor's interception chain.
    let common: Rc<[RuntimeAnnotation]> = common.into();
    let annotations = linker.bean_discovery.member_annotations(
        class,
        &bean,
        &constructor.name,
        &constructor.descriptor,
    )?;
    let construction = effective_bindings(&annotations, &common, linker)?;
    let constructor_checks = if let Some(index) = &checks
        && let Some(method) = bean
            .methods
            .iter()
            .find(|m| m.name == CONSTRUCTOR && m.descriptor == constructor.descriptor)
    {
        index.checks(class, method, Some(&annotations), class_annotations, linker)?
    } else {
        0
    };
    let mut methods = Vec::new();
    let mut seen = HashSet::new();
    let owners: Vec<_> = linker
        .classes
        .ancestors(class)
        .chain(linker.classes.superinterfaces(class).iter().copied())
        .collect();
    for owner in owners {
        let Some(file) = linker.classes.file(owner) else {
            continue;
        };
        let interface = linker.classes.is_interface(owner);
        for method in &file.methods {
            if method.access & (STATIC | PRIVATE | ABSTRACT | FINAL) != 0
                || method.name == CONSTRUCTOR
            {
                continue;
            }
            // With no application interceptors an unconstrained signature
            // cannot contribute a stage, even through a default method.
            if validation_only && checks.as_ref().is_none_or(|index| !index.contains(method)) {
                continue;
            }
            let key = (method.name.clone(), method.descriptor.clone());
            if interface
                && (seen.contains(&key)
                    || !linker.inherits_default(class, owner, &method.name, &method.descriptor))
            {
                continue;
            }
            if !seen.insert(key) {
                continue;
            }
            let annotations = linker.bean_discovery.member_annotations(
                class,
                &file,
                &method.name,
                &method.descriptor,
            )?;
            if injected(&annotations)
                || annotations.iter().any(|a| {
                    matches!(
                        a.descriptor.as_str(),
                        "Ljakarta/annotation/PostConstruct;" | "Ljakarta/annotation/PreDestroy;"
                    )
                })
            {
                continue;
            }
            let effective = effective_bindings(&annotations, &common, linker)?;
            if let Some(checks) = &checks {
                let mask = if method.access & crate::java::classfile::SYNTHETIC != 0 {
                    checks.inherited_checks(class, &file, method, class_annotations, linker)?
                } else {
                    checks.checks(class, method, Some(&annotations), class_annotations, linker)?
                };
                if mask != 0 {
                    validated[mask as usize - 1].push(InterceptedMethod {
                        key: (method.name.clone(), method.descriptor.clone()),
                        bindings: effective.clone(),
                    });
                }
            }
            if !effective.is_empty() {
                methods.push(InterceptedMethod {
                    key: (method.name.clone(), method.descriptor.clone()),
                    bindings: effective,
                });
            }
        }
    }
    if methods.is_empty()
        && common.is_empty()
        && construction.is_empty()
        && constructor_checks == 0
        && validated.iter().all(Vec::is_empty)
    {
        return Ok(Vec::new());
    }
    let mut result = Vec::new();
    let mut position = None;
    for entry in enabled(linker, None)? {
        // Hibernate Validator CDI uses PLATFORM_AFTER + 800.
        if entry.bean.priority.is_none_or(|priority| priority > 4800) {
            position.get_or_insert(result.len());
        }
        if entry.callbacks.is_empty() || entry.bindings.is_empty() {
            continue;
        }
        let construct_match = entry
            .callbacks
            .iter()
            .any(|c| c.lifecycle == Some(Lifecycle::AroundConstruct))
            && matches_bindings(&entry.bindings, &construction, linker)?;
        // Constructor bindings never affect initialization or destruction.
        let lifecycle_match = entry.callbacks.iter().any(|c| {
            matches!(
                c.lifecycle,
                Some(Lifecycle::PostConstruct | Lifecycle::PreDestroy)
            )
        }) && matches_bindings(&entry.bindings, &common, linker)?;
        let mut matches = Vec::new();
        if entry.callbacks.iter().any(|c| c.bit == 1) {
            for method in &methods {
                if matches_bindings(&entry.bindings, &method.bindings, linker)? {
                    matches.push(method.clone());
                }
            }
        }
        if !construct_match && !lifecycle_match && matches.is_empty() {
            continue;
        }
        let factory = build(
            Bean {
                class: entry.class,
                arguments: Default::default(),
                producer: None,
                synthetic: None,
                origin: None,
                delegate: None,
            },
            linker,
        )?;
        for callback in entry.callbacks {
            let (targets, bindings) = match callback.lifecycle {
                Some(Lifecycle::AroundConstruct) if construct_match => {
                    (Vec::new(), construction.clone())
                }
                Some(Lifecycle::PostConstruct | Lifecycle::PreDestroy) if lifecycle_match => {
                    (Vec::new(), common.clone())
                }
                None if callback.bit == 1 && !matches.is_empty() => {
                    (matches.clone(), Default::default())
                }
                _ => continue,
            };
            result.push(Stage {
                factory,
                callback: callback.method,
                targets,
                lifecycle: callback.lifecycle,
                bindings,
            });
        }
    }
    let position = position.unwrap_or(result.len());
    if constructor_checks != 0 {
        let name = [
            "unjwBeforeConstruction",
            "unjwAfterConstruction",
            "unjwAroundConstruction",
            "unjwInvalidOverride",
        ][constructor_checks as usize - 1];
        let mut stage = validation::stage(name, vec![], linker)?;
        stage.lifecycle = Some(Lifecycle::AroundConstruct);
        stage.bindings = construction;
        result.insert(position, stage);
    }
    for (name, targets) in [
        "unjwBefore",
        "unjwAfter",
        "unjwAround",
        "unjwInvalidOverride",
    ]
    .into_iter()
    .zip(validated)
    {
        if !targets.is_empty() {
            result.insert(position, validation::stage(name, targets, linker)?);
        }
    }
    Ok(result)
}
