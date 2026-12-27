//! Link factories for the possible registrations. Only the observer, running
//! in the guest, decides which alternatives belong to this deployment.
use super::*;
use crate::java::classfile::{ClassFile, Method, Number};
use crate::wasm::bytecode::{
    decode::{self, Op},
    documents::throw,
};

pub(super) struct Plan {
    class: u32,
    scope: u32,
    priority: u32,
    active: u32,
}

pub(super) fn resolve<R: Read + Seek>(
    file: &ClassFile,
    method: &Method,
    l: &mut Linker<R>,
) -> Result<Vec<Plan>> {
    let mut plans = Vec::new();
    let Some(body) = &method.code else {
        return Ok(plans);
    };
    let ops = decode::instructions(file, &body.bytes)?;
    for (pos, (_, op)) in ops.iter().enumerate() {
        if !matches!(op, Op::Call { method, .. } if method.class == S::AfterBeanDiscovery.name()
            && method.name == "addBean" && method.descriptor.starts_with("()"))
        {
            continue;
        }
        let Some(end) = ops[pos..].iter().position(|(_, op)| matches!(op,
            Op::Call { method, .. } if method.class == S::BeanConfigurator.name() && method.name == "scope"))
        else { bail!("missing portable bean scope"); };
        let chain = &ops[pos..=pos + end];
        let calls: Vec<_> = chain
            .iter()
            .filter_map(|(_, op)| match op {
                Op::Call { method, .. } if method.class == S::BeanConfigurator.name() => {
                    Some(method.name.as_str())
                }
                _ => None,
            })
            .collect();
        ensure!(
            calls == ["read", "beanClass", "alternative", "priority", "scope"],
            "unsupported BeanConfigurator chain {calls:?}"
        );
        let [.., (_, Op::ClassLiteral { name: scope, .. }), _] = chain else {
            bail!("expected a literal portable bean scope");
        };
        // A literal is only a sorting hint. A jump may also reach priority()
        // with a different value, so always read the actual argument at startup.
        let hint = match &chain[chain.len() - 4].1 {
            Op::Constant(Number::Int(value)) => *value,
            _ => 0,
        };
        ensure!(
            matches!(
                scope.as_str(),
                "jakarta/enterprise/context/ApplicationScoped"
                    | "jakarta/enterprise/context/Dependent"
                    | "jakarta/enterprise/context/RequestScoped"
            ),
            "unsupported portable bean scope {scope}"
        );
        let scope_id = l.classes.load(scope)?;
        let mut names = std::collections::BTreeSet::new();
        for (i, (_, op)) in chain.iter().enumerate() {
            if !matches!(op, Op::Call {method,..} if method.name == "createAnnotatedType" && method.class == S::BeanManager.name())
            {
                continue;
            }
            match &chain[i - 1].1 {
                Op::ClassLiteral { name, .. } => {
                    names.insert(name);
                }
                Op::Load(_, slot) => {
                    // Include both arms of a ternary and distinct assignments
                    // to the same Class local, without evaluating its condition.
                    for (j, (_, prior)) in ops[..pos + i].iter().enumerate() {
                        if !matches!(prior, Op::Store(_, n) if n == slot) {
                            continue;
                        }
                        for (k, (_, candidate)) in ops[..j].iter().enumerate() {
                            if let Op::ClassLiteral { name, .. } = candidate
                                && (k + 1 == j
                                    || matches!(&ops[k+1].1, Op::Jump(pc) if *pc == ops[j].0))
                            {
                                names.insert(name);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        ensure!(!names.is_empty(), "no class literals for portable bean");
        for name in names {
            let class = l.classes.load(name)?;
            if plans
                .iter()
                .any(|p: &Plan| p.class == class && p.scope == scope_id)
            {
                continue;
            }
            let definition = l
                .classes
                .file(class)
                .context("missing portable bean definition")?;
            ensure!(
                definition
                    .runtime_annotations(|d| d.starts_with("Ljakarta/enterprise/context/")
                        || matches!(
                            d,
                            "Ljakarta/inject/Singleton;" | "Ljakarta/annotation/Priority;"
                        ))?
                    .is_empty(),
                "portable registration would override existing scope or priority of {name}"
            );
            let active = l.global(Value::Int);
            l.bean_discovery.portable_alternative(class, scope, hint)?;
            l.bean_discovery.portable_enabled.insert(class, active);
            let priority = l.global(Value::Int);
            l.bean_discovery.portable_priorities.insert(class, priority);
            plans.push(Plan {
                class,
                scope: scope_id,
                priority,
                active,
            });
        }
    }
    Ok(plans)
}

// Publish only complete registrations, after the observer returns. A skipped
// branch produces no builder. Pop the chain so another observer cannot reuse it.
pub(super) fn finish<R: Read + Seek>(
    plans: &[Plan],
    ty: u32,
    event: u32,
    l: &mut Linker<R>,
    code: &mut Code,
) {
    if plans.is_empty() {
        // Also reject unlinked registrations made through helper methods.
        code.extend([
            W::GlobalGet(event),
            cast(ty),
            W::StructGet {
                struct_type_index: ty,
                field_index: 2,
            },
            W::RefIsNull,
            W::I32Eqz,
            W::If(E),
        ]);
        throw(Builtin::UnsupportedOperationException, l, code);
        code.push(W::End);
        return;
    }
    let config = l.classes.load_builtin(Builtin::Cdi(cdi::Class::BeanConfig));
    let event_ref = || [W::GlobalGet(event), cast(ty)];
    let current = || {
        [
            W::GlobalGet(event),
            cast(ty),
            W::StructGet {
                struct_type_index: ty,
                field_index: 2,
            },
        ]
    };
    let get = |index, code: &mut Code| {
        code.extend(current());
        code.extend([
            cast(config),
            W::StructGet {
                struct_type_index: config,
                field_index: index,
            },
        ]);
    };
    code.extend([W::Block(E), W::Loop(E)]);
    code.extend(current());
    code.extend([W::RefIsNull, W::BrIf(1)]);
    get(3, code);
    code.extend([W::I32Const(6), W::I32Ne, W::If(E)]);
    throw(Builtin::IllegalStateException, l, code);
    code.extend([W::End, W::Block(E)]);
    for plan in plans {
        get(0, code);
        code.extend([W::Call(l.class_mirror(plan.class).1), W::RefEq]);
        get(1, code);
        code.extend([W::Call(l.class_mirror(plan.scope).1), W::RefEq, W::I32And]);
        code.extend([W::GlobalGet(plan.active), W::I32Eqz, W::I32And, W::If(E)]);
        get(2, code);
        code.extend([
            W::GlobalSet(plan.priority),
            W::I32Const(1),
            W::GlobalSet(plan.active),
            W::Br(1),
            W::End,
        ]);
    }
    throw(Builtin::IllegalStateException, l, code);
    code.push(W::End);
    code.extend(event_ref());
    get(4, code);
    code.extend([
        W::StructSet {
            struct_type_index: ty,
            field_index: 2,
        },
        W::Br(0),
        W::End,
        W::End,
    ]);
    // A previous lifecycle callback may have queried BeanManager before
    // this observer registered its beans. Invalidate only its cached view.
    let manager = l.builtin_instance(Builtin::Cdi(cdi::Class::CdiManager));
    let mut managers: Vec<u32> = l.cdi_managers.values().copied().collect();
    managers.sort_unstable();
    for slot in managers {
        code.extend([
            W::GlobalGet(slot),
            W::RefIsNull,
            W::I32Eqz,
            W::If(E),
            W::GlobalGet(slot),
            cast(manager),
            NIL,
            W::StructSet {
                struct_type_index: manager,
                field_index: 1,
            },
            W::End,
        ]);
    }
}
