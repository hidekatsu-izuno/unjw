//! Resolve scalar conversions and recursive REST parameter beans at WAR compilation.
use super::*;
use crate::java::{
    classfile::{
        FINAL,
        signatures::{self, Argument, Type},
    },
    compiler::emit::rest::{Capture, Collection, Construction, Injection},
};

pub(super) struct Parameters<'a, F> {
    pub release: u16,
    pub opentelemetry: bool,
    pub converters: &'a mut BTreeMap<String, Converter>,
    pub variables: &'a BTreeMap<String, Capture>,
    pub path: &'a str,
    pub resolve: F,
}

pub(super) fn parts(ty: Option<&Type>) -> bool {
    let Some(Type::Class {
        name, arguments, ..
    }) = ty
    else {
        return false;
    };
    name == "java/util/List"
        && matches!(arguments.as_slice(),[Argument::Exact(Type::Class{name,..})] if name=="jakarta/ws/rs/core/EntityPart")
}

pub(super) fn returns_parts(method: &Method) -> bool {
    method
        .signature
        .as_deref()
        .and_then(signatures::method)
        .is_some_and(|sig| parts(Some(&sig.result)))
}

pub(super) fn formals(method: &Method) -> Vec<Type> {
    method
        .signature
        .as_deref()
        .and_then(signatures::method)
        .map(|signature| signature.formals)
        .unwrap_or_default()
}

fn injectable(annotations: &[RuntimeAnnotation]) -> bool {
    annotations.iter().any(|a| {
        matches!(
            a.descriptor.as_str(),
            "Ljakarta/ws/rs/QueryParam;"
                | "Ljakarta/ws/rs/HeaderParam;"
                | "Ljakarta/ws/rs/FormParam;"
                | "Ljakarta/ws/rs/PathParam;"
                | "Ljakarta/ws/rs/CookieParam;"
                | "Ljakarta/ws/rs/MatrixParam;"
                | "Ljakarta/ws/rs/BeanParam;"
                | "Ljakarta/ws/rs/core/Context;"
        )
    })
}

impl<F: FnMut(&str) -> Result<ClassFile>> Parameters<'_, F> {
    pub(super) fn bind(
        &mut self,
        ty: &str,
        generic: Option<&Type>,
        param: &[RuntimeAnnotation],
        active: &mut BTreeSet<String>,
        provider: bool,
    ) -> Result<Binding> {
        let path = self.path;
        validate(param)?;
        if param
            .iter()
            .any(|a| a.descriptor == "Ljakarta/ws/rs/BeanParam;")
        {
            let owner = ty
                .strip_prefix('L')
                .and_then(|t| t.strip_suffix(';'))
                .with_context(|| format!("invalid REST bean type {ty} on {path}"))?;
            ensure!(
                active.insert(owner.to_owned()),
                "recursive REST bean {owner} on {path}"
            );
            let bean = (self.resolve)(owner)?;
            let mut parents = Vec::new();
            let mut seen = BTreeSet::from([owner.to_owned()]);
            let mut current = &bean;
            while let Some(parent) = current.super_class.as_deref() {
                if parent == "java/lang/Object" {
                    break;
                }
                ensure!(
                    seen.insert(parent.to_owned()),
                    "cyclic REST bean hierarchy {owner}"
                );
                parents.push((self.resolve)(parent)?);
                current = parents.last().unwrap();
            }
            let plan = self.construct(&bean, &parents, active)?;
            active.remove(owner);
            return Ok(Binding {
                collection: None,
                input: Input::Bean(Box::new(plan)),
                default: None,
                converter: None,
            });
        }
        let collection = Collection::from_descriptor(ty);
        let element;
        let ty = if collection.is_some() {
            let Some(Type::Class {
                name, arguments, ..
            }) = generic
            else {
                bail!("missing REST collection element type for {ty} on {path}");
            };
            ensure!(
                ty == format!("L{name};"),
                "inconsistent REST collection signature on {path}"
            );
            let [
                Argument::Exact(Type::Class {
                    name, arguments, ..
                }),
            ] = arguments.as_slice()
            else {
                bail!("unsupported REST collection element type on {path}");
            };
            ensure!(
                arguments.is_empty(),
                "nested REST collection element on {path}"
            );
            element = format!("L{name};");
            &element
        } else {
            ty
        };
        let conversion = if ty == "Ljava/lang/String;" {
            None
        } else if let Some(scalar) = Converter::scalar(ty) {
            Some(scalar)
        } else if let Some(found) = self.converters.get(ty) {
            Some(found.clone())
        } else {
            let owner = ty
                .strip_prefix('L')
                .and_then(|t| t.strip_suffix(';'))
                .with_context(|| format!("unsupported REST parameter type {ty} on {path}"))?;
            let found = if crate::wasm::bytecode::declarations::runtime_class_exists(
                self.release,
                self.opentelemetry,
                owner,
            ) {
                let platform = crate::wasm::bytecode::declarations::platform_class_by_name(
                    self.release,
                    owner,
                )
                .with_context(|| format!("missing runtime declaration for {owner}"))?;
                converter(
                    owner,
                    platform.access,
                    platform
                        .methods
                        .iter()
                        .map(|(flags, m)| (*flags, m.name.as_str(), m.descriptor.as_str())),
                )
            } else {
                let input_class = (self.resolve)(owner)?;
                converter(
                    owner,
                    input_class.access,
                    input_class
                        .methods
                        .iter()
                        .map(|m| (m.access, m.name.as_str(), m.descriptor.as_str())),
                )
            };
            if let Some(found) = found {
                self.converters.insert(ty.to_owned(), found.clone());
                Some(found)
            } else if provider {
                Some(Converter::Required(owner.to_owned()))
            } else {
                bail!("unsupported REST parameter type {ty} on {path}");
            }
        };
        let encoded = param
            .iter()
            .any(|a| a.descriptor == "Ljakarta/ws/rs/Encoded;");
        let input = if let Some(key) = value(param, "Ljakarta/ws/rs/PathParam;")? {
            Input::Path(
                *self
                    .variables
                    .get(&key)
                    .with_context(|| format!("unbound path parameter {key} on {path}"))?,
            )
        } else if let Some(key) = value(param, "Ljakarta/ws/rs/QueryParam;")? {
            if encoded {
                Input::EncodedQuery(key)
            } else {
                Input::Query(key)
            }
        } else if let Some(key) = value(param, "Ljakarta/ws/rs/MatrixParam;")? {
            if encoded {
                Input::EncodedMatrix(key)
            } else {
                Input::Matrix(key)
            }
        } else if let Some(key) = value(param, "Ljakarta/ws/rs/CookieParam;")? {
            Input::Cookie(key)
        } else if let Some(key) = value(param, "Ljakarta/ws/rs/FormParam;")? {
            Input::Form(key)
        } else if let Some(key) = value(param, "Ljakarta/ws/rs/HeaderParam;")? {
            Input::Header(key)
        } else {
            bail!("unsupported REST parameter on {path}")
        };
        Ok(Binding {
            collection,
            input,
            default: value(param, "Ljakarta/ws/rs/DefaultValue;")?,
            converter: conversion,
        })
    }

    pub(super) fn construct(
        &mut self,
        bean: &ClassFile,
        parents: &[ClassFile],
        active: &mut BTreeSet<String>,
    ) -> Result<Construction> {
        let owner = &bean.name;
        ensure!(
            bean.access & (PUBLIC | ABSTRACT | INTERFACE) == PUBLIC,
            "invalid REST bean class {owner}"
        );
        // Choose the longest public constructor whose parameters all have
        // injection sources. Retain classfile order for equal arity.
        let mut selected = None;
        let mut arity = 0;
        for ctor in &bean.methods {
            if ctor.name != "<init>" || ctor.access & (PUBLIC | SYNTHETIC) != PUBLIC {
                continue;
            }
            let (types, _) = crate::wasm::dynamic_class::method_signature(&ctor.descriptor)
                .context("invalid REST constructor descriptor")?;
            if selected.is_some() && types.len() <= arity {
                continue;
            }
            let attrs = bean
                .runtime_parameter_annotations(&ctor.name, &ctor.descriptor)?
                .unwrap_or_default();
            if attrs.len() == types.len() && attrs.iter().all(|a| injectable(a)) {
                arity = types.len();
                selected = Some((ctor, types, attrs));
            }
        }
        let (ctor, types, attrs) = selected
            .with_context(|| format!("no injectable public REST constructor for {owner}"))?;
        let mut arguments = Vec::new();
        let generic = formals(ctor);
        for (i, (ty, param)) in types.into_iter().zip(attrs).enumerate() {
            arguments.push(self.bind(ty, generic.get(i), &param, active, false)?);
        }
        let mut members = Vec::new();
        for class in parents
            .iter()
            .rev()
            .filter(|c| c.access & INTERFACE == 0)
            .chain(std::iter::once(bean))
        {
            for field in &class.fields {
                let attrs =
                    class.runtime_member_annotations(&field.name, &field.descriptor, true)?;
                if !injectable(&attrs) {
                    continue;
                }
                ensure!(
                    class.access & PUBLIC != 0
                        && field.access & (PUBLIC | STATIC | FINAL) == PUBLIC,
                    "REST bean field {owner}.{} must be public, mutable and non-static",
                    field.name
                );
                members.push(Injection {
                    owner: class.name.clone(),
                    name: field.name.clone(),
                    descriptor: field.descriptor.clone(),
                    binding: self.bind(
                        &field.descriptor,
                        field
                            .signature
                            .as_deref()
                            .and_then(signatures::field)
                            .as_ref(),
                        &attrs,
                        active,
                        false,
                    )?,
                });
            }
            for m in &class.methods {
                if m.access & SYNTHETIC != 0 {
                    continue;
                }
                let attrs = class.runtime_member_annotations(&m.name, &m.descriptor, false)?;
                if !injectable(&attrs) {
                    continue;
                }
                let (args, result) = crate::wasm::dynamic_class::method_signature(&m.descriptor)
                    .context("invalid REST bean setter descriptor")?;
                ensure!(
                    class.access & PUBLIC != 0
                        && m.access & (PUBLIC | STATIC) == PUBLIC
                        && m.name.starts_with("set")
                        && args.len() == 1
                        && result == "V",
                    "invalid REST bean setter {owner}.{}",
                    m.name
                );
                members.push(Injection {
                    owner: class.name.clone(),
                    name: m.name.clone(),
                    descriptor: m.descriptor.clone(),
                    binding: self.bind(args[0], formals(m).first(), &attrs, active, false)?,
                });
            }
        }
        Ok(Construction {
            class: owner.clone(),
            descriptor: ctor.descriptor.clone(),
            arguments,
            members,
        })
    }
}
