use std::{collections::HashMap, rc::Rc};

use anyhow::{Context, Result, bail, ensure};

use crate::java::compiler::{
    enter::TypeId,
    resolve::{
        Class, ConstructorBinding, ConstructorCall, ConstructorLookupError, InvocationPhase,
        InvocationScope, InvocationTypeArgument, InvocationTypes, InvocationValue, MethodBinding,
    },
    syntax::{
        Type, TypeKind,
        expression::{ExprId, ExprKind, ExpressionTree},
    },
};

use super::super::control::ConditionalArgument;
use super::{
    BodyEmitter, BodySyntax, CodeTypeUse, GenericType, Receiver, TypeAnnotationTarget,
    TypeAnnotations, Value,
};
use super::{
    lambdas::{BoundLambda, Lambda},
    references::{BoundReference, Reference},
};

struct Call<'tree> {
    receiver: Receiver,
    span: crate::java::compiler::Span,
    name: String,
    explicit: Vec<InvocationTypeArgument>,
    arguments: PreparedArguments<'tree>,
    annotations: TypeAnnotations,
}

struct Creation<'tree> {
    class: Class,
    anonymous: Option<TypeId>,
    enclosing: Option<(Class, Value)>,
    class_type: Option<GenericType>,
    diamond: bool,
    explicit: Vec<InvocationTypeArgument>,
    arguments: PreparedArguments<'tree>,
    annotations: TypeAnnotations,
}

#[derive(Default)]
pub(in crate::java::compiler::emit::body) struct PreparedArguments<'tree>(Vec<Argument<'tree>>);

pub(in crate::java::compiler::emit::body) struct BoundConstructor {
    constructor: ConstructorBinding,
    arguments: Vec<Option<Rc<BoundArgument>>>,
}

enum Argument<'tree> {
    Value(Value),
    Conditional(Box<ConditionalArgument<'tree>>),
    Call(Box<Nested<Call<'tree>>>),
    DeferredCall(Box<Call<'tree>>),
    Creation(Box<Nested<Creation<'tree>>>),
    Reference(Box<Reference>),
    Lambda(Lambda<'tree>),
}

struct Nested<T> {
    expression: T,
    standalone: Rc<BoundArgument>,
}

// A trial may revisit an inner lambda for every overload of every outer call.
// Cache both successful and rejected targets inside one lexical environment.
#[derive(Default)]
pub(in crate::java::compiler::emit::body) struct LambdaTrials(
    std::cell::RefCell<HashMap<(ExprId, InvocationTypeArgument), Option<Rc<BoundArgument>>>>,
);

enum BoundArgument {
    Call(BoundCall),
    Creation(BoundConstructor, InvocationValue),
    Reference(BoundReference),
    Lambda(BoundLambda),
    Conditional(InvocationTypeArgument, InvocationPhase, InvocationValue),
}

impl crate::java::compiler::resolve::PolyArgument for Rc<BoundArgument> {
    fn more_specific_than(&self, other: &Self) -> bool {
        // JLS 15.12.2.5: prefer a value result over void for an
        // explicitly typed lambda or an exact method reference.
        let (left, right) = match (self.as_ref(), other.as_ref()) {
            (BoundArgument::Lambda(a), BoundArgument::Lambda(b)) if a.explicitly_typed => {
                (&a.function, &b.function)
            }
            (BoundArgument::Reference(a), BoundArgument::Reference(b)) if a.exact && b.exact => {
                (&a.function, &b.function)
            }
            _ => return false,
        };
        left.formals == right.formals
            && left.result.erasure != "V"
            && right.result.erasure == "V"
    }
}

impl BoundArgument {
    fn result(&self) -> &InvocationValue {
        match self {
            Self::Call(bound) => &bound.result,
            Self::Creation(_, result) => result,
            Self::Reference(bound) => &bound.result,
            Self::Lambda(bound) => &bound.result,
            Self::Conditional(_, _, result) => result,
        }
    }

    fn is_poly(&self) -> bool {
        match self {
            Self::Call(bound) => bound.poly,
            Self::Creation(_, _) => true,
            Self::Reference(_) | Self::Lambda(_) | Self::Conditional(..) => true,
        }
    }
}

struct BoundCall {
    method: MethodBinding,
    unchecked: bool,
    result: InvocationValue,
    poly: bool,
    input_independent: bool,
    arguments: Vec<Option<Rc<BoundArgument>>>,
}

impl Argument<'_> {
    fn input_independent(&self) -> bool {
        match self {
            Self::Creation(new) => new.expression.diamond && new.expression.arguments.is_empty(),
            Self::Call(call) => matches!(
                call.standalone.as_ref(),
                BoundArgument::Call(bound) if bound.input_independent
            ),
            _ => false,
        }
    }
}

impl BodyEmitter<'_, '_, '_> {
    pub(in crate::java::compiler::emit::body) fn invocation_scope(&self) -> InvocationScope<'_> {
        let scope = self.type_scope();
        InvocationScope {
            owner: self.class.owner,
            parameters: scope.parameters,
            static_context: scope.static_context,
        }
    }

    pub(super) fn compile_invocation<'tree>(
        &mut self,
        get: &'tree dyn BodySyntax,
        receiver: ExprId,
        type_arguments: &[Type],
        arguments: &[ExprId],
        target_type: Option<&InvocationTypeArgument>,
        call_result: Option<&str>,
    ) -> Result<(Value, bool)> {
        let call = self.prepare_invocation(get, receiver, type_arguments, arguments)?;
        let bound = call.bind(self, target_type)?;
        call.emit_with_result(self, &bound, call_result)
    }

    pub(in crate::java::compiler::emit::body) fn compile_conditional_invocation(
        &mut self,
        get: &dyn BodySyntax,
        receiver: ExprId,
        type_arguments: &[Type],
        arguments: &[ExprId],
        target: Option<&InvocationTypeArgument>,
    ) -> Result<(Value, bool)> {
        let call = self.prepare_invocation(get, receiver, type_arguments, arguments)?;
        let standalone = match call.bind(self, None) {
            Ok(bound) => bound,
            Err(_) if call.may_need_target() && target.is_some() => {
                let bound = call.bind(self, target)?;
                return Ok((call.emit(self, &bound)?, true));
            }
            Err(_) if call.may_need_target() && self.probing_conditional => {
                // As for a bare lambda arm, only its reference category is
                // known during this trial. Both arms bind in the selected
                // target context before any code is emitted.
                let mut code = super::super::Code::default();
                code.op(&[0x01], 0, 1)?;
                return Ok((Value {
                    code,
                    descriptor: "Ljava/lang/Object;".into(),
                    generic_type: None,
                }, true));
            }
            Err(error) => return Err(error),
        };
        let poly = standalone.poly;
        let returns_method_type_variable = self
            .class
            .resolver
            .method_generic_signature(standalone.method.method)?
            .is_some_and(|signature| {
                matches!(signature.result, GenericType::Variable(name)
                    if signature.parameters.iter().any(|parameter| parameter.name == name))
            });
        let bound = if let Some(target) = target.filter(|_| poly) {
            call.bind(self, Some(target))?
        } else {
            standalone
        };
        Ok((call.emit(self, &bound)?, returns_method_type_variable))
    }

    fn prepare_invocation<'tree>(
        &mut self,
        get: &'tree dyn BodySyntax,
        target: ExprId,
        type_arguments: &[Type],
        arguments: &[ExprId],
    ) -> Result<Call<'tree>> {
        let (receiver, name) = match &get.expression(target).kind {
            ExprKind::Name(name) => (Receiver::Implicit, &name.text),
            ExprKind::Select { receiver, field } => (self.receiver(get, *receiver)?, &field.text),
            _ => bail!("unsupported invocation target"),
        };
        // Arrays inherit Object methods. Preserve the original value and its
        // array descriptor for verification and getClass() typing.
        let receiver = match receiver {
            Receiver::Array(value) => {
                let object = self
                    .class
                    .resolver
                    .class_from_descriptor(self.class.source, "java/lang/Object")
                    .context("missing java.lang.Object")?;
                Receiver::Value(object, value)
            }
            receiver => receiver,
        };
        let (explicit, annotations) = self.invocation_type_arguments(type_arguments, |index| {
            TypeAnnotationTarget::InvocationArgument {
                constructor: false,
                offset: 0,
                index,
            }
        })?;
        let arguments = self.prepare_arguments(get, arguments)?;
        Ok(Call {
            receiver,
            span: get.expression(target).span,
            name: name.clone(),
            explicit,
            arguments,
            annotations,
        })
    }

    pub(super) fn compile_creation<'tree>(
        &mut self,
        get: &'tree dyn BodySyntax,
        kind: &ExprKind,
        target: Option<&InvocationTypeArgument>,
    ) -> Result<Value> {
        let creation = self.prepare_creation(get, kind)?;
        let (binding, result) = creation.bind(self, target)?;
        creation.emit(self, &binding, &result)
    }

    fn prepare_creation<'tree>(
        &mut self,
        get: &'tree dyn BodySyntax,
        kind: &ExprKind,
    ) -> Result<Creation<'tree>> {
        let ExprKind::NewObject {
            enclosing,
            constructor_type_arguments,
            ty,
            arguments,
            anonymous_body,
        } = kind
        else {
            unreachable!("class instance creation expression");
        };
        let anonymous = anonymous_body
            .as_ref()
            .map(|body| {
                self.class
                    .resolver
                    .anonymous_at(self.class.owner, body.keyword_span)
                    .ok_or_else(|| anyhow::anyhow!("missing anonymous class declaration"))
            })
            .transpose()?;
        let diamond = uses_diamond(ty);
        ensure!(
            !diamond || constructor_type_arguments.is_empty(),
            "diamond cannot be combined with explicit constructor type arguments"
        );
        let (class, class_type, enclosing) = if let Some(enclosing) = enclosing {
            let value = self.expression(get, *enclosing)?;
            let enclosing_class = self.reference_class(&value)?;
            let TypeKind::Named(segments) = &ty.kind else {
                unreachable!("qualified class creation uses a member type name");
            };
            let segment = &segments[0];
            let resolver = self.class.resolver;
            let class = resolver
                .select_member(
                    enclosing_class,
                    &segment.name.text,
                    self.class.source,
                    Some(self.class.owner),
                    false,
                )
                .map_err(|error| {
                    anyhow::anyhow!(
                        "cannot resolve member class {}: {error:?}",
                        segment.name.text
                    )
                })?;
            let scope = self.type_scope();
            let class_type = resolver.named_class_type(
                self.class.owner,
                class,
                &segment.arguments,
                scope.parameters,
                scope.static_context,
            )?;
            let class_type = class_type.requires_signature().then_some(class_type);
            (class, class_type, Some((enclosing_class, value)))
        } else {
            let (class, signature) = self.annotated_class_type(ty)?;
            (class, signature, None)
        };
        ensure!(
            !matches!(&class_type, Some(GenericType::Class { arguments, .. })
                if arguments.iter().any(|arg| !matches!(arg, crate::java::compiler::signature::Argument::Exact(_)))),
            "class instance creation cannot use wildcard type arguments"
        );
        let (explicit, mut annotations) =
            self.invocation_type_arguments(constructor_type_arguments, |index| {
                TypeAnnotationTarget::InvocationArgument {
                    constructor: true,
                    offset: 0,
                    index,
                }
            })?;
        let arguments = self.prepare_arguments(get, arguments)?;
        annotations.append_code(
            self.code_type_annotations(
                CodeTypeUse {
                    ty: Some(ty),
                    declaration: None,
                    resolved_class: Some(class),
                    target: TypeAnnotationTarget::New(0),
                },
                std::iter::empty(),
            )?,
            0,
        );
        Ok(Creation {
            class,
            anonymous,
            enclosing,
            class_type,
            diamond,
            explicit,
            arguments,
            annotations,
        })
    }

    pub(in crate::java::compiler::emit::body) fn prepare_arguments<'tree>(
        &mut self,
        get: &'tree dyn BodySyntax,
        arguments: &[ExprId],
    ) -> Result<PreparedArguments<'tree>> {
        arguments
            .iter()
            .map(|&id| self.prepare_argument(get, id))
            .collect::<Result<_>>()
            .map(PreparedArguments)
    }

    pub(in crate::java::compiler::emit::body) fn prepare_enum_arguments<'tree>(
        &mut self,
        trees: &'tree [ExpressionTree],
    ) -> Result<PreparedArguments<'tree>> {
        trees
            .iter()
            .map(|tree| self.prepare_argument(tree, tree.root))
            .collect::<Result<_>>()
            .map(PreparedArguments)
    }

    fn prepare_argument<'tree>(
        &mut self,
        get: &'tree dyn BodySyntax,
        mut id: ExprId,
    ) -> Result<Argument<'tree>> {
        while let ExprKind::Parenthesized(inner) = get.expression(id).kind {
            id = inner;
        }
        if let ExprKind::Conditional {
            condition,
            then_value,
            else_value,
        } = get.expression(id).kind
        {
            Ok(Argument::Conditional(Box::new(
                ConditionalArgument::prepare(self, get, [condition, then_value, else_value])?,
            )))
        } else if let ExprKind::Call {
            target,
            type_arguments,
            arguments,
        } = &get.expression(id).kind
        {
            ensure!(self.expression_depth < 256, "invocation too deeply nested");
            self.expression_depth += 1;
            let expression = self.prepare_invocation(get, *target, type_arguments, arguments);
            self.expression_depth -= 1;
            let expression = expression?;
            // A lambda inside a generic call can require the enclosing
            // argument's target before it has a functional interface type.
            // Such calls still have to bind in each candidate context.
            let standalone = match expression.bind(self, None) {
                Ok(bound) => bound,
                Err(_) if expression.may_need_target() => {
                    return Ok(Argument::DeferredCall(Box::new(expression)));
                }
                Err(error) => return Err(error),
            };
            Ok(Argument::Call(Box::new(Nested {
                expression,
                standalone: Rc::new(BoundArgument::Call(standalone)),
            })))
        } else if let kind @ ExprKind::NewObject { ty, .. } = &get.expression(id).kind
            && uses_diamond(ty)
        {
            ensure!(
                self.expression_depth < 256,
                "class creation too deeply nested"
            );
            self.expression_depth += 1;
            let expression = self.prepare_creation(get, kind);
            self.expression_depth -= 1;
            let expression = expression?;
            let (binding, result) = expression.bind(self, None)?;
            Ok(Argument::Creation(Box::new(Nested {
                expression,
                standalone: Rc::new(BoundArgument::Creation(binding, result)),
            })))
        } else if let kind @ ExprKind::MethodReference { .. } = &get.expression(id).kind {
            ensure!(
                self.expression_depth < 256,
                "method reference too deeply nested"
            );
            self.expression_depth += 1;
            let reference = self.prepare_reference(get, kind);
            self.expression_depth -= 1;
            Ok(Argument::Reference(Box::new(reference?)))
        } else if let ExprKind::Lambda { parameters, body } = &get.expression(id).kind {
            Ok(Argument::Lambda(Lambda::new(self, get, parameters, body, get.expression(id).span.start)))
        } else {
            self.expression(get, id).map(Argument::Value)
        }
    }
}

fn uses_diamond(ty: &Type) -> bool {
    matches!(&ty.kind, TypeKind::Named(segments) if segments.last().is_some_and(|segment| segment.diamond))
}

impl PreparedArguments<'_> {
    pub(in crate::java::compiler::emit::body) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn functional_arguments(&self) -> Vec<usize> {
        self.0
            .iter()
            .enumerate()
            .filter_map(|(index, argument)| {
                matches!(argument, Argument::Lambda(_) | Argument::Reference(_)).then_some(index)
            })
            .collect()
    }

    fn baseline(&self) -> (Vec<InvocationValue>, Vec<bool>) {
        self.0
            .iter()
            .map(|argument| match argument {
                Argument::Value(value) => (
                    InvocationValue {
                        descriptor: value.descriptor.clone(),
                        generic_type: value.generic_type.clone(),
                    },
                    false,
                ),
                Argument::Conditional(argument) => (argument.baseline.clone(), argument.poly),
                Argument::Call(call) => {
                    (call.standalone.result().clone(), call.standalone.is_poly())
                }
                Argument::Creation(creation) => (
                    creation.standalone.result().clone(),
                    creation.standalone.is_poly(),
                ),
                Argument::Reference(_) | Argument::Lambda(_) | Argument::DeferredCall(_) => (
                    InvocationValue {
                        descriptor: String::new(),
                        generic_type: None,
                    },
                    true,
                ),
            })
            .unzip()
    }

    fn attribute(
        &self,
        emitter: &BodyEmitter<'_, '_, '_>,
        targets: &mut HashMap<
            (usize, InvocationTypeArgument, InvocationPhase),
            Option<Rc<BoundArgument>>,
        >,
        rejected: &mut Option<anyhow::Error>,
        index: usize,
        target: &InvocationTypeArgument,
        phase: InvocationPhase,
    ) -> Option<(InvocationValue, Rc<BoundArgument>)> {
        let argument = self.0.get(index)?;
        let binding = targets
            .entry((index, target.clone(), phase))
            .or_insert_with(|| {
                let record = |error: anyhow::Error| {
                    *rejected = Some(error.context(format!("argument {} for {}", index + 1, target.erasure)));
                };
                Some(Rc::new(match argument {
                    Argument::Value(_) => return None,
                    Argument::Conditional(argument) => BoundArgument::Conditional(
                        target.clone(),
                        phase,
                        argument.bind(emitter, target, phase).ok()?,
                    ),
                    Argument::Call(call) => {
                        // Deep chains often revisit exactly their standalone
                        // result type while testing an enclosing candidate.
                        let result = call.standalone.result();
                        if emitter.class.trace.is_none()
                            && result.generic_type.as_ref() == Some(&target.ty)
                            && result.descriptor == target.erasure
                        {
                            return Some(call.standalone.clone());
                        }
                        BoundArgument::Call(call.expression.bind(emitter, Some(target)).map_err(record).ok()?)
                    }
                    Argument::DeferredCall(call) => {
                        BoundArgument::Call(call.bind(emitter, Some(target)).map_err(record).ok()?)
                    }
                    Argument::Creation(creation) => {
                        let (binding, result) =
                            creation.expression.bind(emitter, Some(target)).map_err(record).ok()?;
                        BoundArgument::Creation(binding, result)
                    }
                    Argument::Reference(reference) => {
                        BoundArgument::Reference(reference.bind(emitter, target).map_err(record).ok()?)
                    }
                    Argument::Lambda(lambda) => {
                        if let Some(scope) = &emitter.lambda_scope
                            && let Some(id) = lambda.expression_id()
                        {
                            let key = (id, target.clone());
                            if let Some(hit) = scope.trials.0.borrow().get(&key) {
                                return hit.clone();
                            }
                            let trial = lambda
                                .bind(emitter, target)
                                .map_err(record)
                                .ok()
                                .map(|bound| Rc::new(BoundArgument::Lambda(bound)));
                            scope.trials.0.borrow_mut().insert(key, trial.clone());
                            return trial;
                        }
                        BoundArgument::Lambda(lambda.bind(emitter, target).map_err(record).ok()?)
                    }
                }))
            })
            .clone()?;
        Some((binding.result().clone(), binding))
    }

    pub(in crate::java::compiler::emit::body) fn bind_constructor(
        &self,
        emitter: &BodyEmitter<'_, '_, '_>,
        call: ConstructorCall,
        types: InvocationTypes<'_>,
    ) -> Result<BoundConstructor, ConstructorLookupError> {
        let (values, poly) = self.baseline();
        let generics = values
            .iter()
            .map(|value| value.generic_type.as_ref())
            .collect::<Vec<_>>();
        let types = InvocationTypes {
            arguments: &generics,
            functional_arguments: &self.functional_arguments(),
            scope: Some(emitter.invocation_scope()),
            infer: true,
            ..types
        };
        let resolver = emitter.class.resolver;
        let owner = emitter.class.owner;
        if poly.iter().any(|&value| value) {
            let mut targets = HashMap::new();
            let (constructor, arguments) = resolver.resolve_nested_constructor(
                owner,
                call,
                (&values, &poly),
                types,
                |index, target, phase| self.attribute(emitter, &mut targets, &mut None, index, target, phase),
            )?;
            Ok(BoundConstructor {
                constructor,
                arguments,
            })
        } else {
            let argument_types = values
                .iter()
                .map(InvocationValue::argument)
                .collect::<Vec<_>>();
            let constructor =
                resolver.resolve_constructor_invocation(owner, call, &argument_types, types)?;
            Ok(BoundConstructor {
                constructor,
                arguments: vec![None; self.0.len()],
            })
        }
    }

    pub(in crate::java::compiler::emit::body) fn emit_constructor(
        self,
        emitter: &mut BodyEmitter<'_, '_, '_>,
        bound: BoundConstructor,
    ) -> Result<(ConstructorBinding, Vec<Value>)> {
        let arguments = self.emit(emitter, &bound.arguments)?;
        Ok((bound.constructor, arguments))
    }

    fn emit(
        self,
        emitter: &mut BodyEmitter<'_, '_, '_>,
        bindings: &[Option<Rc<BoundArgument>>],
    ) -> Result<Vec<Value>> {
        ensure!(
            self.0.len() == bindings.len(),
            "wrong number of argument bindings"
        );
        self.0
            .into_iter()
            .zip(bindings)
            .map(|(argument, binding)| match argument {
                Argument::Value(value) => Ok(value),
                Argument::Conditional(argument) => {
                    let target = match binding.as_deref() {
                        Some(BoundArgument::Conditional(ty, phase, _)) => Some((ty, *phase)),
                        None => None,
                        _ => unreachable!("conditional argument binding"),
                    };
                    argument.emit(emitter, target)
                }
                Argument::Call(call) => {
                    let BoundArgument::Call(bound) = binding.as_deref().unwrap_or(&call.standalone)
                    else {
                        unreachable!("method call binding");
                    };
                    call.expression.emit(emitter, bound)
                }
                Argument::DeferredCall(call) => {
                    let Some(BoundArgument::Call(bound)) = binding.as_deref() else {
                        bail!("nested invocation requires an argument target type");
                    };
                    call.emit(emitter, bound)
                }
                Argument::Creation(creation) => {
                    let BoundArgument::Creation(bound, result) =
                        binding.as_deref().unwrap_or(&creation.standalone)
                    else {
                        unreachable!("class creation binding");
                    };
                    creation.expression.emit(emitter, bound, result)
                }
                Argument::Reference(reference) => {
                    let Some(BoundArgument::Reference(bound)) = binding.as_deref() else {
                        bail!("method reference requires an invocation target type");
                    };
                    reference.emit(emitter, bound)
                }
                Argument::Lambda(lambda) => {
                    let Some(BoundArgument::Lambda(bound)) = binding.as_deref() else {
                        bail!("lambda requires an invocation target type");
                    };
                    lambda.emit(emitter, bound)
                }
            })
            .collect()
    }
}

impl Creation<'_> {
    fn parent_type(&self, binding: &ConstructorBinding) -> Option<GenericType> {
        binding
            .inferred_type
            .clone()
            .or_else(|| self.class_type.clone())
    }

    fn bind(
        &self,
        emitter: &BodyEmitter<'_, '_, '_>,
        target: Option<&InvocationTypeArgument>,
    ) -> Result<(BoundConstructor, InvocationValue)> {
        let enclosing = self.enclosing.as_ref().map(|(class, _)| *class);
        let call = if self.anonymous.is_some() {
            ConstructorCall::Anonymous {
                class: self.class,
                enclosing,
                static_context: emitter.static_context,
            }
        } else {
            ConstructorCall::New {
                class: self.class,
                enclosing,
                static_context: emitter.static_context,
            }
        };
        let bound = self
            .arguments
            .bind_constructor(
                emitter,
                call,
                InvocationTypes {
                    explicit: &self.explicit,
                    receiver: self.class_type.as_ref().map(|ty| (self.class, ty)),
                    diamond: self.diamond,
                    target: target.filter(|_| self.diamond),
                    ..InvocationTypes::default()
                },
            )
            .map_err(|error| anyhow::anyhow!("cannot bind object creation: {error:?}"))?;
        let generic_type = self.parent_type(&bound.constructor);
        let result = if let Some(anonymous) = self.anonymous {
            emitter.class.resolver.bind_anonymous_parent(
                anonymous,
                self.class,
                generic_type,
                emitter.in_early_construction(),
            );
            InvocationValue {
                descriptor: format!(
                    "L{};",
                    emitter.class.internal_name(Class::Source(anonymous))
                ),
                generic_type: None,
            }
        } else {
            InvocationValue {
                descriptor: format!("L{};", emitter.class.internal_name(self.class)),
                generic_type,
            }
        };
        Ok((bound, result))
    }

    fn emit(
        self,
        emitter: &mut BodyEmitter<'_, '_, '_>,
        bound: &BoundConstructor,
        result: &InvocationValue,
    ) -> Result<Value> {
        if let Some(anonymous) = self.anonymous {
            return self.emit_anonymous(emitter, anonymous, bound);
        }
        let arguments = self.arguments.emit(emitter, &bound.arguments)?;
        let enclosing = emitter
            .enclosing_argument(&bound.constructor, self.enclosing.map(|(_, value)| value))?;
        let captures = emitter.capture_arguments(self.class)?;
        emitter.emit_object(
            self.class,
            arguments,
            &bound.constructor,
            result.generic_type.clone(),
            (enclosing, captures),
            self.annotations,
        )
    }

    fn emit_anonymous(
        self,
        emitter: &mut BodyEmitter<'_, '_, '_>,
        owner: TypeId,
        bound: &BoundConstructor,
    ) -> Result<Value> {
        let binding = &bound.constructor;
        let class = Class::Source(owner);
        let parent_type = self.parent_type(binding);
        emitter.class.resolver.bind_anonymous_parent(
            owner,
            self.class,
            parent_type,
            emitter.in_early_construction(),
        );
        emitter
            .class
            .anonymous
            .save_constructor(owner, binding, self.diamond);
        let mut arguments = self.arguments.emit(emitter, &bound.arguments)?;
        emitter.remember_capture_scope(owner)?;
        emitter.record_constructor_exceptions(binding)?;
        emitter.record_exceptions(&emitter.class.anonymous.exceptions(owner));
        emitter.convert_bound_constructor(&mut arguments, binding)?;
        arguments.extend(emitter.capture_arguments(class)?);
        let mut enclosing = Vec::new();
        if let Some(Class::Source(outer)) = emitter.class.resolver.constructor_outer(class) {
            enclosing.push(emitter.lexical_this(outer)?);
        }
        if let Some(code) =
            emitter.enclosing_argument(binding, self.enclosing.map(|(_, value)| value))?
        {
            let (parameters, _) =
                crate::java::compiler::resolve::method_signature(&binding.descriptor)
                    .ok_or_else(|| anyhow::anyhow!("invalid superclass constructor descriptor"))?;
            enclosing.push(Value {
                code,
                descriptor: parameters[0].into(),
                generic_type: None,
            });
        }
        let descriptor = emitter
            .class
            .anonymous_descriptor(owner, &binding.descriptor);
        emitter.allocate_object(
            class,
            (descriptor, 0),
            arguments,
            enclosing,
            self.annotations,
        )
    }
}

impl Call<'_> {
    fn may_need_target(&self) -> bool {
        self.explicit.is_empty() && self.arguments.0.iter().any(|arg| match arg {
            Argument::Lambda(_) | Argument::Reference(_) | Argument::DeferredCall(_) => true,
            // A nested factory may bind on its own while still requiring
            // the outer result type to select its type arguments.
            Argument::Call(call) => call.standalone.is_poly(),
            // A poly conditional may itself contain overloaded method
            // references that cannot be selected before the outer call.
            Argument::Conditional(conditional) => conditional.poly,
            _ => false,
        })
    }

    fn bind(
        &self,
        emitter: &BodyEmitter<'_, '_, '_>,
        target: Option<&InvocationTypeArgument>,
    ) -> Result<BoundCall> {
        let (values, poly) = self.arguments.baseline();
        let argument_methods: Vec<_> = self.arguments.0.iter().map(|arg| {
            if let Argument::Call(call) = arg
                && let BoundArgument::Call(bound) = call.standalone.as_ref()
            {
                return Some(bound.method.method);
            }
            None
        }).collect();
        let deferred_calls: Vec<_> = self.arguments.0.iter().enumerate()
            .filter_map(|(index, arg)| matches!(arg, Argument::DeferredCall(_)).then_some(index))
            .collect();
        let generic_arguments = values
            .iter()
            .map(|value| value.generic_type.as_ref())
            .collect::<Vec<_>>();
        let context_type;
        let receiver = match &self.receiver {
            Receiver::Value(class, value) => {
                context_type = value
                    .generic_type
                    .clone()
                    .unwrap_or_else(|| GenericType::class(emitter.class.internal_name(*class)));
                Some((*class, &context_type))
            }
            Receiver::This
            | Receiver::Implicit
            | Receiver::Super(_)
            | Receiver::InterfaceSuper(_)
                if !emitter.static_context =>
            {
                let owner = match self.receiver {
                    Receiver::Super(outer) => outer,
                    _ => emitter.class.owner,
                };
                context_type = emitter.class.resolver.source_class_type(owner);
                Some((Class::Source(owner), &context_type))
            }
            _ => None,
        };
        let inference = emitter.class.trace
            .filter(|trace| trace.borrow().options.inference && self.explicit.is_empty())
            .map(|_| crate::java::compiler::emit::trace::Inference::default());
        let types = InvocationTypes {
            trace: inference.as_ref(),
            explicit: &self.explicit,
            arguments: &generic_arguments,
            functional_arguments: &self.arguments.functional_arguments(),
            deferred_calls: &deferred_calls,
            input_independent: Some(&|i| self.arguments.0[i].input_independent()),
            argument_methods: &argument_methods,
            reference_receiver: Some(&|index| match &self.arguments.0[index] {
                Argument::Reference(reference) => reference.variable_receiver.clone(),
                _ => None,
            }),
            lambda_constraints: Some(&|index, function, inputs| match &self.arguments.0[index] {
                Argument::Lambda(lambda) => lambda.constraints(emitter, function, inputs).unwrap_or_default(),
                Argument::Reference(reference) => reference.constraints(emitter, function).unwrap_or_default(),
                _ => Vec::new(),
            }),
            receiver,
            target,
            scope: Some(emitter.invocation_scope()),
            infer: true,
            ..InvocationTypes::default()
        };
        let qualifier = emitter.qualifier(&self.receiver)?;
        let resolver = emitter.class.resolver;
        let owner = emitter.class.owner;
        let mut rejected = None;
        let (method, arguments) = if poly.iter().any(|&value| value) {
            let mut targets = HashMap::new();
            resolver.resolve_nested_invocation(
                owner,
                (qualifier, &self.name),
                (&values, &poly),
                types,
                |index, target, phase| {
                    self.arguments
                        .attribute(emitter, &mut targets, &mut rejected, index, target, phase)
                },
            )
        } else {
            let arguments = values
                .iter()
                .map(InvocationValue::argument)
                .collect::<Vec<_>>();
            resolver
                .resolve_invocation(owner, qualifier, &self.name, &arguments, types)
                .map(|method| (method, vec![None; self.arguments.0.len()]))
        }
        .map_err(|error| {
            let message = format!("cannot bind method {} at offset {}: {error:?}", self.name, self.span.start);
            match (error, rejected) {
                (crate::java::compiler::resolve::MethodLookupError::NoApplicableMethod, Some(cause)) => {
                    cause.context(message)
                }
                _ => anyhow::anyhow!(message),
            }
        })?;

        if let (Some(trace), Some(inference)) = (emitter.class.trace, inference) {
            trace.borrow_mut().invocation(inference, &method, self.span.start, target.is_some());
        }
        let declared = resolver.method_generic_signature(method.method)?;
        let poly = self.explicit.is_empty()
            && declared.as_ref().is_some_and(|signature| {
                signature
                    .parameters
                    .iter()
                    .any(|parameter| signature.result.mentions_variable(&parameter.name))
            });
        let mut result = emitter.invocation_result(
            &self.receiver,
            &method,
            declared.map(|signature| signature.result),
        )?;
        // JLS 15.12.2.6: the result is Class<? extends |T|>, where T is
        // the compile-time receiver type, not the declaring class Object.
        if self.name == "getClass"
            && method.descriptor == "()Ljava/lang/Class;"
            && resolver.binary_name(method.method.declaring_class) == "java.lang.Object"
            && let Receiver::Value(_, value) = &self.receiver
        {
            use crate::java::compiler::signature::{Argument, field};
            let erased = field(&value.descriptor).context("invalid getClass receiver type")?;
            result.generic_type = Some(GenericType::Class {
                owner: None,
                name: "java/lang/Class".into(),
                arguments: vec![Argument::Extends(erased)],
            });
        }
        let unchecked = if let Some(invocation) = &method.instantiation {
            resolver.unchecked_invocation(emitter.class.source, invocation, &values)?
        } else {
            false
        };
        if unchecked {
            let (_, erased) = super::method_signature(&method.descriptor).unwrap();
            result = InvocationValue {
                descriptor: erased.into(),
                generic_type: None,
            };
        }
        Ok(BoundCall {
            method,
            unchecked,
            result,
            poly,
            input_independent: poly && self.arguments.0.iter().all(Argument::input_independent),
            arguments,
        })
    }

    fn emit(self, emitter: &mut BodyEmitter<'_, '_, '_>, bound: &BoundCall) -> Result<Value> {
        self.emit_with_result(emitter, bound, None).map(|(value, _)| value)
    }

    fn emit_with_result(
        self,
        emitter: &mut BodyEmitter<'_, '_, '_>,
        bound: &BoundCall,
        call_result: Option<&str>,
    ) -> Result<(Value, bool)> {
        if let Some(warnings) = emitter.class.deprecation
            && emitter.class.resolver.deprecated_method_use(emitter.class.owner, bound.method.method)
        {
            warnings.borrow_mut().push((emitter.class.source, self.span));
        }
        if bound.unchecked
            && let Some(warnings) = emitter.class.unchecked
        {
            warnings
                .borrow_mut()
                .push((emitter.class.source, self.span));
        }
        let arguments = self.arguments.emit(emitter, &bound.arguments)?;
        let mut method = bound.method.clone();
        let mut result = bound.result.clone();
        // JLS 15.12.3 / JVMS 2.9.3: resolve against the declared varargs
        // method, then emit a call site with the actual erased argument types.
        use crate::java::classfile::{NATIVE, VARARGS};
        let polymorphic = method.access & (NATIVE | VARARGS) == (NATIVE | VARARGS)
            && method.descriptor.starts_with("([Ljava/lang/Object;)")
            && matches!(
                emitter.class.resolver.binary_name(method.method.declaring_class),
                "java.lang.invoke.MethodHandle" | "java.lang.invoke.VarHandle"
            );
        if polymorphic {
            if let Some(descriptor) = call_result {
                result.descriptor = descriptor.into();
            }
            let mut descriptor = String::from("(");
            for argument in &arguments {
                // The null type has no JVM descriptor. A typed null keeps
                // its explicit cast, while an untyped one uses java.lang.Void.
                descriptor.push_str(if argument.descriptor.is_empty() {
                    "Ljava/lang/Void;"
                } else {
                    &argument.descriptor
                });
            }
            descriptor.push(')');
            descriptor.push_str(&result.descriptor);
            method.descriptor = descriptor;
            method.phase = InvocationPhase::Strict;
            method.instantiation = None;
            method.argument_conversions = vec![super::InvocationConversion::Identity; arguments.len()];
        }
        let value = emitter.emit_invocation(
            self.receiver,
            &self.name,
            arguments,
            method,
            result,
            None,
            self.annotations,
        )?;
        Ok((value, polymorphic))
    }
}
