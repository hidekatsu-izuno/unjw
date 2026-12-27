//! Portable extensions run in the deployed WAR. Their observers use the
//! same receivers as BeanManager.getExtension, outside normal bean lookup.
mod beans;
mod scopes;
mod registration;
use super::*;
use crate::java::classfile::SYNTHETIC;
use cdi::{annotated, spi::Class as S};

const PHASES: [S; 7] = [
    S::BeforeBeanDiscovery,
    S::ProcessAnnotatedType,
    S::AfterTypeDiscovery,
    S::ProcessBean,
    S::AfterBeanDiscovery,
    S::AfterDeploymentValidation,
    S::BeforeShutdown,
];

struct Callback {
    registration: Vec<registration::Plan>,
    extension: u32,
    synthetic_only: bool,
    bean: Option<beans::Filter>,
    filter: Option<(String, bool, Vec<String>)>,
    priority: i32,
    receiver: Code,
    arguments: Vec<Option<Code>>,
    function: u32,
    returns: bool,
}

fn type_filter(
    signature: Option<&str>,
    index: usize,
    annotations: &[RuntimeAnnotation],
) -> Result<(String, bool, Vec<String>)> {
    let generic = signature.and_then(signatures::method);
    let argument = generic
        .as_ref()
        .and_then(|m| m.formals.get(index))
        .and_then(|ty| match ty {
            Type::Class { arguments, .. } => arguments.first(),
            _ => None,
        });
    let (root, subtypes) = match argument {
        None | Some(Argument::Any) => ("java/lang/Object".to_owned(), true),
        Some(Argument::Exact(Type::Class { name, .. })) => (name.clone(), false),
        Some(Argument::Extends(Type::Class { name, .. })) => (name.clone(), true),
        _ => bail!("unsupported ProcessAnnotatedType observer bound"),
    };
    let mut markers = vec![];
    for annotation in annotations
        .iter()
        .filter(|a| a.descriptor == "Ljakarta/enterprise/inject/spi/WithAnnotations;")
    {
        let Some(AnnotationValue::Array(values)) = annotation.elements.get("value") else {
            bail!("invalid @WithAnnotations")
        };
        for value in values {
            let AnnotationValue::Class(d) = value else {
                bail!("invalid @WithAnnotations value")
            };
            markers.push(d.clone());
        }
    }
    Ok((root, subtypes, markers))
}

impl Callback {
    fn emit(&self, event: u32, code: &mut Code) {
        code.extend_from_slice(&self.receiver);
        for argument in &self.arguments {
            match argument {
                Some(arg) => code.extend_from_slice(arg),
                None => code.push(W::GlobalGet(event)),
            }
        }
        code.push(W::Call(self.function));
        if self.returns {
            code.push(W::Drop);
        }
    }
}

fn seal(ty: u32, event: u32, code: &mut Code) {
    code.extend([
        W::GlobalGet(event),
        W::RefCastNonNull(HeapType::Concrete(ty)),
        W::I32Const(1),
        W::StructSet {
            struct_type_index: ty,
            field_index: 1,
        },
    ]);
}

#[derive(Default)]
pub(in crate::wasm::bytecode::servlet::deployment::injection) struct PortableObservers(
    [Vec<Callback>; PHASES.len()],
);

// Servlet injection can link a bean factory before startup code is emitted.
// Share the same observer filters with both paths so unrelated declarations
// keep their direct constructor and producer calls.
pub(in crate::wasm::bytecode::servlet::deployment::injection) fn observes_factory<
    R: Read + Seek,
>(
    owner: u32,
    product: Option<u32>,
    l: &mut Linker<R>,
) -> Result<bool> {
    let observers = l.bean_discovery.portable_observers.clone();
    let (phase, kind) = if product.is_some() {
        (S::ProcessProducer, S::ProcessProducerMethod)
    } else {
        (S::ProcessInjectionTarget, S::ProcessManagedBean)
    };
    let index = PHASES.iter().position(|&p| p == S::ProcessBean).unwrap();
    for callback in &observers.0[index] {
        if let Some(filter) = &callback.bean
            && filter.kind == phase
            && filter.accepts(kind, owner, product.unwrap_or(owner), l)?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

pub(in crate::wasm::bytecode::servlet::deployment::injection) fn observes_points<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
) -> Result<bool> {
    let observers = l.bean_discovery.portable_observers.clone();
    let index = PHASES.iter().position(|&p| p == S::ProcessBean).unwrap();
    for callback in &observers.0[index] {
        if let Some(filter) = &callback.bean
            && filter.kind == S::ProcessInjectionPoint
            && filter.accepts(S::ProcessManagedBean, class, class, l)?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

pub(in crate::wasm::bytecode) fn prepare<R: Read + Seek>(l: &mut Linker<R>) -> Result<()> {
    let mut phases: [Vec<Callback>; PHASES.len()] = std::array::from_fn(|_| vec![]);
    for (class, global, _) in l.bean_discovery.extensions.clone() {
        let mut current = Some(class);
        while let Some(owner) = current {
            current = l.classes.parent(owner);
            let Some(file) = l.classes.file(owner) else {
                continue;
            };
            for m in &file.methods {
                if m.access & (ABSTRACT | SYNTHETIC) != 0 || m.name == CONSTRUCTOR {
                    continue;
                }
                let Some(annotations) =
                    file.runtime_parameter_annotations(&m.name, &m.descriptor)?
                else {
                    continue;
                };
                let Some(index) = annotations
                    .iter()
                    .position(|p| p.iter().any(|a| a.descriptor == SYNC))
                else {
                    continue;
                };
                if overridden(class, owner, &m.name, &m.descriptor, m.access, l) {
                    continue;
                }
                let sig = signatures::method(&m.descriptor)
                    .context("invalid extension observer signature")?;
                let Some(Type::Class { name, .. }) = sig.formals.get(index) else {
                    continue;
                };
                let bean = beans::Filter::parse(name, m.signature.as_deref(), index);
                let Some(phase) = PHASES
                    .iter()
                    .position(|p| p.name() == name || (*p == S::ProcessBean && bean.is_some())
                        || (*p == S::ProcessAnnotatedType && name == S::ProcessSyntheticAnnotatedType.name()))
                else {
                    continue;
                };
                ensure!(
                    annotations.iter().flatten().filter(|a| observes(a)).count() == 1,
                    "multiple observed parameters in {}.{}",
                    file.name,
                    m.name
                );
                if PHASES[phase] == S::BeforeBeanDiscovery {
                    scopes::link(&file, m, index, &mut l.bean_discovery.portable_scopes)?;
                }
                let registration = if PHASES[phase] == S::AfterBeanDiscovery {
                    registration::resolve(&file, m, l).with_context(|| {
                        format!("CDI AfterBeanDiscovery.addBean in {}.{}", file.name, m.name)
                    })?
                } else {
                    Vec::new()
                };
                let mut arguments = Vec::new();
                for (i, ty) in sig.formals.iter().enumerate() {
                    if i == index {
                        arguments.push(None);
                    } else {
                        ensure!(
                            matches!(ty,Type::Class{name,..} if name==S::BeanManager.name()),
                            "unsupported lifecycle observer parameter in {}.{}",
                            file.name,
                            m.name
                        );
                        arguments.push(Some(manager_reference(selection::archive(class, l), l)));
                    }
                }
                let target = MethodRef {
                    class: file.name.clone(),
                    name: m.name.clone(),
                    descriptor: m.descriptor.clone(),
                };
                let (receiver, function) = if m.access & STATIC != 0 {
                    (
                        vec![W::Call(l.initialize(owner))],
                        l.call(owner, &target, false)?,
                    )
                } else {
                    let function = if m.access & PRIVATE != 0 {
                        l.special_call(owner, &target, false)?.0
                    } else {
                        l.virtual_call(owner, &target, false)?.0
                    };
                    (vec![W::GlobalGet(global)], function)
                };
                let filter = if PHASES[phase] == S::ProcessAnnotatedType {
                    Some(type_filter(
                        m.signature.as_deref(),
                        index,
                        &annotations[index],
                    )?)
                } else {
                    None
                };
                phases[phase].push(Callback {
                    registration,
                    extension: global,
                    synthetic_only: name == S::ProcessSyntheticAnnotatedType.name(),
                    bean,
                    filter,
                    priority: selection::priority(&annotations[index])?.unwrap_or(2500),
                    receiver,
                    arguments,
                    function,
                    returns: !m.descriptor.ends_with(")V"),
                });
            }
        }
    }
    for callbacks in &mut phases {
        callbacks.sort_by_key(|o| o.priority);
    }
    l.bean_discovery.portable_observers = Rc::new(PortableObservers(phases));
    Ok(())
}

pub(super) fn link<R: Read + Seek>(l: &mut Linker<R>, start: &mut Code) -> Result<Code> {
    let observers = l.bean_discovery.portable_observers.clone();
    let mut shutdown = vec![];
    let mut validation = vec![];
    for (phase, callbacks) in PHASES.into_iter().zip(&observers.0) {
        if phase == S::AfterDeploymentValidation && !validation.is_empty() {
            // Validate after bean registration, before even the first
            // AfterDeploymentValidation observer, including lazy beans.
            let mut failure = vec![W::LocalSet(CAUGHT_FAILURE)];
            failure.extend(exceptions::new_throwable(
                l.exception(Builtin::CdiSpi(S::DeploymentException)),
                W::LocalGet(CAUGHT_FAILURE),
                NIL,
                true,
            ));
            failure.push(W::Throw(TAG));
            run_and_catch(std::mem::take(&mut validation), failure, start);
        }
        if callbacks.is_empty() {
            continue;
        }
        let code = if phase == S::BeforeShutdown {
            &mut shutdown
        } else {
            &mut *start
        };
        if phase == S::ProcessBean {
            beans::emit(callbacks, l, code, &mut validation)?;
            continue;
        }
        let ty = l.builtin_instance(Builtin::Cdi(cdi::Class::PhaseEvent(phase)));
        let event = l.global(Value::Ref(ty));
        if phase == S::ProcessAnnotatedType {
            let ordinary: Vec<_> = callbacks.iter().filter(|cb| !cb.synthetic_only).collect();
            if ordinary.is_empty() {
                continue;
            }
            let filters = ordinary.iter()
                .map(|cb| cb.filter.clone().expect("type observer filter"))
                .collect();
            for (name, indices) in l.annotated_targets(filters)? {
                let class = l.classes.load(&name)?;
                code.extend([
                    W::Call(l.class_mirror(class).1),
                    W::Call(l.cdi_annotated_types()),
                    W::I32Const(0),
                    W::StructNew(ty),
                    W::GlobalSet(event),
                ]);
                for i in indices {
                    ordinary[i].emit(event, code);
                }
                seal(ty, event, code);
            }
            code.extend([NIL, W::GlobalSet(event)]);
            continue;
        }
        code.extend([W::StructNewDefault(ty), W::GlobalSet(event)]);
        let registering = matches!(phase, S::BeforeBeanDiscovery | S::AfterTypeDiscovery);
        let type_observers = &observers.0[PHASES.iter().position(|p| *p == S::ProcessAnnotatedType).unwrap()];
        if registering {
            // Reserve the list before the observer bodies are linked so that
            // even deployments without type observers release it at startup.
            annotated::slot(l, annotated::HEAD);
        }
        let previous = if registering && !type_observers.is_empty() {
            let saved = l.global(Value::Ref(crate::wasm::bytecode::classes::OBJECT));
            code.extend([W::GlobalGet(annotated::slot(l, annotated::HEAD)), W::GlobalSet(saved)]);
            Some(saved)
        } else {
            None
        };
        for callback in callbacks {
            if registering {
                code.extend([W::GlobalGet(callback.extension),
                    W::GlobalSet(annotated::slot(l, annotated::EXTENSION))]);
            }
            callback.emit(event, code);
            if phase == S::AfterBeanDiscovery {
                registration::finish(&callback.registration, ty, event, l, code);
            }
        }
        if registering {
            code.extend([NIL, W::GlobalSet(annotated::slot(l, annotated::EXTENSION))]);
        }
        // Report deferred problems only after all observers have run.
        seal(ty, event, code);
        if let Some(previous) = previous {
            synthetic_types(previous, type_observers, l, code)?;
        }
        if matches!(phase, S::AfterBeanDiscovery | S::AfterDeploymentValidation) {
            let error = if phase == S::AfterBeanDiscovery {
                S::DefinitionException
            } else {
                S::DeploymentException
            };
            check_problem(ty, event, error, l, code);
        }
        code.extend([NIL, W::GlobalSet(event)]);
    }
    if let Some(&head) = l.cdi_contexts.get(annotated::HEAD) {
        start.extend([NIL, W::GlobalSet(head)]);
    }
    Ok(shutdown)
}

// Each registration phase contributes only the nodes added since it began.
// Synthetic types may be outside implicit bean discovery, and both ordinary
// ProcessAnnotatedType and synthetic-only observers see the same event.
fn synthetic_types<R: Read + Seek>(
    previous: u32,
    callbacks: &[Callback],
    l: &mut Linker<R>,
    code: &mut Code,
) -> Result<()> {
    let ty = l.builtin_instance(Builtin::Cdi(cdi::Class::PhaseEvent(S::ProcessSyntheticAnnotatedType)));
    let event = l.global(Value::Ref(ty));
    let array = l.classes.load("[Ljava/lang/Object;")?;
    let cursor = l.global(Value::Ref(array));
    let head = annotated::slot(l, annotated::HEAD);
    code.extend([
        W::GlobalGet(head), W::GlobalSet(cursor), W::Block(E), W::Loop(E),
        W::GlobalGet(cursor), W::GlobalGet(previous), W::RefEq, W::BrIf(1),
    ]);
    annotated::read(array, W::GlobalGet(cursor), annotated::TYPE, code);
    code.push(W::I32Const(0));
    annotated::read(array, W::GlobalGet(cursor), annotated::SOURCE, code);
    code.extend([W::StructNew(ty), W::GlobalSet(event)]);
    // Avoid retaining every application class for an unbounded observer.
    // Only @WithAnnotations needs a classpath scan for member annotations.
    let marked: Vec<_> = callbacks.iter().filter_map(|cb| cb.filter.as_ref())
        .filter(|(_, _, markers)| !markers.is_empty()).cloned().collect();
    let candidates = if marked.is_empty() {
        Default::default()
    } else {
        l.annotated_candidates(marked, true)?
    };
    let mut marker_index = 0;
    for callback in callbacks {
        let (root, subtypes, markers) = callback.filter.as_ref().unwrap();
        if !markers.is_empty() {
            code.extend([W::Block(E), W::Block(E)]);
            for (name, indices) in &candidates {
                if !indices.contains(&marker_index) { continue; }
                let class = l.classes.load(name)?;
                annotated::read(array, W::GlobalGet(cursor), annotated::CLASS, code);
                code.extend([W::Call(l.class_mirror(class).1), W::RefEq, W::BrIf(0)]);
            }
            marker_index += 1;
            // The outer block skips a non-match. The inner block jumps to
            // the callback on the first matching class.
            code.push(W::Br(1));
            code.push(W::End);
            callback.emit(event, code);
            code.push(W::End);
        } else if *subtypes && root == "java/lang/Object" {
            callback.emit(event, code);
        } else {
            let class = l.classes.load(root)?;
            code.push(W::Call(l.class_mirror(class).1));
            annotated::read(array, W::GlobalGet(cursor), annotated::CLASS, code);
            code.push(if *subtypes {
                W::Call(virtual_call(Builtin::Class, "isAssignableFrom", "(Ljava/lang/Class;)Z", l)?)
            } else {
                W::RefEq
            });
            code.push(W::If(E));
            callback.emit(event, code);
            code.push(W::End);
        }
    }
    seal(ty, event, code);
    annotated::read(array, W::GlobalGet(cursor), annotated::NEXT, code);
    code.extend([
        W::GlobalSet(cursor), W::Br(0), W::End, W::End,
        NIL, W::GlobalSet(cursor), NIL, W::GlobalSet(previous), NIL, W::GlobalSet(event),
    ]);
    Ok(())
}

fn check_problem<R: Read + Seek>(
    ty: u32,
    event: u32,
    error: S,
    l: &mut Linker<R>,
    code: &mut Code,
) {
    let cast = || W::RefCastNonNull(HeapType::Concrete(ty));
    let problem = || W::StructGet {
        struct_type_index: ty,
        field_index: 0,
    };
    code.extend([
        W::GlobalGet(event),
        cast(),
        problem(),
        W::RefIsNull,
        W::I32Eqz,
        W::If(E),
        W::GlobalGet(event),
        cast(),
    ]);
    code.extend(exceptions::new_throwable(
        l.exception(Builtin::CdiSpi(error)),
        problem(),
        NIL,
        true,
    ));
    code.extend([W::Throw(TAG), W::End]);
}
