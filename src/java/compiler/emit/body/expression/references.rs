//! Method references use a typed adapter and a LambdaMetafactory call site.

use anyhow::{Context, Result, bail, ensure};

use crate::java::compiler::{
    resolve::{
        ArgumentType, Class, ConstructorBinding, ConstructorCall, FunctionalMethod,
        InvocationTypeArgument, InvocationTypes, InvocationValue, MemberQualifier, MethodBinding,
        method_signature,
    },
    signature::Argument,
    syntax::expression::{ExprKind, ReferenceMember, ReferenceQualifier},
};

use super::super::super::TypeScope;
use super::{
    BodyEmitter, BodySyntax, Code, GenericType, Receiver, TypeAnnotationTarget, TypeAnnotations,
    Value, discard, slots, type_offset,
};

enum Qualifier {
    Type(Class, Option<GenericType>),
    Captured(Receiver),
    Array(String),
}

pub(super) struct Reference {
    pub(super) variable_receiver: Option<GenericType>,
    start: usize,
    qualifier: Qualifier,
    member: ReferenceMember,
    explicit: Vec<InvocationTypeArgument>,
    annotations: TypeAnnotations,
}

pub(super) struct BoundReference {
    pub(super) result: InvocationValue,
    pub(super) function: FunctionalMethod,
    pub(super) exact: bool,
    action: Action,
}

enum Action {
    Invoke {
        method: MethodBinding,
        result: InvocationValue,
        unbound: bool,
    },
    Construct {
        class: Class,
        constructor: ConstructorBinding,
        generic_type: Option<GenericType>,
    },
    Array(String),
    ArrayClone(String),
}

impl BodyEmitter<'_, '_, '_> {
    // An ambiguous name before :: can denote a type variable. Use its
    // erasure for method lookup and retain the bounds for generic adaptation.
    fn variable_reference_qualifier(&self, kind: &ExprKind) -> Result<Option<(Qualifier, GenericType)>> {
        let ExprKind::Name(name) = kind else { return Ok(None) };
        let resolver = self.class.resolver;
        let variable = GenericType::Variable(name.text.clone());
        let scope = self.invocation_scope();
        let Some(descriptor) = resolver.invocation_erasure(&variable, &[], Some(scope))? else {
            return Ok(None);
        };
        // In expression context a local or field hides the type name.
        if self.locals.contains_key(&name.text)
            || self.capture_constant(&name.text).is_some()
            || self.lambda_scope.as_ref().is_some_and(|s| s.enclosing_names.contains(&name.text))
            || resolver.resolve_field(self.class.owner, self.qualifier(&Receiver::Implicit)?, &name.text).is_ok()
        {
            return Ok(None);
        }
        let class = descriptor.strip_prefix('L').and_then(|s| s.strip_suffix(';'))
            .and_then(|s| resolver.class_from_descriptor(self.class.source, s))
            .context("unresolved method reference type variable bound")?;
        let mut bounds = resolver.declared_bounds(self.class.owner, scope.parameters, Some(&variable))?;
        let ty = if bounds.len() > 1 {
            Some(GenericType::Intersection(bounds))
        } else {
            bounds.pop()
        };
        Ok(Some((Qualifier::Type(class, ty), variable)))
    }

    pub(super) fn prepare_reference(
        &mut self,
        get: &dyn BodySyntax,
        kind: &ExprKind,
    ) -> Result<Reference> {
        let ExprKind::MethodReference {
            qualifier,
            member,
            type_arguments,
        } = kind
        else {
            unreachable!("method reference expression");
        };
        let start = match qualifier {
            ReferenceQualifier::Type(ty) => ty.span.start,
            ReferenceQualifier::Expression(id) => get.expression(*id).span.start,
        };
        let constructor = matches!(member, ReferenceMember::Constructor(_));
        let mut annotations = match qualifier {
            ReferenceQualifier::Type(ty) => self.expression_type_annotations(
                ty,
                TypeAnnotationTarget::Reference {
                    constructor,
                    offset: 0,
                },
            )?,
            ReferenceQualifier::Expression(_) => TypeAnnotations::default(),
        };
        let mut variable_receiver = None;
        let qualifier = match qualifier {
            ReferenceQualifier::Type(ty) if !ty.dimensions.is_empty() => {
                let (descriptor, signature) = self.annotated_type(ty, 0)?;
                if constructor {
                    ensure!(
                        signature.is_none_or(|ty| ty.is_reifiable()),
                        "array constructor reference requires a reifiable array type"
                    );
                }
                Qualifier::Array(descriptor)
            }
            ReferenceQualifier::Type(ty) => {
                let (class, signature) = self.annotated_class_type(ty)?;
                Qualifier::Type(class, signature)
            }
            ReferenceQualifier::Expression(id) => {
                if !constructor
                    && let Some((site, variable)) = self.variable_reference_qualifier(&get.expression(*id).kind)?
                {
                    variable_receiver = Some(variable);
                    site
                } else {
                    match self.receiver(get, *id)? {
                        Receiver::Type(class) => Qualifier::Type(class, None),
                        receiver => Qualifier::Captured(receiver),
                    }
                }
            }
        };
        let (explicit, argument_annotations) =
            self.invocation_type_arguments(type_arguments, |index| {
                TypeAnnotationTarget::ReferenceArgument {
                    constructor,
                    index,
                    offset: 0,
                }
            })?;
        annotations.append_code(argument_annotations, 0);
        Ok(Reference {
            variable_receiver,
            start,
            qualifier,
            member: member.clone(),
            explicit,
            annotations,
        })
    }

    pub(super) fn compile_reference(
        &mut self,
        get: &dyn BodySyntax,
        kind: &ExprKind,
        target: Option<&InvocationTypeArgument>,
    ) -> Result<Value> {
        let target = target.context("method reference requires a target functional interface")?;
        let reference = self.prepare_reference(get, kind)?;
        let bound = reference.bind(self, target)?;
        reference.emit(self, &bound)
    }
}

impl Reference {
    pub(super) fn constraints(
        &self,
        emitter: &BodyEmitter<'_, '_, '_>,
        mut function: FunctionalMethod,
    ) -> Result<Vec<(GenericType, GenericType)>> {
        let ReferenceMember::Method(name) = &self.member else { return Ok(Vec::new()) };
        let deferred = function.formals.iter().any(|t| t.ty.uses_type_variables());
        if deferred {
            if !function.exceptions.iter().any(|t| t.ty.uses_type_variables()) {
                return Ok(Vec::new());
            }
            // A stuck parameter need not prevent us from discovering checked
            // exceptions. Use its erasure for this trial only. Final method
            // selection and return adaptation use the inferred descriptor.
            for formal in &mut function.formals {
                if formal.ty.uses_type_variables() {
                    formal.ty = crate::java::compiler::signature::field(&formal.erasure)
                        .context("invalid method reference parameter")?;
                }
            }
        }
        let types = InvocationTypes {
            explicit: &self.explicit,
            scope: Some(emitter.invocation_scope()),
            infer: true,
            ..InvocationTypes::default()
        };
        let (method, returned, _) = self.bind_method(emitter, &name.text, &function, types)?;
        let exceptions = emitter.class.resolver.invocation_exceptions(&method)?;
        let mut constraints = emitter.exception_constraints(&exceptions, &function.exceptions);
        // A parameterless generic factory can adapt to the inferred target.
        // Its standalone return type contains defaults, not input constraints.
        let poly_factory = self.explicit.is_empty()
            && emitter.class.resolver.method_generic_signature(method.method)?
                .is_some_and(|sig| sig.formals.is_empty() && sig.parameters.iter()
                    .any(|p| sig.result.mentions_variable(&p.name)));
        if !deferred && !poly_factory && function.result.ty.uses_type_variables()
            && let Some(ty) = returned.generic_type
                .or_else(|| crate::java::compiler::signature::field(&returned.descriptor))
        {
            constraints.push((function.result.ty, ty));
        }
        Ok(constraints)
    }

    pub(super) fn bind(
        &self,
        emitter: &BodyEmitter<'_, '_, '_>,
        target: &InvocationTypeArgument,
    ) -> Result<BoundReference> {
        let resolver = emitter.class.resolver;
        let owner = emitter.class.owner;
        let function =
            resolver.functional_method(owner, target, emitter.invocation_scope(), &[])?;
        let types = InvocationTypes {
            explicit: &self.explicit,
            scope: Some(emitter.invocation_scope()),
            infer: true,
            target: (function.result.erasure != "V").then_some(&function.result),
            ..InvocationTypes::default()
        };
        let (action, returned) = match (&self.qualifier, &self.member) {
            (Qualifier::Array(array), ReferenceMember::Method(name)) => {
                ensure!(
                    name.text == "clone",
                    "only clone is supported in array method references"
                );
                ensure!(
                    matches!(function.formals.as_slice(), [array_parameter] if
                        array_parameter.erasure.starts_with('[')
                        && resolver.assignment_conversion(
                            emitter.class.source, &array_parameter.erasure, array
                        ).is_some()),
                    "unbound array clone requires a compatible array receiver parameter"
                );
                (
                    Action::ArrayClone(array.clone()),
                    InvocationValue {
                        descriptor: array.clone(),
                        generic_type: None,
                    },
                )
            }
            (Qualifier::Captured(Receiver::Array(value)), ReferenceMember::Method(name)) => {
                ensure!(
                    name.text == "clone" && function.formals.is_empty(),
                    "bound array clone requires a zero-argument target"
                );
                (
                    Action::ArrayClone(value.descriptor.clone()),
                    InvocationValue {
                        descriptor: value.descriptor.clone(),
                        generic_type: value.generic_type.clone(),
                    },
                )
            }
            (Qualifier::Array(descriptor), ReferenceMember::Constructor(_)) => {
                ensure!(
                    function.formals.len() == 1,
                    "array constructor reference requires one length parameter"
                );
                ensure!(
                    resolver
                        .assignment_conversion(
                            emitter.class.source,
                            &function.formals[0].erasure,
                            "I"
                        )
                        .is_some(),
                    "array length parameter cannot be converted to int"
                );
                (
                    Action::Array(descriptor.clone()),
                    InvocationValue {
                        descriptor: descriptor.clone(),
                        generic_type: None,
                    },
                )
            }
            (Qualifier::Type(class, class_type), ReferenceMember::Constructor(_)) => {
                ensure!(
                    !matches!(class_type, Some(GenericType::Class { arguments, .. })
                    if arguments.iter().any(|argument| !matches!(argument, Argument::Exact(_)))),
                    "constructor reference cannot use wildcard class arguments"
                );
                let diamond =
                    class_type.is_none() && resolver.class_type_parameter_count(*class) != 0;
                ensure!(
                    !diamond || self.explicit.is_empty(),
                    "raw constructor reference cannot use explicit constructor type arguments"
                );
                let arguments: Vec<_> = function
                    .formals
                    .iter()
                    .map(|formal| ArgumentType::Descriptor(&formal.erasure))
                    .collect();
                let generic: Vec<_> = function
                    .formals
                    .iter()
                    .map(|formal| Some(&formal.ty))
                    .collect();
                let constructor = resolver
                    .resolve_constructor_invocation(
                        owner,
                        ConstructorCall::New {
                            class: *class,
                            enclosing: None,
                            static_context: emitter.static_context,
                        },
                        &arguments,
                        InvocationTypes {
                            arguments: &generic,
                            diamond,
                            receiver: class_type.as_ref().map(|ty| (*class, ty)),
                            ..types
                        },
                    )
                    .map_err(|error| {
                        anyhow::anyhow!("cannot bind constructor reference: {error:?}")
                    })?;
                let generic_type = constructor
                    .inferred_type
                    .clone()
                    .or_else(|| class_type.clone());
                let result = InvocationValue {
                    descriptor: format!("L{};", emitter.class.internal_name(*class)),
                    generic_type: generic_type.clone(),
                };
                (
                    Action::Construct {
                        class: *class,
                        constructor,
                        generic_type,
                    },
                    result,
                )
            }
            (_, ReferenceMember::Method(name)) => {
                let (method, result, unbound) =
                    self.bind_method(emitter, &name.text, &function, types)?;
                let action = Action::Invoke {
                    method,
                    result: result.clone(),
                    unbound,
                };
                (action, result)
            }
            _ => bail!("invalid constructor reference"),
        };
        if function.result.erasure != "V" {
            ensure!(
                returned.descriptor != "V"
                    && resolver
                        .assignment_conversion(
                            emitter.class.source,
                            &returned.descriptor,
                            &function.result.erasure
                        )
                        .is_some(),
                "method reference result is incompatible with its target"
            );
            if let Some(actual) = returned
                .generic_type
                .as_ref()
                .filter(|_| function.result.ty.requires_signature())
            {
                ensure!(
                    resolver.generic_assignment(
                        emitter.class.source,
                        actual,
                        &function.result.ty
                    )?,
                    "method reference generic result is incompatible with its target"
                );
            }
        }
        let exceptions = match &action {
            Action::Invoke { method, .. } => resolver.invocation_exceptions(method)?,
            Action::Construct { constructor, .. } => {
                resolver.constructor_exceptions(constructor)?
            }
            Action::Array(_) | Action::ArrayClone(_) => Vec::new(),
        };
        emitter.check_exception_types(&exceptions, &function.exceptions)?;
        let exact = match &action {
            Action::Invoke { method, .. } => {
                resolver.exact_method_reference(owner, method, !self.explicit.is_empty())
            }
            Action::Array(_) | Action::ArrayClone(_) => true,
            Action::Construct { .. } => false,
        };
        Ok(BoundReference {
            exact,
            result: InvocationValue {
                descriptor: function.factory_type.clone(),
                generic_type: Some(target.ty.clone()),
            },
            function,
            action,
        })
    }

    fn bind_method(
        &self,
        emitter: &BodyEmitter<'_, '_, '_>,
        name: &str,
        function: &FunctionalMethod,
        types: InvocationTypes<'_>,
    ) -> Result<(MethodBinding, InvocationValue, bool)> {
        let resolver = emitter.class.resolver;
        let owner = emitter.class.owner;
        let search = |qualifier, formals, types, static_member| {
            resolver
                .reference_candidate(owner, (qualifier, name), formals, types, static_member)
                .map_err(|error| anyhow::anyhow!("cannot bind method reference {name}: {error:?}"))
        };
        let method;
        let unbound;
        let synthetic_receiver;
        let receiver = match &self.qualifier {
            Qualifier::Captured(receiver) => {
                let scope;
                let receiver_type = match receiver {
                    Receiver::Value(class, value) => {
                        value.generic_type.as_ref().map(|ty| (*class, ty))
                    }
                    Receiver::This | Receiver::Super(_) | Receiver::InterfaceSuper(_) => {
                        let lexical = match receiver {
                            Receiver::Super(outer) => *outer,
                            _ => owner,
                        };
                        scope = resolver.source_class_type(lexical);
                        Some((Class::Source(lexical), &scope))
                    }
                    _ => None,
                };
                let (_, selected) = search(
                    emitter.qualifier(receiver)?,
                    &function.formals[..],
                    InvocationTypes {
                        receiver: receiver_type,
                        ..types
                    },
                    false,
                )?;
                method = selected.context("no applicable instance method for reference")?;
                unbound = false;
                receiver
            }
            Qualifier::Type(class, generic) => {
                let qualifier = MemberQualifier::Expression(*class);
                let receiver_type = generic.as_ref().map(|ty| (*class, ty));
                let (has_static, static_method) = search(
                    qualifier,
                    &function.formals[..],
                    InvocationTypes {
                        receiver: receiver_type,
                        ..types
                    },
                    true,
                )?;
                let first = function.formals.first().and_then(|formal| {
                    let name = formal.erasure.strip_prefix('L')?.strip_suffix(';')?;
                    let receiver = resolver.class_from_descriptor(emitter.class.source, name)?;
                    resolver
                        .is_subclass(receiver, *class)
                        .then_some((receiver, formal))
                });
                let (has_instance, instance_method) = if let Some((receiver, formal)) = first {
                    search(
                        qualifier,
                        &function.formals[1..],
                        InvocationTypes {
                            receiver: receiver_type.or(Some((receiver, &formal.ty))),
                            ..types
                        },
                        false,
                    )?
                } else {
                    (false, None)
                };
                match (has_static, has_instance, static_method, instance_method) {
                    (true, false, Some(binding), _) => {
                        ensure!(
                            generic.is_none(),
                            "static method reference requires an unparameterized type name"
                        );
                        method = binding;
                        unbound = false;
                        synthetic_receiver = Receiver::Type(*class);
                    }
                    (false, true, _, Some(binding)) => {
                        method = binding;
                        unbound = true;
                        let (class, formal) =
                            first.expect("instance search requires a receiver parameter");
                        synthetic_receiver = Receiver::Value(class, typed_local(0, formal)?);
                    }
                    _ => bail!("no unique applicable method reference {name}"),
                }
                &synthetic_receiver
            }
            Qualifier::Array(_) => {
                bail!("array method references other than constructors are unsupported")
            }
        };
        let declared = resolver
            .method_generic_signature(method.method)?
            .map(|signature| signature.result);
        let result = emitter.invocation_result(receiver, &method, declared)?;
        Ok((method, result, unbound))
    }

    pub(super) fn emit(
        self,
        emitter: &mut BodyEmitter<'_, '_, '_>,
        bound: &BoundReference,
    ) -> Result<Value> {
        let function = &bound.function;
        let mut qualifier = self.qualifier;
        let captured = match &mut qualifier {
            Qualifier::Captured(Receiver::Value(_, value) | Receiver::Array(value)) => {
                emitter.check_nonnull_reference(&mut value.code)?;
                Some((value.descriptor.clone(), std::mem::take(&mut value.code)))
            }
            Qualifier::Captured(receiver) => {
                let lexical = match receiver {
                    Receiver::Super(outer) => *outer,
                    _ => emitter.class.owner,
                };
                let value = emitter.lexical_this(lexical)?;
                Some((value.descriptor, value.code))
            }
            _ if let Action::Construct { constructor, .. } = &bound.action
                && let Some(code) = emitter.enclosing_argument(constructor, None)? =>
            {
                let (parameters, _) = method_signature(&constructor.descriptor)
                    .context("invalid enclosing constructor")?;
                Some((
                    parameters
                        .first()
                        .context("missing enclosing constructor parameter")?
                        .to_string(),
                    code,
                ))
            }
            _ => None,
        };
        let has_receiver = captured.is_some();
        let (mut capture_types, mut capture_code) = captured.unwrap_or_default();
        let mut capture_slots = u16::from(has_receiver);
        let mut constructor_captures = Vec::new();
        if let Action::Construct { class, .. } = &bound.action {
            for value in emitter.capture_arguments(*class)? {
                let width = slots(&value.descriptor);
                capture_types.push_str(&value.descriptor);
                capture_code.append(value.code)?;
                let mut load = Code::default();
                load.local(
                    0x15 + type_offset(&value.descriptor),
                    capture_slots,
                    0,
                    width,
                )?;
                constructor_captures.push(Value {
                    code: load,
                    ..value
                });
                capture_slots += width;
            }
        }
        let mut index = capture_slots;
        let mut arguments = function
            .formals
            .iter()
            .map(|formal| {
                let value = typed_local(index, formal)?;
                index += slots(&formal.erasure);
                Ok::<_, anyhow::Error>(value)
            })
            .collect::<Result<Vec<_>>>()?;
        ensure!(
            index <= 255,
            "method reference adapter exceeds 255 parameter slots"
        );
        let mut adapter = BodyEmitter::new(
            emitter.class,
            emitter.pool,
            TypeScope {
                static_context: true,
                ..TypeScope::default()
            },
            &[],
            &[],
            &function.result.erasure,
        )?;
        adapter.set_declared_exceptions(&function.exceptions);
        let capture = has_receiver
            .then(|| {
                let mut code = Code::default();
                code.op(&[0x2a], 0, 1)?;
                Ok::<_, anyhow::Error>(code)
            })
            .transpose()?;
        let mut result = match &bound.action {
            Action::Invoke {
                method,
                result,
                unbound,
            } => {
                let receiver = match qualifier {
                    Qualifier::Captured(receiver) => receiver,
                    Qualifier::Type(_, _) if *unbound => {
                        let value = arguments.remove(0);
                        Receiver::Value(adapter.reference_class(&value)?, value)
                    }
                    Qualifier::Type(class, _) => Receiver::Type(class),
                    Qualifier::Array(_) => unreachable!("array constructor reference"),
                };
                adapter.emit_invocation(
                    receiver,
                    &method.name,
                    arguments,
                    method.clone(),
                    result.clone(),
                    capture,
                    TypeAnnotations::default(),
                )?
            }
            Action::Construct {
                class,
                constructor,
                generic_type,
            } => adapter.emit_object(
                *class,
                arguments,
                constructor,
                generic_type.clone(),
                (capture, constructor_captures),
                Default::default(),
            )?,
            Action::Array(descriptor) => {
                let mut length = arguments.pop().expect("array constructor parameter");
                adapter.assignment_conversion(&mut length, "I")?;
                adapter.allocate_array(&mut length.code, &descriptor[1..])?;
                Value {
                    descriptor: descriptor.clone(),
                    generic_type: None,
                    code: length.code,
                }
            }
            Action::ArrayClone(descriptor) => {
                let member =
                    adapter
                        .pool
                        .member(10, descriptor, "clone", "()Ljava/lang/Object;")?;
                let class = adapter.pool.class(descriptor)?;
                let mut code = match capture {
                    Some(code) => code,
                    None => arguments.pop().expect("array clone receiver").code,
                };
                code.indexed(0xb6, member, 1, 1)?;
                code.indexed(0xc0, class, 1, 1)?;
                Value {
                    descriptor: descriptor.clone(),
                    generic_type: None,
                    code,
                }
            }
        };
        let target = &function.result.erasure;
        if target == "V" {
            discard(&mut result.code, &result.descriptor)?;
        } else {
            adapter.assignment_conversion(&mut result, target)?;
        }
        result.code.op(
            &[if target == "V" {
                0xb1
            } else {
                0xac + type_offset(target)
            }],
            slots(target),
            0,
        )?;
        let code = result.code.body(index, Vec::new(), Vec::new())?;
        capture_code.add_type_annotations(self.annotations, 0);
        emitter.emit_function_object(
            (self.start, true),
            &bound.result,
            function,
            (&capture_types, capture_slots, capture_code),
            code,
            TypeAnnotations::default(),
        )
    }
}

fn typed_local(index: u16, formal: &InvocationTypeArgument) -> Result<Value> {
    let mut code = Code::default();
    code.local(
        0x15 + type_offset(&formal.erasure),
        index,
        0,
        slots(&formal.erasure),
    )?;
    Ok(Value {
        descriptor: formal.erasure.clone(),
        generic_type: Some(formal.ty.clone()),
        code,
    })
}
