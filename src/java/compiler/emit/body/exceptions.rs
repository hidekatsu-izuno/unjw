use std::{cell::Cell, rc::Rc};

use anyhow::{Context, Result, ensure};

use crate::java::compiler::{
    resolve::{ConstructorBinding, InvocationTypeArgument, MethodBinding},
    signature::{self, Type},
    syntax::{
        expression::{ExprId, ExprKind},
        statement::{Catch, StmtKind},
    },
};

use super::super::classfile::{ExceptionHandler, VerificationType};
use super::{
    AnnotationTarget, BodyEmitter, BodySyntax, CodeTypeUse, LocalUse, TypeAnnotationTarget,
    has_final_modifier,
};

const RUNTIME_EXCEPTION: &str = "Ljava/lang/RuntimeException;";
const ERROR: &str = "Ljava/lang/Error;";
const EXCEPTION: &str = "Ljava/lang/Exception;";
pub(super) const THROWABLE: &str = "Ljava/lang/Throwable;";

#[derive(Clone)]
pub(super) struct ThrowEffect {
    ty: InvocationTypeArgument,
    // A catch parameter may be assigned later in its scope. Its thrown
    // types depend on the eventual effective-final status of the binding.
    rethrows: Vec<(Rc<Cell<LocalUse>>, bool)>,
}

impl ThrowEffect {
    fn always(ty: InvocationTypeArgument) -> Self {
        Self {
            ty,
            rethrows: Vec::new(),
        }
    }

    fn active(&self) -> bool {
        self.rethrows
            .iter()
            .all(|(usage, written)| (usage.get() == LocalUse::Written) == *written)
    }
}

pub(super) struct CatchCheck {
    class: String,
    matching: Vec<ThrowEffect>,
}

impl BodyEmitter<'_, '_, '_> {
    fn catches_type(&self, thrown: &str, caught: &str) -> bool {
        self.class
            .resolver
            .assignment_conversion(self.class.source, thrown, caught)
            .is_some()
    }

    fn unchecked(&self, descriptor: &str) -> bool {
        self.catches_type(descriptor, RUNTIME_EXCEPTION) || self.catches_type(descriptor, ERROR)
    }

    pub(in crate::java::compiler::emit) fn set_declared_exceptions(
        &mut self,
        exceptions: &[InvocationTypeArgument],
    ) {
        self.declared_exceptions = exceptions.to_vec();
    }

    pub(super) fn check_declared_exceptions(&self) -> Result<()> {
        for catch in &self.catch_checks {
            ensure!(
                catch.matching.iter().any(ThrowEffect::active),
                "checked exception {} is never thrown in this try block",
                catch.class
            );
        }
        for effect in self.thrown.iter().filter(|effect| effect.active()) {
            self.check_exception_types(
                std::slice::from_ref(&effect.ty),
                &self.declared_exceptions,
            )?;
        }
        Ok(())
    }

    pub(super) fn active_exceptions(&self) -> Vec<InvocationTypeArgument> {
        self.thrown.iter().filter(|e| e.active()).map(|e| e.ty.clone()).collect()
    }

    // JLS 18.2.5: only checked exceptions not covered by a proper throws
    // type constrain the remaining exception variables, in either order.
    pub(super) fn exception_constraints(
        &self,
        thrown: &[InvocationTypeArgument],
        allowed: &[InvocationTypeArgument],
    ) -> Vec<(Type, Type)> {
        let mut constraints = Vec::new();
        for exception in thrown {
            if self.unchecked(&exception.erasure)
                || allowed.iter().any(|ty| !ty.ty.uses_type_variables()
                    && self.catches_type(&exception.erasure, &ty.erasure))
            {
                continue;
            }
            for variable in allowed.iter().filter(|ty| ty.ty.uses_type_variables()) {
                constraints.push((variable.ty.clone(), exception.ty.clone()));
            }
        }
        constraints
    }

    pub(super) fn check_exception_types(
        &self,
        exceptions: &[InvocationTypeArgument],
        allowed: &[InvocationTypeArgument],
    ) -> Result<()> {
        for thrown in exceptions
            .iter()
            .filter(|thrown| !self.unchecked(&thrown.erasure))
        {
            ensure!(
                allowed.iter().any(|declared| {
                    self.catches_type(&thrown.erasure, &declared.erasure)
                        && (!matches!(declared.ty, Type::Variable(_)) || declared.ty == thrown.ty)
                }),
                "unreported checked exception {} must be caught or declared",
                thrown.erasure
            );
        }
        Ok(())
    }

    pub(super) fn record_exceptions(&mut self, exceptions: &[InvocationTypeArgument]) {
        for exception in exceptions {
            if !self.unchecked(&exception.erasure) {
                self.thrown.push(ThrowEffect::always(exception.clone()));
            }
        }
    }

    pub(in crate::java::compiler::emit) fn escaping_exceptions(
        &self,
    ) -> Vec<InvocationTypeArgument> {
        let mut seen = std::collections::HashSet::new();
        self.thrown
            .iter()
            .filter(|entry| entry.active() && seen.insert(entry.ty.clone()))
            .map(|entry| entry.ty.clone())
            .collect()
    }

    pub(super) fn record_constructor_exceptions(
        &mut self,
        binding: &ConstructorBinding,
    ) -> Result<()> {
        self.record_exceptions(&self.class.resolver.constructor_exceptions(binding)?);
        Ok(())
    }

    pub(super) fn record_method_exceptions(&mut self, binding: &MethodBinding) -> Result<()> {
        self.record_exceptions(&self.class.resolver.invocation_exceptions(binding)?);
        Ok(())
    }

    pub(super) fn throw(&mut self, get: &dyn BodySyntax, id: ExprId) -> Result<()> {
        let value = self.expression(get, id)?;
        ensure!(
            self.catches_type(&value.descriptor, THROWABLE),
            "throw requires a Throwable or null"
        );
        if !value.descriptor.is_empty() && !self.unchecked(&value.descriptor) {
            let mut operand = id;
            while let ExprKind::Parenthesized(inner) = get.expression(operand).kind {
                operand = inner;
            }
            let rethrow = if let ExprKind::Name(name) = &get.expression(operand).kind {
                self.locals.get(&name.text).and_then(|local| {
                    local
                        .rethrow
                        .clone()
                        .map(|effects| (effects, local.is_final, local.usage.clone()))
                })
            } else {
                None
            };
            let ty = value
                .generic_type
                .or_else(|| signature::field(&value.descriptor))
                .context("invalid thrown type")?;
            let mut broad = ThrowEffect::always(InvocationTypeArgument {
                erasure: value.descriptor,
                ty,
            });
            match rethrow {
                Some((exact, true, _)) => self.thrown.extend(exact),
                Some((mut exact, false, usage)) => {
                    for effect in &mut exact {
                        effect.rethrows.push((usage.clone(), false));
                    }
                    self.thrown.extend(exact);
                    broad.rethrows.push((usage, true));
                    self.thrown.push(broad);
                }
                None => self.thrown.push(broad),
            }
        }
        self.code.append(value.code)?;
        self.code.op(&[0xbf], 1, 0)?; // athrow
        self.reachable = false;
        Ok(())
    }

    pub(super) fn try_catches(
        &mut self,
        tree: &dyn BodySyntax,
        catches: &[Catch],
        emit_body: impl FnOnce(&mut Self) -> Result<()>,
    ) -> Result<()> {
        if catches.is_empty() {
            return emit_body(self);
        }
        let join = self.flow.label();
        let start = self.code.position();
        let entry = self.assignments();
        let writes_start = self.write_count();
        let thrown_start = self.thrown.len();
        emit_body(self)?;
        let mut pending = self.thrown.split_off(thrown_start);
        let entry = self.catch_assignments(entry, writes_start);
        if start == self.code.position() {
            self.code.op(&[0x00], 0, 0)?; // a protected range must be nonempty
        }
        let end = self.code.position();
        let mut preceding = Vec::<String>::new();
        for catch in catches {
            ensure!(
                matches!(tree.statement(catch.body).kind, StmtKind::Block(_)),
                "expected a catch block"
            );
            let mut alternatives = Vec::<String>::new();
            let mut type_annotations = Vec::with_capacity(catch.types.len());
            for (index, ty) in catch.types.iter().enumerate() {
                let (descriptor, signature) = self.annotated_type(ty, 0)?;
                ensure!(
                    descriptor.starts_with('L') && signature.is_none(),
                    "expected a non-generic catch type"
                );
                let class = &descriptor[1..descriptor.len() - 1];
                type_annotations.push(self.code_type_annotations(
                    CodeTypeUse {
                        ty: Some(ty),
                        resolved_class: None,
                        declaration: (index == 0).then_some((
                            AnnotationTarget::Parameter(0),
                            catch.modifiers.as_slice(),
                        )),
                        target: TypeAnnotationTarget::Catch(0),
                    },
                    std::iter::empty(),
                )?);
                ensure!(
                    self.catches_type(&descriptor, THROWABLE),
                    "catch type {class} must extend Throwable"
                );
                ensure!(
                    preceding
                        .iter()
                        .all(|earlier| !self.catches_type(&descriptor, earlier)),
                    "catch type {class} is already caught"
                );
                ensure!(
                    alternatives.iter().all(|other| {
                        !self.catches_type(&descriptor, other)
                            && !self.catches_type(other, &descriptor)
                    }),
                    "alternatives in a multi-catch must be unrelated exception types"
                );
                if !(self.catches_type(RUNTIME_EXCEPTION, &descriptor)
                    || self.catches_type(ERROR, &descriptor)
                    || self.unchecked(&descriptor)
                    || matches!(descriptor.as_str(), EXCEPTION | THROWABLE))
                {
                    let matching: Vec<_> = pending
                        .iter()
                        .filter(|exception| {
                            self.catches_type(&exception.ty.erasure, &descriptor)
                                || self.catches_type(&descriptor, &exception.ty.erasure)
                        })
                        .cloned()
                        .collect();
                    if !matching.iter().any(|effect| effect.rethrows.is_empty()) {
                        self.catch_checks.push(CatchCheck {
                            class: class.to_owned(),
                            matching,
                        });
                    }
                }
                alternatives.push(descriptor);
            }
            let descriptor = alternatives
                .iter()
                .cloned()
                .reduce(|left, right| {
                    self.class
                        .resolver
                        .common_reference_erasure(self.class.source, &left, &right)
                })
                .context("missing catch type")?;
            if self.reachable {
                self.jump(join)?;
            }

            let target = self.code.position();
            self.restore_assignments(&entry);
            let caught = self.verification_type(&descriptor)?;
            self.frame(vec![caught])?;
            self.code.enter_block(1);
            self.reachable = true;
            let scope = self.scope.len();
            let next_slot = self.next_slot;
            let is_final = has_final_modifier(&catch.modifiers)? || alternatives.len() > 1;
            if let Some(name) = &catch.name {
                let slot = self.add_named_local(name, descriptor.clone(), is_final)?;
                self.code.local(0x3a, slot, 1, 0)?; // astore
                let mut exact = Vec::new();
                for alternative in &alternatives {
                    for exception in &pending {
                        if self.catches_type(&exception.ty.erasure, alternative) {
                            exact.push(exception.clone());
                        } else if self.catches_type(alternative, &exception.ty.erasure) {
                            exact.push(ThrowEffect {
                                ty: InvocationTypeArgument {
                                    erasure: alternative.clone(),
                                    ty: signature::field(alternative)
                                        .expect("valid catch descriptor"),
                                },
                                rethrows: exception.rethrows.clone(),
                            });
                        }
                    }
                }
                self.locals.get_mut(&name.text).unwrap().rethrow = Some(exact);
            } else {
                self.code.op(&[0x57], 1, 0)?; // unnamed catch variable
            }
            self.statement(tree, catch.body)?;
            self.end_scope(scope, next_slot);
            pending.retain(|exception| {
                !alternatives
                    .iter()
                    .any(|alternative| self.catches_type(&exception.ty.erasure, alternative))
            });
            for (alternative, annotations) in alternatives.iter().zip(type_annotations) {
                let VerificationType::Object(class) = self.verification_type(alternative)? else {
                    unreachable!("a catch type is a class");
                };
                self.handlers.push(ExceptionHandler {
                    start,
                    end,
                    target,
                    class,
                    annotations,
                });
            }
            preceding.extend(alternatives);
        }
        self.thrown.extend(pending);
        self.mark(join)
    }
}
