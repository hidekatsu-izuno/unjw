//! Standalone adapters used to access built-in classes from late-loaded code.
use super::*;

fn builtin_linker<R: Read + Seek>(
    archive: BinaryArchive<R>,
    target: JavaVersion,
    abi: dynamic_class::BuiltinAbi,
) -> Linker<R> {
    let mut linker = Linker::new(archive, target, false);
    linker.classes.set_builtin_abi(abi);
    linker
}

// Only calls with a receiver require the already allocated shared classes.
fn receiver_linker<R: Read + Seek>(
    archive: BinaryArchive<R>,
    target: JavaVersion,
    abi: dynamic_class::BuiltinAbi,
) -> Result<Linker<R>> {
    let mut linker = builtin_linker(archive, target, abi);
    linker.enable_runtime_class_definition()?;
    linker.allocated.extend(linker.classes.shared_receivers());
    Ok(linker)
}

fn emit_entry<R: Read + Seek>(linker: Linker<R>, entry: u32) -> Result<Vec<u8>> {
    emit_archive(
        linker,
        &[(dynamic_class::BUILTIN_DISPATCH_ENTRY, entry)],
        &[],
    )
}

pub(in crate::wasm) fn builtin_static_field(
    target: JavaVersion,
    base: &str,
    name: &str,
    descriptor: &str,
) -> Option<dynamic_class::BuiltinStaticField> {
    let mut pending = vec![Builtin::by_name(base)?];
    let mut visited = HashSet::new();
    let release = target.release();
    while let Some(builtin) = pending.pop() {
        if !visited.insert(builtin.name()) || !builtin.available(release) {
            continue;
        }
        let flags = if object_constants(builtin, release).is_some_and(|names| names.contains(&name))
            && descriptor == super::super::declarations::object_descriptor(builtin, name)
        {
            Some(object_constant_access(builtin))
        } else {
            super::super::declarations::literal_fields(builtin, release)
                .find(|field| field.name == name && field.descriptor == descriptor)
                .map(|field| field.access)
        };
        if let Some(flags) = flags {
            return Some(dynamic_class::BuiltinStaticField {
                declaring: builtin.name(),
                flags,
            });
        }
        pending.extend(builtin.parent());
        pending.extend(
            super::super::declarations::interfaces(builtin, release)
                .into_iter()
                .rev(),
        );
    }
    None
}

pub(in crate::wasm) fn compile_builtin_static_field<R: Read + Seek>(
    archive: BinaryArchive<R>,
    target: JavaVersion,
    reference: FieldRef,
    abi: dynamic_class::BuiltinAbi,
) -> Result<Vec<u8>> {
    let mut linker = builtin_linker(archive, target, abi);
    linker.enable_runtime_class_definition()?;
    let entry = linker.request(Task::BuiltinStaticField(reference));
    emit_entry(linker, entry)
}

pub(in crate::wasm) fn inherited_builtin_field<R: Read + Seek>(
    archive: BinaryArchive<R>,
    target: JavaVersion,
    superclass: &str,
    caller_superclass: Option<&str>,
    name: &str,
    descriptor: &str,
) -> Result<Option<dynamic_class::BuiltinInstanceField>> {
    let mut linker = Linker::new(archive, target, false);
    let reference = FieldRef {
        class: superclass.into(),
        name: name.into(),
        descriptor: descriptor.into(),
    };
    let mut current = Builtin::by_name(superclass);
    while let Some(builtin) = current {
        if !builtin.available(target.release()) {
            break;
        }
        let owner = linker.classes.load_builtin(builtin);
        if let Some((slot, flags)) = linker.builtin_instance_field(owner, &reference) {
            let caller_is_subclass =
                caller_superclass
                    .and_then(Builtin::by_name)
                    .is_some_and(|base| {
                        let caller = linker.classes.load_builtin(base);
                        linker.classes.is_assignable(caller, owner)
                    });
            return Ok(Some(dynamic_class::BuiltinInstanceField {
                declaring: builtin.name(),
                position: slot.index as usize,
                flags,
                caller_is_subclass,
            }));
        }
        current = builtin.parent();
    }
    Ok(None)
}

pub(in crate::wasm) fn compile_builtin_dispatch<R: Read + Seek>(
    archive: BinaryArchive<R>,
    target: JavaVersion,
    actual: &str,
    owner: &str,
    name: &str,
    descriptor: &str,
    interface: bool,
    builtin_abi: dynamic_class::BuiltinAbi,
) -> Result<Vec<u8>> {
    let mut linker = receiver_linker(archive, target, builtin_abi)?;
    let class = linker.classes.load(actual)?;
    // Builtin loaders use the ClassLoader layout even though the Java class is abstract.
    // This entry dispatches an existing receiver and does not execute JVM `new`.
    ensure!(
        linker.classes.builtin(class).is_some(),
        "invalid builtin dispatch receiver {actual}"
    );
    linker.allocated.insert(class);
    let entry = linker.request(Task::DispatchEntry(
        class,
        DispatchEntryKind::Builtin(interface),
        MethodRef {
            class: owner.into(),
            name: name.into(),
            descriptor: descriptor.into(),
        },
    ));
    emit_entry(linker, entry)
}

pub(in crate::wasm) fn builtin_reflection_uses_caller(
    method: &dynamic_class::BuiltinReflectiveMethod,
    target: JavaVersion,
) -> bool {
    reflection::builtin_method_uses_caller(&method.reference(), target.release())
}

pub(in crate::wasm) fn compile_builtin_reflection<R: Read + Seek>(
    archive: BinaryArchive<R>,
    target: JavaVersion,
    method: &dynamic_class::BuiltinReflectiveMethod,
    caller: Option<&str>,
    abi: dynamic_class::BuiltinAbi,
) -> Result<Vec<u8>> {
    let mut linker = receiver_linker(archive, target, abi)?;
    let caller = caller.map(|name| linker.classes.load(name)).transpose()?;
    let entry = linker.request(Task::BuiltinReflectiveEntry(caller, method.reference()));
    emit_entry(linker, entry)
}

pub(in crate::wasm) fn compile_resolution_throwable<R: Read + Seek>(
    archive: BinaryArchive<R>,
    target: JavaVersion,
    name: &str,
    has_message: bool,
    abi: dynamic_class::BuiltinAbi,
) -> Result<Vec<u8>> {
    let mut linker = builtin_linker(archive, target, abi);
    let entry = linker.request(Task::ConstructResolutionThrowable(name.into(), has_message));
    let classifier = linker.object_class_function();
    emit_archive(
        linker,
        &[
            (dynamic_class::RESOLUTION_THROWABLE, entry),
            (dynamic_class::OBJECT_CLASS, classifier),
        ],
        &[],
    )
}

pub(in crate::wasm) fn compile_builtin_proxy<R: Read + Seek>(
    archive: BinaryArchive<R>,
    target: JavaVersion,
    proxy: dynamic_class::RuntimeProxy<'_>,
    checked: bool,
    abi: dynamic_class::BuiltinAbi,
) -> Result<Vec<u8>> {
    let linker = builtin_linker(archive, target, abi);
    emit_runtime_proxy(linker, proxy, &[], &dynamic_class::LinkedNames::default(), checked)
}

pub(super) fn emit_runtime_proxy<R: Read + Seek>(
    mut linker: Linker<R>,
    proxy: dynamic_class::RuntimeProxy<'_>,
    hierarchy: &[dynamic_class::LinkedClass<'_>],
    names: &dynamic_class::LinkedNames,
    checked: bool,
) -> Result<Vec<u8>> {
    let mut interfaces = Vec::with_capacity(proxy.interfaces.len());
    for interface in proxy.interfaces {
        let name = match interface {
            dynamic_class::ProxyInterface::Linked(id) => {
                let entry = hierarchy
                    .iter()
                    .find(|entry| entry.identity.id == *id)
                    .context("missing proxy interface in the linked hierarchy")?;
                names.class(entry)
            }
            dynamic_class::ProxyInterface::Builtin(name) => name,
        };
        interfaces.push(linker.classes.load(name)?);
    }
    linker.enable_runtime_class_definition()?;
    let mut plan = std::mem::take(&mut linker.proxies);
    let class = plan.define_runtime(interfaces, proxy.ordinal, proxy.lambda, &mut linker)?;
    linker.proxies = plan;
    linker.runtime_proxy = Some(match class {
        proxy::RuntimeDefinition::Class(class) => RuntimeProxyState::Ready {
            class,
            loader: linker.global(Value::Ref(OBJECT)),
            module: linker.global(Value::Ref(OBJECT)),
        },
        proxy::RuntimeDefinition::Missing(missing) => RuntimeProxyState::Missing(missing),
        proxy::RuntimeDefinition::Incompatible(message) if checked => {
            return Err(dynamic_class::ProxyConflict(message).into());
        }
        proxy::RuntimeDefinition::Incompatible(message) => {
            RuntimeProxyState::Incompatible(crate::wasm::bytecode::concat::word(&message, &mut linker))
        }
    });
    let entry = linker.request(Task::RuntimeProxyCreate);
    let mut exports = vec![(dynamic_class::RUNTIME_PROXY_FACTORY, entry)];
    if let Some(RuntimeProxyState::Ready { class, .. }) = linker.runtime_proxy {
        let interfaces = linker.proxy_interfaces(class).to_vec();
        let mut types = proxy::signature_types(&interfaces, false, &mut linker)?;
        for (_, descriptor) in proxy.lambda.into_iter().flat_map(|shape| &shape.bridges) {
            anyhow::ensure!(
                dynamic_class::method_signature(descriptor).is_some(),
                "invalid bridge descriptor"
            );
            for name in dynamic_class::descriptor_classes(descriptor) {
                types.push(linker.classes.load(name)?);
            }
        }
        if !types.is_empty() {
            exports.push((
                dynamic_class::RUNTIME_PROXY_TYPES,
                linker.request(Task::RuntimeProxyTypes(types)),
            ));
        }
    }
    emit_archive(linker, &exports, &[])
}

pub(in crate::wasm) fn compile_builtin_proxy_default<R: Read + Seek>(
    archive: BinaryArchive<R>,
    target: JavaVersion,
    owner: &str,
    method: dynamic_class::ProxyDefault<'_>,
    abi: dynamic_class::BuiltinAbi,
) -> Result<Vec<u8>> {
    let mut linker = builtin_linker(archive, target, abi);
    let class = linker.classes.load(owner)?;
    emit_proxy_default(linker, class, method)
}

pub(super) fn emit_proxy_default<R: Read + Seek>(
    mut linker: Linker<R>,
    owner: u32,
    method: dynamic_class::ProxyDefault<'_>,
) -> Result<Vec<u8>> {
    let reference = MethodRef {
        class: linker.classes.name(owner).into(),
        name: method.name.into(),
        descriptor: method.descriptor.into(),
    };
    let declaration = linker.resolve_method(owner, &reference, false)?;
    ensure!(
        declaration.owner == owner
            && linker.classes.is_interface(owner)
            && declaration.access & (PUBLIC | STATIC | ABSTRACT) == PUBLIC,
        "invalid proxy default method declaration"
    );
    let entry = linker.request(Task::ProxyDefaultEntry(owner, declaration.method));
    emit_archive(linker, &[(dynamic_class::PROXY_DEFAULT_ENTRY, entry)], &[])
}
