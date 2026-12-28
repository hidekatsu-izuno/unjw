//! Prelink only the public resource methods of closed SE applications.
//! Actual registration and instance lifetime still belong to Application.
use super::*;
use crate::java::classfile::{BRIDGE, MethodRef, PUBLIC, STATIC, SYNTHETIC};
use crate::wasm::bytecode::reflection;
use std::{collections::BTreeSet, rc::Rc};

pub(in crate::wasm::bytecode) enum Dispatch {
    Reflect,
    Known(Vec<Resource>),
}
pub(in crate::wasm::bytecode) struct Resource {
    class: u32,
    extended_parameters: bool,
    methods: Vec<(u32, MethodRef)>,
}

fn discover<R: Read + Seek>(l: &mut Linker<R>) -> Option<Vec<Resource>> {
    #[cfg(test)]
    if crate::wasm::bytecode::link::size_profile::full_rest_lookup() {
        return None;
    }
    if l.classes.may_define_hidden_member() {
        return None;
    }
    let mut routes = Vec::new();
    for name in l.classes.classpath_class_names() {
        let file = l.classes.bean_file(&name)?;
        if file
            .runtime_annotations(|d| d == "Ljakarta/ws/rs/Path;")
            .ok()?
            .is_empty()
        {
            continue;
        }
        let class = l.classes.load(&name).ok()?;
        let mut methods = Vec::new();
        let mut extended_parameters = false;
        let mut seen = BTreeSet::new();
        let mut next = Some(file);
        while let Some(owner) = next {
            // Interface defaults, bridge selection and inaccessible declarations
            // need the normal Class.getMethods resolution rules.
            if !owner.interfaces.is_empty() || owner.access & PUBLIC == 0 {
                return None;
            }
            for m in &owner.methods {
                if m.access & PUBLIC == 0 || m.name.starts_with('<') {
                    continue;
                }
                if m.access & (BRIDGE | SYNTHETIC) != 0 {
                    return None;
                }
                // An unannotated override hides its parent. Return types
                // are not part of the Java overload key.
                let params = m.descriptor.split_once(')')?.0;
                if !seen.insert((m.name.clone(), params.to_owned())) {
                    continue;
                }
                let annotations = owner
                    .runtime_member_annotations(&m.name, &m.descriptor, false)
                    .ok()?;
                if !annotations.iter().any(|a| {
                    a.descriptor
                        .strip_prefix("Ljakarta/ws/rs/")
                        .and_then(|s| s.strip_suffix(';'))
                        .is_some_and(|verb| VERBS.contains(&verb))
                }) {
                    continue;
                }
                if m.access & (STATIC | ABSTRACT) != 0 {
                    return None;
                }
                if !extended_parameters {
                    extended_parameters = owner
                        .runtime_parameter_annotations(&m.name, &m.descriptor)
                        .ok()?
                        .into_iter()
                        .flatten()
                        .flatten()
                        .any(|a| {
                            matches!(
                                a.descriptor.as_str(),
                                "Ljakarta/ws/rs/MatrixParam;"
                                    | "Ljakarta/ws/rs/CookieParam;"
                                    | "Ljakarta/ws/rs/Encoded;"
                            )
                        });
                }
                let target = MethodRef {
                    class: owner.name.clone(),
                    name: m.name.clone(),
                    descriptor: m.descriptor.clone(),
                };
                methods.push((l.classes.load(&owner.name).ok()?, target));
            }
            next = match owner.super_class.as_deref() {
                Some("java/lang/Object") | None => None,
                Some(parent) => Some(l.classes.bean_file(parent)?),
            };
        }
        routes.push(Resource {
            class,
            methods,
            extended_parameters,
        });
    }
    Some(routes)
}

fn plan<R: Read + Seek>(l: &mut Linker<R>) -> Rc<Dispatch> {
    if let Some(plan) = &l.rest_dispatch {
        return plan.clone();
    }
    let plan = Rc::new(discover(l).map_or(Dispatch::Reflect, Dispatch::Known));
    l.rest_dispatch = Some(plan.clone());
    plan
}

pub(super) fn extended_parameters<R: Read + Seek>(l: &mut Linker<R>) -> bool {
    match plan(l).as_ref() {
        Dispatch::Reflect => true,
        Dispatch::Known(resources) => resources.iter().any(|r| r.extended_parameters),
    }
}

pub(super) fn uses_events<R: Read + Seek>(l: &mut Linker<R>) -> bool {
    match plan(l).as_ref() {
        Dispatch::Reflect => true,
        Dispatch::Known(resources) => resources.iter().any(|r| {
            r.methods
                .iter()
                .any(|(_, m)| m.descriptor.contains("/ws/rs/sse/"))
        }),
    }
}

pub(super) fn methods<R: Read + Seek>(array: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let plan = plan(l);
    let Dispatch::Known(resources) = plan.as_ref() else {
        c.extend([
            LocalGet(11),
            v(CLASS, "getMethods", "()[Ljava/lang/reflect/Method;", l)?,
        ]);
        return Ok(());
    };
    c.push(Block(BlockType::Result(PAYLOAD)));
    for resource in resources {
        c.extend([
            LocalGet(11),
            Call(l.class_mirror(resource.class).1),
            RefEq,
            If(E),
        ]);
        for (owner, target) in &resource.methods {
            l.injection_member(*owner, target, c)?;
        }
        c.extend([
            ArrayNewFixed {
                array_type_index: array,
                array_size: resource.methods.len() as u32,
            },
            Br(1),
            End,
        ]);
    }
    // Never expose an endpoint when class identity differs.
    throw(Builtin::IllegalArgumentException, l, c);
    c.push(End);
    Ok(())
}

pub(super) fn invoke<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let plan = plan(l);
    let Dispatch::Known(resources) = plan.as_ref() else {
        c.extend([
            LocalGet(3),
            LocalGet(4),
            LocalGet(7),
            v(
                METHOD,
                "invoke",
                "(Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/Object;",
                l,
            )?,
        ]);
        return Ok(());
    };
    let mut seen = BTreeSet::new();
    let method = l.classes.load_builtin(builtin(METHOD));
    field(method, reflection::MEMBER_ID, 3, c);
    c.extend([LocalSet(8), Block(BlockType::Result(PAYLOAD))]);
    for (owner, target) in resources.iter().flat_map(|r| &r.methods) {
        let id = l.injection_member_id(*owner, target, None)?;
        if seen.insert(id) {
            // Call the specific generated adapter. It performs the normal
            // argument conversions and wraps the target exception once.
            c.extend([
                LocalGet(8),
                I32Const(id as i32),
                I32Eq,
                If(E),
                LocalGet(4),
                LocalGet(7),
                Call(l.reflect_adapter(id, reflection::Call::Invoke)),
                Br(1),
                End,
            ]);
        }
    }
    throw(Builtin::IllegalArgumentException, l, c);
    c.push(End);
    Ok(())
}
