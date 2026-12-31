mod assignments;
mod conditional;
mod coverage;
mod finally;
mod patterns;
mod resources;
mod switch;

use std::collections::BTreeMap;
use super::super::ranges::{BRANCH_FALSE, BRANCH_TRUE, FLOW_CONTROLLER, FLOW_TARGET};

use anyhow::{Context, Result, bail, ensure};

use crate::java::compiler::{
    Symbol,
    constants::Evaluator,
    resolve::InvocationConversion,
    syntax::{
        expression::{BindingType, ExprId, ExprKind, InstanceOf},
        statement::{ForInitializer, LocalDeclaration, StmtId, StmtKind},
    },
};

use super::super::classfile::{StackMap, VerificationType};
use super::{
    Assignment, BodyEmitter, BodySyntax, Code, GenericType, Value, convert, discard,
    expression::{array_load_opcode, numeric_type},
    slots, type_offset,
};
pub(super) use crate::java::compiler::constants::{Constant, integer_literal, number_literal};
pub(super) use assignments::Assignments;
pub(super) use conditional::ConditionalArgument;
pub(super) use finally::Completion;
use patterns::ConditionBindings;

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) struct Label(usize);

#[derive(Default)]
struct LabelState {
    offset: Option<usize>,
    targeted: bool,
    assignments: Option<Assignments>,
    last_predecessor: usize,
    loop_entry: Option<assignments::LoopEntry>,
    cleanup_depth: usize,
}

struct Target {
    name: Option<String>,
    exit: Label,
    repeat: Option<Label>,
    unlabeled_break: bool,
    break_reached: bool,
}

#[derive(Default)]
pub(super) struct ControlFlow {
    labels: Vec<LabelState>,
    jumps: Vec<(usize, usize, Label)>,
    frames: BTreeMap<usize, StackMap>,
    targets: Vec<Target>,
    yields: Vec<switch::YieldTarget>,
    pub(super) inferred_switch: Option<(String, Option<crate::java::compiler::signature::Type>)>,
    next_assignment_id: usize,
    writes: Vec<(usize, Assignment)>,
    cleanups: Vec<finally::Cleanup>,
}

impl ControlFlow {
    pub(super) fn label(&mut self) -> Label {
        let id = Label(self.labels.len());
        self.labels.push(LabelState {
            cleanup_depth: self.cleanups.len(),
            ..LabelState::default()
        });
        id
    }

    fn jump(&mut self, code: &mut Code, label: Label) -> Result<()> {
        let origin = code.position();
        self.fix_branch(origin, origin + 1, label);
        code.op(&[0xc8, 0, 0, 0, 0], 0, 0) // goto_w
    }

    fn fix_branch(&mut self, origin: usize, operand: usize, label: Label) {
        self.labels[label.0].targeted = true;
        self.jumps.push((origin, operand, label));
    }

    pub(super) fn finish(self, code: &mut Code) -> Result<Vec<StackMap>> {
        self.finish_branches(code, false)
    }

    fn finish_branches(self, code: &mut Code, fragment: bool) -> Result<Vec<StackMap>> {
        for (start, operand, label) in self.jumps {
            let target = self.labels[label.0]
                .offset
                .context("unbound branch target")?;
            ensure!(
                target < code.position() || fragment && target == code.position(),
                "branch target outside method code"
            );
            code.patch_jump(start, operand, target)?;
        }
        Ok(self.frames.into_values().collect())
    }

    fn detached(&self) -> Self {
        Self {
            next_assignment_id: self.next_assignment_id,
            ..Self::default()
        }
    }
}

fn verification_slots(types: &[VerificationType]) -> impl Iterator<Item = VerificationType> + '_ {
    types.iter().flat_map(|&ty| {
        let wide = matches!(ty, VerificationType::Long | VerificationType::Double);
        std::iter::once(ty).chain(wide.then_some(VerificationType::Top))
    })
}

impl BodyEmitter<'_, '_, '_> {
    pub(super) fn constant(&self, tree: &dyn BodySyntax, id: ExprId) -> Option<Constant> {
        let resolver = self.class.resolver;
        let expression = |id| tree.expression(id);
        let hides_field = |name: &str| {
            self.locals.contains_key(name)
                || self.capture_constant(name).is_some()
                || self
                    .lambda_scope
                    .as_ref()
                    .is_some_and(|scope| scope.enclosing_names.contains(name))
        };
        let reference = |kind: &ExprKind| {
            if let ExprKind::Name(name) = kind {
                if let Some(local) = self.locals.get(&name.text) {
                    local.assignment.definitely_assigned().then_some(())?;
                    return local.constant.clone();
                }
                if let Some(scope) = &self.lambda_scope
                    && scope.enclosing_names.contains(&name.text)
                {
                    return scope.constants.get(&name.text).cloned();
                }
                if let Some(captured) = self.capture_constant(&name.text) {
                    return captured;
                }
            }
            let binding = resolver.constant_field_reference(
                self.class.owner,
                self.static_context,
                kind,
                expression,
                hides_field,
            )?;
            if (self.before_super && binding.access & crate::java::classfile::STATIC == 0)
                || (matches!(kind, ExprKind::Name(_))
                    && self.initializer_position.is_some_and(|position| {
                        binding.is_forward_reference(
                            self.class.owner,
                            self.static_context,
                            position,
                        )
                    }))
            {
                return None;
            }
            resolver.field_constant(binding.field, binding.access, &binding.descriptor)
        };
        Evaluator {
            expression,
            reference,
            descriptor: |ty: &crate::java::compiler::syntax::Type| self.descriptor(ty, 0).ok(),
            release: self.class.release,
        }
        .evaluate(id)
    }

    pub(super) fn assertion(
        &mut self,
        tree: &dyn BodySyntax,
        condition: ExprId,
        detail: Option<ExprId>,
    ) -> Result<()> {
        let end = self.flow.label();
        self.class.assertions.disabled(self.pool, &mut self.code)?;
        self.branch(0x9a, 0x99, 1, true, end)?; // skip if disabled
        let scope = self.scope.len();
        let next_slot = self.next_slot;
        self.condition(tree, condition, true, end)?;

        let error = "java/lang/AssertionError";
        let class = self.pool.class(error)?;
        let argument = if let Some(detail) = detail {
            let value = self.expression(tree, detail)?;
            let descriptor = match value.descriptor.as_str() {
                "V" => bail!("assertion detail cannot be void"),
                "B" | "S" => "I",
                ty if is_reference(ty) => "Ljava/lang/Object;",
                ty => ty,
            };
            let width = slots(descriptor);
            self.code.append(value.code)?;
            let name = format!("#assertion{}", self.next_slot);
            let slot = self.add_local(&name, descriptor.into(), true)?;
            self.code
                .local(0x36 + type_offset(descriptor), slot, width, 0)?;
            Some((descriptor.to_owned(), slot))
        } else {
            None
        };
        self.code.indexed(0xbb, class, 0, 1)?; // new
        self.code.op(&[0x59], 1, 2)?; // dup
        let (descriptor, width) = if let Some((descriptor, slot)) = argument {
            let width = slots(&descriptor);
            self.code
                .local(0x15 + type_offset(&descriptor), slot, 0, width)?;
            (format!("({descriptor})V"), width)
        } else {
            ("()V".into(), 0)
        };
        let constructor = self.pool.member(10, error, "<init>", &descriptor)?;
        self.code.indexed(0xb7, constructor, width + 1, 0)?; // invokespecial
        self.code.op(&[0xbf], 1, 0)?; // athrow
        self.reachable = false;
        self.end_scope(scope, next_slot);
        self.mark(end)
    }

    pub(super) fn synchronized(
        &mut self,
        tree: &dyn BodySyntax,
        monitor: ExprId,
        body: StmtId,
    ) -> Result<()> {
        let value = self.expression(tree, monitor)?;
        ensure!(
            value.descriptor.starts_with(['L', '[']),
            "synchronized requires a monitor expression with a reference type"
        );
        let scope = self.scope.len();
        let next_slot = self.next_slot;
        let slot = self.add_local(
            &format!("#monitor{next_slot}"),
            "Ljava/lang/Object;".into(),
            true,
        )?;
        self.code.append(value.code)?;
        self.code.op(&[0x59], 1, 2)?; // dup
        self.code.local(0x3a, slot, 1, 0)?; // astore
        self.code.op(&[0xc2], 1, 0)?; // monitorenter

        // Only install the cleanup after acquisition succeeds.
        let cleanup = self.begin_cleanup()?;
        self.statement(tree, body)?;
        self.end_cleanup(cleanup, |emitter, _| {
            emitter.code.local(0x19, slot, 0, 1)?; // aload
            emitter.code.op(&[0xc3], 1, 0) // monitorexit
        })?;
        self.end_scope(scope, next_slot);
        Ok(())
    }

    pub(super) fn verification_type(&mut self, descriptor: &str) -> Result<VerificationType> {
        VerificationType::descriptor(self.pool, descriptor)
    }

    pub(super) fn frame(&mut self, stack: Vec<VerificationType>) -> Result<()> {
        let mut locals: Vec<_> = self
            .locals
            .values()
            .chain(&self.initializer_hidden_locals)
            .filter(|local| local.assignment.definitely_assigned() && !local.descriptor.is_empty())
            .map(|local| (local.slot, local.descriptor.clone()))
            .collect();
        locals.sort_unstable_by_key(|local| local.0);
        let mut types = Vec::with_capacity(locals.len() + usize::from(self.receiver_slot));
        if self.receiver_slot && self.before_super {
            types.push(VerificationType::UninitializedThis);
        } else if self.receiver_slot {
            let owner = self
                .lambda_scope
                .as_ref()
                .and_then(|scope| scope.receiver_root)
                .map(|owner| {
                    self.class
                        .internal_name(crate::java::compiler::resolve::Class::Source(owner))
                });
            types.push(VerificationType::Object(
                self.pool
                    .class(owner.as_deref().unwrap_or(&self.class.name))?,
            ));
        }
        let mut next = u16::from(self.receiver_slot);
        for (slot, descriptor) in locals {
            types.extend((next..slot).map(|_| VerificationType::Top));
            types.push(self.verification_type(&descriptor)?);
            next = slot + slots(&descriptor);
        }
        let offset = self.code.position();
        if let Some(previous) = self.flow.frames.get(&offset) {
            // An empty branch can join another predecessor at this same
            // offset, making a formerly assigned slot unavailable.
            let previous_slots = verification_slots(&previous.locals)
                .chain(std::iter::repeat(VerificationType::Top));
            ensure!(
                previous.stack == stack
                    && verification_slots(&types)
                        .zip(previous_slots)
                        .all(|(ty, previous)| ty == VerificationType::Top || ty == previous),
                "incompatible stack maps at bytecode offset {offset}"
            );
        }
        self.flow.frames.insert(
            offset,
            StackMap {
                offset,
                locals: types,
                stack,
            },
        );
        Ok(())
    }

    pub(super) fn mark(&mut self, label: Label) -> Result<()> {
        self.mark_stack(label, Vec::new())
    }

    fn mark_stack(&mut self, label: Label, stack: Vec<VerificationType>) -> Result<()> {
        self.join_assignments(label);
        let state = &mut self.flow.labels[label.0];
        self.reachable |= state.targeted;
        if self.reachable {
            state.offset = Some(self.code.position());
            self.frame(stack)?;
        }
        Ok(())
    }

    pub(super) fn jump(&mut self, label: Label) -> Result<()> {
        self.branch_assignments(label)?;
        self.flow.jump(&mut self.code, label)?;
        self.reachable = false;
        Ok(())
    }

    fn branch(
        &mut self,
        positive: u8,
        negative: u8,
        pop: u16,
        when: bool,
        target: Label,
    ) -> Result<()> {
        self.branch_assignments(target)?;
        // The conditional instruction skips the wide jump. Both branches can
        // therefore reach anywhere in a method without rewriting byte offsets.
        self.code
            .op(&[if when { negative } else { positive }, 0, 8], pop, 0)?;
        self.flow.jump(&mut self.code, target)?;
        self.frame(Vec::new())
    }

    pub(super) fn selection(
        &mut self,
        tree: &dyn BodySyntax,
        condition: ExprId,
        then_branch: StmtId,
        else_branch: Option<StmtId>,
    ) -> Result<()> {
        let alternative = self.flow.label();
        let scope = self.scope.len();
        let slot = self.next_slot;
        let bindings = self.condition(tree, condition, false, alternative)?;
        let after_test = self.next_slot;
        self.install_pattern_bindings(&bindings.yes)?;
        self.marked_statement(tree, then_branch, FLOW_TARGET)?;
        let then_completes = self.reachable;
        self.end_scope(scope, after_test);
        if let Some(else_branch) = else_branch {
            let end = self.flow.label();
            if then_completes {
                self.jump(end)?;
            }
            self.install_pattern_bindings(&bindings.no)?;
            self.mark(alternative)?;
            self.marked_statement(tree, else_branch, FLOW_TARGET)?;
            let else_completes = self.reachable;
            self.end_scope(scope, slot);
            match (then_completes, else_completes) {
                (true, false) => self.install_pattern_bindings(&bindings.yes)?,
                (false, true) => self.install_pattern_bindings(&bindings.no)?,
                _ => {}
            }
            self.mark(end)
        } else {
            self.end_scope(scope, slot);
            if !then_completes {
                self.install_pattern_bindings(&bindings.no)?;
            }
            self.mark(alternative)
        }
    }

    pub(super) fn labeled(
        &mut self,
        tree: &dyn BodySyntax,
        name: &str,
        body: StmtId,
    ) -> Result<()> {
        ensure!(
            self.flow
                .targets
                .iter()
                .all(|target| target.name.as_deref() != Some(name)),
            "duplicate active statement label {name}"
        );
        let kind = &tree.statement(body).kind;
        if matches!(
            kind,
            StmtKind::While { .. }
                | StmtKind::For { .. }
                | StmtKind::DoWhile { .. }
                | StmtKind::ForEach { .. }
        ) {
            return self.loop_statement(tree, kind, Some(name));
        }
        let exit = self.flow.label();
        self.flow.targets.push(Target {
            name: Some(name.into()),
            exit,
            repeat: None,
            unlabeled_break: false,
            break_reached: false,
        });
        self.statement(tree, body)?;
        self.flow.targets.pop();
        self.mark(exit)
    }

    pub(super) fn transfer(&mut self, name: Option<&str>, repeat: bool) -> Result<()> {
        let floor = self
            .flow
            .yields
            .last()
            .map_or(0, |target| target.enclosing_targets);
        let target = self
            .flow
            .targets
            .get(floor..)
            .unwrap_or_default()
            .iter()
            .rev()
            .find(|target| match name {
                Some(name) => target.name.as_deref() == Some(name),
                None if repeat => target.repeat.is_some(),
                None => target.unlabeled_break,
            })
            .context("break or continue has no enclosing target")?;
        let completion = if repeat {
            Completion::Jump(target.repeat.context("continue must target a loop")?)
        } else {
            Completion::Break(target.exit)
        };
        self.complete(completion)
    }

    pub(super) fn loop_statement(
        &mut self,
        tree: &dyn BodySyntax,
        kind: &StmtKind,
        name: Option<&str>,
    ) -> Result<()> {
        let head = self.flow.label();
        let exit = self.flow.label();
        let get = tree;
        let name = name.map(str::to_owned);
        match kind {
            StmtKind::While { condition, body } => {
                self.mark_loop_head(head)?;
                let scope = self.scope.len();
                let slot = self.next_slot;
                let bindings = self.loop_test(get, *condition, exit)?;
                self.install_pattern_bindings(&bindings.yes)?;
                self.flow.targets.push(Target {
                    name,
                    exit,
                    repeat: Some(head),
                    unlabeled_break: true,
                    break_reached: false,
                });
                self.marked_statement(tree, *body, FLOW_TARGET)?;
                let exit_by_break = self.flow.targets.pop().unwrap().break_reached;
                self.end_scope(scope, slot);
                if self.reachable {
                    self.jump(head)?;
                }
                if !exit_by_break {
                    self.install_pattern_bindings(&bindings.no)?;
                }
            }
            StmtKind::DoWhile { body, condition } => {
                let test = self.flow.label();
                self.mark_loop_head(head)?;
                self.flow.targets.push(Target {
                    name,
                    exit,
                    repeat: Some(test),
                    unlabeled_break: true,
                    break_reached: false,
                });
                self.marked_statement(tree, *body, FLOW_TARGET)?;
                let exit_by_break = self.flow.targets.pop().unwrap().break_reached;
                self.mark(test)?;
                if self.reachable {
                    match self.constant(get, *condition) {
                        Some(Constant::Boolean(true)) => self.jump(head)?,
                        Some(Constant::Boolean(false)) => {}
                        _ => {
                            let scope = self.scope.len();
                            let slot = self.next_slot;
                            let bindings = self.condition(get, *condition, true, head)?;
                            self.end_scope(scope, slot);
                            if !exit_by_break {
                                self.install_pattern_bindings(&bindings.no)?;
                            }
                        }
                    }
                }
            }
            StmtKind::For {
                initializer,
                condition,
                update,
                body,
            } => {
                let scope = self.scope.len();
                let slot = self.next_slot;
                match initializer {
                    ForInitializer::Empty => {}
                    ForInitializer::Declaration(local) => self.local_declaration(tree, local)?,
                    ForInitializer::Expressions(expressions) => {
                        for &expression in expressions {
                            self.expression_statement(get, expression)?;
                        }
                    }
                }
                let next = self.flow.label();
                self.mark_loop_head(head)?;
                let bindings = if let Some(condition) = condition {
                    self.loop_test(get, *condition, exit)?
                } else {
                    ConditionBindings::default()
                };
                self.install_pattern_bindings(&bindings.yes)?;
                self.flow.targets.push(Target {
                    name,
                    exit,
                    repeat: Some(next),
                    unlabeled_break: true,
                    break_reached: false,
                });
                self.marked_statement(tree, *body, FLOW_TARGET)?;
                let exit_by_break = self.flow.targets.pop().unwrap().break_reached;
                self.mark(next)?;
                if self.reachable {
                    for &expression in update {
                        self.expression_statement(get, expression)?;
                    }
                    self.jump(head)?;
                }
                self.end_scope(scope, slot);
                if !exit_by_break {
                    self.install_pattern_bindings(&bindings.no)?;
                }
            }
            StmtKind::ForEach {
                variable,
                iterable,
                body,
            } => {
                let value = self.expression(get, *iterable)?;
                if value.descriptor.starts_with('[') {
                    self.array_foreach(tree, variable, value, *body, name, [head, exit])?;
                } else {
                    self.iterable_foreach(tree, variable, value, *body, name, [head, exit])?;
                }
            }
            _ => bail!("expected a loop statement"),
        }
        self.close_loop(head);
        self.mark(exit)
    }

    fn array_foreach(
        &mut self,
        tree: &dyn BodySyntax,
        variable: &LocalDeclaration,
        array: Value,
        body: StmtId,
        name: Option<String>,
        [head, exit]: [Label; 2],
    ) -> Result<()> {
        let component = &array.descriptor[1..];
        let generic_type = match array.generic_type {
            Some(GenericType::Array(component)) => Some(*component),
            _ => None,
        };

        let scope = self.scope.len();
        let base_slot = self.next_slot;
        self.code.append(array.code)?;
        let array_slot = self.add_local(
            &format!("#foreachArray{base_slot}"),
            array.descriptor.clone(),
            true,
        )?;
        self.code.local(0x3a, array_slot, 1, 0)?; // astore
        self.code.local(0x19, array_slot, 0, 1)?; // aload
        self.code.op(&[0xbe], 1, 1)?; // arraylength
        let length = self.add_local(&format!("#foreachLength{base_slot}"), "I".into(), true)?;
        self.code.local(0x36, length, 1, 0)?; // istore
        self.code.op(&[0x03], 0, 1)?; // iconst_0
        let index = self.add_local(&format!("#foreachIndex{base_slot}"), "I".into(), false)?;
        self.code.local(0x36, index, 1, 0)?;

        self.mark_loop_head(head)?;
        self.code.local(0x15, index, 0, 1)?; // iload
        self.code.local(0x15, length, 0, 1)?;
        self.branch(0xa2, 0xa1, 2, true, exit)?; // if_icmpge / if_icmplt

        let mut element = Value {
            generic_type,
            descriptor: component.into(),
            code: Code::default(),
        };
        element.code.local(0x19, array_slot, 0, 1)?;
        element.code.local(0x15, index, 0, 1)?;
        element
            .code
            .op(&[array_load_opcode(component)], 2, slots(component))?;
        let iteration_scope = self.scope.len();
        let iteration_slot = self.next_slot;
        let (descriptor, generic_type) = self.foreach_type(variable, &element)?;
        self.check_generic_assignment(&element, generic_type.as_ref())?;
        self.assignment_conversion(&mut element, &descriptor)?;
        self.bind_foreach(variable, element, generic_type)?;
        let next = self.flow.label();
        self.foreach_body(tree, body, name, [next, exit])?;
        self.end_scope(iteration_scope, iteration_slot);
        self.mark(next)?;
        if self.reachable {
            self.code.local(0x15, index, 0, 1)?;
            self.code.op(&[0x04], 0, 1)?; // iconst_1
            self.code.op(&[0x60], 2, 1)?; // iadd
            self.code.local(0x36, index, 1, 0)?;
            self.jump(head)?;
        }
        self.end_scope(scope, base_slot);
        Ok(())
    }

    fn iterable_foreach(
        &mut self,
        tree: &dyn BodySyntax,
        variable: &LocalDeclaration,
        mut iterable: Value,
        body: StmtId,
        name: Option<String>,
        [head, exit]: [Label; 2],
    ) -> Result<()> {
        const ITERABLE: &str = "java/lang/Iterable";
        const ITERATOR: &str = "java/util/Iterator";
        const ITERATOR_TYPE: &str = "Ljava/util/Iterator;";
        const OBJECT_TYPE: &str = "Ljava/lang/Object;";

        self.resolve_receiver_bound(&mut iterable)?;
        let class_name = iterable
            .descriptor
            .strip_prefix('L')
            .and_then(|name| name.strip_suffix(';'))
            .context("enhanced for requires an array or an Iterable")?;
        let generic_type = self.class.resolver.iterable_element(
            self.class.source,
            class_name,
            iterable.generic_type.as_ref(),
        )?;
        let component = self
            .class
            .resolver
            .invocation_erasure(&generic_type, &[], Some(self.invocation_scope()))?
            .context("cannot erase the Iterable element type")?;
        let mut element = Value {
            descriptor: component,
            generic_type: Some(generic_type),
            code: Code::default(),
        };
        let (descriptor, generic_type) = self.foreach_type(variable, &element)?;
        self.check_generic_assignment(&element, generic_type.as_ref())?;
        ensure!(
            self.class
                .resolver
                .assignment_conversion(self.class.source, &element.descriptor, &descriptor)
                .is_some(),
            "cannot assign Iterable element type {:?} to {descriptor}",
            element.descriptor
        );

        let scope = self.scope.len();
        let base_slot = self.next_slot;
        let iterator_method =
            self.pool
                .member(11, ITERABLE, "iterator", "()Ljava/util/Iterator;")?;
        let has_next = self.pool.member(11, ITERATOR, "hasNext", "()Z")?;
        let next = self
            .pool
            .member(11, ITERATOR, "next", "()Ljava/lang/Object;")?;
        if self.intersection_verifier_cast(&iterable, "Ljava/lang/Iterable;") {
            let class = self.pool.class(ITERABLE)?;
            iterable.code.indexed(0xc0, class, 1, 1)?;
        }
        self.code.append(iterable.code)?;
        invoke_iterator_method(&mut self.code, iterator_method)?;
        let iterator = self.add_local(
            &format!("#foreachIterator{base_slot}"),
            ITERATOR_TYPE.into(),
            true,
        )?;
        self.code.local(0x3a, iterator, 1, 0)?;

        self.mark_loop_head(head)?;
        self.code.local(0x19, iterator, 0, 1)?;
        invoke_iterator_method(&mut self.code, has_next)?;
        self.branch(0x99, 0x9a, 1, true, exit)?;

        element.code.local(0x19, iterator, 0, 1)?;
        invoke_iterator_method(&mut element.code, next)?;
        let cast = if descriptor.starts_with(['L', '[']) {
            &descriptor
        } else {
            &element.descriptor
        };
        if cast != OBJECT_TYPE {
            let class = self.pattern_class_index(cast)?;
            element.code.indexed(0xc0, class, 1, 1)?;
        }
        if descriptor.starts_with(['L', '[']) {
            element.descriptor = descriptor;
        } else {
            self.assignment_conversion(&mut element, &descriptor)?;
        }
        self.bind_foreach(variable, element, generic_type)?;
        self.foreach_body(tree, body, name, [head, exit])?;
        self.end_scope(scope, base_slot);
        if self.reachable {
            self.jump(head)?;
        }
        Ok(())
    }

    fn foreach_type(
        &self,
        variable: &LocalDeclaration,
        element: &Value,
    ) -> Result<(String, Option<GenericType>)> {
        let dimensions = &variable.declarators[0].dimensions;
        match &variable.ty {
            BindingType::Explicit(ty) => self.annotated_type(ty, dimensions.len()),
            BindingType::Var(_) => Ok((element.descriptor.clone(), element.generic_type.clone())),
        }
    }

    fn bind_foreach(
        &mut self,
        variable: &LocalDeclaration,
        element: Value,
        generic_type: Option<GenericType>,
    ) -> Result<()> {
        let is_final = super::has_final_modifier(&variable.modifiers)?;
        let annotations = self.binding_type_annotations(
            &variable.ty,
            &variable.modifiers,
            &variable.declarators[0].dimensions,
        )?;
        self.code.append(element.code)?;
        let descriptor = element.descriptor;
        if let Some(name) = &variable.declarators[0].name {
            let slot = self.add_named_local(name, descriptor.clone(), is_final)?;
            self.set_local_type_annotations(&name.text, false, annotations);
            self.locals.get_mut(&name.text).unwrap().generic_type = generic_type;
            self.code
                .local(0x36 + type_offset(&descriptor), slot, slots(&descriptor), 0)
        } else {
            discard(&mut self.code, &descriptor)
        }
    }

    fn foreach_body(
        &mut self,
        tree: &dyn BodySyntax,
        body: StmtId,
        name: Option<String>,
        [repeat, exit]: [Label; 2],
    ) -> Result<()> {
        self.flow.targets.push(Target {
            name,
            exit,
            repeat: Some(repeat),
            unlabeled_break: true,
            break_reached: false,
        });
        let result = self.marked_statement(tree, body, FLOW_TARGET);
        self.flow.targets.pop();
        result
    }

    fn loop_test(
        &mut self,
        get: &dyn BodySyntax,
        id: ExprId,
        exit: Label,
    ) -> Result<ConditionBindings> {
        match self.constant(get, id) {
            Some(Constant::Boolean(true)) => Ok(ConditionBindings::default()),
            Some(Constant::Boolean(false)) => {
                bail!("unreachable loop body after a constant false condition")
            }
            _ => self.condition(get, id, false, exit),
        }
    }

    fn condition(
        &mut self,
        get: &dyn BodySyntax,
        id: ExprId,
        when: bool,
        target: Label,
    ) -> Result<ConditionBindings> {
        ensure!(self.expression_depth < 256, "condition too deeply nested");
        let start = self.code.position();
        self.expression_depth += 1;
        let result = self.condition_inner(get, id, when, target);
        self.expression_depth -= 1;
        if self.class.positions.is_some() && result.is_ok() {
            let span = get.expression(id).span;
            self.code.mark_range(self.class.positions, span, start..self.code.position(), FLOW_CONTROLLER);
        }
        result
    }

    fn mark_condition_branch(&mut self, get: &dyn BodySyntax, id: ExprId, when: bool) {
        if self.class.positions.is_some() {
            // branch() emits an inverted three-byte test followed by goto_w.
            let end = self.code.position();
            let flags = if when { BRANCH_FALSE } else { BRANCH_TRUE };
            self.code.mark_range(self.class.positions, get.expression(id).span, end-8..end-5, flags);
        }
    }

    pub(super) fn emit_boolean(&mut self, get: &dyn BodySyntax, id: ExprId) -> Result<()> {
        let false_branch = self.flow.label();
        let join = self.flow.label();
        let scope = self.scope.len();
        let slot = self.next_slot;
        let bindings = self.condition(get, id, false, false_branch)?;
        self.install_pattern_bindings(&bindings.yes)?;
        self.code.op(&[0x04], 0, 1)?; // iconst_1
        self.jump(join)?;
        self.end_scope(scope, slot);
        self.code.enter_block(0);
        self.install_pattern_bindings(&bindings.no)?;
        self.mark(false_branch)?;
        self.code.op(&[0x03], 0, 1)?; // iconst_0
        self.end_scope(scope, slot);
        self.mark_stack(join, vec![VerificationType::Integer])
    }

    fn condition_inner(
        &mut self,
        get: &dyn BodySyntax,
        id: ExprId,
        when: bool,
        target: Label,
    ) -> Result<ConditionBindings> {
        if let Some(Constant::Boolean(value)) = self.constant(get, id) {
            self.constant_condition(value, when, target)?;
            return Ok(ConditionBindings::default());
        }
        match &get.expression(id).kind {
            ExprKind::Parenthesized(id) => self.condition(get, *id, when, target),
            ExprKind::Prefix {
                operator: Symbol::Not,
                operand,
            } => {
                let inner = self.condition(get, *operand, !when, target)?;
                Ok(ConditionBindings {
                    yes: inner.no,
                    no: inner.yes,
                })
            }
            ExprKind::Binary {
                operator: operator @ (Symbol::AndThen | Symbol::OrElse),
                left,
                right,
            } => {
                let shortcut = *operator == Symbol::OrElse;
                let skip = (shortcut != when).then(|| self.flow.label());
                let left = self.condition(get, *left, shortcut, skip.unwrap_or(target))?;
                let mut bindings = if shortcut { left.no } else { left.yes };
                let scope = self.scope.len();
                self.install_pattern_bindings(&bindings)?;
                let right = self.condition(get, *right, when, target)?;
                bindings.extend(if shortcut { right.no } else { right.yes });
                self.end_scope(scope, self.next_slot);
                if let Some(skip) = skip {
                    self.mark(skip)?;
                }
                Ok(if shortcut {
                    ConditionBindings {
                        yes: Vec::new(),
                        no: bindings,
                    }
                } else {
                    ConditionBindings {
                        yes: bindings,
                        no: Vec::new(),
                    }
                })
            }
            ExprKind::Conditional {
                condition,
                then_value,
                else_value,
            } => {
                self.conditional_boolean(get, [*condition, *then_value, *else_value], when, target)
            }
            ExprKind::InstanceOf {
                operand,
                test: InstanceOf::Pattern(pattern),
            } => self.condition_pattern(get, *operand, pattern, when, target),
            ExprKind::Binary {
                operator,
                left,
                right,
            } if relation(*operator).is_some() => {
                let left = self.expression(get, *left)?;
                let right = self.expression(get, *right)?;
                self.compare(*operator, left, right, when, target)?;
                self.mark_condition_branch(get, id, when);
                Ok(ConditionBindings::default())
            }
            _ => {
                self.append_assignment_expression(get, id, "Z", None)
                    .context("condition must produce a boolean")?;
                self.branch(0x9a, 0x99, 1, when, target)?;
                self.mark_condition_branch(get, id, when);
                Ok(ConditionBindings::default())
            }
        }
    }

    fn conditional_boolean(
        &mut self,
        get: &dyn BodySyntax,
        [test, then_value, else_value]: [ExprId; 3],
        when: bool,
        target: Label,
    ) -> Result<ConditionBindings> {
        let alternative = self.flow.label();
        let join = self.flow.label();
        let scope = self.scope.len();
        let slot = self.next_slot;
        let test = self.condition(get, test, false, alternative)?;
        let after_test = self.next_slot;
        self.install_pattern_bindings(&test.yes)?;
        let then_result = self.condition(get, then_value, when, target)?;
        self.end_scope(scope, after_test);
        self.jump(join)?;

        self.install_pattern_bindings(&test.no)?;
        self.mark(alternative)?;
        let else_result = self.condition(get, else_value, when, target)?;
        self.end_scope(scope, slot);
        for (left, right) in [
            (&test.yes, &else_result.yes),
            (&test.yes, &else_result.no),
            (&test.no, &then_result.yes),
            (&test.no, &then_result.no),
            (&then_result.yes, &else_result.yes),
            (&then_result.no, &else_result.no),
        ] {
            for (name, _) in left {
                ensure!(
                    right.iter().all(|(other, _)| name != other),
                    "duplicate pattern variable {name} in conditional expression"
                );
            }
        }
        self.mark(join)?;
        Ok(ConditionBindings::default())
    }

    fn constant_condition(&mut self, value: bool, when: bool, target: Label) -> Result<()> {
        // Java's statement reachability rules still apply to the untaken arm.
        // Give the verifier both edges and establish local types on the dead edge.
        let taken = if value == when {
            target
        } else {
            self.flow.label()
        };
        self.code.op(&[0x04], 0, 1)?; // iconst_1
        self.branch(0x9a, 0x99, 1, true, taken)?;
        self.vacuous_assignments()?;

        if value != when {
            self.jump(target)?;
            self.mark(taken)?;
        }
        Ok(())
    }

    fn vacuous_assignments(&mut self) -> Result<()> {
        for field in self.final_fields.values_mut() {
            field.assignment = Assignment::Vacuous;
        }
        let mut stores = Vec::new();
        for local in self
            .locals
            .values_mut()
            .filter(|local| local.assignment_id.is_some())
        {
            if !local.assignment.definitely_assigned() && !local.descriptor.is_empty() {
                stores.push((
                    local.slot,
                    type_offset(&local.descriptor),
                    slots(&local.descriptor),
                ));
            }
            local.assignment = Assignment::Vacuous;
        }
        stores.sort_unstable();
        for (slot, offset, width) in stores {
            let zero = [0x03, 0x09, 0x0b, 0x0e, 0x01][usize::from(offset)];
            self.code.op(&[zero], 0, width)?;
            self.code.local(0x36 + offset, slot, width, 0)?;
        }

        Ok(())
    }

    fn compare(
        &mut self,
        operator: Symbol,
        mut left: Value,
        mut right: Value,
        when: bool,
        target: Label,
    ) -> Result<()> {
        let relation = relation(operator).context("expected a comparison")?;
        let equality = relation < 2;
        // Equality between two references tests identity, even for wrappers.
        // Ordering or a primitive operand requires unboxing before promotion.
        let references = equality && is_reference(&left.descriptor) && is_reference(&right.descriptor);
        if !references {
            self.unbox_operand(&mut left)?;
            self.unbox_operand(&mut right)?;
        }
        let (base, operands) = if references {
            let resolver = self.class.resolver;
            let source = self.class.source;
            ensure!(
                left.descriptor == right.descriptor
                    || resolver
                        .assignment_conversion(source, &left.descriptor, &right.descriptor)
                        .is_some()
                    || resolver
                        .assignment_conversion(source, &right.descriptor, &left.descriptor)
                        .is_some(),
                "incomparable reference types {} and {}",
                left.descriptor,
                right.descriptor
            );
            let left_type = self.verification_type(&left.descriptor)?;
            self.code.append(left.code)?;
            self.code.append_with_stack(right.code, &[left_type])?;
            (0xa5, 2)
        } else if left.descriptor == "Z" && right.descriptor == "Z" {
            ensure!(equality, "boolean values only support equality comparisons");
            self.code.append(left.code)?;
            self.code
                .append_with_stack(right.code, &[VerificationType::Integer])?;
            (0x9f, 2)
        } else {
            let left_type = numeric_type(&left.descriptor)?;
            let right_type = numeric_type(&right.descriptor)?;
            let common = if type_offset(left_type) >= type_offset(right_type) {
                left_type
            } else {
                right_type
            };
            if left.descriptor != common {
                convert(&mut left, common, InvocationConversion::WidenPrimitive)?;
            }
            if right.descriptor != common {
                convert(&mut right, common, InvocationConversion::WidenPrimitive)?;
            }
            let left_type = self.verification_type(common)?;
            self.code.append(left.code)?;
            self.code.append_with_stack(right.code, &[left_type])?;
            if common == "I" {
                (0x9f, 2)
            } else {
                let nan_is_greater = matches!(operator, Symbol::Less | Symbol::LessOrEqual);
                let opcode = match common {
                    "J" => 0x94,
                    "F" => 0x95 + u8::from(nan_is_greater),
                    "D" => 0x97 + u8::from(nan_is_greater),
                    _ => unreachable!(),
                };
                self.code.op(&[opcode], 2 * slots(common), 1)?;
                (0x99, 1)
            }
        };
        self.branch(
            base + relation,
            base + (relation ^ 1),
            operands,
            when,
            target,
        )
    }
}

fn invoke_iterator_method(code: &mut Code, method: u16) -> Result<()> {
    let [high, low] = method.to_be_bytes();
    code.op(&[0xb9, high, low, 1, 0], 1, 1) // invokeinterface
}

fn is_reference(descriptor: &str) -> bool {
    descriptor.is_empty() || descriptor.starts_with(['L', '['])
}

fn relation(operator: Symbol) -> Option<u8> {
    Some(match operator {
        Symbol::Equal => 0,
        Symbol::NotEqual => 1,
        Symbol::Less => 2,
        Symbol::GreaterOrEqual => 3,
        Symbol::Greater => 4,
        Symbol::LessOrEqual => 5,
        _ => return None,
    })
}

pub(super) fn branching_expression(get: &dyn BodySyntax, mut id: ExprId) -> bool {
    loop {
        match &get.expression(id).kind {
            ExprKind::Parenthesized(inner)
            | ExprKind::Prefix {
                operator: Symbol::Not,
                operand: inner,
            } => id = *inner,
            ExprKind::InstanceOf {
                test: InstanceOf::Pattern(_),
                ..
            } => return true,
            ExprKind::Binary { operator, .. } => {
                return matches!(operator, Symbol::AndThen | Symbol::OrElse)
                    || relation(*operator).is_some();
            }
            _ => return false,
        }
    }
}
