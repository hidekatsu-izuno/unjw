use std::collections::HashSet;

use anyhow::{Context, Result, bail, ensure};

use crate::java::compiler::syntax::expression::{CaseLabel, ExprId, Pattern, SwitchArm};

use super::super::super::{Local, Value};
use super::super::{is_reference, patterns::Bindings};
use super::{BodyEmitter, BodySyntax, Constant, GenericType, Label, STRING, Selector};

impl BodyEmitter<'_, '_, '_> {
    pub(super) fn switch_with_patterns(
        &mut self,
        tree: &dyn BodySyntax,
        mut selector: Value,
        arms: &[SwitchArm],
        result: Option<(&str, Option<&GenericType>)>,
    ) -> Result<()> {
        let primitive = !is_reference(&selector.descriptor);
        if primitive {
            self.require_primitive_patterns()?;
            let wrapper = crate::java::compiler::resolve::WRAPPERS.iter()
                .find(|&&(ty, _, _)| ty == selector.descriptor)
                .context("invalid primitive selector")?.1;
            self.convert_value(&mut selector, wrapper,
                crate::java::compiler::resolve::InvocationConversion::Box)?;
        }
        let scope = self.scope.len();
        let slot = self.next_slot;
        let input = self.pattern_input(selector)?;
        let test_scope = self.scope.len();
        let join = self.flow.label();
        let mut targets: Vec<_> = arms
            .iter()
            .map(|_| (self.flow.label(), Bindings::new()))
            .collect();
        let mut null = None;
        let mut default = None;
        for (arm, (target, _)) in arms.iter().zip(&targets) {
            for label in &arm.labels {
                match label {
                    CaseLabel::Null(_) => ensure!(
                        null.replace(*target).is_none(),
                        "duplicate null switch label"
                    ),
                    CaseLabel::Default(_) => ensure!(
                        default.replace(*target).is_none(),
                        "duplicate default switch label"
                    ),
                    _ => {}
                }
            }
        }
        self.load_pattern_slot(&input)?;
        if let Some(null) = null {
            ensure!(!primitive, "null case on primitive selector");
            self.branch(0xc6, 0xc7, 1, true, null)?;
        } else {
            let nonnull = self.flow.label();
            self.branch(0xc7, 0xc6, 1, true, nonnull)?;
            self.code.op(&[0x01], 0, 1)?; // aconst_null
            self.code.op(&[0xbf], 1, 0)?;
            self.reachable = false;
            self.mark(nonnull)?;
        }

        let get = tree;
        let mut unconditional = false;
        let mut constants = HashSet::new();
        let mut unguarded_patterns = Vec::<&Pattern>::new();
        for (arm, (target, bindings)) in arms.iter().zip(&mut targets) {
            for label in &arm.labels {
                let next = self.flow.label();
                match label {
                    CaseLabel::Pattern(pattern) => {
                        for previous in &unguarded_patterns {
                            ensure!(
                                !self.pattern_dominates(previous, pattern, &input.descriptor)?,
                                "dominated switch pattern"
                            );
                        }
                        self.match_pattern(&input, pattern, false, next)?;
                        let guard_true = if let Some(guard) = arm.guard {
                            ensure!(arm.labels.len() == 1, "guarded rule must have one pattern");
                            let constant = self.constant(get, guard);
                            ensure!(
                                constant != Some(Constant::Boolean(false)),
                                "constant false switch guard"
                            );
                            let conditions = self.condition(get, guard, false, next)?;
                            self.install_pattern_bindings(&conditions.yes)?;
                            constant == Some(Constant::Boolean(true))
                        } else {
                            true
                        };
                        if guard_true {
                            unconditional |=
                                self.unconditional_pattern(pattern, &input.descriptor)?;
                            unguarded_patterns.push(pattern);
                        }
                        let matched = self.existing_pattern_bindings(test_scope);
                        ensure!(
                            arm.labels.len() == 1 || matched.is_empty(),
                            "combined case labels cannot introduce variables"
                        );
                        *bindings = matched;
                    }
                    CaseLabel::Constant(id) => {
                        let key = self.test_switch_constant(tree, &input, *id, next)?;
                        for pattern in &unguarded_patterns {
                            // Numeric constants are compared after unboxing.
                            // A reference pattern does not dominate a primitive label.
                            if matches!(key, Constant::Int(_)) && self.class.release.release() >= 25 {
                                use crate::java::compiler::syntax::expression::{BindingType, PatternKind};
                                if let PatternKind::Binding { ty: BindingType::Explicit(ty), .. } = &pattern.kind
                                    && is_reference(&self.annotated_type(ty, 0)?.0)
                                {
                                    continue;
                                }
                            }
                            ensure!(
                                !self.unconditional_pattern(pattern, &input.descriptor)?,
                                "dominated switch constant"
                            );
                        }
                        ensure!(constants.insert(key), "duplicate switch constant");
                    }
                    CaseLabel::Default(_) | CaseLabel::Null(_) => continue,
                }
                self.jump(*target)?;
                self.end_scope(test_scope, self.next_slot);
                self.mark(next)?;
            }
        }
        ensure!(
            !(unconditional && default.is_some()),
            "unconditional pattern conflicts with default"
        );
        if let Some(default) = default {
            self.jump(default)?;
        } else {
            ensure!(
                self.exhaustive_patterns(&input.descriptor, &unguarded_patterns)?,
                "pattern switch requires an exhaustive set of labels"
            );
            self.throw_unmatched_switch()?;
        }
        self.end_scope(scope, self.next_slot);
        self.emit_switch_arms(tree, arms, targets, result, join)?;
        self.next_slot = slot;
        Ok(())
    }

    fn test_switch_constant(
        &mut self,
        tree: &dyn BodySyntax,
        input: &Local,
        id: ExprId,
        failure: Label,
    ) -> Result<Constant> {
        let kind = Selector::resolve(self, &input.descriptor)?;
        let constant = self.constant(tree, id);
        self.load_pattern_slot(input)?;
        let value = match kind {
            Selector::String => {
                let value @ Constant::String(_) =
                    constant.context("invalid String switch label")?
                else {
                    bail!("expected String switch label");
                };
                value
            }
            Selector::Enum { class, constants } => {
                let name = self.enum_case_name(tree, id, class)?;
                ensure!(
                    constants.contains(name),
                    "{name} is not a constant of the selector enum"
                );
                let method =
                    self.pool
                        .member(10, "java/lang/Enum", "name", "()Ljava/lang/String;")?;
                self.code.indexed(0xb6, method, 1, 1)?;
                Constant::String(name.encode_utf16().collect())
            }
            Selector::Integer {
                descriptor,
                unbox: Some(method),
            } => {
                let owner = input
                    .descriptor
                    .trim_start_matches('L')
                    .trim_end_matches(';');
                let member = self
                    .pool
                    .member(10, owner, method, &format!("(){descriptor}"))?;
                self.code.indexed(0xb6, member, 1, 1)?;
                let key = constant
                    .and_then(|value| value.assigned_to(descriptor))
                    .and_then(|value| value.int())
                    .context("invalid integral switch label")?;
                Constant::Int(key)
            }
            _ => bail!("unsupported constant label for pattern switch"),
        };
        let test = self.load_constant(&value)?;
        self.code.append(test.code)?;
        if matches!(value, Constant::Int(_)) {
            self.branch(0x9f, 0xa0, 2, false, failure)?;
        } else {
            let equals = self.pool.member(
                10,
                STRING.trim_start_matches('L').trim_end_matches(';'),
                "equals",
                "(Ljava/lang/Object;)Z",
            )?;
            self.code.indexed(0xb6, equals, 2, 1)?;
            self.branch(0x9a, 0x99, 1, false, failure)?;
        }
        Ok(value)
    }
}
