use anyhow::{Context, Result, bail, ensure};

use crate::java::compiler::syntax::expression::{BindingType, ExprId, Pattern, PatternKind};

use super::BodySyntax;

use super::super::super::classfile::ExceptionHandler;
use super::super::{Local, Value, has_final_modifier};
use super::{BodyEmitter, Label, VerificationType, is_reference, slots, type_offset};

pub(super) type Bindings = Vec<(String, Local)>;

#[derive(Default)]
pub(super) struct ConditionBindings {
    pub(super) yes: Bindings,
    pub(super) no: Bindings,
}

impl BodyEmitter<'_, '_, '_> {
    pub(super) fn existing_pattern_bindings(&self, scope: usize) -> Bindings {
        self.scope[scope..]
            .iter()
            .filter(|name| !name.starts_with('#'))
            .map(|name| (name.clone(), self.locals[name].clone()))
            .collect()
    }

    pub(super) fn install_pattern_bindings(&mut self, bindings: &Bindings) -> Result<()> {
        for (name, local) in bindings {
            ensure!(
                !self.locals.contains_key(name),
                "duplicate local variable {name}"
            );
            self.next_slot = self.next_slot.max(local.slot + slots(&local.descriptor));
            let mut local = local.clone();
            if local.debug_start.is_some() {
                local.debug_start = Some((self.code.position(), true));
            }
            if let Some(annotations) = &mut local.type_annotations {
                annotations.start = self.code.position();
                annotations.assigned_on_entry = true;
            }
            self.scope.push(name.clone());
            self.locals.insert(name.clone(), local);
        }
        Ok(())
    }

    fn pattern_slot(&mut self, descriptor: &str) -> Result<Local> {
        let name = format!("#pattern{}", self.next_slot);
        self.add_local(&name, descriptor.into(), true)?;
        Ok(self.locals[&name].clone())
    }

    pub(super) fn load_pattern_slot(&mut self, local: &Local) -> Result<()> {
        self.code.local(
            0x15 + type_offset(&local.descriptor),
            local.slot,
            0,
            slots(&local.descriptor),
        )
    }

    fn store_pattern_slot(&mut self, local: &Local) -> Result<()> {
        self.code.local(
            0x36 + type_offset(&local.descriptor),
            local.slot,
            slots(&local.descriptor),
            0,
        )
    }

    pub(super) fn pattern_input(&mut self, value: Value) -> Result<Local> {
        let descriptor = if value.descriptor.is_empty() {
            "Ljava/lang/Object;"
        } else {
            &value.descriptor
        };
        let mut local = self.pattern_slot(descriptor)?;
        local.generic_type = value.generic_type;
        self.code.append(value.code)?;
        self.store_pattern_slot(&local)?;
        Ok(local)
    }

    pub(super) fn condition_pattern(
        &mut self,
        get: &dyn BodySyntax,
        operand: ExprId,
        pattern: &Pattern,
        when: bool,
        target: Label,
    ) -> Result<ConditionBindings> {
        let scope = self.scope.len();
        let value = self.expression(get, operand)?;
        ensure!(
            is_reference(&value.descriptor),
            "instanceof needs a reference operand"
        );
        if self.class.release.release() < 21
            && let PatternKind::Binding {
                ty: BindingType::Explicit(ty),
                ..
            } = &pattern.kind
        {
            let (descriptor, _) = self.annotated_type(ty, 0)?;
            ensure!(
                self.class
                    .resolver
                    .assignment_conversion(self.class.source, &value.descriptor, &descriptor)
                    .is_none(),
                "Java 17 does not allow a type pattern that is unconditional for the operand type"
            );
        }
        let input = self.pattern_input(value)?;
        let failure = if when { self.flow.label() } else { target };
        self.match_pattern(&input, pattern, false, failure)?;
        let yes = self.existing_pattern_bindings(scope);
        if when {
            self.jump(target)?;
        }
        self.end_scope(scope, self.next_slot);
        if when {
            self.mark(failure)?;
        }
        Ok(ConditionBindings {
            yes,
            no: Vec::new(),
        })
    }

    pub(in crate::java::compiler::emit::body) fn pattern_class_index(
        &mut self,
        descriptor: &str,
    ) -> Result<u16> {
        let name = if descriptor.starts_with('[') {
            descriptor
        } else {
            descriptor
                .strip_prefix('L')
                .and_then(|name| name.strip_suffix(';'))
                .context("expected a reference type in a pattern")?
        };
        self.pool.class(name)
    }

    pub(super) fn require_primitive_patterns(&self) -> Result<()> {
        ensure!(self.class.preview.get().is_some(), "primitive patterns require --enable-preview");
        self.class.preview.set(Some(true));
        Ok(())
    }

    pub(super) fn match_pattern(
        &mut self,
        input: &Local,
        pattern: &Pattern,
        component: bool,
        failure: Label,
    ) -> Result<()> {
        match &pattern.kind {
            PatternKind::Unnamed => Ok(()),
            PatternKind::Binding {
                ty,
                modifiers,
                name,
            } => {
                let (descriptor, generic_type) = match ty {
                    BindingType::Var(_) => (input.descriptor.clone(), input.generic_type.clone()),
                    BindingType::Explicit(ty) => self.annotated_type(ty, 0)?,
                };
                let is_final = has_final_modifier(modifiers)?;
                let annotations = self.binding_type_annotations(ty, modifiers, &[])?;
                let mut unbox = None;
                let comparison = if is_reference(&descriptor) {
                    ensure!(
                        self.class.resolver.testing_conversion(
                            self.class.source,
                            &input.descriptor,
                            &descriptor
                        ),
                        "type pattern {descriptor} is incompatible with {}",
                        input.descriptor
                    );
                    !component
                        || self
                            .class
                            .resolver
                            .assignment_conversion(
                                self.class.source,
                                &input.descriptor,
                                &descriptor,
                            )
                            .is_none()
                } else if !component && is_reference(&input.descriptor) {
                    self.require_primitive_patterns()?;
                    let &(source, wrapper, method) = crate::java::compiler::resolve::WRAPPERS.iter()
                        .find(|&&(_, ty, _)| input.descriptor == ty)
                        .context("expected a boxed primitive selector")?;
                    ensure!(matches!(source, "B" | "C" | "S" | "I")
                        && matches!(descriptor.as_str(), "B" | "C" | "S" | "I"),
                        "unsupported primitive pattern conversion");
                    let method = self.pool.member(10, &wrapper[1..wrapper.len()-1], method,
                        &format!("(){source}"))?;
                    unbox = Some(method);
                    // Narrowing matches exactly when casting back preserves
                    // the input. All four integral types use JVM int slots.
                    if source != descriptor && descriptor != "I"
                        && !(source == "B" && descriptor == "S")
                    {
                        self.load_pattern_slot(input)?;
                        self.code.indexed(0xb6, method, 1, 1)?;
                        self.code.op(&[0x59], 1, 2)?;
                        let cast = match descriptor.as_str() {
                            "B" => 0x91, "C" => 0x92, "S" => 0x93, _ => unreachable!(),
                        };
                        self.code.op(&[cast], 1, 1)?;
                        self.branch(0x9f, 0xa0, 2, false, failure)?;
                    }
                    false
                } else {
                    ensure!(
                        component && descriptor == input.descriptor,
                        "primitive pattern {descriptor} is incompatible with {}",
                        input.descriptor
                    );
                    false
                };
                let class = if comparison {
                    Some(self.test_pattern_type(input, &descriptor, failure)?)
                } else {
                    None
                };
                if let Some(name) = name {
                    self.load_pattern_slot(input)?;
                    if let Some(method) = unbox {
                        self.code.indexed(0xb6, method, 1, 1)?;
                    }
                    if let Some(class) = class {
                        self.code.indexed(0xc0, class, 1, 1)?;
                    }
                    let slot = self.add_named_local(name, descriptor.clone(), is_final)?;
                    self.locals.get_mut(&name.text).unwrap().generic_type = generic_type;
                    self.set_local_type_annotations(&name.text, false, annotations);
                    self.code.local(
                        0x36 + type_offset(&descriptor),
                        slot,
                        slots(&descriptor),
                        0,
                    )?;
                }
                Ok(())
            }
            PatternKind::Record { ty, components } => {
                let class = self.class_type(ty)?;
                let owner = self.class.internal_name(class);
                let descriptor = format!("L{owner};");
                ensure!(
                    self.class.resolver.testing_conversion(
                        self.class.source,
                        &input.descriptor,
                        &descriptor
                    ),
                    "record pattern {descriptor} is incompatible with {}",
                    input.descriptor
                );
                let accessors = self
                    .class
                    .resolver
                    .record_accessors(class)
                    .map_err(|error| {
                        anyhow::anyhow!("cannot resolve record components: {error:?}")
                    })?
                    .context("record pattern requires a record type")?;
                ensure!(
                    accessors.len() == components.len(),
                    "wrong number of components in record pattern"
                );
                let class = self.test_pattern_type(input, &descriptor, failure)?;
                self.load_pattern_slot(input)?;
                self.code.indexed(0xc0, class, 1, 1)?;
                let receiver = self.pattern_slot(&descriptor)?;
                self.store_pattern_slot(&receiver)?;
                for ((name, descriptor), pattern) in accessors.iter().zip(components) {
                    let component =
                        self.read_pattern_component(&receiver, &owner, name, descriptor)?;
                    self.match_pattern(&component, pattern, true, failure)?;
                }
                Ok(())
            }
        }
    }

    fn test_pattern_type(
        &mut self,
        input: &Local,
        descriptor: &str,
        failure: Label,
    ) -> Result<u16> {
        let ty = self.pattern_class_index(descriptor)?;
        self.load_pattern_slot(input)?;
        self.code.indexed(0xc1, ty, 1, 1)?;
        self.branch(0x9a, 0x99, 1, false, failure)?;
        Ok(ty)
    }

    fn read_pattern_component(
        &mut self,
        receiver: &Local,
        owner: &str,
        name: &str,
        descriptor: &str,
    ) -> Result<Local> {
        let normal = self.flow.label();
        let accessor = self
            .pool
            .member(10, owner, name, &format!("(){descriptor}"))?;
        self.load_pattern_slot(receiver)?;
        let start = self.code.position();
        self.code.indexed(0xb6, accessor, 1, slots(descriptor))?;
        let end = self.code.position();
        let scope = self.scope.len();
        let next_slot = self.next_slot;
        let component = self.pattern_slot(descriptor)?;
        self.store_pattern_slot(&component)?;
        self.jump(normal)?;
        self.end_scope(scope, next_slot);

        let target = self.code.position();
        let throwable = self.pool.class("java/lang/Throwable")?;
        self.frame(vec![VerificationType::Object(throwable)])?;
        self.code.enter_block(1);
        let cause = self.pattern_slot("Ljava/lang/Throwable;")?;
        self.store_pattern_slot(&cause)?;
        let error = self.pool.class("java/lang/MatchException")?;
        let display = self.pool.member(
            10,
            "java/lang/Throwable",
            "toString",
            "()Ljava/lang/String;",
        )?;
        let constructor = self.pool.member(
            10,
            "java/lang/MatchException",
            "<init>",
            "(Ljava/lang/String;Ljava/lang/Throwable;)V",
        )?;
        self.code.indexed(0xbb, error, 0, 1)?;
        self.code.op(&[0x59], 1, 2)?;
        self.load_pattern_slot(&cause)?;
        self.code.indexed(0xb6, display, 1, 1)?;
        self.load_pattern_slot(&cause)?;
        self.code.indexed(0xb7, constructor, 3, 0)?;
        self.code.op(&[0xbf], 1, 0)?;
        self.handlers.push(ExceptionHandler {
            start,
            end,
            target,
            class: throwable,
            annotations: Default::default(),
        });
        self.end_scope(scope, next_slot);
        let visible = self.pattern_slot(descriptor)?;
        self.mark(normal)?;
        Ok(visible)
    }

    pub(super) fn pattern_covers(&self, pattern: &Pattern, descriptor: &str) -> Result<bool> {
        Ok(match &pattern.kind {
            PatternKind::Unnamed
            | PatternKind::Binding {
                ty: BindingType::Var(_),
                ..
            } => true,
            PatternKind::Binding {
                ty: BindingType::Explicit(ty),
                ..
            } => {
                let (target, _) = self.annotated_type(ty, 0)?;
                descriptor == target
                    || (is_reference(descriptor)
                        && self
                            .class
                            .resolver
                            .assignment_conversion(self.class.source, descriptor, &target)
                            .is_some())
            }
            PatternKind::Record { ty, components } => {
                let class = self.class_type(ty)?;
                let expected = format!("L{};", self.class.internal_name(class));
                if expected != descriptor {
                    return Ok(false);
                }
                let accessors = self
                    .class
                    .resolver
                    .record_accessors(class)
                    .map_err(|error| {
                        anyhow::anyhow!("cannot resolve record components: {error:?}")
                    })?
                    .context("record pattern requires a record type")?;
                if accessors.len() != components.len() {
                    bail!("wrong number of components in record pattern");
                }
                for ((_, ty), pattern) in accessors.iter().zip(components) {
                    if !self.pattern_covers(pattern, ty)? {
                        return Ok(false);
                    }
                }
                true
            }
        })
    }
}
