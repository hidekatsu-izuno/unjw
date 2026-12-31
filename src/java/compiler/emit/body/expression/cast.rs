use anyhow::{Context, Result, ensure};

use crate::java::compiler::{signature, syntax::Type};

use super::{
    BodyEmitter, BodySyntax, ExprId, ExprKind, GenericType, InvocationConversion,
    InvocationTypeArgument, TypeAnnotationTarget, TypeAnnotations, Value, numeric_cast,
};

impl BodyEmitter<'_, '_, '_> {
    pub(super) fn cast_expression(
        &mut self,
        get: &dyn BodySyntax,
        ty: &Type,
        bounds: &[Type],
        operand: ExprId,
        context: Option<&InvocationTypeArgument>,
    ) -> Result<Value> {
        if !bounds.is_empty() {
            return self.intersection_cast(get, ty, bounds, operand, context);
        }
        let (target, ty_signature) = self.annotated_type(ty, 0)?;
        let annotations = self.expression_type_annotations(
            ty,
            TypeAnnotationTarget::Cast {
                offset: 0,
                index: 0,
            },
        )?;
        let functional = is_function_operand(get, operand);
        let (mut value, polymorphic) = if functional {
            let ty = ty_signature
                .clone()
                .or_else(|| signature::field(&target))
                .context("invalid functional expression cast target")?;
            self.expression_context(
                get,
                operand,
                Some(&InvocationTypeArgument {
                    ty,
                    erasure: target.clone(),
                }),
                None,
            )?
        } else {
            self.expression_context(get, operand, None, Some(&target))?
        };
        if let Some(warnings) = self.class.casts
            && !functional
            && !polymorphic
            && target == value.descriptor
            && ty_signature == value.generic_type
            && !super::super::super::annotations::has_annotations(ty)
        {
            warnings.borrow_mut().push((self.class.source, ty.span));
        }
        let mut offset = value.code.position();
        if target.starts_with(['L', '[']) {
            // A primitive may be boxed and then widened, but a reference
            // narrowing conversion after boxing is not a casting conversion.
            if let Some(&(_, wrapper, _)) = super::WRAPPERS.iter()
                .find(|&&(primitive, _, _)| value.descriptor == primitive)
            {
                self.convert_value(&mut value, wrapper, InvocationConversion::Box)?;
                value.generic_type = None;
                ensure!(
                    self.class.resolver.assignment_conversion(self.class.source, wrapper, &target).is_some(),
                    "cannot cast boxed {wrapper} to {target}"
                );
                self.check_generic_assignment(&value, ty_signature.as_ref())?;
            }
            self.check_reference_cast(&value, &target)?;
            if let Some(warnings) = self.class.unchecked
                && let Some(required) = &ty_signature
                && let Some(actual) = value
                    .generic_type
                    .clone()
                    .or_else(|| signature::field(&value.descriptor))
                && self.class.resolver.unchecked_cast(
                    self.class.owner,
                    self.invocation_scope().parameters,
                    &actual,
                    required,
                )?
            {
                warnings.borrow_mut().push((self.class.source, ty.span));
            }
            if !matches!(
                self.class.resolver.assignment_conversion(
                    self.class.source,
                    &value.descriptor,
                    &target,
                ),
                Some(InvocationConversion::Identity | InvocationConversion::WidenReference)
            ) {
                let class = self.pattern_class_index(&target)?;
                value.code.indexed(0xc0, class, 1, 1)?;
            }
            value.descriptor = target;
            value.generic_type = ty_signature;
        } else if value.descriptor.starts_with(['L', '[']) {
            // JLS 5.5 permits a narrowing reference conversion to the
            // target wrapper followed by unboxing, e.g. (int) object.
            let conversion = self.class.resolver.assignment_conversion(
                self.class.source,
                &value.descriptor,
                &target,
            );
            if let Some(
                conversion @ (InvocationConversion::Unbox
                | InvocationConversion::UnboxAndWidenPrimitive),
            ) = conversion
            {
                self.convert_value(&mut value, &target, conversion)?;
            } else {
                let &(_, wrapper, _) = crate::java::compiler::resolve::WRAPPERS
                    .iter()
                    .find(|&&(primitive, _, _)| primitive == target)
                    .context("invalid primitive cast target")?;
                self.check_reference_cast(&value, wrapper)?;
                let class = self.pattern_class_index(wrapper)?;
                value.code.indexed(0xc0, class, 1, 1)?;
                value.descriptor = wrapper.to_owned();
                self.convert_value(&mut value, &target, InvocationConversion::Unbox)?;
            }
            value.generic_type = None;
        } else if !(target == "Z" && value.descriptor == "Z") {
            numeric_cast(&mut value, &target)?;
            offset = value.code.position();
        }
        value.code.add_type_annotations(annotations, offset);
        Ok(value)
    }

    fn intersection_cast(
        &mut self,
        get: &dyn BodySyntax,
        first: &Type,
        bounds: &[Type],
        operand: ExprId,
        context: Option<&InvocationTypeArgument>,
    ) -> Result<Value> {
        let mut annotations = TypeAnnotations::default();
        let mut descriptors = Vec::new();
        let mut types = Vec::new();
        for (index, syntax) in std::iter::once(first).chain(bounds).enumerate() {
            let (descriptor, ty) = self.annotated_type(syntax, 0)?;
            let ty = ty
                .or_else(|| signature::field(&descriptor))
                .context("invalid intersection bound")?;
            if super::super::super::annotations::has_annotations(syntax) {
                let site = TypeAnnotationTarget::Cast {
                    offset: 0,
                    index: u8::try_from(index)
                        .context("annotated intersection bound index exceeds 255")?,
                };
                annotations.append_code(self.expression_type_annotations(syntax, site)?, 0);
            }
            types.push(ty);
            descriptors.push(descriptor);
        }
        self.class
            .resolver
            .validate_intersection(self.class.owner, &types)?;
        let ty = GenericType::Intersection(types);
        let functional = is_function_operand(get, operand);
        let mut value = if functional {
            self.targeted_expression(
                get,
                operand,
                Some(&InvocationTypeArgument {
                    ty: ty.clone(),
                    erasure: descriptors[0].clone(),
                }),
            )?
        } else {
            self.expression(get, operand)?
        };
        for descriptor in &descriptors {
            self.check_reference_cast(&value, descriptor)?;
        }

        // Keep the required result type at the top of the JVM stack.
        let last = context
            .and_then(|target| {
                descriptors
                    .iter()
                    .position(|bound| *bound == target.erasure)
            })
            .unwrap_or(0);
        for (index, descriptor) in descriptors.iter().enumerate() {
            if index != last && !(functional && *descriptor == value.descriptor) {
                let class = self.pattern_class_index(descriptor)?;
                value.code.indexed(0xc0, class, 1, 1)?;
            }
        }
        let result = descriptors.swap_remove(last);
        value
            .code
            .add_type_annotations(annotations, value.code.position());
        let class = self.pattern_class_index(&result)?;
        value.code.indexed(0xc0, class, 1, 1)?;
        value.descriptor = result;
        value.generic_type = Some(ty);
        Ok(value)
    }

    fn check_reference_cast(&self, value: &Value, target: &str) -> Result<()> {
        let resolver = self.class.resolver;
        let source = self.class.source;
        let compatible = if let Some(GenericType::Intersection(bounds)) = &value.generic_type {
            bounds.iter().all(|bound| {
                bound.descriptor().is_some_and(|descriptor| {
                    resolver.testing_conversion(source, &descriptor, target)
                })
            })
        } else {
            resolver.testing_conversion(source, &value.descriptor, target)
        };
        ensure!(
            compatible,
            "cannot cast JVM type {:?} to {target}",
            value.descriptor
        );
        Ok(())
    }
}

fn is_function_operand(get: &dyn BodySyntax, mut operand: ExprId) -> bool {
    while let ExprKind::Parenthesized(inner) = get.expression(operand).kind {
        operand = inner;
    }
    matches!(
        get.expression(operand).kind,
        ExprKind::MethodReference { .. } | ExprKind::Lambda { .. }
    )
}
