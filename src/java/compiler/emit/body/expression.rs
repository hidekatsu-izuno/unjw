pub(super) mod calls;
mod cast;
mod closure;
mod concat;
mod lambdas;
mod references;

use anyhow::{Context, Result, bail, ensure};

use crate::java::{
    classfile::{FINAL, PRIVATE, PROTECTED, STATIC},
    compiler::{
        Symbol,
        enter::TypeId,
        resolve::{
            Class, ConstructorBinding, InvocationConversion, InvocationPhase,
            InvocationTypeArgument, InvocationValue, MemberQualifier, MethodBinding, WRAPPERS,
            method_signature,
        },
        signature::{self, Argument},
        syntax::{
            Type,
            expression::{ClassLiteralType, Dimension, ExprId, ExprKind, InstanceOf, Literal},
        },
    },
};

use super::{
    Access, BodyEmitter, BodySyntax, Code, CodeTypeUse, GenericType, TypeAnnotationTarget,
    TypeAnnotations, Value, VerificationType, append_arguments,
    control::{Constant, integer_literal, number_literal},
    convert, discard, move_receiver_below_value, parameter_slots, slots, type_offset,
};

enum Receiver {
    Implicit,
    This,
    Super(TypeId),
    InterfaceSuper(Class),
    Type(Class),
    Value(Class, Value),
    Array(Value),
}

#[derive(Clone, Copy)]
enum Destination {
    Inlined,
    Local(u16),
    Static(u16),
    Instance(u16),
    BridgedField {
        read: u16,
        write: Option<u16>,
        instance: bool,
    },
    Array,
}

impl Destination {
    fn read(self, code: &mut Code, descriptor: &str) -> Result<()> {
        let width = slots(descriptor);
        match self {
            Self::Inlined => Ok(()),
            Self::Local(slot) => code.local(0x15 + type_offset(descriptor), slot, 0, width),
            Self::Static(field) => code.indexed(0xb2, field, 0, width),
            Self::Instance(field) => code.indexed(0xb4, field, 1, width),
            Self::BridgedField { read, instance, .. } => {
                code.indexed(0xb8, read, u16::from(instance), width)
            }
            Self::Array => code.op(&[array_load_opcode(descriptor)], 2, width),
        }
    }

    fn write(self, code: &mut Code, descriptor: &str) -> Result<()> {
        let width = slots(descriptor);
        match self {
            Self::Inlined => bail!("assignment to a constant field"),
            Self::Local(slot) => code.local(0x36 + type_offset(descriptor), slot, width, 0),
            Self::Static(field) => code.indexed(0xb3, field, width, 0),
            Self::Instance(field) => code.indexed(0xb5, field, width + 1, 0),
            Self::BridgedField {
                write, instance, ..
            } => {
                let write = write.context("missing private field setter")?;
                code.indexed(0xb8, write, width + u16::from(instance), 0)
            }
            Self::Array => code.op(&[array_load_opcode(descriptor) + 0x21], width + 2, 0),
        }
    }

    fn duplicate_address(self, code: &mut Code) -> Result<()> {
        match self {
            Self::Instance(_) | Self::BridgedField { instance: true, .. } => code.op(&[0x59], 1, 2),
            Self::Array => code.op(&[0x5c], 2, 4),
            _ => Ok(()),
        }
    }

    fn duplicate_value(self, code: &mut Code, width: u16) -> Result<()> {
        let receiver = match self {
            Self::Instance(_) | Self::BridgedField { instance: true, .. } => 1,
            Self::Array => 2,
            _ => 0,
        };
        let dup = if width == 1 { 0x59 } else { 0x5c };
        code.op(
            &[dup + receiver as u8],
            width + receiver,
            2 * width + receiver,
        )
    }
}

struct Place {
    address: Code,
    address_stack: Vec<VerificationType>,
    destination: Destination,
    descriptor: String,
    is_final: bool,
    generic_type: Option<GenericType>,
    load_cast: Option<u16>,
    local_name: Option<String>,
    initializing_field: Option<String>,
}

impl Place {
    fn load(mut self) -> Result<Value> {
        self.destination.read(&mut self.address, &self.descriptor)?;
        if let Some(class) = self.load_cast {
            self.address.indexed(0xc0, class, 1, 1)?;
        }
        Ok(Value {
            generic_type: self.generic_type,
            descriptor: self.descriptor,
            code: self.address,
        })
    }

    fn store(mut self, value: Value) -> Result<Value> {
        ensure!(
            self.local_name.is_some() || self.initializing_field.is_some() || !self.is_final,
            "assignment to a final variable"
        );
        if self.initializing_field.is_some() && matches!(self.destination, Destination::Instance(_))
        {
            // The receiver is this. Keep the operand stack empty while
            // evaluating a field initializer with its own exception handlers.
            let mut code = value.code;
            code.append(self.address)?;
            move_receiver_below_value(&mut code, slots(&self.descriptor))?;
            self.address = code;
        } else {
            self.address
                .append_with_stack(value.code, &self.address_stack)?;
        }
        self.destination
            .duplicate_value(&mut self.address, slots(&self.descriptor))?;
        self.destination
            .write(&mut self.address, &self.descriptor)?;
        Ok(Value {
            generic_type: self.generic_type,
            descriptor: self.descriptor,
            code: self.address,
        })
    }

    fn update(
        mut self,
        operator: Symbol,
        mut right: Value,
        postfix: bool,
        emitter: &mut BodyEmitter<'_, '_, '_>,
    ) -> Result<Value> {
        ensure!(!self.is_final, "assignment to a final variable");
        self.destination.duplicate_address(&mut self.address)?;
        let width = slots(&self.descriptor);
        self.destination.read(&mut self.address, &self.descriptor)?;
        if let Some(class) = self.load_cast {
            self.address.indexed(0xc0, class, 1, 1)?;
        }
        if postfix {
            // Postfix returns the original reference, even for Long and Double.
            self.destination.duplicate_value(&mut self.address, width)?;
            self.address_stack
                .insert(0, emitter.verification_type(&self.descriptor)?);
        }
        let mut left = Value {
            generic_type: None,
            descriptor: self.descriptor.clone(),
            code: self.address,
        };
        let mut result = if operator == Symbol::Plus && concat::is_concatenation(&left, &right) {
            ensure!(
                emitter
                    .class
                    .resolver
                    .assignment_conversion(emitter.class.source, concat::STRING, &self.descriptor,)
                    .is_some(),
                "cannot assign a string concatenation to JVM type {:?}",
                self.descriptor
            );
            let mut result = concat::emit(
                emitter.pool,
                emitter.class.release,
                vec![left, right],
                self.address_stack,
            )?;
            emitter.check_generic_assignment(&result, self.generic_type.as_ref())?;
            result.descriptor = self.descriptor.clone();
            result.generic_type = self.generic_type;
            result
        } else {
            let update = matches!(operator, Symbol::Increment | Symbol::Decrement);
            let operation = match operator {
                Symbol::Increment => Symbol::Plus,
                Symbol::Decrement => Symbol::Minus,
                other => other,
            };
            emitter.unbox_operand(&mut left)?;
            emitter.unbox_operand(&mut right)?;
            let primitive = left.descriptor.clone();
            let mut result = binary(operation, left, right, self.address_stack)?;
            // ++ and -- allow narrowing before boxing (e.g. Byte). Compound
            // assignment to a wrapper requires the promoted type to match.
            if (update || primitive == self.descriptor) && result.descriptor != primitive {
                numeric_cast(&mut result, &primitive)?;
            }
            if primitive != self.descriptor {
                emitter.assignment_conversion(&mut result, &self.descriptor)?;
            }
            result
        };
        if !postfix {
            self.destination.duplicate_value(&mut result.code, width)?;
        }
        self.destination.write(&mut result.code, &self.descriptor)?;
        Ok(result)
    }
}

impl BodyEmitter<'_, '_, '_> {
    pub(super) fn unbox_operand(&mut self, value: &mut Value) -> Result<()> {
        if let Some(&(primitive, _, _)) = WRAPPERS
            .iter()
            .find(|&&(_, reference, _)| value.descriptor == reference)
        {
            self.convert_value(value, primitive, InvocationConversion::Unbox)?;
            value.generic_type = None;
        }
        Ok(())
    }

    pub(super) fn load_resource_access(
        &mut self,
        get: &dyn BodySyntax,
        id: ExprId,
    ) -> Result<Value> {
        let place = self.place(get, &get.expression(id).kind, true)?;
        if let Some(name) = &place.local_name {
            let local = &self.locals[name];
            ensure!(
                local.usage.get() != super::LocalUse::Written,
                "resource {name} must be final or effectively final"
            );
            if local.usage.get() == super::LocalUse::Initial {
                local.usage.set(super::LocalUse::Resource);
            }
        } else {
            ensure!(place.is_final, "resource field must be final");
        }
        place.load()
    }

    pub(super) fn probe_method_reference(
        &mut self,
        get: &dyn BodySyntax,
        kind: &ExprKind,
    ) -> Result<()> {
        self.prepare_reference(get, kind)?;
        Ok(())
    }

    pub(super) fn expression(&mut self, get: &dyn BodySyntax, id: ExprId) -> Result<Value> {
        self.targeted_expression(get, id, None)
    }

    pub(super) fn targeted_expression(
        &mut self,
        get: &dyn BodySyntax,
        id: ExprId,
        target_type: Option<&InvocationTypeArgument>,
    ) -> Result<Value> {
        self.expression_context(get, id, target_type, None).map(|(value, _)| value)
    }

    // A cast or a statement (unlike an assignment target) fixes the return
    // descriptor of a signature-polymorphic invocation, ignoring parentheses.
    pub(super) fn expression_context(
        &mut self,
        get: &dyn BodySyntax,
        mut id: ExprId,
        target_type: Option<&InvocationTypeArgument>,
        call_result: Option<&str>,
    ) -> Result<(Value, bool)> {
        while let ExprKind::Parenthesized(inner) = get.expression(id).kind {
            id = inner;
        }
        let expression = get.expression(id);
        ensure!(
            self.expression_depth < 256,
            "expression too deeply nested at {:?}",
            expression.span
        );
        self.expression_depth += 1;
        let result = if let ExprKind::Call { target, type_arguments, arguments } = &expression.kind {
            self.compile_invocation(get, *target, type_arguments, arguments, target_type, call_result)
        } else if super::control::branching_expression(get, id) {
            self.expression_fragment(|emitter| emitter.emit_boolean(get, id))
                .map(|(code, ())| (Value {
                    descriptor: "Z".into(),
                    generic_type: None,
                    code,
                }, false))
        } else {
            self.expression_inner(get, id, target_type).map(|value| (value, false))
        };
        self.expression_depth -= 1;
        let (mut value, polymorphic) = result?;
        if self.class.positions.is_some() {
            use super::super::ranges::{ASSIGNMENT, CREATE, INVOKE};
            let flags = match expression.kind {
                ExprKind::Assign { .. } => ASSIGNMENT,
                ExprKind::Call { .. } => INVOKE,
                ExprKind::NewArray { .. } | ExprKind::NewObject { .. } => CREATE,
                _ => return Ok((value, polymorphic)),
            };
            let end = value.code.position();
            value.code.mark_range(self.class.positions, expression.span, 0..end, flags);
        }
        Ok((value, polymorphic))
    }

    fn expression_inner(
        &mut self,
        get: &dyn BodySyntax,
        id: ExprId,
        target_type: Option<&InvocationTypeArgument>,
    ) -> Result<Value> {
        let kind = &get.expression(id).kind;
        match kind {
            ExprKind::Switch { selector, arms } => {
                let (code, (descriptor, generic_type)) = self.expression_fragment(|emitter| {
                    let target = target_type.map_or(("", None), |t| (t.erasure.as_str(), Some(&t.ty)));
                    emitter.switch(get, *selector, arms, Some(target))?;
                    if let Some(ty) = target_type {
                        Ok((ty.erasure.clone(), Some(ty.ty.clone())))
                    } else {
                        emitter.flow.inferred_switch.take().context("switch has no result")
                    }
                })?;
                Ok(Value { code, descriptor, generic_type })
            }
            ExprKind::Literal(literal) => self.literal(literal),
            ExprKind::ClassLiteral(ty) => self.class_literal(ty),
            ExprKind::Conditional {
                condition,
                then_value,
                else_value,
            } => self.conditional_value(
                get,
                [*condition, *then_value, *else_value],
                target_type,
                None,
            ),
            ExprKind::This(None) => self.lexical_this(self.class.owner),
            ExprKind::This(Some(qualifier)) => {
                let Class::Source(owner) = self.named_receiver_type(get, *qualifier)? else {
                    bail!("qualified this requires a lexically enclosing type");
                };
                self.lexical_this(owner)
            }
            ExprKind::Name(_) | ExprKind::Index { .. } => self.place(get, kind, true)?.load(),
            ExprKind::Select { receiver, field } => match self.receiver(get, *receiver)? {
                Receiver::Array(mut value) if field.text == "length" => {
                    value.code.op(&[0xbe], 1, 1)?;
                    value.descriptor = "I".into();
                    value.generic_type = None;
                    Ok(value)
                }
                receiver => self.field_place(receiver, &field.text, true)?.load(),
            },
            ExprKind::Assign {
                operator: Symbol::Assign,
                target,
                value,
            } => {
                let place = self.place(get, &get.expression(*target).kind, false)?;
                let value = if let Some(name) = &place.initializing_field {
                    let (code, ()) = self.expression_fragment(|emitter| {
                        emitter.append_assignment_expression(
                            get,
                            *value,
                            &place.descriptor,
                            place.generic_type.as_ref(),
                        )
                    })?;
                    self.assign_final(name)?;
                    Value {
                        descriptor: place.descriptor.clone(),
                        code,
                        generic_type: place.generic_type.clone(),
                    }
                } else {
                    self.assignment_value(
                        get,
                        *value,
                        &place.descriptor,
                        place.generic_type.as_ref(),
                    )?
                };
                self.assign_local(place.local_name.as_deref(), false)?;
                place.store(value)
            }
            ExprKind::Assign {
                operator,
                target,
                value,
            } => {
                let operator =
                    compound_operator(*operator).context("unsupported assignment operator")?;
                let place = self.place(get, &get.expression(*target).kind, true)?;
                let right = self.expression(get, *value)?;
                self.assign_local(place.local_name.as_deref(), true)?;
                place.update(operator, right, false, self)
            }
            ExprKind::Prefix {
                operator: operator @ (Symbol::Increment | Symbol::Decrement),
                operand,
            }
            | ExprKind::Postfix {
                operator: operator @ (Symbol::Increment | Symbol::Decrement),
                operand,
            } => {
                let place = self.place(get, &get.expression(*operand).kind, true)?;
                self.assign_local(place.local_name.as_deref(), true)?;
                let one = self.integer(1, "I")?;
                place.update(
                    *operator,
                    one,
                    matches!(kind, ExprKind::Postfix { .. }),
                    self,
                )
            }
            ExprKind::Prefix { operator, operand } => {
                if *operator == Symbol::Minus
                    && let ExprKind::Literal(Literal::Number(number)) =
                        &get.expression(*operand).kind
                    && let Some(constant) = integer_literal(number, true)
                {
                    return self.load_constant(&constant);
                }
                let mut value = self.expression(get, *operand)?;
                self.unbox_operand(&mut value)?;
                unary(*operator, value)
            }
            ExprKind::Cast {
                ty,
                bounds,
                operand,
            } => self.cast_expression(get, ty, bounds, *operand, target_type),
            ExprKind::InstanceOf {
                operand,
                test: InstanceOf::Type(ty),
            } => {
                let mut value = self.expression(get, *operand)?;
                let (descriptor, _) = self.annotated_type(ty, 0)?;
                ensure!(
                    self.class.resolver.testing_conversion(
                        self.class.source,
                        &value.descriptor,
                        &descriptor
                    ),
                    "instanceof type {descriptor} is incompatible with {}",
                    value.descriptor
                );
                let class = self.pattern_class_index(&descriptor)?;
                let annotations =
                    self.expression_type_annotations(ty, TypeAnnotationTarget::InstanceOf(0))?;
                value
                    .code
                    .add_type_annotations(annotations, value.code.position());
                value.code.indexed(0xc1, class, 1, 1)?;
                value.descriptor = "Z".into();
                Ok(value)
            }
            ExprKind::Binary {
                operator: Symbol::Plus,
                left,
                right,
            } => self.addition(get, *left, *right),
            ExprKind::Binary {
                operator,
                left,
                right,
            } => {
                let mut left = self.expression(get, *left)?;
                let mut right = self.expression(get, *right)?;
                self.unbox_operand(&mut left)?;
                self.unbox_operand(&mut right)?;
                binary(*operator, left, right, Vec::new())
            }
            ExprKind::MethodReference { .. } => self.compile_reference(get, kind, target_type),
            ExprKind::Lambda { parameters, body } => {
                let target =
                    target_type.context("lambda requires a target functional interface")?;
                let lambda = lambdas::Lambda::new(self, get, parameters, body, get.expression(id).span.start);
                let bound = lambda.bind(self, target)?;
                lambda.emit(self, &bound)
            }
            ExprKind::NewArray {
                element,
                dimensions,
                initializer,
            } => self.new_array(get, element, dimensions, *initializer),
            ExprKind::NewObject { .. } => self.compile_creation(get, kind, target_type),
            _ => bail!("unsupported expression {kind:?}"),
        }
    }

    fn receiver(&mut self, get: &dyn BodySyntax, id: ExprId) -> Result<Receiver> {
        let mut core = id;
        if self.class.release.release() >= 11 {
            while let ExprKind::Parenthesized(inner) = get.expression(core).kind {
                core = inner;
            }
        }
        if matches!(get.expression(core).kind, ExprKind::This(None)) {
            ensure!(
                !self.static_context && !self.before_super,
                "this is unavailable in this context"
            );
            return Ok(Receiver::This);
        }
        if let ExprKind::Super(qualifier) = get.expression(id).kind {
            ensure!(
                !self.static_context && !self.before_super,
                "super is unavailable in this context"
            );
            let Some(qualifier) = qualifier else {
                return Ok(Receiver::Super(self.class.owner));
            };
            let class = self.named_receiver_type(get, qualifier)?;
            return if self.class.resolver.is_interface_class(class) {
                Ok(Receiver::InterfaceSuper(class))
            } else if let Class::Source(owner) = class {
                Ok(Receiver::Super(owner))
            } else {
                bail!(
                    "qualified super requires a lexically enclosing class or a direct superinterface"
                );
            };
        }
        if let Some(class) = self.class.resolver.field_type_qualifier(
            self.class.owner,
            self.static_context,
            id,
            |id| get.expression(id),
            |name| {
                self.locals.contains_key(name)
                    || self.capture_constant(name).is_some()
                    || self
                        .lambda_scope
                        .as_ref()
                        .is_some_and(|scope| scope.enclosing_names.contains(name))
            },
        ) {
            return Ok(Receiver::Type(class));
        }

        let mut value = self.expression(get, id)?;
        if value.descriptor.starts_with('[') {
            return Ok(Receiver::Array(value));
        }
        let class = self.reference_class(&value)?;
        self.resolve_receiver_bound(&mut value)?;
        Ok(Receiver::Value(class, value))
    }

    // Explicit member access and the implicit iterator() call in enhanced
    // for both use the parameterized bound, not the erased receiver type.
    pub(super) fn resolve_receiver_bound(&self, value: &mut Value) -> Result<()> {
        let mut parameters = self.type_scope().parameters;
        let mut seen = std::collections::HashSet::new();
        while let Some(GenericType::Variable(name)) = &value.generic_type {
            if !parameters.iter().any(|p| p.name.text == *name) {
                parameters = &[];
            }
            if !seen.insert((name.clone(), parameters.is_empty())) {
                break;
            }
            let mut bounds = self.class.resolver.declared_bounds(
                self.class.owner,
                parameters,
                value.generic_type.as_ref(),
            )?;
            if bounds.len() > 1 {
                value.generic_type = Some(GenericType::Intersection(bounds));
            } else if let Some(bound) = bounds.pop() {
                value.generic_type = Some(bound);
            } else {
                break;
            }
        }
        Ok(())
    }

    fn named_receiver_type(&self, get: &dyn BodySyntax, mut cursor: ExprId) -> Result<Class> {
        let mut names = Vec::new();
        while let ExprKind::Select { receiver, field } = &get.expression(cursor).kind {
            names.push(field.text.as_str());
            cursor = *receiver;
        }
        let ExprKind::Name(name) = &get.expression(cursor).kind else {
            bail!("qualified this or super requires a type name");
        };
        names.push(&name.text);
        names.reverse();
        self.class
            .class_named(&names, name.span.start)
            .ok_or_else(|| anyhow::anyhow!("cannot resolve type {}", names.join(".")))
    }

    pub(super) fn reference_class(&self, value: &Value) -> Result<Class> {
        value
            .descriptor
            .strip_prefix('L')
            .and_then(|name| name.strip_suffix(';'))
            .and_then(|name| {
                self.class
                    .resolver
                    .class_from_descriptor(self.class.source, name)
            })
            .with_context(|| {
                format!(
                    "unsupported member receiver of JVM type {:?}",
                    value.descriptor
                )
            })
    }

    fn qualifier(&self, receiver: &Receiver) -> Result<MemberQualifier> {
        Ok(match receiver {
            Receiver::Implicit => MemberQualifier::Simple {
                static_context: self.static_context,
            },
            &Receiver::Super(owner) => MemberQualifier::Super(owner),
            &Receiver::InterfaceSuper(interface) => MemberQualifier::InterfaceSuper(interface),
            Receiver::This => MemberQualifier::Expression(Class::Source(self.class.owner)),
            &Receiver::Type(class) => MemberQualifier::Type(class),
            &Receiver::Value(class, _) => MemberQualifier::Expression(class),
            Receiver::Array(_) => bail!("unsupported array member"),
        })
    }

    fn receiver_code(
        &mut self,
        receiver: Receiver,
        instance: bool,
        qualifier: Class,
    ) -> Result<Code> {
        let mut code = Code::default();
        match receiver {
            Receiver::Value(_, value) => {
                let cast = if instance {
                    self.intersection_receiver_cast(&value, qualifier)
                } else {
                    None
                };
                code = value.code;
                if let Some(target) = cast {
                    let class = self.pattern_class_index(&target)?;
                    code.indexed(0xc0, class, 1, 1)?;
                } else if !instance {
                    discard(&mut code, &value.descriptor)?;
                }
            }
            Receiver::Implicit if instance => {
                let owner = self
                    .lexical_receiver(qualifier)
                    .context("no enclosing instance for member access")?;
                code = self.lexical_this(owner)?.code;
            }
            Receiver::This | Receiver::InterfaceSuper(_) if instance => {
                code = self.lexical_this(self.class.owner)?.code
            }
            Receiver::Super(owner) if instance => code = self.lexical_this(owner)?.code,
            Receiver::Type(_) if instance => bail!("instance member requires a receiver"),
            _ => {}
        }
        Ok(code)
    }

    fn receiver_verification_type(
        &mut self,
        receiver: &Receiver,
        qualifier: Class,
    ) -> Result<VerificationType> {
        let owner = match receiver {
            Receiver::Value(_, value) => {
                return if let Some(target) = self.intersection_receiver_cast(value, qualifier) {
                    self.verification_type(&target)
                } else {
                    self.verification_type(&value.descriptor)
                };
            }
            Receiver::Super(outer) => *outer,
            Receiver::Implicit => self
                .lexical_receiver(qualifier)
                .context("missing enclosing instance")?,
            _ => self.class.owner,
        };
        Ok(VerificationType::Object(
            self.pool
                .class(&self.class.internal_name(Class::Source(owner)))?,
        ))
    }

    fn intersection_receiver_cast(&self, value: &Value, qualifier: Class) -> Option<String> {
        if !matches!(value.generic_type, Some(GenericType::Intersection(_))) {
            return None;
        }
        let target = format!("L{};", self.class.internal_name(qualifier));
        self.intersection_verifier_cast(value, &target)
            .then_some(target)
    }

    fn place(&mut self, get: &dyn BodySyntax, kind: &ExprKind, read: bool) -> Result<Place> {
        let (receiver, name) = match kind {
            ExprKind::Name(name) => {
                if let Some(local) = self.locals.get(&name.text) {
                    ensure!(
                        !read || local.assignment.definitely_assigned(),
                        "local variable {} may not have been initialized",
                        name.text
                    );
                    ensure!(
                        !local.descriptor.is_empty(),
                        "cannot reference var {} in its initializer",
                        name.text
                    );
                    if let Some(scope) = &mut self.lambda_scope
                        && scope.enclosing_names.contains(&name.text)
                    {
                        scope.captures.insert(name.text.clone());
                    }
                    return Ok(Place {
                        address: Code::default(),
                        address_stack: Vec::new(),
                        destination: Destination::Local(local.slot),
                        descriptor: local.descriptor.clone(),
                        is_final: local.is_final,
                        generic_type: local.generic_type.clone(),
                        load_cast: None,
                        local_name: Some(name.text.clone()),
                        initializing_field: None,
                    });
                }
                if let Some(value) = self.named_capture(&name.text)? {
                    return Ok(Place {
                        address: value.code,
                        address_stack: Vec::new(),
                        destination: Destination::Inlined,
                        descriptor: value.descriptor,
                        is_final: true,
                        generic_type: value.generic_type,
                        load_cast: None,
                        local_name: None,
                        initializing_field: None,
                    });
                }
                return self.field_place(Receiver::Implicit, &name.text, read)
                    .context(super::super::NamePosition(name.span.start));
            }
            ExprKind::Select { receiver, field } => (self.receiver(get, *receiver)?, &field.text),
            ExprKind::Index { array, index } => {
                let mut array = self.expression(get, *array)?;
                let index = self.expression(get, *index)?;
                let descriptor = array
                    .descriptor
                    .strip_prefix('[')
                    .context("indexed expression must be an array")?
                    .to_owned();
                ensure!(
                    matches!(index.descriptor.as_str(), "B" | "C" | "S" | "I"),
                    "array index must promote to int"
                );
                let array_type = self.verification_type(&array.descriptor)?;
                array.code.append_with_stack(index.code, &[array_type])?;
                return Ok(Place {
                    address: array.code,
                    address_stack: vec![array_type, VerificationType::Integer],
                    destination: Destination::Array,
                    descriptor,
                    is_final: false,
                    generic_type: match array.generic_type {
                        Some(GenericType::Array(component)) => Some(*component),
                        _ => None,
                    },
                    load_cast: None,
                    local_name: None,
                    initializing_field: None,
                });
            }
            ExprKind::Parenthesized(id) => return self.place(get, &get.expression(*id).kind, read),
            _ => bail!("unsupported variable expression"),
        };
        self.field_place(receiver, name, read)
    }

    fn field_place(&mut self, receiver: Receiver, name: &str, read: bool) -> Result<Place> {
        let resolver = self.class.resolver;
        let binding = match &receiver {
            Receiver::Value(
                _,
                Value {
                    generic_type: Some(GenericType::Intersection(bounds)),
                    ..
                },
            ) => resolver.resolve_intersection_field(self.class.owner, bounds, name),
            _ => resolver.resolve_field(self.class.owner, self.qualifier(&receiver)?, name),
        }
        .map_err(|error| anyhow::anyhow!("cannot bind field {name}: {error:?}"))?;
        let field_static = binding.access & STATIC != 0;
        let instance = !field_static;
        let own_field = binding.field.declaring_class == Class::Source(self.class.owner);
        let direct = matches!(receiver, Receiver::Implicit | Receiver::This);
        let tracked = own_field && direct && self.final_fields.contains_key(name);
        let constant =
            self.class
                .resolver
                .field_constant(binding.field, binding.access, &binding.descriptor);
        if own_field {
            if read
                && matches!(receiver, Receiver::Implicit)
                && let Some(initializer) = self.initializer_position
            {
                ensure!(
                    !binding.is_forward_reference(
                        self.class.owner,
                        self.static_context,
                        initializer
                    ),
                    "illegal forward or self reference to field {name}"
                );
            }
            ensure!(
                !self.pending_enum_constants.contains(name),
                "illegal forward reference to enum constant {name}"
            );
            ensure!(
                instance || !self.enum_constructing || constant.is_some(),
                "cannot reference enum static field {name} during construction"
            );
            ensure!(
                !read || !tracked || self.final_fields[name].assignment.definitely_assigned(),
                "final field {name} may not have been initialized"
            );
        }
        if read && let Some(constant) = constant {
            let check_receiver = matches!(receiver, Receiver::This | Receiver::Value(..));
            let mut address = self.receiver_code(receiver, instance, binding.qualifying_class)?;
            if instance {
                if check_receiver {
                    if self.class.release == crate::java::JavaVersion::Java8 {
                        let check = self.pool.member(
                            10,
                            "java/lang/Object",
                            "getClass",
                            "()Ljava/lang/Class;",
                        )?;
                        address.indexed(0xb6, check, 1, 1)?;
                    } else {
                        let check = self.pool.member(
                            10,
                            "java/util/Objects",
                            "requireNonNull",
                            "(Ljava/lang/Object;)Ljava/lang/Object;",
                        )?;
                        address.indexed(0xb8, check, 1, 1)?;
                    }
                }
                address.op(&[0x57], 1, 0)?;
            }
            address.append(self.load_constant(&constant)?.code)?;
            return Ok(Place {
                address,
                address_stack: Vec::new(),
                destination: Destination::Inlined,
                descriptor: binding.descriptor,
                is_final: true,
                generic_type: None,
                load_cast: None,
                local_name: None,
                initializing_field: None,
            });
        }
        let owner = binding.field.declaring_class;
        let cross_package_protected = self.cross_package_protected(owner, binding.access);
        let accessor = |kind| {
            if let Receiver::Super(outer) = receiver
                && outer != self.class.owner
                && cross_package_protected
            {
                self.class
                    .superclass_accessor(
                        outer,
                        binding.qualifying_class,
                        binding.access,
                        kind,
                        name,
                        &binding.descriptor,
                    )
                    .map(Some)
            } else {
                self.class
                    .private_accessor(owner, binding.access, kind, name, &binding.descriptor)
            }
        };
        let destination = if let Some(read) = accessor(Access::FieldRead)? {
            let class = self.class.internal_name(read.owner);
            let read = self.pool.member(10, &class, &read.name, &read.descriptor)?;
            let write = if binding.access & FINAL == 0 {
                accessor(Access::FieldWrite)?
                    .map(|accessor| {
                        self.pool
                            .member(10, &class, &accessor.name, &accessor.descriptor)
                    })
                    .transpose()?
            } else {
                None
            };
            Destination::BridgedField {
                read,
                write,
                instance,
            }
        } else {
            let field = self.pool.member(
                9,
                &self.class.internal_name(binding.qualifying_class),
                name,
                &binding.descriptor,
            )?;
            if instance {
                Destination::Instance(field)
            } else {
                Destination::Static(field)
            }
        };
        let declared_type = self
            .class
            .resolver
            .field_generic_type(binding.field, name)?;
        let generic_type = self.member_type(
            &receiver,
            binding.qualifying_class,
            binding.field.declaring_class,
            declared_type,
        )?;
        let descriptor = generic_type
            .as_ref()
            .and_then(GenericType::descriptor)
            .unwrap_or_else(|| binding.descriptor.clone());
        let load_cast = (descriptor != binding.descriptor)
            .then(|| self.pattern_class_index(&descriptor))
            .transpose()?;
        let address_stack = if instance {
            vec![self.receiver_verification_type(&receiver, binding.qualifying_class)?]
        } else {
            Vec::new()
        };
        Ok(Place {
            address: self.receiver_code(receiver, instance, binding.qualifying_class)?,
            address_stack,
            destination,
            descriptor,
            is_final: binding.access & FINAL != 0,
            generic_type,
            load_cast,
            local_name: None,
            initializing_field: (tracked && self.initializing_finals && !self.compact_record)
                .then(|| name.to_owned()),
        })
    }

    fn cross_package_protected(&self, declaring: Class, access: u16) -> bool {
        access & PROTECTED != 0
            && !self
                .class
                .resolver
                .same_runtime_package(Class::Source(self.class.owner), declaring)
    }

    fn emit_invocation(
        &mut self,
        receiver: Receiver,
        name: &str,
        mut arguments: Vec<Value>,
        binding: MethodBinding,
        result_type: InvocationValue,
        capture: Option<Code>,
        annotations: TypeAnnotations,
    ) -> Result<Value> {
        self.record_method_exceptions(&binding)?;
        let declared = if binding.instantiation.is_none() {
            self.class
                .resolver
                .method_generic_signature(binding.method)?
        } else {
            None
        };
        if let Some(declared) = &declared {
            let varargs = (binding.phase == InvocationPhase::VariableArity)
                .then(|| declared.formals.split_last())
                .flatten();
            for (index, value) in arguments.iter().enumerate() {
                let formal = match varargs {
                    Some((GenericType::Array(component), fixed)) if index >= fixed.len() => {
                        Some(component.as_ref())
                    }
                    _ => declared.formals.get(index),
                };
                if let Some(formal) = formal {
                    let ty = self.member_type(
                        &receiver,
                        binding.qualifying_class,
                        binding.method.declaring_class,
                        Some(formal.clone()),
                    )?;
                    self.check_generic_assignment(value, ty.as_ref())?;
                    if let Some(descriptor) = ty.as_ref().and_then(GenericType::descriptor) {
                        ensure!(
                            self.class
                                .resolver
                                .assignment_conversion(
                                    self.class.source,
                                    &value.descriptor,
                                    &descriptor
                                )
                                .is_some()
                                || self.class.resolver.intersection_widens(
                                    self.class.source,
                                    value.generic_type.as_ref(),
                                    &descriptor,
                                ),
                            "incompatible argument type {:?} for {name}, expected {descriptor}",
                            value.descriptor
                        );
                    }
                }
            }
        }
        let invocation_descriptor = binding
            .instantiation
            .as_ref()
            .map_or(binding.descriptor.as_str(), |instantiation| {
                instantiation.descriptor.as_str()
            });
        self.convert_arguments(
            &mut arguments,
            binding.phase,
            invocation_descriptor,
            &binding.argument_conversions,
        )?;
        let instance = binding.access & STATIC == 0;
        let special = instance
            && (matches!(receiver, Receiver::Super(_) | Receiver::InterfaceSuper(_))
                || binding.access & PRIVATE != 0
                    && binding.method.declaring_class == Class::Source(self.class.owner));
        let owner = if binding.access & PRIVATE != 0 {
            binding.method.declaring_class
        } else {
            binding.qualifying_class
        };
        let mut accessor = self.class.private_accessor(
            owner,
            binding.access,
            Access::Method,
            name,
            &binding.descriptor,
        )?;
        if accessor.is_none()
            && let Receiver::Super(outer) = receiver
            && outer != self.class.owner
            && (instance
                || self.cross_package_protected(binding.method.declaring_class, binding.access))
        {
            accessor = Some(self.class.superclass_accessor(
                outer,
                owner,
                binding.access,
                Access::Method,
                name,
                &binding.descriptor,
            )?);
        }
        let owner = accessor.as_ref().map_or(owner, |accessor| accessor.owner);
        let interface = self.class.resolver.is_interface_class(owner);
        let (name, symbol) = accessor
            .as_ref()
            .map_or((name, binding.descriptor.as_str()), |accessor| {
                (accessor.name.as_str(), accessor.descriptor.as_str())
            });
        let method = self.pool.member(
            if interface { 11 } else { 10 },
            &self.class.internal_name(owner),
            name,
            symbol,
        )?;
        let prefix = if instance && arguments.iter().any(|argument| argument.code.has_frames()) {
            vec![self.receiver_verification_type(&receiver, binding.qualifying_class)?]
        } else {
            Vec::new()
        };
        let mut code = match capture {
            Some(mut code) => {
                if instance
                    && let Receiver::Value(_, value) = &receiver
                    && let Some(target) =
                        self.intersection_receiver_cast(value, binding.qualifying_class)
                {
                    let class = self.pattern_class_index(&target)?;
                    code.indexed(0xc0, class, 1, 1)?;
                }
                code
            }
            None => self.receiver_code(receiver, instance, binding.qualifying_class)?,
        };
        append_arguments(self.pool, &mut code, arguments, prefix)?;
        let (_, result) = method_signature(&binding.descriptor).context("invalid method result")?;
        let popped = parameter_slots(&binding.descriptor)? + u16::from(instance);
        ensure!(
            popped <= 255,
            "method invocation exceeds 255 argument slots"
        );
        let pushed = slots(result);
        if accessor.is_some() {
            code.indexed(0xb8, method, popped, pushed)?;
        } else if !instance || special || !interface {
            let opcode = match (instance, special) {
                (false, _) => 0xb8,
                (true, true) => 0xb7,
                (true, false) => 0xb6,
            };
            code.indexed(opcode, method, popped, pushed)?;
        } else {
            let [high, low] = method.to_be_bytes();
            code.op(&[0xb9, high, low, popped as u8, 0], popped, pushed)?;
        }
        let InvocationValue {
            descriptor,
            generic_type,
        } = result_type;
        // Match javac's anchor for an erased result cast or the start of an ordinary call.
        let annotation_offset = if descriptor != result {
            let offset = code.position();
            let class = self.pattern_class_index(&descriptor)?;
            code.indexed(0xc0, class, 1, 1)?;
            offset
        } else {
            0
        };
        code.add_type_annotations(annotations, annotation_offset);
        Ok(Value {
            generic_type,
            descriptor,
            code,
        })
    }

    fn invocation_result(
        &self,
        receiver: &Receiver,
        method: &MethodBinding,
        declared_result: Option<GenericType>,
    ) -> Result<InvocationValue> {
        if let Some(instantiation) = &method.instantiation {
            let (_, result) = method_signature(&instantiation.descriptor)
                .context("invalid instantiation descriptor")?;
            return Ok(InvocationValue {
                descriptor: result.into(),
                generic_type: instantiation.result.clone(),
            });
        }
        let generic_type = self.member_type(
            receiver,
            method.qualifying_class,
            method.method.declaring_class,
            declared_result,
        )?;
        let (_, erased) = method_signature(&method.descriptor).context("invalid method result")?;
        Ok(InvocationValue {
            descriptor: generic_type
                .as_ref()
                .and_then(GenericType::descriptor)
                .unwrap_or_else(|| erased.to_owned()),
            generic_type,
        })
    }

    fn member_type(
        &self,
        receiver: &Receiver,
        qualifier: Class,
        owner: Class,
        ty: Option<GenericType>,
    ) -> Result<Option<GenericType>> {
        let Some(ty) = ty else {
            return Ok(None);
        };
        match receiver {
            Receiver::Value(class, value) => {
                let resolver = self.class.resolver;
                let (class, receiver_type) = resolver.intersection_member_bound(
                    self.class.source,
                    (*class, value.generic_type.as_ref()),
                    owner,
                );
                resolver.specialize_member_type(class, receiver_type, owner, ty)
            }
            Receiver::This
            | Receiver::Implicit
            | Receiver::Super(_)
            | Receiver::InterfaceSuper(_)
                if !self.static_context =>
            {
                let context = match receiver {
                    Receiver::Implicit => self.lexical_receiver(qualifier).unwrap_or(self.class.owner),
                    Receiver::Super(outer) => *outer,
                    _ => self.class.owner,
                };
                let class = Class::Source(context);
                let receiver = self.class.resolver.source_class_type(context);
                let specialized = self.class.resolver.specialize_member_type(
                    class,
                    Some(&receiver),
                    owner,
                    ty.clone(),
                )?;
                Ok(specialized.or_else(|| (class == owner).then_some(ty)))
            }
            _ => Ok(Some(ty)),
        }
    }

    fn emit_object(
        &mut self,
        class: Class,
        mut arguments: Vec<Value>,
        binding: &ConstructorBinding,
        generic_type: Option<GenericType>,
        (enclosing, captures): (Option<Code>, Vec<Value>),
        annotations: TypeAnnotations,
    ) -> Result<Value> {
        self.record_constructor_exceptions(binding)?;
        ensure!(
            !binding.enum_parameters,
            "enum constructors are reserved for enum constants"
        );
        self.convert_bound_constructor(&mut arguments, binding)?;
        arguments.extend(captures);
        let target = self.constructor_target(binding)?;
        let enclosing = enclosing
            .map(|code| -> Result<Value> {
                let (parameters, _) =
                    method_signature(&target.0).context("invalid constructor descriptor")?;
                Ok(Value {
                    code,
                    descriptor: parameters[0].into(),
                    generic_type: None,
                })
            })
            .transpose()?;
        self.allocate_object(
            class,
            target,
            arguments,
            enclosing.into_iter().collect(),
            annotations,
        )
        .map(|mut value| {
            value.generic_type = generic_type;
            value
        })
    }

    fn allocate_object(
        &mut self,
        class: Class,
        (descriptor, extra_arguments): (String, u16),
        arguments: Vec<Value>,
        enclosing: Vec<Value>,
        annotations: TypeAnnotations,
    ) -> Result<Value> {
        let name = self.class.internal_name(class);
        let class_index = self.pool.class(&name)?;
        let constructor = self.pool.member(10, &name, "<init>", &descriptor)?;
        let mut code = Code::default();
        let mut prefix = Vec::new();
        for value in enclosing {
            code.append_with_stack(value.code, &prefix)?;
            prefix.push(self.verification_type(&value.descriptor)?);
        }
        let allocation = code.position();
        code.add_type_annotations(annotations, allocation);
        code.indexed(0xbb, class_index, 0, 1)?;
        let instance = VerificationType::Uninitialized(allocation);
        match prefix.len() {
            0 => code.op(&[0x59], 1, 2)?,
            1 => code.op(&[0x5a, 0x5f], 2, 3)?,
            // [lexical, superclass, new] -> [new, new, lexical, superclass]
            2 => {
                code.op(&[0x5b], 3, 4)?;
                code.op(&[0x5b], 3, 4)?;
                code.op(&[0x57], 1, 0)?;
            }
            _ => unreachable!("a class creation has at most two enclosing instances"),
        }
        prefix.splice(0..0, [instance, instance]);
        append_arguments(self.pool, &mut code, arguments, prefix)?;
        for _ in 0..extra_arguments {
            code.op(&[0x01], 0, 1)?; // aconst_null
        }
        let popped = parameter_slots(&descriptor)? + 1;
        ensure!(
            popped <= 255,
            "constructor invocation exceeds 255 argument slots"
        );
        code.indexed(0xb7, constructor, popped, 0)?;
        Ok(Value {
            generic_type: None,
            descriptor: format!("L{name};"),
            code,
        })
    }

    pub(super) fn array_values(&mut self, descriptor: &str, values: Vec<Value>) -> Result<Value> {
        let element = descriptor
            .strip_prefix('[')
            .context("expected an array descriptor")?;
        let length = self.integer(i32::try_from(values.len())?, "I")?;
        let mut code = length.code;
        self.allocate_array(&mut code, element)?;
        for (index, value) in values.into_iter().enumerate() {
            code.op(&[0x59], 1, 2)?;
            code.append(self.integer(i32::try_from(index)?, "I")?.code)?;
            if value.code.has_frames() {
                let array = self.verification_type(descriptor)?;
                code.append_with_stack(value.code, &[array, array, VerificationType::Integer])?;
            } else {
                code.append(value.code)?;
            }
            Destination::Array.write(&mut code, element)?;
        }
        Ok(Value {
            generic_type: None,
            descriptor: descriptor.to_owned(),
            code,
        })
    }

    fn allocate_array(&mut self, code: &mut Code, element: &str) -> Result<()> {
        let primitive = match element {
            "Z" => Some(4),
            "C" => Some(5),
            "F" => Some(6),
            "D" => Some(7),
            "B" => Some(8),
            "S" => Some(9),
            "I" => Some(10),
            "J" => Some(11),
            _ => None,
        };
        if let Some(primitive) = primitive {
            code.op(&[0xbc, primitive], 1, 1)?;
        } else {
            let name = element
                .strip_prefix('L')
                .and_then(|name| name.strip_suffix(';'))
                .unwrap_or(element);
            let component = self.pool.class(name)?;
            code.indexed(0xbd, component, 1, 1)?;
        }
        Ok(())
    }

    fn new_array(
        &mut self,
        get: &dyn BodySyntax,
        element: &Type,
        dimensions: &[Dimension],
        initializer: Option<ExprId>,
    ) -> Result<Value> {
        let (descriptor, generic_type) = self.annotated_type(element, dimensions.len())?;
        let annotations = self.code_type_annotations(
            CodeTypeUse {
                ty: Some(element),
                declaration: None,
                resolved_class: None,
                target: TypeAnnotationTarget::New(0),
            },
            dimensions
                .iter()
                .map(|dimension| dimension.annotations.as_slice()),
        )?;
        ensure!(
            generic_type.as_ref().is_none_or(GenericType::is_reifiable),
            "generic array creation requires a reifiable element type"
        );
        if let Some(initializer) = initializer {
            let mut value =
                self.array_initializer(get, initializer, &descriptor, generic_type.as_ref())?;
            value.code.add_type_annotations(annotations, 0);
            value.generic_type = generic_type;
            return Ok(value);
        }
        let mut code = Code::default();
        code.add_type_annotations(annotations, 0);
        let mut sized = 0_u8;
        for size in dimensions.iter().map_while(|dimension| dimension.size) {
            let size = self.expression(get, size)?;
            ensure!(
                matches!(size.descriptor.as_str(), "B" | "C" | "S" | "I"),
                "array size must promote to int"
            );
            if size.code.has_frames() {
                code.append_with_stack(
                    size.code,
                    &vec![VerificationType::Integer; usize::from(sized)],
                )?;
            } else {
                code.append(size.code)?;
            }
            sized = sized.checked_add(1).context("too many array dimensions")?;
        }
        if sized == 1 {
            let element = descriptor
                .strip_prefix('[')
                .context("expected an array type")?;
            self.allocate_array(&mut code, element)?;
        } else {
            ensure!(sized != 0, "array creation requires a size or initializer");
            let class = self.pool.class(&descriptor)?;
            let [high, low] = class.to_be_bytes();
            code.op(&[0xc5, high, low, sized], u16::from(sized), 1)?; // multianewarray
        }
        Ok(Value {
            descriptor,
            code,
            generic_type,
        })
    }

    pub(super) fn array_initializer(
        &mut self,
        get: &dyn BodySyntax,
        id: ExprId,
        descriptor: &str,
        generic_type: Option<&GenericType>,
    ) -> Result<Value> {
        ensure!(
            generic_type.is_none_or(GenericType::is_reifiable),
            "generic array creation requires a reifiable element type"
        );
        let element = descriptor
            .strip_prefix('[')
            .context("array initializer requires an array type")?;
        let ExprKind::ArrayInitializer(expressions) = &get.expression(id).kind else {
            bail!("expected an array initializer");
        };
        let generic_element = match generic_type {
            Some(GenericType::Array(element)) => Some(element.as_ref()),
            _ => None,
        };
        let mut values = Vec::with_capacity(expressions.len());
        for &expression in expressions {
            let value = if matches!(
                get.expression(expression).kind,
                ExprKind::ArrayInitializer(_)
            ) {
                self.array_initializer(get, expression, element, generic_element)?
            } else if let Some(constant) = self
                .constant(get, expression)
                .and_then(|value| value.assigned_to(element))
            {
                self.load_constant(&constant)?
            } else {
                self.assignment_value(get, expression, element, generic_element)?
            };
            values.push(value);
        }
        self.array_values(descriptor, values)
    }

    fn class_literal(&mut self, ty: &ClassLiteralType) -> Result<Value> {
        let descriptor = match ty {
            ClassLiteralType::Type(ty) => {
                ensure!(
                    self.generic_type(ty, 0)?.is_none(),
                    "class literals require a non-generic type"
                );
                self.descriptor(ty, 0)?
            }
            ClassLiteralType::Void(_) => "V".into(),
        };
        let mut code = Code::default();
        const CLASS: &str = "Ljava/lang/Class;";
        let argument = if descriptor.starts_with(['[', 'L']) {
            let name = descriptor
                .strip_prefix('L')
                .and_then(|name| name.strip_suffix(';'))
                .unwrap_or(&descriptor);
            let class = self.pool.class(name)?;
            code.indexed(0x13, class, 0, 1)?; // ldc_w
            signature::field(&descriptor).context("invalid class literal descriptor")?
        } else {
            let wrapper = match descriptor.as_str() {
                "Z" => "java/lang/Boolean",
                "B" => "java/lang/Byte",
                "C" => "java/lang/Character",
                "S" => "java/lang/Short",
                "I" => "java/lang/Integer",
                "J" => "java/lang/Long",
                "F" => "java/lang/Float",
                "D" => "java/lang/Double",
                "V" => "java/lang/Void",
                _ => bail!("invalid class literal descriptor {descriptor}"),
            };
            let field = self.pool.member(9, wrapper, "TYPE", CLASS)?;
            code.indexed(0xb2, field, 0, 1)?; // getstatic
            GenericType::class(wrapper)
        };
        Ok(Value {
            generic_type: Some(GenericType::Class {
                owner: None,
                name: "java/lang/Class".into(),
                arguments: vec![Argument::Exact(argument)],
            }),
            descriptor: CLASS.to_owned(),
            code,
        })
    }

    fn literal(&mut self, literal: &Literal) -> Result<Value> {
        let constant = match literal {
            Literal::Number(number) => {
                number_literal(number).context("out-of-range numeric literal")?
            }
            Literal::Character(value) => Constant::Char(*value),
            Literal::Boolean(value) => Constant::Boolean(*value),
            Literal::String(text) | Literal::TextBlock(text) => return self.string_literal(text),
            Literal::Null => {
                let mut code = Code::default();
                code.op(&[0x01], 0, 1)?;
                return Ok(Value {
                    generic_type: None,
                    descriptor: String::new(),
                    code,
                });
            }
        };
        self.load_constant(&constant)
    }

    pub(super) fn load_constant(&mut self, constant: &Constant) -> Result<Value> {
        match *constant {
            Constant::Byte(value) => self.integer(i32::from(value), "B"),
            Constant::Short(value) => self.integer(i32::from(value), "S"),
            Constant::Int(value) => self.integer(value, "I"),
            Constant::Char(value) => self.integer(i32::from(value), "C"),
            Constant::Boolean(value) => self.integer(i32::from(value), "Z"),
            Constant::String(ref text) => self.string_literal(text),
            Constant::Float(_) => {
                let index = self.pool.constant_value(constant)?;
                let mut code = Code::default();
                code.indexed(0x13, index, 0, 1)?;
                Ok(Value {
                    generic_type: None,
                    descriptor: "F".into(),
                    code,
                })
            }
            Constant::Double(_) => {
                let index = self.pool.constant_value(constant)?;
                let mut code = Code::default();
                code.indexed(0x14, index, 0, 2)?;
                Ok(Value {
                    generic_type: None,
                    descriptor: "D".into(),
                    code,
                })
            }
            Constant::Long(value) => {
                let mut code = Code::default();
                if let 0 | 1 = value {
                    code.op(&[0x09 + value as u8], 0, 2)?; // lconst_0, lconst_1
                } else {
                    let index = self.pool.long(value)?;
                    code.indexed(0x14, index, 0, 2)?; // ldc2_w
                }
                Ok(Value {
                    generic_type: None,
                    descriptor: "J".into(),
                    code,
                })
            }
        }
    }

    fn string_literal(&mut self, text: &[u16]) -> Result<Value> {
        let mut code = Code::default();
        let index = self.pool.string(text)?;
        code.indexed(0x13, index, 0, 1)?;
        Ok(Value {
            generic_type: None,
            descriptor: "Ljava/lang/String;".into(),
            code,
        })
    }

    fn integer(&mut self, number: i32, descriptor: &str) -> Result<Value> {
        let mut code = Code::default();
        if (-1..=5).contains(&number) {
            code.op(&[(number + 3) as u8], 0, 1)?;
        } else if let Ok(byte) = i8::try_from(number) {
            code.op(&[0x10, byte as u8], 0, 1)?;
        } else if let Ok(short) = i16::try_from(number) {
            let [high, low] = short.to_be_bytes();
            code.op(&[0x11, high, low], 0, 1)?;
        } else {
            let index = self.pool.integer(number)?;
            code.indexed(0x13, index, 0, 1)?;
        }
        Ok(Value {
            generic_type: None,
            descriptor: descriptor.into(),
            code,
        })
    }
}

pub(super) fn array_load_opcode(descriptor: &str) -> u8 {
    match descriptor {
        "I" => 0x2e,
        "J" => 0x2f,
        "F" => 0x30,
        "D" => 0x31,
        "Z" | "B" => 0x33,
        "C" => 0x34,
        "S" => 0x35,
        _ => 0x32,
    }
}

pub(super) fn numeric_type(descriptor: &str) -> Result<&'static str> {
    Ok(match descriptor {
        "B" | "C" | "S" | "I" => "I",
        "J" => "J",
        "F" => "F",
        "D" => "D",
        _ => bail!("expected a numeric operand, got JVM type {descriptor:?}"),
    })
}

fn unary(operator: Symbol, mut value: Value) -> Result<Value> {
    use Symbol::*;
    match operator {
        Plus | Minus => {
            value.descriptor = numeric_type(&value.descriptor)?.into();
            if operator == Minus {
                let width = slots(&value.descriptor);
                value
                    .code
                    .op(&[0x74 + type_offset(&value.descriptor)], width, width)?;
            }
        }
        Not if value.descriptor == "Z" => {
            value.code.op(&[0x04], 0, 1)?; // iconst_1
            value.code.op(&[0x82], 2, 1)?; // ixor
        }
        Complement if numeric_type(&value.descriptor)? == "I" => {
            value.code.op(&[0x02], 0, 1)?; // iconst_m1
            value.code.op(&[0x82], 2, 1)?; // ixor
            value.descriptor = "I".into();
        }
        _ => bail!("unsupported unary operation {}", operator.spelling()),
    }
    Ok(value)
}

fn binary(
    operator: Symbol,
    mut left: Value,
    mut right: Value,
    mut prefix: Vec<VerificationType>,
) -> Result<Value> {
    use Symbol::*;
    let (result, right_type, opcode) = match operator {
        And | Or | Xor if left.descriptor == "Z" && right.descriptor == "Z" => (
            "Z",
            "Z",
            match operator {
                And => 0x7e,
                Or => 0x80,
                _ => 0x82,
            },
        ),
        ShiftLeft | ShiftRight | UnsignedShiftRight => {
            let left = numeric_type(&left.descriptor)?;
            let right = numeric_type(&right.descriptor)?;
            ensure!(
                matches!(left, "I" | "J") && matches!(right, "I" | "J"),
                "expected integral operands"
            );
            let base = match operator {
                ShiftLeft => 0x78,
                ShiftRight => 0x7a,
                _ => 0x7c,
            };
            (left, "I", base + type_offset(left))
        }
        Plus | Minus | Multiply | Divide | Remainder | And | Or | Xor => {
            let left = numeric_type(&left.descriptor)?;
            let right = numeric_type(&right.descriptor)?;
            let result = if type_offset(left) >= type_offset(right) {
                left
            } else {
                right
            };
            let base = match operator {
                Plus => 0x60,
                Minus => 0x64,
                Multiply => 0x68,
                Divide => 0x6c,
                Remainder => 0x70,
                And => 0x7e,
                Or => 0x80,
                _ => 0x82,
            };
            ensure!(
                base < 0x7e || matches!(result, "I" | "J"),
                "expected integral operands"
            );
            (result, result, base + type_offset(result))
        }
        _ => bail!("unsupported binary operation {}", operator.spelling()),
    };
    if result != left.descriptor {
        convert(&mut left, result, InvocationConversion::WidenPrimitive)?;
    }
    if right_type != right.descriptor {
        if matches!(operator, ShiftLeft | ShiftRight | UnsignedShiftRight)
            && right.descriptor == "J"
        {
            right.code.op(&[0x88], 2, 1)?; // l2i
        } else {
            convert(&mut right, right_type, InvocationConversion::WidenPrimitive)?;
        }
    }
    if right.code.has_frames() {
        prefix.push(numeric_verification_type(result));
        left.code.append_with_stack(right.code, &prefix)?;
    } else {
        left.code.append(right.code)?;
    }
    left.code
        .op(&[opcode], slots(result) + slots(right_type), slots(result))?;
    Ok(Value {
        generic_type: None,
        descriptor: result.into(),
        code: left.code,
    })
}

fn numeric_verification_type(descriptor: &str) -> VerificationType {
    match descriptor {
        "J" => VerificationType::Long,
        "F" => VerificationType::Float,
        "D" => VerificationType::Double,
        _ => VerificationType::Integer,
    }
}

fn compound_operator(symbol: Symbol) -> Option<Symbol> {
    use Symbol::*;
    Some(match symbol {
        AddAssign => Plus,
        SubtractAssign => Minus,
        MultiplyAssign => Multiply,
        DivideAssign => Divide,
        RemainderAssign => Remainder,
        ShiftLeftAssign => ShiftLeft,
        ShiftRightAssign => ShiftRight,
        UnsignedShiftRightAssign => UnsignedShiftRight,
        AndAssign => And,
        XorAssign => Xor,
        OrAssign => Or,
        _ => return None,
    })
}

fn numeric_cast(value: &mut Value, target: &str) -> Result<()> {
    let from = type_offset(numeric_type(&value.descriptor)?);
    let to = type_offset(numeric_type(target)?);
    let opcode = match (from, to) {
        (0, 1..=3) => Some(0x84 + to),
        (1, 0) => Some(0x88),
        (1, 2..=3) => Some(0x87 + to),
        (2, 0..=1) => Some(0x8b + to),
        (2, 3) => Some(0x8d),
        (3, 0..=2) => Some(0x8e + to),
        _ => None,
    };
    if let Some(opcode) = opcode {
        value
            .code
            .op(&[opcode], slots(&value.descriptor), slots(target))?;
    }
    if let Some(opcode) = match target {
        "B" => Some(0x91),
        "C" => Some(0x92),
        "S" => Some(0x93),
        _ => None,
    } {
        value.code.op(&[opcode], 1, 1)?;
    }
    value.descriptor = target.to_owned();
    Ok(())
}
