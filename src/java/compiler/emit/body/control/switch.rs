mod pattern_switch;

use std::collections::{BTreeMap, HashSet};

use anyhow::{Context, Result, bail, ensure};

use crate::java::compiler::{
    resolve::Class,
    syntax::expression::{CaseLabel, ExprId, ExprKind, SwitchArm, SwitchBody},
};

use super::{
    BodyEmitter, BodySyntax, Code, Constant, ControlFlow, GenericType, Label, Target,
    patterns::Bindings, slots, type_offset,
};

const STRING: &str = "Ljava/lang/String;";

pub(super) struct YieldTarget {
    join: Label,
    descriptor: String,
    generic_type: Option<GenericType>,
    pub(super) enclosing_targets: usize,
    has_result: bool,
}

impl ControlFlow {
    fn emit_switch(
        &mut self,
        code: &mut Code,
        cases: &BTreeMap<i32, Label>,
        default: Label,
    ) -> Result<()> {
        code.require_switch_alignment();
        let start = code.position();
        let padding = (4 - (start + 1) % 4) % 4;
        let dense = cases
            .first_key_value()
            .zip(cases.last_key_value())
            .map(|((&low, _), (&high, _))| (low, high))
            .filter(|&(low, high)| {
                let span = i64::from(high) - i64::from(low) + 1;
                12 + 4 * span <= 8 + 8 * cases.len() as i64
            });
        let mut bytes = vec![if dense.is_some() { 0xaa } else { 0xab }];
        bytes.resize(1 + padding, 0);
        self.switch_offset(start, &mut bytes, default);
        if let Some((low, high)) = dense {
            bytes.extend(low.to_be_bytes());
            bytes.extend(high.to_be_bytes());
            for key in low..=high {
                self.switch_offset(
                    start,
                    &mut bytes,
                    cases.get(&key).copied().unwrap_or(default),
                );
            }
        } else {
            bytes.extend(i32::try_from(cases.len())?.to_be_bytes());
            for (&key, &label) in cases {
                bytes.extend(key.to_be_bytes());
                self.switch_offset(start, &mut bytes, label);
            }
        }
        code.op(&bytes, 1, 0)
    }

    fn switch_offset(&mut self, start: usize, bytes: &mut Vec<u8>, label: Label) {
        self.fix_branch(start, start + bytes.len(), label);
        bytes.extend([0; 4]);
    }
}

enum Selector {
    String,
    Enum {
        class: Class,
        constants: HashSet<String>,
    },
    Integer {
        descriptor: &'static str,
        unbox: Option<&'static str>,
    },
}

impl Selector {
    fn resolve(emitter: &BodyEmitter<'_, '_, '_>, descriptor: &str) -> Result<Self> {
        let (descriptor, unbox) = match descriptor {
            STRING => return Ok(Self::String),
            "B" => ("B", None),
            "C" => ("C", None),
            "S" => ("S", None),
            "I" => ("I", None),
            "Ljava/lang/Byte;" => ("B", Some("byteValue")),
            "Ljava/lang/Character;" => ("C", Some("charValue")),
            "Ljava/lang/Short;" => ("S", Some("shortValue")),
            "Ljava/lang/Integer;" => ("I", Some("intValue")),
            _ => {
                let class = descriptor
                    .strip_prefix('L')
                    .and_then(|name| name.strip_suffix(';'))
                    .and_then(|name| {
                        emitter
                            .class
                            .resolver
                            .class_from_descriptor(emitter.class.source, name)
                    })
                    .with_context(|| format!("unsupported switch selector type {descriptor:?}"))?;
                let constants = emitter
                    .class
                    .resolver
                    .enum_constants(class)
                    .with_context(|| format!("unsupported switch selector type {descriptor:?}"))?
                    .into_iter()
                    .map(str::to_owned)
                    .collect();
                return Ok(Self::Enum { class, constants });
            }
        };
        Ok(Self::Integer { descriptor, unbox })
    }

    fn reference(&self) -> bool {
        matches!(
            self,
            Self::String | Self::Enum { .. } | Self::Integer { unbox: Some(_), .. }
        )
    }
}

enum CaseKeys {
    Integers(BTreeMap<i32, Label>),
    Strings(BTreeMap<Vec<u16>, Label>),
}

struct Cases {
    arms: Vec<Label>,
    keys: CaseKeys,
    default: Label,
    null: Option<Label>,
    unmatched_enum: Option<Label>,
}

impl BodyEmitter<'_, '_, '_> {
    pub(in crate::java::compiler::emit::body) fn switch(
        &mut self,
        tree: &dyn BodySyntax,
        selector: ExprId,
        arms: &[SwitchArm],
        result: Option<(&str, Option<&GenericType>)>,
    ) -> Result<()> {
        let get = tree;
        let selector = self.expression(get, selector)?;
        if (self.class.release.release() >= 21 && selector.descriptor.starts_with(['L', '['])
            && arms.iter().all(|arm| arm.labels.iter().all(|l| matches!(l, CaseLabel::Default(_)))))
            || arms.iter().any(|arm| {
            arm.labels
                .iter()
                .any(|label| matches!(label, CaseLabel::Pattern(_)))
        }) {
            return self.switch_with_patterns(tree, selector, arms, result);
        }
        let kind = Selector::resolve(self, &selector.descriptor)?;
        let end = self.flow.label();
        let cases = self.switch_cases(tree, arms, &kind, end, result.is_some())?;
        self.code.append(selector.code)?;
        self.dispatch_switch(&kind, &selector.descriptor, &cases)?;
        if let Some(label) = cases.unmatched_enum {
            self.mark(label)?;
            self.throw_unmatched_switch()?;
        }

        let targets = cases
            .arms
            .into_iter()
            .map(|label| (label, Bindings::new()))
            .collect();
        self.emit_switch_arms(tree, arms, targets, result, end)
    }

    fn emit_switch_arms(
        &mut self,
        tree: &dyn BodySyntax,
        arms: &[SwitchArm],
        targets: Vec<(Label, Bindings)>,
        result: Option<(&str, Option<&GenericType>)>,
        end: Label,
    ) -> Result<()> {
        let get = tree;
        if let Some((descriptor, generic_type)) = result {
            self.flow.yields.push(YieldTarget {
                join: end,
                descriptor: descriptor.to_owned(),
                generic_type: generic_type.cloned(),
                enclosing_targets: self.flow.targets.len(),
                has_result: false,
            });
        } else {
            self.flow.targets.push(Target {
                name: None,
                exit: end,
                repeat: None,
                unlabeled_break: true,
                break_reached: false,
            });
        }
        let scope = self.scope.len();
        let next_slot = self.next_slot;
        for (arm, (label, bindings)) in arms.iter().zip(targets) {
            ensure!(
                bindings.is_empty() || !self.reachable,
                "cannot fall through into a case with pattern variables"
            );
            let binding_start = self.scope.len();
            self.install_pattern_bindings(&bindings)?;
            self.mark(label)?;
            match &arm.body {
                SwitchBody::Statements(statements) => {
                    for &statement in statements {
                        self.statement(tree, statement)?;
                    }
                }
                SwitchBody::Block(block) => self.statement(tree, *block)?,
                SwitchBody::Throw(expression) => self.throw(get, *expression)?,
                SwitchBody::Expression(expression) if result.is_some() => {
                    self.yield_result(tree, *expression)?
                }
                SwitchBody::Expression(expression) => {
                    self.expression_statement(get, *expression)?
                }
            }
            self.close_local_scopes(binding_start..binding_start + bindings.len());
            if self.reachable && !matches!(arm.body, SwitchBody::Statements(_)) {
                ensure!(
                    result.is_none(),
                    "switch expression rule can complete without a value"
                );
                self.jump(end)?;
            }
        }
        self.end_scope(scope, next_slot);
        if let Some((descriptor, _)) = result {
            let target = self.flow.yields.pop().expect("active switch expression");
            ensure!(
                !self.reachable,
                "switch expression can complete without a value"
            );
            ensure!(target.has_result, "switch expression has no result values");
            let descriptor = if descriptor.is_empty() {
                self.flow.inferred_switch = Some((target.descriptor.clone(), target.generic_type));
                target.descriptor.as_str()
            } else {
                descriptor
            };
            if !self.flow.labels[end.0].targeted {
                // A finally block can replace every yield with an abrupt
                // completion. Keep the source continuation type-checkable.
                self.code.enter_block(0);
                self.frame(Vec::new())?;
                self.vacuous_assignments()?;
                let zero = [0x03, 0x09, 0x0b, 0x0e, 0x01][usize::from(type_offset(descriptor))];
                self.reachable = true;
                return self.code.op(&[zero], 0, slots(descriptor));
            }
            let stack_type = self.verification_type(descriptor)?;
            self.code.enter_block(slots(descriptor));
            self.mark_stack(end, vec![stack_type])
        } else {
            self.flow.targets.pop();
            self.mark(end)
        }
    }

    fn switch_cases(
        &mut self,
        tree: &dyn BodySyntax,
        arms: &[SwitchArm],
        kind: &Selector,
        exit: Label,
        expression: bool,
    ) -> Result<Cases> {
        let mut keys = match kind {
            Selector::String | Selector::Enum { .. } => CaseKeys::Strings(BTreeMap::new()),
            Selector::Integer { .. } => CaseKeys::Integers(BTreeMap::new()),
        };
        let mut default = None;
        let mut null = None;
        let mut targets = Vec::with_capacity(arms.len());
        let get = tree;
        for arm in arms {
            ensure!(
                arm.guard.is_none(),
                "guarded switch patterns are unsupported"
            );
            let target = self.flow.label();
            targets.push(target);
            for label in &arm.labels {
                match label {
                    CaseLabel::Default(_) => {
                        ensure!(
                            default.replace(target).is_none(),
                            "duplicate default switch label"
                        );
                    }
                    CaseLabel::Null(_) => {
                        ensure!(kind.reference(), "case null requires a reference selector");
                        ensure!(
                            null.replace(target).is_none(),
                            "duplicate null switch label"
                        );
                    }
                    CaseLabel::Pattern(_) => bail!("pattern switch labels are unsupported"),
                    CaseLabel::Constant(id) if let Selector::Enum { class, constants } = kind => {
                        let name = self.enum_case_name(tree, *id, *class)?;
                        ensure!(
                            constants.contains(name),
                            "{name} is not a constant of the selector enum"
                        );
                        let CaseKeys::Strings(keys) = &mut keys else {
                            unreachable!("enum cases contain names");
                        };
                        ensure!(
                            keys.insert(name.encode_utf16().collect(), target).is_none(),
                            "duplicate enum switch label {name}"
                        );
                    }
                    CaseLabel::Constant(id) => {
                        let constant = self
                            .constant(get, *id)
                            .context("switch label requires a constant expression")?;
                        match (&mut keys, kind, constant) {
                            (
                                CaseKeys::Strings(keys),
                                Selector::String,
                                Constant::String(value),
                            ) => {
                                ensure!(
                                    keys.insert(value, target).is_none(),
                                    "duplicate String switch label"
                                );
                            }
                            (
                                CaseKeys::Integers(keys),
                                Selector::Integer { descriptor, .. },
                                constant,
                            ) => {
                                let key = constant
                                    .assigned_to(descriptor)
                                    .and_then(|value| value.int())
                                    .context(
                                        "switch label is outside the selector's integral type",
                                    )?;
                                ensure!(
                                    keys.insert(key, target).is_none(),
                                    "duplicate integral switch label {key}"
                                );
                            }
                            _ => bail!("switch label type is incompatible with the selector"),
                        }
                    }
                }
            }
        }
        let unmatched_enum = if default.is_none() && (expression || null.is_some()) {
            let exhaustive = match (kind, &keys) {
                (Selector::Enum { constants, .. }, CaseKeys::Strings(keys)) => {
                    constants.len() == keys.len()
                }
                _ => false,
            };
            ensure!(exhaustive, "switch requires an exhaustive set of labels");
            Some(self.flow.label())
        } else {
            None
        };
        Ok(Cases {
            arms: targets,
            keys,
            default: default.or(unmatched_enum).unwrap_or(exit),
            null,
            unmatched_enum,
        })
    }

    fn enum_case_name<'tree>(
        &self,
        tree: &'tree dyn BodySyntax,
        id: ExprId,
        class: Class,
    ) -> Result<&'tree str> {
        match &tree.expression(id).kind {
            ExprKind::Name(name) => Ok(&name.text),
            ExprKind::Select { receiver, field } if self.class.release.release() >= 21 => {
                let mut receiver = *receiver;
                let mut path = Vec::new();
                loop {
                    match &tree.expression(receiver).kind {
                        ExprKind::Name(name) => {
                            path.push(name.text.as_str());
                            break;
                        }
                        ExprKind::Select {
                            receiver: parent,
                            field,
                        } => {
                            path.push(field.text.as_str());
                            receiver = *parent;
                        }
                        _ => bail!("enum case qualifier must name the selector enum"),
                    }
                }
                path.reverse();
                ensure!(
                    self.class
                        .class_named(&path, tree.expression(id).span.start)
                        == Some(class),
                    "enum case qualifier must name the selector enum"
                );
                Ok(&field.text)
            }
            _ => bail!("expected an enum constant name"),
        }
    }

    fn throw_unmatched_switch(&mut self) -> Result<()> {
        let (class, descriptor, arguments) = if self.class.release.release() >= 21 {
            (
                "java/lang/MatchException",
                "(Ljava/lang/String;Ljava/lang/Throwable;)V",
                2,
            )
        } else {
            ("java/lang/IncompatibleClassChangeError", "()V", 0)
        };
        let error = self.pool.class(class)?;
        let constructor = self.pool.member(10, class, "<init>", descriptor)?;
        self.code.indexed(0xbb, error, 0, 1)?;
        self.code.op(&[0x59], 1, 2)?;
        for _ in 0..arguments {
            self.code.op(&[0x01], 0, 1)?;
        }
        self.code.indexed(0xb7, constructor, arguments + 1, 0)?;
        self.code.op(&[0xbf], 1, 0)?;
        self.reachable = false;
        Ok(())
    }

    fn dispatch_switch(&mut self, kind: &Selector, selector: &str, cases: &Cases) -> Result<()> {
        let scope = self.scope.len();
        let next_slot = self.next_slot;
        let temp = if kind.reference() && (cases.null.is_some() || matches!(kind, Selector::String))
        {
            let local = self.add_local(&format!("#selector{next_slot}"), selector.into(), true)?;
            self.code.local(0x3a, local, 1, 0)?;
            if let Some(null) = cases.null {
                self.code.local(0x19, local, 0, 1)?;
                self.branch(0xc6, 0xc7, 1, true, null)?;
            }
            self.code.local(0x19, local, 0, 1)?;
            Some(local)
        } else {
            None
        };
        match (kind, &cases.keys) {
            (Selector::Integer { descriptor, unbox }, CaseKeys::Integers(keys)) => {
                if let Some(method) = unbox {
                    let class = selector.trim_start_matches('L').trim_end_matches(';');
                    let unbox = self
                        .pool
                        .member(10, class, method, &format!("(){descriptor}"))?;
                    self.code.indexed(0xb6, unbox, 1, 1)?;
                }
                self.integer_dispatch(keys, cases.default)?;
            }
            (Selector::String, CaseKeys::Strings(keys)) => {
                self.dispatch_strings(
                    temp.context("missing String selector slot")?,
                    keys,
                    cases.default,
                )?;
            }
            (Selector::Enum { .. }, CaseKeys::Strings(keys)) => {
                // Names stay stable when an enum dependency is reordered or
                // grows. Ordinal dispatch would bind to its compile-time order.
                let name =
                    self.pool
                        .member(10, "java/lang/Enum", "name", "()Ljava/lang/String;")?;
                self.code.indexed(0xb6, name, 1, 1)?;
                let slot =
                    self.add_local(&format!("#selectorName{next_slot}"), STRING.into(), true)?;
                self.code.local(0x3a, slot, 1, 0)?;
                self.code.local(0x19, slot, 0, 1)?;
                self.dispatch_strings(slot, keys, cases.default)?;
            }
            _ => bail!("invalid selector dispatch"),
        }
        self.end_scope(scope, next_slot);
        Ok(())
    }

    fn dispatch_strings(
        &mut self,
        slot: u16,
        cases: &BTreeMap<Vec<u16>, Label>,
        default: Label,
    ) -> Result<()> {
        // String hashes operate on UTF-16 code units. Every hash match is
        // confirmed with equals before control reaches an arm.
        let mut buckets = BTreeMap::<i32, Vec<(&[u16], Label)>>::new();
        for (text, &target) in cases {
            let hash = text.iter().fold(0_i32, |hash, &unit| {
                hash.wrapping_mul(31).wrapping_add(i32::from(unit))
            });
            buckets.entry(hash).or_default().push((text, target));
        }
        let labels = buckets
            .keys()
            .map(|&hash| (hash, self.flow.label()))
            .collect();
        let hash_code = self
            .pool
            .member(10, "java/lang/String", "hashCode", "()I")?;
        self.code.indexed(0xb6, hash_code, 1, 1)?;
        self.integer_dispatch(&labels, default)?;
        if !buckets.is_empty() {
            let equals =
                self.pool
                    .member(10, "java/lang/String", "equals", "(Ljava/lang/Object;)Z")?;
            for (hash, texts) in buckets {
                self.mark(labels[&hash])?;
                for (text, target) in texts {
                    self.code.local(0x19, slot, 0, 1)?;
                    let constant = self.pool.string(text)?;
                    self.code.indexed(0x13, constant, 0, 1)?;
                    self.code.indexed(0xb6, equals, 2, 1)?;
                    self.branch(0x9a, 0x99, 1, true, target)?;
                }
                self.jump(default)?;
            }
        }
        Ok(())
    }

    fn integer_dispatch(&mut self, keys: &BTreeMap<i32, Label>, default: Label) -> Result<()> {
        for label in keys.values().copied().chain([default]) {
            self.branch_assignments(label)?;
        }
        self.flow.emit_switch(&mut self.code, keys, default)?;
        self.reachable = false;
        Ok(())
    }

    pub(in crate::java::compiler::emit::body) fn yield_result(
        &mut self,
        tree: &dyn BodySyntax,
        expression: ExprId,
    ) -> Result<()> {
        let target = self
            .flow
            .yields
            .last_mut()
            .context("yield requires a switch expression")?;
        target.has_result = true;
        let (join, descriptor, generic_type) = (
            target.join,
            target.descriptor.clone(),
            target.generic_type.clone(),
        );
        let descriptor = if descriptor.is_empty() {
            let (actual, ty) = self.append_inferred_initializer(tree, expression)?;
            let current = self.flow.yields.last_mut().expect("active switch");
            current.descriptor = actual.clone();
            current.generic_type = ty;
            actual
        } else {
            self.append_assignment_expression(tree, expression, &descriptor, generic_type.as_ref())?;
            descriptor
        };
        self.complete(super::Completion::Yield(join, descriptor))?;
        self.code.enter_block(0);
        Ok(())
    }
}

impl ControlFlow {
    pub(in crate::java::compiler::emit::body) fn in_switch_expression(&self) -> bool {
        !self.yields.is_empty()
    }
}
