//! WAR-backed BeanContainer operations. Each creational context owns a
//! private dependent queue, separate from the Instance that supplied the Bean.
mod attributes;
pub(super) use attributes::{allocate, invoke};
pub(in crate::wasm::bytecode) mod contexts;
mod created;
mod injection_point;
mod injection_target;
mod lookup;
mod matching;
use super::*;
use crate::wasm::bytecode::servlet::deployment::injection;

use crate::wasm::bytecode::NIL;

fn new_queue(array: u32, c: &mut Vec<W<'static>>) {
    // A non-null tail on an empty queue prevents the factory from attaching
    // it to the provider owner. The context alone controls its lifetime.
    c.extend([
        NIL,
        W::I32Const(0),
        W::RefI31,
        W::ArrayNewFixed {
            array_type_index: array,
            array_size: 2,
        },
    ]);
}

pub(super) fn queue<R: Read + Seek>(
    descriptor: u32,
    context: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) {
    let creation = l.builtin_instance(B(Creation));
    c.extend([
        W::LocalGet(context),
        W::RefTestNonNull(wasm_encoder::HeapType::Concrete(creation)),
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    field(creation, 0, context, c);
    c.push(W::Else);
    // Internal handles pass null and use the descriptor's provider queue.
    field(descriptor, 1, 0, c);
    c.push(W::End);
}

pub(super) fn is_role_query(name: &str) -> bool {
    injection::kinds::mask(name).is_some()
}

pub(super) fn emit<R: Read + Seek>(
    owner: Class,
    name: &str,
    descriptor: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if owner == CdiManager
        && let Some(mask) = injection::kinds::mask(name)
    {
        nonnull(1, l, c);
        c.extend([
            W::LocalGet(1),
            W::Call(l.cdi_annotation_roles()),
            W::I32Const(mask),
            W::I32And,
            W::I32Const(0),
            W::I32Ne,
        ]);
        return Ok(vec![]);
    }
    let array = l.classes.load("[Ljava/lang/Object;")?;
    match (owner, name) {
        (CdiManager, "resolveObserverMethods") => {
            return injection::event::resolution::resolve(id, l, c);
        }
        (ResolvedObserver, _) => {
            return injection::event::resolution::method(name, descriptor, id, l, c);
        }
        (
            CdiManager,
            "areQualifiersEquivalent"
            | "areInterceptorBindingsEquivalent"
            | "getQualifierHashCode"
            | "getInterceptorBindingHashCode",
        ) => {
            let equals = name.starts_with("are");
            let query = if name.contains("Qualifier") {
                "isQualifier"
            } else {
                "isInterceptorBinding"
            };
            let annotation =
                Builtin::Annotation(crate::wasm::bytecode::annotation::Class::Annotation);
            for local in 1..=if equals { 2 } else { 1 } {
                nonnull(local, l, c);
                c.extend([
                    W::LocalGet(local),
                    W::Call(virtual_call(
                        annotation,
                        "annotationType",
                        "()Ljava/lang/Class;",
                        l,
                    )?),
                    W::Call(l.cdi_annotation_roles()),
                    W::I32Const(injection::kinds::mask(query).unwrap()),
                    W::I32And,
                    W::I32Eqz,
                    W::If(E),
                ]);
                throw(Builtin::IllegalArgumentException, l, c);
                c.push(W::End);
            }
            return crate::wasm::bytecode::cdiliteral::binding_members(equals, id, l, c);
        }
        (CdiManager, "getStereotypeDefinition" | "getInterceptorBindingDefinition") => {
            nonnull(1, l, c);
            let role = if name == "getStereotypeDefinition" {
                "isStereotype"
            } else {
                "isInterceptorBinding"
            };
            let mask = injection::kinds::mask(role).unwrap();
            c.extend([
                W::LocalGet(1),
                W::Call(l.cdi_annotation_roles()),
                W::I32Const(mask),
                W::I32And,
                W::I32Eqz,
                W::If(E),
            ]);
            throw(Builtin::IllegalArgumentException, l, c);
            c.extend([W::End, W::Block(BlockType::Result(PAYLOAD))]);
            injection::kinds::definition_overrides(mask, l, c)?;
            c.extend([
                W::LocalGet(1),
                W::Call(virtual_call(
                    Builtin::Class,
                    "getDeclaredAnnotations",
                    "()[Ljava/lang/annotation/Annotation;",
                    l,
                )?),
                W::End,
            ]);
            points::set(id, l, c)?;
        }
        (CdiManager, "createInjectionPoint") => {
            return injection_point::create(descriptor.contains("AnnotatedField;"), l, c);
        }
        (CdiManager, "validate" | "getInjectableReference") => {
            return injection_point::resolve(name == "validate", l, c);
        }
        (SpiInvocation, _) => {
            return injection::interceptor::resolution::invocation(name, descriptor, id, l, c);
        }
        (CdiManager, "resolveInterceptors") | (InterceptorDescriptor, _) => {
            return injection::interceptor::resolution::emit(name, id, l, c);
        }
        (CdiManager, "resolveDecorators") => return injection::decorator::resolve(id, l, c),
        (CdiManager, "isMatchingBean" | "isMatchingEvent" | "matchesDelegate") => {
            return matching::emit(name == "isMatchingEvent", name == "matchesDelegate", l, c);
        }
        (CdiManager, "getExtension") => {
            // The most recent registration supplies the lookup result.
            for (class, global, _) in l.bean_discovery.extensions.clone().into_iter().rev() {
                c.extend([
                    W::LocalGet(1),
                    W::Call(l.class_mirror(class).1),
                    W::RefEq,
                    W::If(E),
                    W::GlobalGet(global),
                    W::Return,
                    W::End,
                ]);
            }
            throw(Builtin::IllegalArgumentException, l, c);
        }
        (CdiManager, "createBean") | (CreatedBean, _) => {
            return created::emit(name, descriptor, id, l, c);
        }
        (CdiManager, "getProducerFactory") | (MemberFactory | MemberProducer, _) => {
            return injection_target::producer::emit(name, descriptor, id, l, c);
        }
        (CdiManager, "getInjectionTargetFactory") | (TargetFactory | TargetView, _) => {
            return injection_target::emit(name, id, l, c);
        }
        (CdiManager, "createBeanAttributes") => {
            return attributes::create(descriptor.contains("AnnotatedMember;"), id, l, c);
        }
        (Attributes, _) => attributes::get(name, id, c),
        (CdiManager, "createAnnotatedType") => {
            nonnull(1, l, c);
            c.extend([
                W::LocalGet(1),
                W::Call(l.cdi_annotated_types()),
                W::LocalTee(2),
                W::RefIsNull,
                W::If(E),
            ]);
            throw(Builtin::IllegalArgumentException, l, c);
            c.extend([W::End, W::LocalGet(2)]);
            return Ok(vec![PAYLOAD]);
        }
        (ScopeContext, _) | (CdiManager, "getContext" | "getContexts") => {
            return contexts::emit(owner, name, descriptor, id, l, c);
        }
        (CdiManager, "createInstance" | "getEvent") => {
            c.push(W::LocalGet(0));
            c.extend(injection::manager_lookup(name == "getEvent", l)?);
        }
        (CdiManager, "getBeans" | "resolve" | "getPassivationCapableBean") => {
            return lookup::emit(name, descriptor, l, c);
        }
        (CdiManager, "createCreationalContext") => {
            new_queue(array, c);
            c.extend([NIL, W::LocalGet(1)]);
            // Direct Dependent context lookups survive release(), but still
            // need their callbacks and nested dependencies on Bean.destroy.
            new_queue(array, c);
            c.push(W::StructNew(l.builtin_instance(B(Creation))));
        }
        (CdiManager, "getReference") => {
            for arg in 1..=3 {
                nonnull(arg, l, c);
            }
            lookup::matches_type(1, 2, l, c)?;
            c.extend([W::I32Eqz, W::If(E)]);
            throw(Builtin::IllegalArgumentException, l, c);
            c.push(W::End);
            let bean = l.builtin_instance(B(BeanDescriptor));
            c.extend([
                W::LocalGet(1),
                W::RefTestNonNull(wasm_encoder::HeapType::Concrete(bean)),
                W::If(E),
            ]);
            contexts::custom_reference(1, l, c)?;
            c.extend([
                W::End,
                W::LocalGet(1),
                W::LocalGet(3),
                W::Call(virtual_call(
                    B(Contextual),
                    "create",
                    "(Ljakarta/enterprise/context/spi/CreationalContext;)Ljava/lang/Object;",
                    l,
                )?),
            ]);
        }
        (Creation, "push") => {
            c.extend([
                W::LocalGet(0),
                cast(id),
                W::LocalGet(1),
                W::StructSet {
                    struct_type_index: id,
                    field_index: 1,
                },
            ]);
        }
        (Creation, "release") => {
            // Detach before user callbacks so a reentrant release is safe.
            field(id, 0, 0, c);
            c.extend([W::LocalGet(0), cast(id)]);
            new_queue(array, c);
            c.extend([
                W::StructSet {
                    struct_type_index: id,
                    field_index: 0,
                },
                W::LocalGet(0),
                cast(id),
                NIL,
                W::StructSet {
                    struct_type_index: id,
                    field_index: 1,
                },
                W::Call(l.dependents()?.release),
            ]);
        }
        _ => unreachable!(),
    }
    Ok(vec![])
}
