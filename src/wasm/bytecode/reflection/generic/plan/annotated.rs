use crate::java::classfile::{
    ClassFile, ENUM, STATIC, TypeAnnotation, TypeAnnotationTarget as Target, TypePathStep as Step,
};
use crate::wasm::bytecode::annotation::declarations::embedded_annotations;

use super::*;
use crate::wasm::bytecode::reflection::generic::ANNOTATED_ARRAY;

#[derive(Clone, Copy)]
struct Site<'a> {
    annotations: &'a [TypeAnnotation],
    target: Option<Target>,
}

impl<'a> Site<'a> {
    fn new(annotations: &'a [TypeAnnotation], target: Target) -> Self {
        Self {
            annotations,
            target: Some(target),
        }
    }

    fn empty() -> Self {
        Self {
            annotations: &[],
            target: None,
        }
    }

    fn emit<R: Read + Seek>(self, path: &[Step], linker: &mut Linker<R>) -> Linked<Code> {
        let matched = self
            .annotations
            .iter()
            .filter(|entry| Some(entry.target) == self.target && entry.path == path)
            .map(|entry| &entry.annotation);
        embedded_annotations(matched, linker)
            .map_err(|error| Failure::Annotation(error.to_string()))
    }
}

impl Plan {
    pub(super) fn scan_variable_annotations<R: Read + Seek>(
        &self,
        table: &mut Table,
        members: &[Member],
        linker: &mut Linker<R>,
    ) {
        for (id, variable) in self.variables.iter().enumerate().skip(table.scanned) {
            let result = self
                .type_parameter_annotations(
                    &variable.parameter.name,
                    variable.scope,
                    members,
                    linker,
                )
                .and_then(|(position, annotations)| {
                    let site = u8::try_from(position)
                        .ok()
                        .map_or_else(Site::empty, |position| {
                            let target = if variable.scope.executable.is_some() {
                                Target::MethodTypeParameter(position)
                            } else {
                                Target::ClassTypeParameter(position)
                            };
                            Site::new(annotations.as_deref().unwrap_or_default(), target)
                        });
                    site.emit(&[], linker)
                });
            table.row(id as u32, 0, finish(result, linker));
        }
        table.scanned = self.variables.len();
    }

    pub(super) fn scan_annotated<R: Read + Seek>(
        &mut self,
        query: Annotated,
        table: &mut Table,
        members: &[Member],
        linker: &mut Linker<R>,
    ) {
        match query {
            Annotated::Superclass | Annotated::Interfaces | Annotated::Component => {
                for owner in linker.reflected_classes() {
                    if !table.classes.insert(owner) {
                        continue;
                    }
                    if query == Annotated::Component {
                        let Some(file) = linker.classes.file(owner) else {
                            continue;
                        };
                        for (index, component) in
                            file.record_components().into_iter().flatten().enumerate()
                        {
                            let result = self.annotated_field(
                                &file,
                                component
                                    .signature
                                    .as_deref()
                                    .unwrap_or(&component.descriptor),
                                component.visible_type_annotations.as_deref(),
                                Scope::class(owner),
                                linker,
                            );
                            table.row(owner, index as u32, finish(result, linker));
                        }
                    } else {
                        let result = self.annotated_class(query, owner, linker);
                        table.row(owner, 0, finish(result, linker));
                    }
                }
            }
            Annotated::Bounds => {
                while table.scanned < self.variables.len() {
                    let id = table.scanned;
                    let variable = &self.variables[id];
                    let scope = variable.scope;
                    let parameter = variable.parameter.clone();
                    let result = self.annotated_bounds(&parameter, scope, members, linker);
                    table.row(id as u32, 0, finish(result, linker));
                    table.scanned += 1;
                }
            }
            _ => {
                for (id, member) in members.iter().enumerate().skip(table.scanned) {
                    if (query == Annotated::Field) != (member.kind == Kind::Field) {
                        continue;
                    }
                    let id = id as u32;
                    if matches!(query, Annotated::Formals | Annotated::Parameter) {
                        let params = self.annotated_parameters(id, member, linker);
                        if query == Annotated::Parameter {
                            for (index, result) in params.into_iter().enumerate() {
                                table.row(id, index as u32, finish(result, linker));
                            }
                        } else {
                            let result = annotated_array(params, linker);
                            table.row(id, 0, finish(result, linker));
                        }
                    } else {
                        let result = self.annotated_member(query, id, member, linker);
                        table.row(id, 0, finish(result, linker));
                    }
                }
                table.scanned = members.len();
            }
        }
    }

    fn annotated_class<R: Read + Seek>(
        &mut self,
        query: Annotated,
        owner: u32,
        linker: &mut Linker<R>,
    ) -> Linked<Code> {
        let superclass = query == Annotated::Superclass;
        if owner == OBJECT
            || linker.classes.name(owner).starts_with('[')
            || superclass && linker.classes.is_interface(owner)
        {
            return if superclass {
                Ok(vec![W::RefNull(NULL_REF)])
            } else {
                type_array(Vec::new(), 0, ANNOTATED_ARRAY, linker)
            };
        }
        let scope = Scope::class(owner);
        let signature = self.metadata.class_signature(owner, linker)?;
        let file = linker.classes.file(owner);
        let annotations = self.metadata.class_annotations(owner, file.as_deref())?;
        let annotations = annotations.as_deref().unwrap_or_default();
        if superclass {
            let Some(parent) = linker.classes.parent(owner) else {
                return Ok(vec![W::RefNull(NULL_REF)]);
            };
            let raw;
            let ty = if let Some(signature) = &signature {
                &signature.parents[0]
            } else {
                raw = raw_type(linker.classes.name(parent).to_owned());
                &raw
            };
            let site = Site::new(annotations, Target::Supertype(u16::MAX));
            self.annotated_type(ty, scope, site, &[], linker)
        } else {
            let raw;
            let types = if let Some(signature) = &signature {
                &signature.parents[1..]
            } else {
                raw = linker
                    .classes
                    .interfaces(owner)
                    .iter()
                    .map(|&parent| raw_type(linker.classes.name(parent).to_owned()))
                    .collect::<Vec<_>>();
                &raw
            };
            let entries = types
                .iter()
                .enumerate()
                .map(|(index, ty)| {
                    let site = Site::new(annotations, Target::Supertype(index as u16));
                    self.annotated_type(ty, scope, site, &[], linker)
                })
                .collect::<Vec<_>>();
            annotated_array(entries, linker)
        }
    }

    fn annotated_field<R: Read + Seek>(
        &mut self,
        file: &ClassFile,
        signature: &str,
        attribute: Option<&[u8]>,
        scope: Scope,
        linker: &mut Linker<R>,
    ) -> Linked<Code> {
        let ty = signatures::field(signature).ok_or(Failure::Format)?;
        let annotations = read_annotations(file, attribute)?;
        self.annotated_type(
            &ty,
            scope,
            Site::new(&annotations, Target::Field),
            &[],
            linker,
        )
    }

    fn annotated_member<R: Read + Seek>(
        &mut self,
        query: Annotated,
        id: u32,
        member: &Member,
        linker: &mut Linker<R>,
    ) -> Linked<Code> {
        if query == Annotated::Receiver {
            return self.annotated_receiver(id, member, linker);
        }
        let scope = Scope::member(id, member);
        let file = linker.classes.file(member.owner);
        if query == Annotated::Field {
            if let Some(file) = &file
                && let Some(field) = file.fields.iter().find(|field| {
                    field.name == member.reference.name
                        && field.descriptor == member.reference.descriptor
                })
            {
                return self.annotated_field(
                    file,
                    field.signature.as_deref().unwrap_or(&field.descriptor),
                    field.visible_type_annotations.as_deref(),
                    scope,
                    linker,
                );
            }
            let ty = match Self::platform_field_signature(member, linker) {
                Some(signature) => signatures::field(signature).ok_or(Failure::Format)?,
                None => erased_type(member.result, linker)?,
            };
            return self.annotated_type(&ty, scope, Site::empty(), &[], linker);
        }
        let annotations =
            self.metadata
                .method_annotations(id, &member.reference, file.as_deref())?;
        let annotations = annotations.as_deref().unwrap_or_default();
        if query == Annotated::Return {
            let signature = if member.kind == Kind::Constructor {
                None
            } else {
                self.method_signature(id, member, linker)?
            };
            let raw;
            let ty = if let Some(signature) = &signature {
                &signature.result
            } else {
                raw = if member.kind == Kind::Constructor {
                    raw_type(linker.classes.name(member.owner).to_owned())
                } else {
                    erased_type(member.result, linker)?
                };
                &raw
            };
            let site = Site::new(annotations, Target::Return);
            self.annotated_type(ty, scope, site, &[], linker)
        } else {
            let signature = self.method_signature(id, member, linker)?;
            let raw;
            let types = if let Some(signature) = signature
                .as_ref()
                .filter(|signature| !signature.throws.is_empty())
            {
                &signature.throws[..]
            } else {
                raw = self
                    .declared_exceptions(id, member, linker)
                    .into_iter()
                    .map(raw_type)
                    .collect::<Vec<_>>();
                &raw
            };
            let entries = types
                .iter()
                .enumerate()
                .map(|(index, ty)| {
                    let site = Site::new(annotations, Target::Throws(index as u16));
                    self.annotated_type(ty, scope, site, &[], linker)
                })
                .collect();
            annotated_array(entries, linker)
        }
    }

    fn annotated_receiver<R: Read + Seek>(
        &mut self,
        id: u32,
        member: &Member,
        linker: &mut Linker<R>,
    ) -> Linked<Code> {
        let class = if member.kind == Kind::Constructor {
            if let Some(file) = linker.classes.file(member.owner)
                && matches!(file.nesting, ClassNesting::LocalOrAnonymous)
                && !file.simple_name.is_empty()
                && crate::wasm::bytecode::reflection::parameter_annotations::local_outer_parameter(
                    &file, member, linker,
                )
            {
                // The enclosing instance is a constructor receiver, not
                // a declaring class in the local class's generic type.
                file.enclosing_class_name()
                    .map(|name| load(name, linker))
                    .transpose()?
            } else {
                inner_enclosing_class(member.owner, linker)?
            }
        } else {
            (member.access & STATIC == 0).then_some(member.owner)
        };
        let Some(class) = class else {
            return Ok(vec![W::RefNull(NULL_REF)]);
        };
        let ty = receiver_type(&self.metadata, class, linker)?;
        let file = linker.classes.file(member.owner);
        let annotations =
            self.metadata
                .method_annotations(id, &member.reference, file.as_deref())?;
        self.annotated_type(
            &ty,
            TypeScope::Receiver,
            Site::new(annotations.as_deref().unwrap_or_default(), Target::Receiver),
            &[],
            linker,
        )
    }

    fn annotated_parameters<R: Read + Seek>(
        &mut self,
        id: u32,
        member: &Member,
        linker: &mut Linker<R>,
    ) -> Vec<Linked<Code>> {
        let file = linker.classes.file(member.owner);
        let (aligned, annotations) =
            match self.parameter_types(id, member, linker).and_then(|types| {
                Ok((
                    types,
                    self.metadata
                        .method_annotations(id, &member.reference, file.as_deref())?,
                ))
            }) {
                Ok(metadata) => metadata,
                Err(error) => return vec![Err(error); member.params.len()],
            };
        // Formal type annotations use source indices. The JVM descriptor
        // also includes the enum name and ordinal or an enclosing instance.
        let prefix = if member.kind != Kind::Constructor {
            0
        } else if let Some(file) = file {
            if file.access & ENUM != 0
                && member
                    .reference
                    .descriptor
                    .starts_with("(Ljava/lang/String;I")
            {
                2
            } else {
                match file.nesting {
                    ClassNesting::Member { access, .. } if access & STATIC == 0 => 1,
                    ClassNesting::LocalOrAnonymous => usize::from(
                        crate::wasm::bytecode::reflection::parameter_annotations::local_outer_parameter(
                            &file, member, linker,
                        ),
                    ),
                    _ => 0,
                }
            }
        } else {
            0
        };
        let scope = Scope::member(id, member);
        aligned
            .into_iter()
            .zip(&member.params)
            .enumerate()
            .map(|(index, (ty, &erased))| {
                let ty = ty.map_or_else(|| erased_type(erased, linker), Ok)?;
                let site = if let Some(index) = index.checked_sub(prefix) {
                    Site::new(
                        annotations.as_deref().unwrap_or_default(),
                        Target::Parameter(index as u8),
                    )
                } else {
                    Site::empty()
                };
                self.annotated_type(&ty, scope, site, &[], linker)
            })
            .collect()
    }

    fn type_parameter_annotations<R: Read + Seek>(
        &self,
        name: &str,
        scope: Scope,
        members: &[Member],
        linker: &Linker<R>,
    ) -> Linked<(usize, metadata::Annotations)> {
        let file = linker.classes.file(scope.class);
        let (position, annotations) = if let Some((id, _)) = scope.executable {
            let position = self
                .method_parameters
                .get(&id)
                .and_then(|params| params.iter().position(|param| param.name == name));
            let member = members.get(id as usize).ok_or(Failure::Format)?;
            (
                position,
                self.metadata
                    .method_annotations(id, &member.reference, file.as_deref())?,
            )
        } else {
            let position = self
                .metadata
                .class_signature(scope.class, linker)?
                .and_then(|signature| {
                    signature
                        .parameters
                        .iter()
                        .position(|param| param.name == name)
                });
            let annotations = self
                .metadata
                .class_annotations(scope.class, file.as_deref())?;
            (position, annotations)
        };
        Ok((position.ok_or(Failure::Format)?, annotations))
    }

    fn annotated_bounds<R: Read + Seek>(
        &mut self,
        parameter: &TypeParameter,
        scope: Scope,
        members: &[Member],
        linker: &mut Linker<R>,
    ) -> Linked<Code> {
        let (position, annotations) =
            self.type_parameter_annotations(&parameter.name, scope, members, linker)?;
        let implicit = raw_type("java/lang/Object".to_owned());
        let bounds = if parameter.bounds.is_empty() {
            std::slice::from_ref(&implicit)
        } else {
            &parameter.bounds
        };
        let offset = match bounds.first() {
            Some(Type::Class { name, .. }) => {
                let raw = load(name, linker)?;
                usize::from(linker.classes.is_interface(raw))
            }
            _ => 0,
        };
        let entries = bounds
            .iter()
            .enumerate()
            .map(|(index, ty)| {
                let site = match (u8::try_from(position), u8::try_from(index + offset)) {
                    (Ok(position), Ok(index)) => {
                        let target = if scope.executable.is_some() {
                            Target::MethodBound(position, index)
                        } else {
                            Target::ClassBound(position, index)
                        };
                        Site::new(annotations.as_deref().unwrap_or_default(), target)
                    }
                    _ => Site::empty(),
                };
                self.annotated_type(ty, scope, site, &[], linker)
            })
            .collect();
        annotated_array(entries, linker)
    }

    fn annotated_type<R: Read + Seek>(
        &mut self,
        ty: &Type,
        scope: impl Into<TypeScope>,
        site: Site<'_>,
        base: &[Step],
        linker: &mut Linker<R>,
    ) -> Linked<Code> {
        let scope = scope.into();
        let mut code = self.ty(ty, scope, linker)?.code;
        let owner = annotated_owner(ty, linker)?;
        let mut path = base.to_vec();
        let mut enclosing = owner.clone();
        let mut seen = BTreeSet::new();
        let mut within_static_boundary = true;
        while let Some((outer, inner)) = enclosing {
            if let Type::Class { name, .. } = &outer
                && !seen.insert(name.clone())
            {
                return Err(Failure::Format);
            }
            within_static_boundary &= inner;
            if within_static_boundary {
                path.push(Step::Inner);
            }
            enclosing = annotated_owner(&outer, linker)?;
        }
        code.extend(site.emit(&path, linker)?);
        if let Some((owner, inner)) = owner {
            let site = if inner { site } else { Site::empty() };
            code.extend(self.annotated_type(&owner, scope, site, base, linker)?);
        } else {
            code.push(W::RefNull(NULL_REF));
        }
        let class = match ty {
            Type::Array(component) => {
                path.push(Step::Array);
                code.extend(self.annotated_type(component, scope, site, &path, linker)?);
                Generic::AnnotatedArrayImpl
            }
            Type::Variable(_) => Generic::AnnotatedVariableImpl,
            Type::Class {
                name, arguments, ..
            } if plain_descriptor(ty).is_none() => {
                let scope = scope.arguments_of(load(name, linker)?);
                let entries = arguments
                    .iter()
                    .enumerate()
                    .map(|(index, arg)| {
                        let mut path = path.clone();
                        path.push(Step::Argument(index as u8));
                        self.annotated_argument(arg, scope, site, &path, linker)
                    })
                    .collect();
                code.extend(annotated_array(entries, linker)?);
                Generic::AnnotatedParameterizedImpl
            }
            _ => Generic::AnnotatedImpl,
        };
        super::reflection_type(class, linker, &mut code);
        Ok(code)
    }

    fn annotated_argument<R: Read + Seek>(
        &mut self,
        argument: &Argument,
        scope: TypeScope,
        site: Site<'_>,
        path: &[Step],
        linker: &mut Linker<R>,
    ) -> Linked<Code> {
        if let Argument::Exact(ty) = argument {
            return self.annotated_type(ty, scope, site, path, linker);
        }
        let mut code = self.argument(argument, scope, linker)?.code;
        code.extend(site.emit(path, linker)?);
        code.push(W::RefNull(NULL_REF));
        let mut bound_path = path.to_vec();
        bound_path.push(Step::Wildcard);
        let (upper, upper_site) = match argument {
            Argument::Extends(ty) => (ty.clone(), site),
            _ => (raw_type("java/lang/Object".to_owned()), Site::empty()),
        };
        let upper = self.annotated_type(&upper, scope, upper_site, &bound_path, linker);
        code.extend(annotated_array(vec![upper], linker)?);
        let lower = if let Argument::Super(lower) = argument {
            vec![self.annotated_type(lower, scope, site, &bound_path, linker)]
        } else {
            Vec::new()
        };
        code.extend(annotated_array(lower, linker)?);
        super::reflection_type(Generic::AnnotatedWildcardImpl, linker, &mut code);
        Ok(code)
    }
}

fn read_annotations(file: &ClassFile, attribute: Option<&[u8]>) -> Linked<Vec<TypeAnnotation>> {
    file.type_annotations(attribute)
        .map_err(|error| Failure::Annotation(error.to_string()))
}

fn inner_enclosing_class<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
) -> Linked<Option<u32>> {
    let Some(file) = linker.classes.file(class) else {
        return Ok(None);
    };
    match &file.nesting {
        ClassNesting::Member { owner, access } if access & STATIC == 0 => {
            load(owner, linker).map(Some)
        }
        _ => Ok(None),
    }
}

fn receiver_type<R: Read + Seek>(
    metadata: &Metadata,
    mut class: u32,
    linker: &mut Linker<R>,
) -> Linked<Type> {
    let mut chain = Vec::new();
    let mut seen = BTreeSet::new();
    loop {
        if !seen.insert(class) {
            return Err(Failure::Format);
        }
        let arguments =
            metadata
                .class_signature(class, linker)?
                .map_or_else(Vec::new, |signature| {
                    signature
                        .parameters
                        .iter()
                        .map(|parameter| Argument::Exact(Type::Variable(parameter.name.clone())))
                        .collect()
                });
        chain.push((linker.classes.name(class).to_owned(), arguments));
        let Some(owner) = inner_enclosing_class(class, linker)? else {
            break;
        };
        class = owner;
    }
    let mut owner = None;
    while let Some((name, arguments)) = chain.pop() {
        let ty = Type::Class {
            name,
            arguments,
            owner,
        };
        if chain.is_empty() {
            return Ok(ty);
        }
        owner = Some(Box::new(ty));
    }
    unreachable!("receiver has a declaring class")
}

fn erased_type<R: Read + Seek>(ty: Erased, linker: &Linker<R>) -> Linked<Type> {
    match ty {
        Erased::Primitive(primitive) => {
            Ok(Type::Primitive(primitive.descriptor().as_bytes()[0].into()))
        }
        Erased::Reference(class) => {
            let name = linker.classes.name(class);
            if name.starts_with('[') {
                signatures::field(name).ok_or(Failure::Format)
            } else {
                Ok(raw_type(name.to_owned()))
            }
        }
    }
}

fn annotated_owner<R: Read + Seek>(
    ty: &Type,
    linker: &mut Linker<R>,
) -> Linked<Option<(Type, bool)>> {
    let Type::Class { name, owner, .. } = ty else {
        return Ok(None);
    };
    let class = load(name, linker)?;
    let inner = linker.classes.file(class).is_some_and(
        |file| matches!(file.nesting, ClassNesting::Member { access, .. } if access & STATIC == 0),
    );
    if let Some(owner) = owner {
        return Ok(Some(((**owner).clone(), inner)));
    }
    Ok(declaring_class(class, linker)?
        .map(|owner| (raw_type(linker.classes.name(owner).to_owned()), inner)))
}

fn annotated_array<R: Read + Seek>(
    entries: Vec<Linked<Code>>,
    linker: &mut Linker<R>,
) -> Linked<Code> {
    let count = entries.len();
    let mut code = Vec::new();
    for entry in entries {
        code.extend(entry?);
    }
    type_array(code, count, ANNOTATED_ARRAY, linker)
}
