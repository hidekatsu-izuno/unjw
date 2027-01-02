//! JVM field resolution and access for symbols linked at runtime.

use crate::runtime_cli::archive::object::RootedGcExt as _;
use std::collections::HashSet;

use unjw::wasm::dynamic_class::{
    self, FINAL_ACCESS as FINAL, FieldError, FieldOperation, INTERFACE_ACCESS as INTERFACE,
    PRIVATE_ACCESS as PRIVATE, PROTECTED_ACCESS as PROTECTED, PUBLIC_ACCESS as PUBLIC,
    STATIC_ACCESS as STATIC,
};
use wasmtime::{
    Caller, ExternType, Func, Instance, Linker, Rooted, StoreContextMut, Val,
    error::Context,
};

use super::super::{DefinedClasses, array_classes, constraints};
use super::{
    GuestArray, Object, Payload, Result, Runtime, WasiAccess, call_storage, char_array, linkage,
    receiver_class, storage_accessor, structure,
};

#[derive(Clone)]
pub(in crate::runtime_cli::archive::dynamic_classes) enum Binding {
    Resolved(Resolved),
    Failed(Failure),
}

#[derive(Clone, Copy)]
pub(in crate::runtime_cli::archive::dynamic_classes) struct Resolved {
    declaring: Storage,
    position: usize,
    flags: u16,
    protected_receiver: bool,
    requires_initializer: bool,
    check_loader_constraint: bool,
}

#[derive(Clone, Copy)]
enum Storage {
    Defined(i32),
    Builtin { symbolic: i32 },
    Constant(Instance, Func),
}

#[derive(Clone)]
pub(in crate::runtime_cli::archive::dynamic_classes) struct Failure {
    kind: FieldError,
    detail: Option<String>,
}

pub(in crate::runtime_cli::archive::dynamic_classes) fn bind<'m, T: 'static>(
    mut store: StoreContextMut<'_, T>,
    state: fn(&mut T) -> &mut Runtime,
    wasi: WasiAccess<T>,
    linker: &mut Linker<T>,
    imports: impl Iterator<Item = wasmtime::ImportType<'m>>,
) -> Result<()> {
    for import in imports {
        if linker.try_get_by_import(&mut store, &import)?.is_some() {
            continue;
        }
        let ExternType::Func(ty) = import.ty() else {
            return Err(wasmtime::format_err!("invalid symbolic field import"));
        };
        let operation = import
            .name()
            .split_once('/')
            .and_then(|(name, _)| FieldOperation::from_name(name))
            .context("invalid symbolic field operation")?;
        let body = Func::new(&mut store, ty, move |mut caller, args, results| {
            let (args, [source, symbolic, index, initializer, chars]) = args
                .split_last_chunk()
                .context("missing symbolic field operands")?;
            let source = structure(&mut caller, *source)?.context("missing field caller mirror")?;
            let symbolic =
                structure(&mut caller, *symbolic)?.context("missing symbolic field class")?;
            let index = u16::try_from(index.unwrap_i32())
                .ok()
                .filter(|&index| index != 0)
                .context("invalid field constant index")?;
            let owner = linkage::linkage_id(&mut caller, state, source)?
                .context("missing field caller class")?;
            let cached = state(caller.data_mut()).defined_classes.classes[&owner]
                .field_resolutions
                .get(&index)
                .cloned();
            let binding = if let Some(binding) = cached {
                binding
            } else {
                let symbol = linkage::linkage_id(&mut caller, state, symbolic)?
                    .context("missing symbolic field class identity")?;
                let binding = resolve(&mut caller, state, wasi, (owner, source), symbol, index)?;
                state(caller.data_mut())
                    .defined_classes
                    .classes
                    .get_mut(&owner)
                    .context("missing field constant owner")?
                    .field_resolutions
                    .entry(index)
                    .or_insert(binding)
                    .clone()
            };
            let initializer = initializer.unwrap_i32() != 0;
            let field = match binding {
                Binding::Failed(error) => return throw(&mut caller, *chars, error),
                Binding::Resolved(field) => field,
            };
            if (field.flags & STATIC != 0) != operation.is_static() {
                let definitions = &state(caller.data_mut()).defined_classes;
                let member = field_label(definitions, owner, index)?;
                let kind = if operation.is_static() {
                    "static"
                } else {
                    "non-static"
                };
                return throw(
                    &mut caller,
                    *chars,
                    Failure {
                        kind: FieldError::WrongKind,
                        detail: Some(format!("Expected {kind} field {member}")),
                    },
                );
            }
            if operation.write()
                && field.flags & FINAL != 0
                && (!matches!(field.declaring, Storage::Defined(id) if id == owner)
                    || field.requires_initializer && !initializer)
            {
                let definitions = &state(caller.data_mut()).defined_classes;
                let member = field_label(definitions, owner, index)?;
                let scope = if operation.is_static() {
                    "static"
                } else {
                    "non-static"
                };
                let message = if !matches!(field.declaring, Storage::Defined(id) if id == owner) {
                    let caller = definitions.classes[&owner].class.name().replace('/', ".");
                    format!(
                        "Update to {scope} final field {member} attempted from a different class ({caller}) than the field's declaring class"
                    )
                } else {
                    format!(
                        "Update to {scope} final field {member} attempted outside its initializing method"
                    )
                };
                return throw(
                    &mut caller,
                    *chars,
                    Failure {
                        kind: FieldError::Inaccessible,
                        detail: Some(message),
                    },
                );
            }
            let location = match field.declaring {
                Storage::Defined(id) => (id, field.position),
                Storage::Constant(image, getter) => {
                    return array_classes::call(&mut caller, state, image, getter, args, results);
                }
                Storage::Builtin { symbolic } => {
                    let receiver = args[0];
                    if receiver.unwrap_anyref().is_none() {
                        return throw(
                            &mut caller,
                            *chars,
                            Failure {
                                kind: FieldError::NullReceiver,
                                detail: None,
                            },
                        );
                    }
                    let actual = receiver_class(&mut caller, state, receiver)?;
                    let definitions = &state(caller.data_mut()).defined_classes;
                    if !actual.is_some_and(|id| {
                        linkage::inherits(definitions, id, symbolic)
                            && (!field.protected_receiver
                                || linkage::inherits(definitions, id, owner))
                    }) {
                        return throw(
                            &mut caller,
                            *chars,
                            Failure {
                                kind: FieldError::Inaccessible,
                                detail: Some("incompatible inherited field receiver".into()),
                            },
                        );
                    }
                    let object = structure(&mut caller, receiver)?
                        .context("missing inherited field receiver")?;
                    if operation.write() {
                        object.set_payload_field(&mut caller, field.position, args[1])?;
                    } else {
                        results[0] = object.payload_field(&mut caller, field.position)?;
                    }
                    return Ok(());
                }
            };
            // HotSpot initializes the declaring class before imposing a static
            // field's loading constraint.
            let static_accessor = if operation.is_static() {
                Some(storage_accessor(
                    &mut caller,
                    state,
                    wasi,
                    location,
                    operation,
                    args,
                )?)
            } else {
                None
            };
            if field.check_loader_constraint {
                let binding = constrain(&mut caller, state, owner, field)?;
                let definitions = &mut state(caller.data_mut()).defined_classes;
                let cached = definitions
                    .classes
                    .get_mut(&owner)
                    .context("missing field constant owner")?
                    .field_resolutions
                    .get_mut(&index)
                    .context("missing field binding")?;
                if matches!(cached, Binding::Resolved(_)) {
                    *cached = binding;
                }
                if let Binding::Failed(failure) = cached {
                    let failure = failure.clone();
                    return throw(&mut caller, *chars, failure);
                }
            }
            if let Some((image, accessor)) = static_accessor {
                array_classes::call(&mut caller, state, image, accessor, args, results)
            } else {
                let receiver = *args.first().context("missing instance field receiver")?;
                if receiver.unwrap_anyref().is_none() {
                    return throw(
                        &mut caller,
                        *chars,
                        Failure {
                            kind: FieldError::NullReceiver,
                            detail: None,
                        },
                    );
                }
                if field.protected_receiver {
                    let actual = receiver_class(&mut caller, state, receiver)?;
                    let definitions = &state(caller.data_mut()).defined_classes;
                    if !actual.is_some_and(|actual| linkage::inherits(definitions, actual, owner)) {
                        return throw(
                            &mut caller,
                            *chars,
                            Failure {
                                kind: FieldError::Inaccessible,
                                detail: Some("incompatible protected field receiver".into()),
                            },
                        );
                    }
                }
                call_storage(&mut caller, state, wasi, location, operation, args, results)
            }
        });
        linker.define(&store, import.module(), import.name(), body)?;
    }
    Ok(())
}

fn resolve<T: 'static>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut Runtime,
    wasi: WasiAccess<T>,
    (owner, source): (i32, Object),
    symbolic: i32,
    index: u16,
) -> Result<Binding> {
    let definitions = &state(caller.data_mut()).defined_classes;
    let from = definitions.classes[&owner].class.clone();
    let (symbolic_name, name, descriptor) = from
        .field_symbol(index)
        .map_err(|error| wasmtime::format_err!("{error:#}"))?;
    let name = name.as_str();
    let descriptor = descriptor.as_str();
    let found = lookup(definitions, symbolic, name, descriptor);
    if let Some(Declaration::Constant(field)) = found {
        if field.flags & PUBLIC == 0 {
            return Ok(Binding::Failed(Failure {
                kind: FieldError::Inaccessible,
                detail: Some(format!(
                    "{} cannot access field {}.{name}",
                    from.name().replace('/', "."),
                    field.declaring.replace('/', ".")
                )),
            }));
        }
        super::super::require_compiler()?;
        let wasm = field
            .compile(
                from.target(),
                name,
                descriptor,
                linkage::builtin_abi(caller),
            )
            .map_err(|error| wasmtime::format_err!("{error:#}"))?;
        let image = super::instantiate_image(caller, state, wasi, &wasm)
            .map_err(|error| wasmtime::format_err!("{error:#}"))?;
        let getter = image
            .get_func(&mut *caller, dynamic_class::BUILTIN_DISPATCH_ENTRY)
            .context("missing builtin field getter")?;
        return Ok(Binding::Resolved(Resolved {
            declaring: Storage::Constant(image, getter),
            position: 0,
            flags: field.flags,
            protected_receiver: false,
            requires_initializer: false,
            check_loader_constraint: false,
        }));
    }
    let Some(Declaration::Defined(declaring, position, flags)) = found else {
        // Builtins have no classfile entry in the runtime registry. Only
        // search them after exhausting application declarations and interfaces.
        if let Some(base) = builtin_superclass(definitions, symbolic)
            && let Some(field) = dynamic_class::builtin_instance_field(
                from.target(),
                base,
                builtin_superclass(definitions, owner),
                name,
                descriptor,
            )
            .map_err(|error| wasmtime::format_err!("{error:#}"))?
        {
            let protected = field.flags & PROTECTED != 0 && field.caller_is_subclass;
            if field.flags & PUBLIC == 0 && !protected {
                return Ok(Binding::Failed(Failure {
                    kind: FieldError::Inaccessible,
                    detail: Some(format!(
                        "{} cannot access field {}.{name}",
                        from.name().replace('/', "."),
                        field.declaring.replace('/', ".")
                    )),
                }));
            }
            return Ok(Binding::Resolved(Resolved {
                declaring: Storage::Builtin { symbolic },
                position: field.position,
                flags: field.flags,
                protected_receiver: protected,
                requires_initializer: false,
                check_loader_constraint: false,
            }));
        }
        return Ok(Binding::Failed(Failure {
            kind: FieldError::Missing,
            detail: Some(dynamic_class::missing_field_message(
                from.target().release(),
                &symbolic_name.replace('/', "."),
                name,
                descriptor,
            )),
        }));
    };
    let to = definitions.classes[&declaring].class.clone();
    let subclass = linkage::inherits(definitions, owner, declaring);
    let mut protected_receiver = false;
    let allowed = if flags & PUBLIC != 0 || owner == declaring {
        true
    } else if flags & PRIVATE != 0 {
        let mirror = definitions
            .mirror(declaring)?
            .upgrade(&mut *caller)?
            .context("missing field declaration mirror")?;
        let access = caller
            .get_export(dynamic_class::CONSTRUCTOR_ACCESS)
            .and_then(|export| export.into_func())
            .context("missing field access check")?;
        let mut result = [Val::I32(0)];
        access.call(
            &mut *caller,
            &[
                Val::AnyRef(Some(source.to_anyref().into())),
                Val::AnyRef(Some(mirror.into())),
                Val::I32(to.reflected_method_flags(flags)),
                Val::AnyRef(None),
            ],
            &mut result,
        )?;
        result[0].unwrap_i32() != 0
    } else {
        let from_loader = linkage::loader_for(caller, state, owner)?;
        let to_loader = linkage::loader_for(caller, state, declaring)?;
        let same_package = package(from.name()) == package(to.name())
            && Rooted::ref_eq(&*caller, &from_loader, &to_loader)?;
        let protected = flags & PROTECTED != 0 && subclass;
        protected_receiver = protected && !same_package;
        same_package || protected
    };
    let member = format!("{}.{}", to.name().replace('/', "."), name);
    if !allowed {
        return Ok(Binding::Failed(Failure {
            kind: FieldError::Inaccessible,
            detail: Some(format!(
                "{} cannot access field {member}",
                from.name().replace('/', ".")
            )),
        }));
    }
    Ok(Binding::Resolved(Resolved {
        declaring: Storage::Defined(declaring),
        position,
        flags,
        protected_receiver,
        requires_initializer: to.class_file_major_version() >= 53,
        check_loader_constraint: owner != declaring
            && dynamic_class::descriptor_classes(descriptor).any(|name| !name.starts_with("java/")),
    }))
}

fn constrain<T>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut Runtime,
    owner: i32,
    mut field: Resolved,
) -> Result<Binding> {
    let Storage::Defined(id) = field.declaring else {
        unreachable!("built-in storage uses bootstrap types");
    };
    let declaring = state(caller.data_mut()).defined_classes.classes[&id]
        .class
        .clone();
    let (name, descriptor, _) = declaring
        .fields()
        .nth(field.position)
        .context("missing resolved field")?;
    let left = linkage::loader_for(caller, state, owner)?;
    let right = linkage::loader_for(caller, state, id)?;
    if constraints::impose(caller, state, [(left, right, descriptor)])?.is_some() {
        let class = declaring.name().replace('/', ".");
        return Ok(Binding::Failed(Failure {
            kind: FieldError::LoaderConstraint,
            detail: Some(format!(
                "loader constraint violation resolving field {class}.{name}"
            )),
        }));
    }
    field.check_loader_constraint = false;
    Ok(Binding::Resolved(field))
}

fn builtin_superclass(classes: &DefinedClasses, mut id: i32) -> Option<&str> {
    loop {
        let definition = classes.classes.get(&id)?;
        if definition.class.access() & INTERFACE != 0 {
            return None;
        }
        let parent = definition.class.superclass()?;
        let Some(&next) = definition
            .dependencies
            .iter()
            .find(|id| classes.classes[id].class.access() & INTERFACE == 0)
        else {
            return Some(parent);
        };
        id = next;
    }
}

enum Declaration {
    Defined(i32, usize, u16),
    Constant(dynamic_class::BuiltinStaticField),
}

fn lookup(
    classes: &DefinedClasses,
    symbolic: i32,
    name: &str,
    descriptor: &str,
) -> Option<Declaration> {
    enum Candidate<'a> {
        Defined(i32),
        Builtin(&'a str),
    }

    let mut visited = HashSet::new();
    let mut pending = vec![Candidate::Defined(symbolic)];
    while let Some(candidate) = pending.pop() {
        let id = match candidate {
            Candidate::Defined(id) => id,
            Candidate::Builtin(base) => {
                let target = classes.classes[&symbolic].class.target();
                if let Some(field) =
                    dynamic_class::BuiltinStaticField::lookup(target, base, name, descriptor)
                {
                    return Some(Declaration::Constant(field));
                }
                continue;
            }
        };
        if !visited.insert(id) {
            continue;
        }
        let definition = &classes.classes[&id];
        if let Some((position, (_, _, flags))) = definition
            .class
            .fields()
            .enumerate()
            .find(|(_, (field, kind, _))| *field == name && *kind == descriptor)
        {
            return Some(Declaration::Defined(id, position, flags));
        }
        // Preserve classfile interface order, including bootstrap interfaces
        // which have no entry in the application loader's dependency list.
        let mut push = |parent| {
            let candidate = definition
                .dependencies
                .iter()
                .find(|id| classes.classes[id].class.name() == parent)
                .map_or(Candidate::Builtin(parent), |id| Candidate::Defined(*id));
            pending.push(candidate);
        };
        if definition.class.access() & INTERFACE == 0
            && let Some(parent) = definition.class.superclass()
        {
            push(parent);
        }
        for interface in definition.class.interfaces().iter().rev() {
            push(interface);
        }
    }
    None
}

fn package(name: &str) -> &str {
    name.rsplit_once('/').map_or("", |(package, _)| package)
}

fn field_label(classes: &DefinedClasses, owner: i32, index: u16) -> Result<String> {
    let (symbolic, name, _) = classes.classes[&owner]
        .class
        .field_symbol(index)
        .map_err(|error| wasmtime::format_err!("{error:#}"))?;
    Ok(format!("{}.{name}", symbolic.replace('/', ".")))
}

fn throw<T>(caller: &mut Caller<'_, T>, chars: Val, failure: Failure) -> Result<()> {
    let throw = caller
        .get_export(dynamic_class::THROW_FIELD_LINKAGE)
        .and_then(|export| export.into_func())
        .context("missing field linkage error handler")?;
    let detail = if let Some(detail) = failure.detail {
        let template: GuestArray = chars
            .unwrap_anyref()
            .context("missing field message template")?
            .rooted_array(&mut *caller)?
            .context("invalid field message template")?;
        Some(char_array(caller, &template, detail.encode_utf16())?.to_anyref())
    } else {
        None
    };
    throw.call(
        &mut *caller,
        &[Val::I32(failure.kind as i32), Val::AnyRef(detail.map(Into::into))],
        &mut [],
    )?;
    Err(wasmtime::format_err!(
        "field linkage error handler returned"
    ))
}
