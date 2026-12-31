//! Target typing, capture discovery, and body generation for source lambdas.

use std::collections::BTreeSet;

use anyhow::{Context, Result, ensure};

use crate::java::compiler::{
    Symbol,
    enter::TypeId,
    resolve::{Class, FunctionalMethod, InvocationTypeArgument, InvocationValue},
    signature,
    syntax::expression::{BindingType, ExprKind, LambdaBody, LambdaParameter},
};

use super::super::super::{
    ClassEmitter, TypeScope, classfile::Pool, private_access::PrivateAccess,
};
use super::super::{
    AnnotationTarget, Assignment, CodeTypeUse, FinalField, LambdaScope, Local, LocalUse,
    TypeAnnotationTarget, TypeAnnotations, captures::PARAMETER_PREFIX, control::Assignments,
    has_final_modifier,
};
use super::{BodyEmitter, BodySyntax, Code, Value, slots, type_offset};

pub(super) struct Lambda<'tree> {
    start: usize,
    tree: &'tree dyn BodySyntax,
    parameters: &'tree [LambdaParameter],
    body: &'tree LambdaBody,
    assignments: Assignments,
}

pub(super) struct BoundLambda {
    pub(super) result: InvocationValue,
    pub(super) function: FunctionalMethod,
    pub(super) explicitly_typed: bool,
    captures: BTreeSet<String>,
    receiver: Option<TypeId>,
}

struct Environment {
    scope: LambdaScope,
    locals: Vec<(String, Local)>,
    analyzing: bool,
    depth: usize,
    initializer_position: Option<usize>,
    final_fields: Vec<(String, Assignment)>,
}

impl Environment {
    fn new(
        emitter: &BodyEmitter<'_, '_, '_>,
        assignments: &Assignments,
        bound: Option<&BoundLambda>,
    ) -> Self {
        let mut scope = LambdaScope::default();
        if let Some(parent) = &emitter.lambda_scope {
            scope.enclosing_names.clone_from(&parent.enclosing_names);
            scope.constants.clone_from(&parent.constants);
            scope.enclosing_locals.clone_from(&parent.enclosing_locals);
            scope.before_super = parent.before_super;
        }
        scope.before_super |= emitter.before_super;
        let mut locals = Vec::new();
        for (name, local) in &emitter.locals {
            if name.starts_with('#') && !(scope.before_super && name.starts_with(PARAMETER_PREFIX))
            {
                continue;
            }
            scope.enclosing_names.insert(name.clone());
            if let Some(constant) = &local.constant {
                scope.constants.insert(name.clone(), constant.clone());
            }
            let mut local = local.clone();
            local.assignment = capture_assignment(&local, assignments);
            if local.variable.is_some() {
                scope.enclosing_locals.insert(name.clone(), local.clone());
            }
            if bound.is_none_or(|bound| bound.captures.contains(name)) {
                locals.push((name.clone(), local));
            }
        }
        locals.sort_unstable_by(|(left, _), (right, _)| left.cmp(right));
        scope.receiver_root = if let Some(bound) = bound {
            bound.receiver
        } else if emitter.static_context {
            None
        } else if let Some(parent) = &emitter.lambda_scope {
            parent.receiver_root
        } else if emitter.before_super {
            match emitter
                .class
                .resolver
                .constructor_outer(Class::Source(emitter.class.owner))
            {
                Some(Class::Source(outer)) => Some(outer),
                _ => None,
            }
        } else {
            Some(emitter.class.owner)
        };
        Self {
            scope,
            locals,
            analyzing: bound.is_none(),
            depth: emitter.expression_depth + 1,
            initializer_position: emitter.initializer_position,
            final_fields: emitter
                .final_fields
                .iter()
                .map(|(name, field)| (name.clone(), assignments.get(&field.id).unwrap_or_default()))
                .collect(),
        }
    }
}

impl<'tree> Lambda<'tree> {
    pub(super) fn new(
        emitter: &BodyEmitter<'_, '_, '_>,
        tree: &'tree dyn BodySyntax,
        parameters: &'tree [LambdaParameter],
        body: &'tree LambdaBody,
        start: usize,
    ) -> Self {
        Self {
            start,
            tree,
            parameters,
            body,
            assignments: emitter.assignments(),
        }
    }

    pub(super) fn expression_id(
        &self,
    ) -> Option<crate::java::compiler::syntax::expression::ExprId> {
        match self.body {
            LambdaBody::Expression(id) if self.parameters.is_empty() => Some(*id),
            _ => None,
        }
    }

    fn explicit_parameters(
        &self,
        emitter: &BodyEmitter<'_, '_, '_>,
    ) -> Result<Vec<Option<InvocationTypeArgument>>> {
        self
            .parameters
            .iter()
            .map(|parameter| {
                let Some(BindingType::Explicit(ty)) = &parameter.ty else {
                    return Ok(None);
                };
                let dimensions =
                    parameter.trailing_dimensions.len() + usize::from(parameter.varargs.is_some());
                let erasure = emitter.descriptor(ty, dimensions)?;
                let ty = emitter
                    .generic_type(ty, dimensions)?
                    .or_else(|| signature::field(&erasure))
                    .context("invalid explicit lambda parameter type")?;
                Ok(Some(InvocationTypeArgument { ty, erasure }))
            })
            .collect()
    }

    // Attribute an expression body before the invocation's type arguments
    // are fixed. The final binding still checks all conversions and bounds.
    pub(super) fn constraints(
        &self,
        emitter: &BodyEmitter<'_, '_, '_>,
        mut function: FunctionalMethod,
        inputs: &[(&str, &signature::Argument)],
    ) -> Result<Vec<(signature::Type, signature::Type)>> {
        let explicit = self.explicit_parameters(emitter)?;
        ensure!(explicit.len() == function.formals.len(), "incompatible lambda arity");
        let mut constraints = Vec::new();
        for (formal, parameter) in function.formals.iter_mut().zip(explicit) {
            if let Some(parameter) = parameter {
                constraints.push((formal.ty.clone(), parameter.ty.clone()));
                *formal = parameter;
            } else if formal.ty.uses_type_variables() {
                // Keep explicit parameters and the result symbolic. Only
                // inferred inputs get the bounds from sibling arguments.
                if let Some(ty) = formal.ty.substitute(inputs)
                    && !ty.uses_type_variables()
                    && let Some(erasure) = ty.descriptor()
                {
                    formal.ty = ty;
                    formal.erasure = erasure;
                } else {
                    formal.ty = signature::field(&formal.erasure).context("invalid lambda formal")?;
                }
            }
        }
        if (function.result.ty.uses_type_variables()
            || function.exceptions.iter().any(|t| t.ty.uses_type_variables()))
            && let Ok((returns, thrown)) = self.trial(emitter, &function, |mut body| {
                let mut returns = Vec::new();
                match self.body {
                    LambdaBody::Expression(id) => {
                        let value = body.expression(self.tree, *id)?;
                        if let Some(ty) = value.generic_type.or_else(|| signature::field(&value.descriptor)) {
                            returns.push(ty);
                        }
                    }
                    LambdaBody::Block(statement) if function.result.ty.uses_type_variables() => {
                        body.lambda_scope.as_mut().unwrap().inferred_returns = Some(Vec::new());
                        body.statement(self.tree, *statement)?;
                        returns = body.lambda_scope.as_mut().unwrap().inferred_returns.take().unwrap();
                    }
                    LambdaBody::Block(statement) => body.statement(self.tree, *statement)?,
                }
                Ok((returns, body.active_exceptions()))
            })
        {
            constraints.extend(emitter.exception_constraints(&thrown, &function.exceptions));
            for actual in returns {
                constraints.push((function.result.ty.clone(), actual));
            }
        }
        Ok(constraints)
    }

    fn trial<T>(
        &self,
        emitter: &BodyEmitter<'_, '_, '_>,
        function: &FunctionalMethod,
        check: impl FnOnce(BodyEmitter<'_, '_, '_>) -> Result<T>,
    ) -> Result<T> {
        // Use the normal body emitter for attribution and capture discovery,
        // with isolated bytecode output so overload trials leave no methods.
        let mut environment = Environment::new(emitter, &self.assignments, None);
        // Only parameterless expression lambdas keep the same visible locals
        // under different target types. Blocks and parameters start fresh trials.
        if self.expression_id().is_some()
            && let Some(scope) = &emitter.lambda_scope
        {
            environment.scope.trials = scope.trials.clone();
        }
        let mut scratch_pool = Pool::default();
        let private_access = PrivateAccess::default();
        let captures = emitter.class.captures.clone();
        let anonymous = emitter.class.anonymous.clone();
        let scratch_class = ClassEmitter {
            positions: None,
            preview: emitter.class.preview.clone(),
            debug: None,
            trace: None,
            deprecation: None,
            unchecked: None,
            casts: None,
            resolver: emitter.class.resolver,
            source_annotations: emitter.class.source_annotations,
            owner: emitter.class.owner,
            source: emitter.class.source,
            name: emitter.class.name.clone(),
            release: emitter.class.release,
            options: emitter.class.options,
            is_enum: false,
            blank_finals: Default::default(),
            private_access: &private_access,
            closure_methods: Default::default(),
            assertions: emitter.class.assertions.clone(),
            captures: &captures,
            anonymous: &anonymous,
        };
        let adapter = self.adapter(
            &scratch_class,
            &mut scratch_pool,
            emitter.type_scope(),
            function,
            environment,
        )?;
        check(adapter)
    }

    pub(super) fn bind(
        &self,
        emitter: &BodyEmitter<'_, '_, '_>,
        target: &InvocationTypeArgument,
    ) -> Result<BoundLambda> {
        let explicit = self.explicit_parameters(emitter)?;
        let function = emitter.class.resolver.functional_method(
            emitter.class.owner,
            target,
            emitter.invocation_scope(),
            &explicit,
        )?;
        ensure!(!function.generic_method, "lambda requires a non-generic function descriptor");
        ensure!(
            function.formals.len() == self.parameters.len(),
            "lambda has an incompatible parameter count"
        );
        for (parameter, formal) in explicit.iter().zip(&function.formals) {
            ensure!(
                parameter.as_ref().is_none_or(|ty| ty == formal),
                "explicit lambda parameter type does not match the target"
            );
        }

        let scope = self.trial(emitter, &function, |mut adapter| {
            self.emit_body(&mut adapter)?;
            let scope = adapter.lambda_scope.take().expect("lambda attribution scope");
            adapter.finish()?;
            Ok(scope)
        })?;
        for name in &scope.captures {
            emitter.capturable_local(name, &self.assignments)?;
        }
        Ok(BoundLambda {
            result: InvocationValue {
                descriptor: function.factory_type.clone(),
                generic_type: Some(target.ty.clone()),
            },
            function,
            explicitly_typed: explicit.iter().all(Option::is_some),
            captures: scope.captures,
            receiver: scope.receiver_root.filter(|_| scope.uses_receiver),
        })
    }

    pub(super) fn emit(
        &self,
        emitter: &mut BodyEmitter<'_, '_, '_>,
        bound: &BoundLambda,
    ) -> Result<Value> {
        let mut descriptors = String::new();
        let mut captures = Code::default();
        let mut capture_slots = 0;
        if let Some(receiver) = bound.receiver {
            let value = emitter.lexical_this(receiver)?;
            descriptors.push_str(&value.descriptor);
            captures.append(value.code)?;
            capture_slots += 1;
        }
        for name in &bound.captures {
            let local = emitter.capturable_local(name, &self.assignments)?;
            local.usage.set(LocalUse::Captured);
            let width = slots(&local.descriptor);
            descriptors.push_str(&local.descriptor);
            captures.local(0x15 + type_offset(&local.descriptor), local.slot, 0, width)?;
            capture_slots += width;
            if let Some(scope) = &mut emitter.lambda_scope
                && scope.enclosing_names.contains(name)
            {
                scope.captures.insert(name.clone());
            }
        }
        if emitter.analyzing_lambda {
            let mut code = Code::default();
            code.op(&[0x01], 0, 1)?; // function object placeholder while attributing the outer body
            return Ok(Value {
                descriptor: bound.result.descriptor.clone(),
                generic_type: bound.result.generic_type.clone(),
                code,
            });
        }
        let mut type_uses = TypeAnnotations::default();
        // Captured values precede the declared parameters in our static adapter.
        // Parameter indices count values, even when a capture occupies two slots.
        let hidden = bound.captures.len() + usize::from(bound.receiver.is_some());
        for (index, parameter) in self.parameters.iter().enumerate() {
            let ty = match &parameter.ty {
                Some(BindingType::Explicit(ty)) => Some(ty),
                _ if parameter.modifiers.is_empty() => continue,
                _ => None,
            };
            let annotations = emitter.code_type_annotations_with_varargs(
                CodeTypeUse {
                    ty,
                    declaration: Some((AnnotationTarget::Parameter(0), &parameter.modifiers)),
                    resolved_class: None,
                    target: TypeAnnotationTarget::Parameter(u8::try_from(hidden + index)?),
                },
                parameter
                    .trailing_dimensions
                    .iter()
                    .map(|dim| dim.annotations.as_slice()),
                parameter.varargs.as_ref(),
            )?;
            type_uses.append_code(annotations, 0);
        }
        let environment = Environment::new(emitter, &self.assignments, Some(bound));
        let scope = emitter.type_scope();
        let mut adapter = self.adapter(
            emitter.class,
            emitter.pool,
            scope,
            &bound.function,
            environment,
        )?;
        self.emit_body(&mut adapter)?;
        let body = adapter.finish()?;
        emitter.emit_function_object(
            (self.start, false),
            &bound.result,
            &bound.function,
            (&descriptors, capture_slots, captures),
            body,
            type_uses,
        )
    }

    fn adapter<'a, 'class, 'unit>(
        &self,
        class: &'a ClassEmitter<'class, 'unit>,
        pool: &'a mut Pool,
        lexical: TypeScope<'a>,
        function: &'a FunctionalMethod,
        environment: Environment,
    ) -> Result<BodyEmitter<'a, 'class, 'unit>> {
        let mut emitter = BodyEmitter::new(
            class,
            pool,
            TypeScope {
                static_context: environment.scope.receiver_root.is_none(),
                ..lexical
            },
            &[],
            &[],
            &function.result.erasure,
        )?;
        emitter.set_declared_exceptions(&function.exceptions);
        emitter.static_context = lexical.static_context;
        emitter.declaration_scope = lexical;
        emitter.initializer_position = environment.initializer_position;
        for (name, assignment) in environment.final_fields {
            emitter.final_fields.insert(
                name,
                FinalField {
                    id: emitter.flow.assignment_id(),
                    assignment,
                },
            );
        }
        emitter.analyzing_lambda = environment.analyzing;
        ensure!(
            environment.depth < 256,
            "lambda expression is too deeply nested"
        );
        emitter.expression_depth = environment.depth;
        for (name, outer) in environment.locals {
            emitter.add_local(&name, outer.descriptor, true)?;
            let local = emitter.locals.get_mut(&name).unwrap();
            local.variable = outer.variable;
            local.assignment = outer.assignment;
            local.constant = outer.constant;
            local.generic_type = outer.generic_type;
            local.rethrow = outer.rethrow;
        }
        emitter.lambda_scope = Some(environment.scope);
        for (index, (parameter, formal)) in
            self.parameters.iter().zip(&function.formals).enumerate()
        {
            let name = parameter
                .name
                .as_ref()
                .map_or_else(|| format!("#lambda{index}"), |name| name.text.clone());
            let is_final = has_final_modifier(&parameter.modifiers)?;
            if let Some(identifier) = &parameter.name {
                emitter.add_named_local(identifier, formal.erasure.clone(), is_final)?;
            } else {
                emitter.add_local(&name, formal.erasure.clone(), is_final)?;
            }
            emitter.locals.get_mut(&name).unwrap().generic_type = Some(formal.ty.clone());
        }
        ensure!(
            emitter.analyzing_lambda || emitter.next_slot <= 255,
            "lambda adapter exceeds 255 parameter slots"
        );
        emitter.mark_debug_parameters();
        emitter.generic_result = Some(function.result.ty.clone());
        Ok(emitter)
    }

    fn emit_body(&self, emitter: &mut BodyEmitter<'_, '_, '_>) -> Result<()> {
        if let LambdaBody::Expression(expression) = self.body {
            emitter.mark_line(0, self.tree.expression(*expression).span.start);
        }
        match self.body {
            LambdaBody::Block(statement) => emitter.statement(self.tree, *statement),
            LambdaBody::Expression(expression) if emitter.result == "V" => {
                ensure!(
                    matches!(
                        &self.tree.expression(*expression).kind,
                        ExprKind::Assign { .. }
                            | ExprKind::Call { .. }
                            | ExprKind::NewObject { .. }
                            | ExprKind::Prefix {
                                operator: Symbol::Increment | Symbol::Decrement,
                                ..
                            }
                            | ExprKind::Postfix {
                                operator: Symbol::Increment | Symbol::Decrement,
                                ..
                            }
                    ),
                    "void lambda requires a statement expression"
                );
                emitter.expression_statement(self.tree, *expression)
            }
            LambdaBody::Expression(expression) => {
                let result = emitter.generic_result.clone();
                emitter.append_assignment_expression(
                    self.tree,
                    *expression,
                    emitter.result,
                    result.as_ref(),
                )?;
                emitter.code.op(
                    &[0xac + type_offset(emitter.result)],
                    slots(emitter.result),
                    0,
                )?;
                emitter.reachable = false;
                Ok(())
            }
        }
    }
}

impl BodyEmitter<'_, '_, '_> {
    fn capturable_local(&self, name: &str, assignments: &Assignments) -> Result<&Local> {
        let local = self
            .locals
            .get(name)
            .with_context(|| format!("missing captured local {name}"))?;
        ensure!(
            capture_assignment(local, assignments).definitely_assigned(),
            "captured variable {name} may not have been initialized"
        );
        ensure!(
            local.usage.get() != LocalUse::Written,
            "captured variable {name} must be final or effectively final"
        );
        Ok(local)
    }
}

fn capture_assignment(local: &Local, assignments: &Assignments) -> Assignment {
    local.assignment_id.map_or(local.assignment, |id| {
        assignments.get(&id).expect("captured assignment")
    })
}
