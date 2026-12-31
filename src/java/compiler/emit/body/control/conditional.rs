use std::{cell::Cell, rc::Rc};

use anyhow::{Context, Result, ensure};

use crate::java::compiler::{
    resolve::{
        InvocationConversion, InvocationPhase, InvocationTypeArgument, InvocationValue, WRAPPERS,
    },
    signature,
    syntax::expression::{ExprId, ExprKind},
};

use super::super::super::{ClassEmitter, classfile::Pool, private_access::PrivateAccess};
use super::super::LocalUse;
use super::{
    Assignments, BodyEmitter, BodySyntax, Constant, GenericType, Value, branching_expression,
    is_reference, slots,
};

#[derive(Clone, Copy, Eq, PartialEq)]
enum Category {
    Boolean,
    Numeric,
    Reference,
}

pub(in crate::java::compiler::emit::body) struct Operand {
    pub(in crate::java::compiler::emit::body) descriptor: String,
    pub(in crate::java::compiler::emit::body) generic_type: Option<GenericType>,
    category: Category,
    standalone_operand: bool,
    constant: Option<Constant>,
}

pub(in crate::java::compiler::emit::body) struct ConditionalArgument<'tree> {
    tree: &'tree dyn BodySyntax,
    arms: [ExprId; 3],
    entry: Assignments,
    pub(in crate::java::compiler::emit::body) baseline: InvocationValue,
    pub(in crate::java::compiler::emit::body) poly: bool,
}

impl<'tree> ConditionalArgument<'tree> {
    pub(in crate::java::compiler::emit::body) fn prepare(
        emitter: &mut BodyEmitter<'_, '_, '_>,
        tree: &'tree dyn BodySyntax,
        arms: [ExprId; 3],
    ) -> Result<Self> {
        let entry = emitter.assignments();
        let (operand, exit, usage) = emitter.speculate_conditional(&entry, |scratch| {
            scratch.probing_conditional = true;
            let operand = scratch.append_conditional(tree, arms, None)?;
            let usage: Vec<_> = scratch
                .locals
                .iter()
                .map(|(name, local)| (name.clone(), local.usage.get()))
                .collect();
            Ok((operand, scratch.assignments(), usage))
        })?;
        emitter.restore_assignments(&exit);
        for (name, state) in usage {
            if state != LocalUse::Initial {
                emitter.locals[&name].usage.set(state);
            }
        }
        Ok(Self {
            tree,
            arms,
            entry,
            poly: !operand.standalone_operand,
            baseline: InvocationValue {
                descriptor: operand.descriptor,
                generic_type: operand.generic_type,
            },
        })
    }

    pub(in crate::java::compiler::emit::body) fn bind(
        &self,
        emitter: &BodyEmitter<'_, '_, '_>,
        target: &InvocationTypeArgument,
        phase: InvocationPhase,
    ) -> Result<InvocationValue> {
        emitter.speculate_conditional(&self.entry, |scratch| {
            let operand = scratch.append_conditional_in_context(
                self.tree,
                self.arms,
                Some(target),
                Some(phase),
            )?;
            Ok(InvocationValue {
                descriptor: operand.descriptor,
                generic_type: operand.generic_type,
            })
        })
    }

    pub(in crate::java::compiler::emit::body) fn emit(
        self,
        emitter: &mut BodyEmitter<'_, '_, '_>,
        target: Option<(&InvocationTypeArgument, InvocationPhase)>,
    ) -> Result<Value> {
        let exit = emitter.assignments();
        emitter.restore_assignments(&self.entry);
        let value = emitter.conditional_value(
            self.tree,
            self.arms,
            target.map(|(ty, _)| ty),
            target.map(|(_, phase)| phase),
        );
        emitter.restore_assignments(&exit);
        value
    }
}

impl BodyEmitter<'_, '_, '_> {
    pub(in crate::java::compiler::emit::body) fn conditional_value(
        &mut self,
        tree: &dyn BodySyntax,
        arms: [ExprId; 3],
        target: Option<&InvocationTypeArgument>,
        phase: Option<InvocationPhase>,
    ) -> Result<Value> {
        let (fragment, operand) = self.expression_fragment(|emitter| {
            emitter.append_conditional_in_context(tree, arms, target, phase)
        })?;
        Ok(Value {
            code: fragment,
            descriptor: operand.descriptor,
            generic_type: operand.generic_type,
        })
    }

    pub(in crate::java::compiler::emit::body) fn expression_fragment<T>(
        &mut self,
        emit: impl FnOnce(&mut Self) -> Result<T>,
    ) -> Result<(super::Code, T)> {
        let code = std::mem::take(&mut self.code);
        let detached = self.flow.detached();
        let flow = std::mem::replace(&mut self.flow, detached);
        let handlers = std::mem::take(&mut self.handlers);
        let result = emit(self);
        let mut fragment = std::mem::replace(&mut self.code, code);
        let mut fragment_flow = std::mem::replace(&mut self.flow, flow);
        let inner_handlers = std::mem::replace(&mut self.handlers, handlers);
        let result = result?;
        self.flow.next_assignment_id = fragment_flow.next_assignment_id;
        self.flow.writes.append(&mut fragment_flow.writes);
        let frames = fragment_flow.finish_branches(&mut fragment, true)?;
        fragment.add_frames(frames);
        fragment.add_handlers(inner_handlers);
        Ok((fragment, result))
    }

    fn speculate_conditional<T>(
        &self,
        entry: &Assignments,
        check: impl FnOnce(&mut BodyEmitter<'_, '_, '_>) -> Result<T>,
    ) -> Result<T> {
        let mut pool = Pool::default();
        let private_access = PrivateAccess::default();
        let captures = self.class.captures.clone();
        let anonymous = self.class.anonymous.clone();
        let class = ClassEmitter {
            positions: None,
            preview: self.class.preview.clone(),
            debug: None,
            trace: None,
            deprecation: None,
            unchecked: None,
            casts: None,
            resolver: self.class.resolver,
            source_annotations: self.class.source_annotations,
            owner: self.class.owner,
            source: self.class.source,
            name: self.class.name.clone(),
            release: self.class.release,
            options: self.class.options,
            is_enum: self.class.is_enum,
            blank_finals: self.class.blank_finals.clone(),
            private_access: &private_access,
            closure_methods: Default::default(),
            assertions: self.class.assertions.clone(),
            captures: &captures,
            anonymous: &anonymous,
        };
        let mut scratch =
            BodyEmitter::new(&class, &mut pool, self.type_scope(), &[], &[], self.result)?;
        scratch.static_context = self.static_context;
        scratch.receiver_slot = self.receiver_slot;
        scratch.initializer_position = self.initializer_position;
        scratch.before_super = self.before_super;
        scratch.enum_constructing = self.enum_constructing;
        scratch.locals = self.locals.clone();
        for local in scratch.locals.values_mut() {
            local.usage = Rc::new(Cell::new(local.usage.get()));
        }
        scratch.initializer_hidden_locals = self.initializer_hidden_locals.clone();
        scratch.final_fields = self.final_fields.clone();
        scratch.initializing_finals = self.initializing_finals;
        scratch.pending_enum_constants = self.pending_enum_constants.clone();
        scratch.scope = self.scope.clone();
        scratch.next_slot = self.next_slot;
        scratch.max_locals = self.max_locals;
        scratch.flow = self.flow.detached();
        scratch.expression_depth = self.expression_depth;
        scratch.lambda_scope = self.lambda_scope.clone();
        scratch.analyzing_lambda = true;
        scratch.restore_assignments(entry);
        check(&mut scratch)
    }

    pub(in crate::java::compiler::emit::body) fn append_conditional_assignment(
        &mut self,
        tree: &dyn BodySyntax,
        id: ExprId,
        arms: [ExprId; 3],
        descriptor: &str,
        generic_type: Option<&GenericType>,
    ) -> Result<()> {
        let constant = self.constant(tree, id);
        let target = generic_type
            .cloned()
            .or_else(|| signature::field(descriptor))
            .map(|ty| InvocationTypeArgument {
                ty,
                erasure: descriptor.into(),
            });
        let mut value = self.append_conditional(tree, arms, target.as_ref())?;
        value.constant = constant;
        self.convert_conditional_operand(value, descriptor, generic_type, None)
    }

    pub(in crate::java::compiler::emit::body) fn append_conditional(
        &mut self,
        tree: &dyn BodySyntax,
        [test, then_value, else_value]: [ExprId; 3],
        target: Option<&InvocationTypeArgument>,
    ) -> Result<Operand> {
        self.append_conditional_in_context(tree, [test, then_value, else_value], target, None)
    }

    fn append_conditional_in_context(
        &mut self,
        tree: &dyn BodySyntax,
        arms: [ExprId; 3],
        target: Option<&InvocationTypeArgument>,
        phase: Option<InvocationPhase>,
    ) -> Result<Operand> {
        ensure!(
            self.expression_depth < 256,
            "conditional expression too deeply nested"
        );
        self.expression_depth += 1;
        let result = self.append_conditional_inner(tree, arms, target, phase);
        self.expression_depth -= 1;
        result
    }

    fn append_conditional_inner(
        &mut self,
        tree: &dyn BodySyntax,
        [test, then_value, else_value]: [ExprId; 3],
        target: Option<&InvocationTypeArgument>,
        phase: Option<InvocationPhase>,
    ) -> Result<Operand> {
        let alternative = self.flow.label();
        let convert_then = self.flow.label();
        let join = self.flow.label();
        let scope = self.scope.len();
        let slot = self.next_slot;
        let bindings = self.condition(tree, test, false, alternative)?;
        let after_test = self.next_slot;

        self.install_pattern_bindings(&bindings.yes)?;
        let then_operand = self.append_conditional_operand(tree, then_value, target, phase)?;
        self.end_scope(scope, after_test);
        self.jump(convert_then)?;

        self.code.enter_block(0);
        self.install_pattern_bindings(&bindings.no)?;
        self.mark(alternative)?;
        let else_operand = self.append_conditional_operand(tree, else_value, target, phase)?;
        self.end_scope(scope, slot);

        let result = self.conditional_type(&then_operand, &else_operand, target);
        let conversion_phase = phase.filter(|_| !result.standalone_operand);
        self.convert_conditional_operand(
            else_operand,
            &result.descriptor,
            result.generic_type.as_ref(),
            conversion_phase,
        )?;
        self.jump(join)?;

        // Both operand types are now known. Finish the first arm with the
        // same conversion that would run had that arm fallen through here.
        self.code.enter_block(slots(&then_operand.descriptor));
        let then_type = self.verification_type(&then_operand.descriptor)?;
        self.mark_stack(convert_then, vec![then_type])?;
        let start = self.code.position();
        self.convert_conditional_operand(
            then_operand,
            &result.descriptor,
            result.generic_type.as_ref(),
            conversion_phase,
        )?;
        let joined_type = self.verification_type(&result.descriptor)?;
        if start == self.code.position() && then_type != joined_type {
            self.code.op(&[0x00], 0, 0)?;
        }
        self.mark_stack(join, vec![joined_type])?;
        Ok(result)
    }

    fn append_conditional_operand(
        &mut self,
        tree: &dyn BodySyntax,
        mut id: ExprId,
        target: Option<&InvocationTypeArgument>,
        phase: Option<InvocationPhase>,
    ) -> Result<Operand> {
        while let ExprKind::Parenthesized(inner) = tree.expression(id).kind {
            id = inner;
        }
        let constant = self.constant(tree, id);
        let kind = &tree.expression(id).kind;
        if let ExprKind::Conditional {
            condition,
            then_value,
            else_value,
        } = kind
        {
            let mut result = self.append_conditional_in_context(
                tree,
                [*condition, *then_value, *else_value],
                target,
                phase,
            )?;
            result.constant = constant;
            return Ok(result);
        }
        let (descriptor, generic_type, poly_call) = if target.is_none()
            && self.probing_conditional
            && matches!(
                kind,
                ExprKind::Lambda { .. } | ExprKind::MethodReference { .. }
            ) {
            if matches!(kind, ExprKind::MethodReference { .. }) {
                self.probe_method_reference(tree, kind)?;
            }
            self.code.op(&[0x01], 0, 1)?; // placeholder until the invocation target is known
            ("Ljava/lang/Object;".into(), None, false)
        } else if let Some(value @ Constant::String(_)) = &constant {
            let value = self.load_constant(value)?;
            self.code.append(value.code)?;
            (value.descriptor, None, false)
        } else if branching_expression(tree, id) {
            self.emit_boolean(tree, id)?;
            ("Z".into(), None, false)
        } else {
            let boxed_target = target.and_then(|target| {
                let erasure = boxed_descriptor(&target.erasure);
                (erasure != target.erasure).then(|| InvocationTypeArgument {
                    ty: signature::field(erasure).expect("valid wrapper signature"),
                    erasure: erasure.into(),
                })
            });
            let target = boxed_target.as_ref().or(target);
            let (value, poly_call) = match kind {
                ExprKind::Call {
                    target: receiver,
                    type_arguments,
                    arguments,
                } => self.compile_conditional_invocation(
                    tree,
                    *receiver,
                    type_arguments,
                    arguments,
                    target,
                )?,
                _ => (self.targeted_expression(tree, id, target)?, false),
            };
            ensure!(
                value.descriptor != "V",
                "conditional operand cannot have type void"
            );
            self.code.append(value.code)?;
            (value.descriptor, value.generic_type, poly_call)
        };
        let category = category(&descriptor);
        let standalone_operand =
            !poly_call && (category != Category::Reference || descriptor.is_empty());
        Ok(Operand {
            descriptor,
            generic_type,
            category,
            standalone_operand,
            constant,
        })
    }

    fn conditional_type(
        &self,
        left: &Operand,
        right: &Operand,
        target: Option<&InvocationTypeArgument>,
    ) -> Operand {
        // A boolean and a numeric expression form a reference conditional
        // (JLS 15.25), even when both operands are primitive literals.
        let standalone_operand = left.standalone_operand
            && right.standalone_operand
            && !matches!(
                (left.category, right.category),
                (Category::Boolean, Category::Numeric) | (Category::Numeric, Category::Boolean)
            );
        if standalone_operand
            && left.category == right.category
            && left.category != Category::Reference
        {
            return Operand {
                descriptor: primitive_type(left, right).into(),
                generic_type: None,
                category: left.category,
                standalone_operand,
                constant: None,
            };
        }
        let (descriptor, generic_type) = if let Some(target) = target.filter(|target| {
            !standalone_operand && !target.erasure.is_empty() && target.erasure != "V"
        }) {
            (
                target.erasure.clone(),
                target.ty.requires_signature().then(|| target.ty.clone()),
            )
        } else {
            let descriptor = self.class.resolver.common_reference_erasure(
                self.class.source,
                boxed_descriptor(&left.descriptor),
                boxed_descriptor(&right.descriptor),
            );
            let generic_type = reference_signature(left, right, &descriptor);
            (descriptor, generic_type)
        };
        let category = category(&descriptor);
        Operand {
            descriptor,
            generic_type,
            category,
            standalone_operand,
            constant: None,
        }
    }

    fn convert_conditional_operand(
        &mut self,
        operand: Operand,
        descriptor: &str,
        generic_type: Option<&GenericType>,
        phase: Option<InvocationPhase>,
    ) -> Result<()> {
        let mut value = Value {
            code: std::mem::take(&mut self.code),
            descriptor: operand.descriptor,
            generic_type: operand.generic_type,
        };
        if phase.is_none() && value.descriptor.is_empty() && !is_reference(descriptor) {
            value.descriptor = boxed_descriptor(descriptor).into();
        }
        if is_reference(descriptor) && boxed_descriptor(&value.descriptor) != value.descriptor {
            value.generic_type = signature::field(boxed_descriptor(&value.descriptor));
        }
        self.check_generic_assignment(&value, generic_type)?;
        if let Some(phase) = phase {
            let conversion = self
                .class
                .resolver
                .assignment_conversion(self.class.source, &value.descriptor, descriptor)
                .with_context(|| {
                    format!(
                        "cannot pass conditional operand of type {:?} to {descriptor}",
                        value.descriptor
                    )
                })?;
            ensure!(
                phase != InvocationPhase::Strict
                    || matches!(
                        conversion,
                        InvocationConversion::Identity
                            | InvocationConversion::WidenPrimitive
                            | InvocationConversion::WidenReference
                    ),
                "conditional operand requires loose invocation conversion"
            );
            self.convert_value(&mut value, descriptor, conversion)?;
        } else if !matches!(value.descriptor.as_str(), "B" | "C" | "S" | "I")
            || !fits_narrow_type(operand.constant.as_ref(), descriptor)
        {
            self.assignment_conversion(&mut value, descriptor)?;
        }
        self.code = value.code;
        Ok(())
    }
}

fn category(descriptor: &str) -> Category {
    match unboxed_descriptor(descriptor) {
        "Z" => Category::Boolean,
        "B" | "C" | "S" | "I" | "J" | "F" | "D" => Category::Numeric,
        _ => Category::Reference,
    }
}

fn primitive_type<'a>(left: &'a Operand, right: &'a Operand) -> &'a str {
    let unboxed_left = unboxed_descriptor(&left.descriptor);
    let unboxed_right = unboxed_descriptor(&right.descriptor);
    if left.descriptor == right.descriptor {
        return &left.descriptor;
    }
    if unboxed_left == unboxed_right {
        return unboxed_left;
    }
    match (unboxed_left, unboxed_right) {
        ("B", "S") | ("S", "B") => return "S",
        _ => {}
    }
    for (small, other) in [(unboxed_left, right), (unboxed_right, left)] {
        if other.descriptor == "I" && fits_narrow_type(other.constant.as_ref(), small) {
            return small;
        }
    }
    match (unboxed_left, unboxed_right) {
        ("D", _) | (_, "D") => "D",
        ("F", _) | (_, "F") => "F",
        ("J", _) | (_, "J") => "J",
        _ => "I",
    }
}

fn fits_narrow_type(constant: Option<&Constant>, target: &str) -> bool {
    let Some(value) = constant.and_then(Constant::int) else {
        return false;
    };
    match target {
        "B" => i8::try_from(value).is_ok(),
        "C" => u16::try_from(value).is_ok(),
        "S" => i16::try_from(value).is_ok(),
        _ => false,
    }
}

fn unboxed_descriptor(descriptor: &str) -> &str {
    WRAPPERS
        .iter()
        .find_map(|&(primitive, boxed, _)| (descriptor == boxed).then_some(primitive))
        .unwrap_or(descriptor)
}

fn boxed_descriptor(descriptor: &str) -> &str {
    WRAPPERS
        .iter()
        .find_map(|&(primitive, boxed, _)| (descriptor == primitive).then_some(boxed))
        .unwrap_or(descriptor)
}

fn reference_signature(left: &Operand, right: &Operand, descriptor: &str) -> Option<GenericType> {
    if left.descriptor.is_empty() || left.generic_type == right.generic_type {
        return right.generic_type.clone();
    }
    if right.descriptor.is_empty() {
        return left.generic_type.clone();
    }
    let (
        Some(GenericType::Class {
            name,
            arguments: left_arguments,
            owner,
        }),
        Some(GenericType::Class {
            name: right_name,
            arguments: right_arguments,
            owner: right_owner,
        }),
    ) = (&left.generic_type, &right.generic_type)
    else {
        return None;
    };
    if owner != right_owner || name != right_name
        || left_arguments.len() != right_arguments.len()
        || left.descriptor != descriptor
    {
        return None;
    }
    let arguments = left_arguments
        .iter()
        .zip(right_arguments)
        .map(|(left, right)| {
            if left == right {
                left.clone()
            } else {
                signature::Argument::Any
            }
        })
        .collect();
    Some(GenericType::Class {
        owner: owner.clone(),
        name: name.clone(),
        arguments,
    })
}
