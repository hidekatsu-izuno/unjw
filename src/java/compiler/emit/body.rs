mod captures;
mod control;
mod exceptions;
mod expression;

use std::{
    cell::Cell,
    collections::{BTreeSet, HashMap, HashSet},
    rc::Rc,
};

pub(super) use captures::Captures;
use expression::calls::PreparedArguments;

use anyhow::{Context, Result, bail, ensure};

use crate::java::compiler::{
    enter::TypeId,
    resolve::{
        Class, ConstructorBinding, ConstructorCall, ConstructorLookupError, ENUM_PARAMETERS,
        EnclosingInstance, InvocationConversion, InvocationPhase, InvocationTypeArgument,
        InvocationTypes, WRAPPERS, method_signature,
    },
    signature::Type as GenericType,
    syntax::{
        Annotation, ArrayDimension, Name, Type,
        expression::{BindingType, ExprId, ExprKind, Expression, ExpressionTree, VariableModifier},
        members::{EnumConstant, Parameter},
        statement::{
            ConstructorTarget, LocalDeclaration, Statement, StatementTree, StmtId, StmtKind,
            VariableDeclarator,
        },
    },
};

use super::{
    ClassEmitter, TypeScope,
    annotations::{CodeTypeUse, Target as AnnotationTarget, TypeAnnotationTarget, TypeAnnotations},
    classfile::{Body, Code, ExceptionHandler, LocalAnnotation, Pool, VerificationType},
    private_access::Access,
    record_class::RecordConstructor,
};

pub(super) trait BodySyntax {
    fn expression(&self, id: ExprId) -> &Expression;
    fn statement(&self, id: StmtId) -> &Statement;
}

impl BodySyntax for StatementTree {
    fn expression(&self, id: ExprId) -> &Expression {
        self.expression(id)
    }

    fn statement(&self, id: StmtId) -> &Statement {
        self.get(id)
    }
}

impl BodySyntax for ExpressionTree {
    fn expression(&self, id: ExprId) -> &Expression {
        self.get(id)
    }

    fn statement(&self, id: StmtId) -> &Statement {
        self.statement(id)
    }
}

pub(super) enum Initializer<'a> {
    Field {
        name: &'a str,
        descriptor: String,
        generic_type: Option<GenericType>,
        position: usize,
        expression: &'a ExpressionTree,
    },
    Block {
        position: usize,
        body: &'a StatementTree,
    },
}

#[derive(Clone, Copy)]
struct FinalField {
    id: usize,
    assignment: Assignment,
}

#[derive(Clone)]
struct Local {
    slot: u16,
    descriptor: String,
    is_final: bool,
    assignment: Assignment,
    assignment_id: Option<usize>,
    variable: Option<captures::VariableId>,
    blank: bool,
    constant: Option<control::Constant>,
    generic_type: Option<GenericType>,
    rethrow: Option<Vec<exceptions::ThrowEffect>>,
    usage: Rc<Cell<LocalUse>>,
    type_annotations: Option<LocalTypeAnnotations>,
    debug_start: Option<(usize, bool)>,
}

#[derive(Clone)]
struct LocalTypeAnnotations {
    start: usize,
    assigned_on_entry: bool,
    declaration: Rc<LocalAnnotation>,
}

impl Local {
    fn assigned(
        slot: u16,
        descriptor: String,
        is_final: bool,
        assignment_id: Option<usize>,
    ) -> Self {
        Self {
            slot,
            descriptor,
            is_final,
            assignment: Assignment::Assigned,
            assignment_id,
            variable: None,
            blank: false,
            constant: None,
            generic_type: None,
            rethrow: None,
            usage: Rc::default(),
            type_annotations: None,
            debug_start: None,
        }
    }
}

#[derive(Clone, Copy, Default, Eq, PartialEq)]
enum Assignment {
    #[default]
    Unassigned,
    Assigned,
    MaybeAssigned,
    // The outcome of a constant boolean test that cannot occur at runtime.
    Vacuous,
}

impl Assignment {
    fn definitely_assigned(self) -> bool {
        matches!(self, Self::Assigned | Self::Vacuous)
    }

    fn definitely_unassigned(self) -> bool {
        matches!(self, Self::Unassigned | Self::Vacuous)
    }
}

#[derive(Clone, Copy, Default, Eq, PartialEq)]
enum LocalUse {
    #[default]
    Initial,
    Written,
    Captured,
    Resource,
}

#[derive(Clone, Default)]
struct LambdaScope {
    inferred_returns: Option<Vec<GenericType>>,
    trials: Rc<expression::calls::LambdaTrials>,
    enclosing_names: HashSet<String>,
    constants: HashMap<String, control::Constant>,
    enclosing_locals: HashMap<String, Local>,
    captures: BTreeSet<String>,
    receiver_root: Option<TypeId>,
    uses_receiver: bool,
    before_super: bool,
}

struct Value {
    /// An empty descriptor represents the null type.
    descriptor: String,
    code: Code,
    generic_type: Option<GenericType>,
}

pub(super) struct BodyEmitter<'a, 'class, 'tree> {
    class: &'a ClassEmitter<'class, 'tree>,
    pool: &'a mut Pool,
    static_context: bool,
    receiver_slot: bool,
    return_position: Option<usize>,
    declaration_scope: TypeScope<'a>,
    initializer_position: Option<usize>,
    result: &'a str,
    generic_result: Option<GenericType>,
    locals: HashMap<String, Local>,
    initializer_hidden_locals: Vec<Local>,
    final_fields: HashMap<String, FinalField>,
    initializing_finals: bool,
    pending_enum_constants: HashSet<String>,
    enum_constructing: bool,
    before_super: bool,
    compact_record: bool,
    scope: Vec<String>,
    next_slot: u16,
    max_locals: u16,
    code: Code,
    reachable: bool,
    flow: control::ControlFlow,
    handlers: Vec<ExceptionHandler>,
    thrown: Vec<exceptions::ThrowEffect>,
    catch_checks: Vec<exceptions::CatchCheck>,
    declared_exceptions: Vec<InvocationTypeArgument>,
    expression_depth: usize,
    lambda_scope: Option<LambdaScope>,
    analyzing_lambda: bool,
    probing_conditional: bool,
}

impl<'a, 'class, 'tree> BodyEmitter<'a, 'class, 'tree> {
    fn in_early_construction(&self) -> bool {
        self.before_super
            || self
                .lambda_scope
                .as_ref()
                .is_some_and(|scope| scope.before_super)
    }

    pub(super) fn set_generic_result(&mut self, result: Option<GenericType>) {
        self.generic_result = result;
    }

    pub(super) fn new(
        class: &'a ClassEmitter<'class, 'tree>,
        pool: &'a mut Pool,
        scope: TypeScope<'a>,
        parameters: &[Parameter],
        descriptors: &[&str],
        result: &'a str,
    ) -> Result<Self> {
        let slot = u16::from(!scope.static_context);
        let mut emitter = Self {
            class,
            pool,
            static_context: scope.static_context,
            receiver_slot: !scope.static_context,
            return_position: None,
            declaration_scope: scope,
            initializer_position: None,
            result,
            generic_result: None,
            locals: HashMap::new(),
            initializer_hidden_locals: Vec::new(),
            final_fields: HashMap::new(),
            initializing_finals: false,
            pending_enum_constants: HashSet::new(),
            enum_constructing: false,
            before_super: false,
            compact_record: false,
            scope: Vec::new(),
            next_slot: slot,
            max_locals: slot,
            code: Code::default(),
            reachable: true,
            flow: control::ControlFlow::default(),
            handlers: Vec::new(),
            thrown: Vec::new(),
            catch_checks: Vec::new(),
            declared_exceptions: Vec::new(),
            expression_depth: 0,
            lambda_scope: None,
            analyzing_lambda: false,
            probing_conditional: false,
        };
        for (parameter, descriptor) in parameters.iter().zip(descriptors) {
            let is_final = parameter
                .modifiers
                .iter()
                .any(|modifier| matches!(modifier, VariableModifier::Final(_)));
            emitter.add_named_local(&parameter.name, (*descriptor).into(), is_final)?;
            emitter
                .locals
                .get_mut(&parameter.name.text)
                .unwrap()
                .generic_type = class.signature_type(
                &parameter.ty,
                parameter.dimensions.len() + usize::from(parameter.varargs.is_some()),
                scope,
            )?;
        }
        emitter.mark_debug_parameters();
        ensure!(
            emitter.next_slot <= 255,
            "method parameters exceed 255 slots"
        );
        Ok(emitter)
    }

    fn type_scope(&self) -> TypeScope<'a> {
        self.declaration_scope
    }

    fn descriptor(&self, ty: &Type, dimensions: usize) -> Result<String> {
        self.class
            .scoped_descriptor(ty, dimensions, self.type_scope())
    }

    fn generic_type(&self, ty: &Type, dimensions: usize) -> Result<Option<GenericType>> {
        self.class
            .scoped_generic_type(ty, dimensions, self.type_scope())
    }

    fn annotated_type(
        &self,
        ty: &Type,
        dimensions: usize,
    ) -> Result<(String, Option<GenericType>)> {
        let scope = self.type_scope();
        let signature = self.class.signature_type(ty, dimensions, scope)?;
        let descriptor = self.class.erased_in_scope(ty, dimensions, scope)?;
        Ok((descriptor, signature))
    }

    fn code_type_annotations<'s>(
        &self,
        site: CodeTypeUse<'s>,
        dimensions: impl Iterator<Item = &'s [Annotation]> + Clone,
    ) -> Result<TypeAnnotations> {
        self.code_type_annotations_with_varargs(site, dimensions, None)
    }

    fn code_type_annotations_with_varargs<'s>(
        &self,
        site: CodeTypeUse<'s>,
        dimensions: impl Iterator<Item = &'s [Annotation]> + Clone,
        varargs: Option<&'s crate::java::compiler::syntax::Varargs>,
    ) -> Result<TypeAnnotations> {
        let constant = |name: &str| {
            if let Some(local) = self.locals.get(name) {
                return Some(local.constant.clone());
            }
            let scope = self.lambda_scope.as_ref()?;
            scope
                .enclosing_names
                .contains(name)
                .then(|| scope.constants.get(name).cloned())
        };
        self.class
            .code_type_annotations(site, dimensions, varargs, self.type_scope(), &constant)
    }

    fn expression_type_annotations(
        &self,
        ty: &Type,
        target: TypeAnnotationTarget,
    ) -> Result<TypeAnnotations> {
        self.code_type_annotations(
            CodeTypeUse {
                ty: Some(ty),
                declaration: None,
                resolved_class: None,
                target,
            },
            std::iter::empty(),
        )
    }

    fn invocation_type_arguments(
        &self,
        types: &[Type],
        target: impl Fn(u8) -> TypeAnnotationTarget,
    ) -> Result<(Vec<InvocationTypeArgument>, TypeAnnotations)> {
        let mut args = Vec::with_capacity(types.len());
        let mut annotations = TypeAnnotations::default();
        for (index, ty) in types.iter().enumerate() {
            let (erasure, signature) = self.annotated_type(ty, 0)?;
            ensure!(
                erasure.starts_with(['L', '[']),
                "type arguments must be reference types"
            );
            if super::annotations::has_annotations(ty) {
                let site = target(
                    u8::try_from(index).context("annotated type argument index exceeds 255")?,
                );
                annotations.append_code(self.expression_type_annotations(ty, site)?, 0);
            }
            let ty = signature
                .or_else(|| crate::java::compiler::signature::field(&erasure))
                .context("invalid explicit type argument")?;
            args.push(InvocationTypeArgument { ty, erasure });
        }
        Ok((args, annotations))
    }

    fn annotated_class_type(&self, ty: &Type) -> Result<(Class, Option<GenericType>)> {
        let signature = self.class.signature_type(ty, 0, self.type_scope())?;
        ensure!(
            !matches!(signature, Some(GenericType::Variable(_))),
            "expected a class type, found a type variable"
        );
        Ok((self.class.resolve_class_type(ty)?, signature))
    }

    fn class_type(&self, ty: &Type) -> Result<crate::java::compiler::resolve::Class> {
        self.class.scoped_class_type(ty, self.type_scope())
    }

    fn add_local(&mut self, name: &str, descriptor: String, is_final: bool) -> Result<u16> {
        ensure!(
            !self.locals.contains_key(name)
                && self
                    .lambda_scope
                    .as_ref()
                    .is_none_or(|scope| !scope.enclosing_names.contains(name)),
            "duplicate local variable {name}"
        );
        let slot = self.next_slot;
        self.next_slot = slot
            .checked_add(slots(&descriptor))
            .context("too many local slots")?;
        self.max_locals = self.max_locals.max(self.next_slot);
        self.scope.push(name.into());
        let assignment_id = (!name.starts_with('#')).then(|| self.flow.assignment_id());
        self.locals.insert(
            name.into(),
            Local::assigned(slot, descriptor, is_final, assignment_id),
        );
        Ok(slot)
    }

    fn add_named_local(&mut self, name: &Name, descriptor: String, is_final: bool) -> Result<u16> {
        let slot = self.add_local(&name.text, descriptor, is_final)?;
        let local = self.locals.get_mut(&name.text).unwrap();
        if self.class.debug.is_some_and(|debug| debug.variables) {
            local.debug_start = Some((self.code.position(), false));
        }
        local.variable = Some(captures::VariableId {
            source: self.class.source,
            position: name.span.start,
        });
        Ok(slot)
    }

    fn mark_debug_parameters(&mut self) {
        if self.class.debug.is_some_and(|debug| debug.variables) {
            for local in self.locals.values_mut() {
                if local.debug_start.is_some() {
                    local.debug_start = Some((0, true));
                }
            }
        }
    }

    fn mark_line(&mut self, pc: usize, offset: usize) {
        if let Some(line) = self.class.debug.and_then(|debug| debug.line(offset)) {
            self.code.mark_line(pc, line);
        }
    }

    pub(super) fn add_hidden_parameters(&mut self, parameters: &[(&str, &str)]) -> Result<()> {
        let width = parameters
            .iter()
            .map(|(_, descriptor)| slots(descriptor))
            .sum::<u16>();
        ensure!(
            self.next_slot + width <= 255,
            "constructor parameters exceed 255 slots"
        );
        for local in self.locals.values_mut() {
            local.slot += width;
        }
        let mut slot = 1;
        for &(name, descriptor) in parameters {
            self.locals.insert(
                name.into(),
                Local::assigned(slot, descriptor.into(), true, None),
            );
            slot += slots(descriptor);
        }
        self.next_slot += width;
        self.max_locals += width;
        Ok(())
    }

    pub(super) fn initialize_enum(
        &mut self,
        constants: &[EnumConstant],
        storage: &str,
    ) -> Result<()> {
        let enum_class = self.pool.class(&self.class.name)?;
        let descriptor = format!("L{};", self.class.name);
        let array_descriptor = format!("[{descriptor}");
        let values = self
            .pool
            .member(9, &self.class.name, storage, &array_descriptor)?;
        self.pending_enum_constants
            .extend(constants.iter().map(|constant| constant.name.text.clone()));
        let mut fields = Vec::with_capacity(constants.len());
        for (ordinal, constant) in constants.iter().enumerate() {
            let arguments =
                self.prepare_enum_arguments(constant.arguments.as_deref().unwrap_or_default())?;
            let bound = arguments
                .bind_constructor(
                    self,
                    ConstructorCall::EnumConstant,
                    InvocationTypes::default(),
                )
                .map_err(|error| {
                    anyhow::anyhow!(
                        "cannot bind enum constant {}: {error:?}",
                        constant.name.text
                    )
                })?;
            let (binding, mut arguments) = arguments.emit_constructor(self, bound)?;
            self.record_constructor_exceptions(&binding)?;
            self.convert_bound_constructor(&mut arguments, &binding)?;
            let (allocated_class, constructor_descriptor) = if let Some(class) = &constant.body {
                let id = self
                    .class
                    .resolver
                    .anonymous_at(self.class.owner, class.keyword_span)
                    .context("missing enum constant class")?;
                self.class.anonymous.save_constructor(id, &binding, false);
                self.record_exceptions(&self.class.anonymous.exceptions(id));
                let name = self.class.internal_name(Class::Source(id));
                (
                    name,
                    self.class.anonymous_descriptor(id, &binding.descriptor),
                )
            } else {
                (self.class.name.clone(), binding.descriptor)
            };
            let owner = self.pool.class(&allocated_class)?;
            let constructor =
                self.pool
                    .member(10, &allocated_class, "<init>", &constructor_descriptor)?;
            let field = self
                .pool
                .member(9, &self.class.name, &constant.name.text, &descriptor)?;
            let allocation = self.code.position();
            self.code.indexed(0xbb, owner, 0, 1)?;
            self.code.op(&[0x59], 1, 2)?;
            let name = self
                .pool
                .string(&constant.name.text.encode_utf16().collect::<Vec<_>>())?;
            self.code.indexed(0x13, name, 0, 1)?;
            let ordinal = self.load_constant(&control::Constant::Int(i32::try_from(ordinal)?))?;
            self.code.append(ordinal.code)?;
            let instance = VerificationType::Uninitialized(allocation);
            let string = VerificationType::descriptor(self.pool, "Ljava/lang/String;")?;
            append_arguments(
                self.pool,
                &mut self.code,
                arguments,
                vec![instance, instance, string, VerificationType::Integer],
            )?;
            let popped = parameter_slots(&constructor_descriptor)? + 1;
            ensure!(
                popped <= 255,
                "enum constructor invocation exceeds 255 argument slots"
            );
            self.code.indexed(0xb7, constructor, popped, 0)?;
            self.code.indexed(0xb3, field, 1, 0)?;
            self.pending_enum_constants.remove(&constant.name.text);
            fields.push(field);
        }
        let length = self.load_constant(&control::Constant::Int(i32::try_from(fields.len())?))?;
        self.code.append(length.code)?;
        self.code.indexed(0xbd, enum_class, 1, 1)?; // anewarray
        for (ordinal, field) in fields.into_iter().enumerate() {
            self.code.op(&[0x59], 1, 2)?;
            let index = self.load_constant(&control::Constant::Int(i32::try_from(ordinal)?))?;
            self.code.append(index.code)?;
            self.code.indexed(0xb2, field, 0, 1)?;
            self.code.op(&[0x53], 3, 0)?; // aastore
        }
        self.code.indexed(0xb3, values, 1, 0)
    }

    pub(super) fn initialize(&mut self, initializers: &[Initializer<'_>]) -> Result<()> {
        // Initializers are in class scope. Keep constructor locals live for
        // the verifier while hiding their names and constructor type parameters.
        let locals = std::mem::take(&mut self.locals);
        self.initializer_hidden_locals
            .extend(locals.values().cloned());
        let parameters = std::mem::take(&mut self.declaration_scope.parameters);
        for initializer in initializers {
            match initializer {
                Initializer::Field {
                    name,
                    descriptor,
                    generic_type,
                    position,
                    expression,
                } => {
                    self.initializer_position = Some(*position);
                    self.mark_line(self.code.position(), *position);
                    self.append_assignment_expression(
                        *expression,
                        expression.root,
                        descriptor,
                        generic_type.as_ref(),
                    )?;
                    self.store_initialized_field(name, descriptor, self.static_context)?;
                }
                Initializer::Block { position, body } => {
                    self.initializer_position = Some(*position);
                    self.statement(*body, body.root)?;
                    ensure!(
                        self.reachable,
                        "initializer block must be able to complete normally"
                    );
                }
            }
        }
        self.locals = locals;
        self.initializer_hidden_locals.clear();
        self.declaration_scope.parameters = parameters;
        self.initializer_position = None;
        Ok(())
    }

    fn store_initialized_field(
        &mut self,
        name: &str,
        descriptor: &str,
        is_static: bool,
    ) -> Result<()> {
        if !is_static {
            self.code.op(&[0x2a], 0, 1)?;
            move_receiver_below_value(&mut self.code, slots(descriptor))?;
        }
        let field = self.pool.member(9, &self.class.name, name, descriptor)?;
        let opcode = if is_static { 0xb3 } else { 0xb5 };
        self.code
            .indexed(opcode, field, u16::from(!is_static) + slots(descriptor), 0)
    }

    fn require_initialized_finals(&self) -> Result<()> {
        if self.initializing_finals
            && let Some(name) = self
                .final_fields
                .iter()
                .filter(|(_, field)| !field.assignment.definitely_assigned())
                .map(|(name, _)| name)
                .min()
        {
            bail!("final field {name} may not have been initialized");
        }
        Ok(())
    }

    pub(super) fn constructor(
        &mut self,
        superclass: &str,
        tree: Option<&StatementTree>,
        initializers: &[Initializer<'_>],
        record: Option<RecordConstructor>,
        parameters: &[Parameter],
    ) -> Result<Option<String>> {
        let mut statements: &[StmtId] = &[];
        if self.class.debug.is_some() {
            let position = tree.map_or_else(
                || self.class.resolver.source_declaration(self.class.owner).span.start,
                |tree| tree.get(tree.root).span.start,
            );
            self.mark_line(0, position);
            self.return_position = tree.map(|tree| tree.get(tree.root).span.end.saturating_sub(1));
        }
        if let Some(tree) = tree {
            let StmtKind::Block(body) = &tree.get(tree.root).kind else {
                bail!("expected a constructor block");
            };
            statements = body;
        }
        self.enum_constructing = self.class.is_enum;
        self.compact_record = record == Some(RecordConstructor::Compact);
        let mut call = ConstructorCall::Super { enclosing: None };
        let mut arguments = PreparedArguments::default();
        let mut explicit = Vec::new();
        let mut annotations = TypeAnnotations::default();
        let mut qualifier_value = None;
        self.before_super = true;
        if let Some(tree) = tree
            && let Some((&first, rest)) = statements.split_first()
            && let StmtKind::ConstructorInvocation {
                target,
                qualifier,
                type_arguments,
                arguments: args,
            } = &tree.get(first).kind
        {
            ensure!(
                record.is_none()
                    || (record == Some(RecordConstructor::Delegating)
                        && *target == ConstructorTarget::This),
                "a canonical record constructor cannot invoke another constructor explicitly"
            );
            if *target == ConstructorTarget::This {
                call = ConstructorCall::This;
            } else {
                ensure!(
                    !self.class.is_enum,
                    "enum constructors cannot invoke super explicitly"
                );
                if let Some(qualifier) = qualifier {
                    let value = self.expression(tree, *qualifier)?;
                    let class = self.reference_class(&value)?;
                    call = ConstructorCall::Super {
                        enclosing: Some(class),
                    };
                    qualifier_value = Some(value);
                }
            }
            arguments = self.prepare_arguments(tree, args)?;
            (explicit, annotations) = self.invocation_type_arguments(type_arguments, |index| {
                TypeAnnotationTarget::InvocationArgument {
                    constructor: true,
                    offset: 0,
                    index,
                }
            })?;
            statements = rest;
        }
        ensure!(
            record != Some(RecordConstructor::Delegating) || call == ConstructorCall::This,
            "a non-canonical record constructor must delegate to another constructor"
        );
        let receiver = self.class.resolver.source_class_type(self.class.owner);
        let (owner, descriptor, enclosing, argument_values, extra_arguments) =
            if self.class.is_enum && call != ConstructorCall::This {
                (
                    superclass.to_owned(),
                    format!("({ENUM_PARAMETERS})V"),
                    None,
                    Vec::new(),
                    0,
                )
            } else if record.is_some() && call != ConstructorCall::This {
                (superclass.to_owned(), "()V".to_owned(), None, Vec::new(), 0)
            } else {
                match arguments.bind_constructor(
                    self,
                    call,
                    InvocationTypes {
                        explicit: &explicit,
                        receiver: Some((
                            crate::java::compiler::resolve::Class::Source(self.class.owner),
                            &receiver,
                        )),
                        ..InvocationTypes::default()
                    },
                ) {
                    Ok(bound) => {
                        let (binding, mut values) = arguments.emit_constructor(self, bound)?;
                        self.record_constructor_exceptions(&binding)?;
                        self.convert_bound_constructor(&mut values, &binding)?;
                        values.extend(self.capture_arguments(binding.constructor.declaring_class)?);
                        let (descriptor, extra_arguments) = self.constructor_target(&binding)?;
                        let enclosing = self.enclosing_argument(&binding, qualifier_value)?;
                        (
                            self.class
                                .internal_name(binding.constructor.declaring_class),
                            descriptor,
                            enclosing,
                            values,
                            extra_arguments,
                        )
                    }
                    Err(ConstructorLookupError::NoSuperclass)
                        if superclass == "java/lang/Object"
                            && matches!(call, ConstructorCall::Super { .. })
                            && arguments.is_empty() =>
                    {
                        (superclass.to_owned(), "()V".to_owned(), None, Vec::new(), 0)
                    }
                    Err(error) => bail!("cannot bind constructor invocation: {error:?}"),
                }
            };
        if call != ConstructorCall::This {
            self.store_constructor_fields()?;
        }
        self.code
            .add_type_annotations(annotations, self.code.position());
        self.code.op(&[0x2a], 0, 1)?;
        let mut prefix = vec![VerificationType::UninitializedThis];
        if let Some(enclosing) = enclosing {
            self.code.append_with_stack(enclosing, &prefix)?;
            let (parameters, _) =
                method_signature(&descriptor).context("invalid constructor descriptor")?;
            prefix.push(VerificationType::descriptor(self.pool, parameters[0])?);
        }
        if self.class.is_enum {
            self.code.op(&[0x2b], 0, 1)?; // aload_1, enum name
            self.code.op(&[0x1c], 0, 1)?; // iload_2, enum ordinal
            prefix.extend([
                VerificationType::descriptor(self.pool, "Ljava/lang/String;")?,
                VerificationType::Integer,
            ]);
        }
        append_arguments(self.pool, &mut self.code, argument_values, prefix)?;
        for _ in 0..extra_arguments {
            self.code.op(&[0x01], 0, 1)?; // aconst_null
        }
        let constructor = self.pool.member(10, &owner, "<init>", &descriptor)?;
        let popped = parameter_slots(&descriptor)? + 1;
        ensure!(
            popped <= 255,
            "constructor invocation exceeds 255 argument slots"
        );
        self.code.indexed(0xb7, constructor, popped, 0)?;
        self.before_super = false;
        self.track_blank_finals(false, call == ConstructorCall::This);
        let delegate = if call == ConstructorCall::This {
            Some(descriptor)
        } else {
            self.initialize(initializers)?;
            None
        };
        let automatic_components = record.is_some_and(RecordConstructor::assigns_components);
        if let Some(tree) = tree {
            for &statement in statements {
                self.statement(tree, statement)?;
            }
        }
        if automatic_components && self.reachable {
            for parameter in parameters {
                let name = &parameter.name.text;
                let local = self
                    .locals
                    .get(name)
                    .context("missing record constructor parameter")?;
                let descriptor = local.descriptor.clone();
                self.code.local(
                    0x15 + type_offset(&descriptor),
                    local.slot,
                    0,
                    slots(&descriptor),
                )?;
                self.store_initialized_field(name, &descriptor, false)?;
                self.assign_final(name)?;
            }
        }
        Ok(delegate)
    }

    fn store_constructor_fields(&mut self) -> Result<()> {
        if let Some((name, descriptor)) = self.class.outer_field() {
            let field = self.pool.member(9, &self.class.name, &name, &descriptor)?;
            self.code.op(&[0x2a, 0x2b], 0, 2)?; // aload_0, aload_1
            self.code.indexed(0xb5, field, 2, 0)?;
        }
        self.store_captures()
    }

    pub(super) fn anonymous_super(
        &mut self,
        binding: &ConstructorBinding,
        forwarded: &[&str],
        initializers: &[Initializer<'_>],
    ) -> Result<()> {
        self.before_super = true;
        self.record_constructor_exceptions(binding)?;
        let (descriptor, extra) = self.constructor_target(binding)?;
        let parent = binding.constructor.declaring_class;
        let captures = self.capture_arguments(parent)?;
        let parent_name = self.class.internal_name(parent);
        let member = self.pool.member(10, &parent_name, "<init>", &descriptor)?;
        self.store_constructor_fields()?;
        self.code.op(&[0x2a], 0, 1)?;
        for (index, ty) in forwarded.iter().enumerate() {
            let slot = self.locals[&format!("#super{index}")].slot;
            self.code
                .local(0x15 + type_offset(ty), slot, 0, slots(ty))?;
        }
        for capture in captures {
            self.code.append(capture.code)?;
        }
        for _ in 0..extra {
            self.code.op(&[0x01], 0, 1)?;
        }
        self.code
            .indexed(0xb7, member, parameter_slots(&descriptor)? + 1, 0)?;
        self.before_super = false;
        self.track_blank_finals(false, false);
        self.initialize(initializers)
    }

    pub(super) fn add_anonymous_parameters(&mut self, formals: &[&str]) -> Result<()> {
        if let Some((_, descriptor)) = self.class.outer_field() {
            self.add_hidden_parameters(&[("#enclosing", &descriptor)])?;
        }
        for (index, ty) in formals.iter().enumerate() {
            self.add_local(&format!("#super{index}"), (*ty).into(), true)?;
        }
        ensure!(
            self.next_slot <= 255,
            "constructor parameters exceed 255 slots"
        );
        self.add_capture_parameters()
    }

    pub(super) fn statement(&mut self, tree: &dyn BodySyntax, id: StmtId) -> Result<()> {
        self.marked_statement(tree, id, 0)
    }

    fn marked_statement(&mut self, tree: &dyn BodySyntax, id: StmtId, flags: u16) -> Result<()> {
        use super::ranges::{BLOCK, STATEMENT};
        let start = self.code.position();
        self.statement_inner(tree, id)?;
        if self.class.debug.is_some() {
            let node = tree.statement(id);
            if matches!(node.kind, StmtKind::Block(_)) {
                self.return_position = Some(node.span.end.saturating_sub(1));
            } else if start < self.code.position() {
                self.mark_line(start, node.span.start);
            }
        }
        if self.class.positions.is_some() {
            let node = tree.statement(id);
            let kind = if matches!(node.kind, StmtKind::Block(_)) { BLOCK } else { STATEMENT };
            self.code.mark_range(self.class.positions, node.span, start..self.code.position(), flags | kind);
        }
        Ok(())
    }

    fn statement_inner(&mut self, tree: &dyn BodySyntax, id: StmtId) -> Result<()> {
        let statement = tree.statement(id);
        ensure!(
            self.reachable,
            "unreachable statement at {:?}",
            statement.span
        );
        let get = tree;
        match &statement.kind {
            StmtKind::Block(statements) => {
                let scope = self.scope.len();
                let next_slot = self.next_slot;
                for &statement in statements {
                    self.statement(tree, statement)?;
                }
                self.end_scope(scope, next_slot);
            }
            StmtKind::Empty => {}
            StmtKind::LocalType(ty) => self.enter_capture_scope(ty)?,
            StmtKind::Return(expression) => {
                ensure!(
                    self.initializer_position.is_none() || self.lambda_scope.is_some(),
                    "return is not allowed in an initializer"
                );
                ensure!(
                    !self.compact_record,
                    "return is unsupported in a compact record constructor"
                );
                ensure!(
                    !self.flow.in_switch_expression(),
                    "return cannot exit a switch expression"
                );
                if let Some(expression) = expression {
                    ensure!(self.result != "V", "void method cannot return a value");
                    if self.lambda_scope.as_ref().is_some_and(|s| s.inferred_returns.is_some()) {
                        let mut value = self.expression(tree, *expression)?;
                        if let Some(ty) = value.generic_type.clone()
                            .or_else(|| crate::java::compiler::signature::field(&value.descriptor))
                        {
                            self.lambda_scope.as_mut().unwrap().inferred_returns.as_mut().unwrap().push(ty);
                        }
                        self.assignment_conversion(&mut value, self.result)?;
                        self.code.append(value.code)?;
                    } else {
                        let generic_result = self.generic_result.clone();
                        self.append_assignment_expression(
                            tree,
                            *expression,
                            self.result,
                            generic_result.as_ref(),
                        )?;
                    }
                } else {
                    ensure!(self.result == "V", "missing return value");
                }
                self.complete(control::Completion::Return)?;
            }
            StmtKind::Local(local) => self.local_declaration(tree, local)?,
            StmtKind::Expression(expression) => self.expression_statement(get, *expression)?,
            StmtKind::If {
                condition,
                then_branch,
                else_branch,
            } => self.selection(tree, *condition, *then_branch, *else_branch)?,
            StmtKind::While { .. }
            | StmtKind::DoWhile { .. }
            | StmtKind::For { .. }
            | StmtKind::ForEach { .. } => self.loop_statement(tree, &statement.kind, None)?,
            StmtKind::Labeled { label, body } => self.labeled(tree, &label.text, *body)?,
            StmtKind::Break(label) | StmtKind::Continue(label) => self.transfer(
                label.as_ref().map(|label| label.text.as_str()),
                matches!(statement.kind, StmtKind::Continue(_)),
            )?,
            StmtKind::Switch { selector, arms } => self.switch(tree, *selector, arms, None)?,
            StmtKind::Yield(expression) => self.yield_result(tree, *expression)?,
            StmtKind::Throw(expression) => self.throw(get, *expression)?,
            StmtKind::Synchronized { monitor, body } => self.synchronized(tree, *monitor, *body)?,
            StmtKind::Assert { condition, detail } => self.assertion(tree, *condition, *detail)?,
            StmtKind::Try {
                resources,
                body,
                catches,
                finally,
            } => {
                self.try_statement(tree, resources, *body, catches, *finally)?;
            }
            _ => bail!("unsupported statement at {:?}", statement.span),
        }
        Ok(())
    }

    fn end_scope(&mut self, scope: usize, next_slot: u16) {
        self.close_local_scopes(scope..self.scope.len());
        self.next_slot = next_slot;
    }

    fn close_local_scopes(&mut self, range: std::ops::Range<usize>) {
        for name in self.scope.drain(range) {
            let Some(local) = self.locals.remove(&name) else {
                continue;
            };
            if let Some((start, assigned)) = local.debug_start {
                let signature = local.generic_type.as_ref()
                    .filter(|ty| ty.requires_signature() && ty.is_denotable())
                    .map(GenericType::signature);
                self.code.debug_variable(
                    start, local.slot, assigned, name, local.descriptor, signature,
                );
            }
            if let Some(annotations) = local.type_annotations {
                self.code.add_annotated_local(
                    annotations.start,
                    local.slot,
                    annotations.assigned_on_entry,
                    annotations.declaration,
                );
            }
        }
    }

    fn local_declaration(&mut self, tree: &dyn BodySyntax, local: &LocalDeclaration) -> Result<()> {
        let is_final = has_final_modifier(&local.modifiers)?;
        for variable in &local.declarators {
            if let Some(name) = &variable.name {
                self.declare_local(tree, local, variable, &name.text, is_final, false)?;
            } else {
                self.binding_type_annotations(&local.ty, &local.modifiers, &variable.dimensions)?;
                let initializer = variable
                    .initializer
                    .context("unnamed local requires an initializer")?;
                let target = self.local_type(&local.ty, variable)?;
                let (descriptor, _) = self.append_local_initializer(tree, initializer, target)?;
                discard(&mut self.code, &descriptor)?;
            }
        }
        Ok(())
    }

    fn local_type(
        &self,
        binding: &BindingType,
        variable: &VariableDeclarator,
    ) -> Result<(Option<String>, Option<GenericType>)> {
        match binding {
            BindingType::Explicit(ty) => {
                let (descriptor, signature) = self.annotated_type(ty, variable.dimensions.len())?;
                Ok((Some(descriptor), signature))
            }
            BindingType::Var(_) => {
                ensure!(
                    variable.initializer.is_some(),
                    "var requires an initializer"
                );
                Ok((None, None))
            }
        }
    }

    fn declare_local(
        &mut self,
        tree: &dyn BodySyntax,
        declaration: &LocalDeclaration,
        variable: &VariableDeclarator,
        name: &str,
        is_final: bool,
        resource: bool,
    ) -> Result<u16> {
        let annotations = self.binding_type_annotations(
            &declaration.ty,
            &declaration.modifiers,
            &variable.dimensions,
        )?;
        let (declared, generic_type) = self.local_type(&declaration.ty, variable)?;
        let identifier = variable
            .name
            .as_ref()
            .context("missing local variable name")?;
        let slot =
            self.add_named_local(identifier, declared.clone().unwrap_or_default(), is_final)?;
        self.set_local_type_annotations(name, resource, annotations);
        let local = self.locals.get_mut(name).unwrap();
        local.assignment = Assignment::Unassigned;
        local.blank = variable.initializer.is_none();
        local.generic_type = generic_type.clone();
        let Some(initializer) = variable.initializer else {
            return Ok(slot);
        };
        let inferred = declared.is_none();
        let (descriptor, generic_type) =
            self.append_local_initializer(tree, initializer, (declared, generic_type))?;
        if inferred {
            // Inferred long and double locals need two slots once typed.
            self.next_slot = slot
                .checked_add(slots(&descriptor))
                .context("too many local slots")?;
            self.max_locals = self.max_locals.max(self.next_slot);
        }
        let constant = if is_final {
            self.constant(tree, initializer)
                .and_then(|value| value.assigned_to(&descriptor))
        } else {
            None
        };
        let local = self.locals.get_mut(name).unwrap();
        local.descriptor.clone_from(&descriptor);
        local.assignment = Assignment::Assigned;
        local.constant = constant;
        local.generic_type = generic_type;
        self.code
            .local(0x36 + type_offset(&descriptor), slot, slots(&descriptor), 0)?;
        Ok(slot)
    }

    fn binding_type_annotations(
        &self,
        binding: &BindingType,
        modifiers: &[VariableModifier],
        dimensions: &[ArrayDimension],
    ) -> Result<TypeAnnotations> {
        let ty = match binding {
            BindingType::Explicit(ty) => Some(ty),
            BindingType::Var(_) => None,
        };
        self.code_type_annotations(
            CodeTypeUse {
                ty,
                declaration: Some((AnnotationTarget::LocalVariable, modifiers)),
                resolved_class: None,
                target: TypeAnnotationTarget::Field,
            },
            dimensions
                .iter()
                .map(|dimension| dimension.annotations.as_slice()),
        )
    }

    fn set_local_type_annotations(
        &mut self,
        name: &str,
        resource: bool,
        annotations: TypeAnnotations,
    ) {
        if !annotations.is_empty() {
            self.locals.get_mut(name).unwrap().type_annotations = Some(LocalTypeAnnotations {
                start: self.code.position(),
                assigned_on_entry: false,
                declaration: Rc::new(LocalAnnotation {
                    resource,
                    annotations,
                }),
            });
        }
    }

    fn append_local_initializer(
        &mut self,
        tree: &dyn BodySyntax,
        initializer: ExprId,
        (declared, generic_type): (Option<String>, Option<GenericType>),
    ) -> Result<(String, Option<GenericType>)> {
        if let Some(descriptor) = declared {
            self.append_assignment_expression(
                tree,
                initializer,
                &descriptor,
                generic_type.as_ref(),
            )?;
            Ok((descriptor, generic_type))
        } else {
            self.append_inferred_initializer(tree, initializer)
        }
    }

    fn append_inferred_initializer(
        &mut self,
        tree: &dyn BodySyntax,
        mut id: ExprId,
    ) -> Result<(String, Option<GenericType>)> {
        let get = tree;
        while let ExprKind::Parenthesized(inner) = get.expression(id).kind {
            id = inner;
        }
        ensure!(
            !matches!(
                get.expression(id).kind,
                ExprKind::Lambda { .. }
                    | ExprKind::MethodReference { .. }
                    | ExprKind::ArrayInitializer(_)
            ),
            "var initializer requires a standalone expression"
        );
        if let ExprKind::Conditional {
            condition,
            then_value,
            else_value,
        } = get.expression(id).kind
        {
            let value = self.append_conditional(get, [condition, then_value, else_value], None)?;
            ensure!(
                !value.descriptor.is_empty(),
                "cannot infer local variable type from null"
            );
            return Ok((value.descriptor, value.generic_type));
        }
        if let ExprKind::Switch { selector, arms } = &get.expression(id).kind {
            // Infer the result where the yield occurs, while the locals
            // introduced by the rule are still in scope.
            self.switch(tree, *selector, arms, Some(("", None)))?;
            return self.flow.inferred_switch.take().context("switch has no result");
        }
        if control::branching_expression(get, id) {
            self.emit_boolean(get, id)?;
            return Ok(("Z".into(), None));
        }
        let value = self.expression(get, id)?;
        ensure!(
            !matches!(value.descriptor.as_str(), "" | "V"),
            "cannot infer local variable type from null or void"
        );
        self.code.append(value.code)?;
        Ok((value.descriptor, value.generic_type))
    }

    fn expression_statement(&mut self, get: &dyn BodySyntax, id: ExprId) -> Result<()> {
        let (value, _) = self.expression_context(get, id, None, Some("V"))?;
        self.code.append(value.code)?;
        discard(&mut self.code, &value.descriptor)
    }

    fn append_assignment_expression(
        &mut self,
        tree: &dyn BodySyntax,
        mut id: ExprId,
        target: &str,
        generic_type: Option<&GenericType>,
    ) -> Result<()> {
        let get = tree;
        while let ExprKind::Parenthesized(inner) = get.expression(id).kind {
            id = inner;
        }
        if let ExprKind::Conditional {
            condition,
            then_value,
            else_value,
        } = get.expression(id).kind
        {
            self.append_conditional_assignment(
                get,
                id,
                [condition, then_value, else_value],
                target,
                generic_type,
            )
        } else if let ExprKind::Switch { selector, arms } = &get.expression(id).kind {
            self.switch(tree, *selector, arms, Some((target, generic_type)))
        } else if matches!(get.expression(id).kind, ExprKind::ArrayInitializer(_)) {
            let value = self.array_initializer(get, id, target, generic_type)?;
            self.code.append(value.code)
        } else if target == "Z" && control::branching_expression(get, id) {
            self.emit_boolean(get, id)
        } else if let Some(constant) = self
            .constant(get, id)
            .and_then(|value| value.assigned_to(target))
        {
            let value = self.load_constant(&constant)?;
            self.code.append(value.code)
        } else {
            let value = self.assignment_value(get, id, target, generic_type)?;
            self.code.append(value.code)
        }
    }

    fn assignment_value(
        &mut self,
        get: &dyn BodySyntax,
        expression: ExprId,
        descriptor: &str,
        generic_type: Option<&GenericType>,
    ) -> Result<Value> {
        if let Some(constant) = self
            .constant(get, expression)
            .and_then(|value| value.assigned_to(descriptor))
        {
            let mut value = self.load_constant(&constant)?;
            value.descriptor = descriptor.into();
            return Ok(value);
        }
        let target = generic_type
            .cloned()
            .or_else(|| crate::java::compiler::signature::field(descriptor))
            .map(|ty| InvocationTypeArgument {
                ty,
                erasure: descriptor.into(),
            });
        let mut value = self.targeted_expression(get, expression, target.as_ref())?;
        self.check_generic_assignment(&value, generic_type)?;
        self.assignment_conversion(&mut value, descriptor)?;
        Ok(value)
    }

    pub(super) fn finish_class_initializer(self) -> Result<Body> {
        let flag = &self.class.assertions;
        let prologue = flag
            .used()
            .then(|| flag.initialize(&self.class.name, self.pool))
            .transpose()?;
        self.finish_with_prologue(prologue)
    }

    pub(super) fn finish(self) -> Result<Body> {
        self.finish_with_prologue(None)
    }

    fn finish_with_prologue(mut self, prologue: Option<Code>) -> Result<Body> {
        if !self.class.anonymous.discovering {
            self.check_declared_exceptions()?;
        }
        if self.reachable {
            self.require_initialized_finals()?;
            ensure!(
                self.result == "V",
                "method can complete without returning a value"
            );
            if let Some(position) = self.return_position {
                self.mark_line(self.code.position(), position);
            }
            self.code.op(&[0xb1], 0, 0)?;
        }
        self.close_local_scopes(0..self.scope.len());
        if self.receiver_slot && self.class.debug.is_some_and(|debug| debug.variables) {
            let ty = self.class.resolver.source_class_type(self.class.owner);
            self.code.debug_variable(
                0, 0, true, "this".into(), format!("L{};", self.class.name), Some(ty.signature()),
            );
        }
        let frames = self.flow.finish(&mut self.code)?;
        if let Some(mut prologue) = prologue {
            self.code.add_frames(frames);
            self.code.add_handlers(self.handlers);
            prologue.append(self.code)?;
            prologue.body(self.max_locals, Vec::new(), Vec::new())
        } else {
            self.code.body(self.max_locals, frames, self.handlers)
        }
    }

    fn convert_arguments(
        &mut self,
        arguments: &mut Vec<Value>,
        phase: InvocationPhase,
        descriptor: &str,
        conversions: &[InvocationConversion],
    ) -> Result<()> {
        let (formals, _) = method_signature(descriptor).context("invalid invocation descriptor")?;
        let (fixed, variable) = if phase == InvocationPhase::VariableArity {
            let (array, fixed) = formals
                .split_last()
                .context("varargs declaration is missing its array parameter")?;
            (fixed, Some(*array))
        } else {
            ensure!(
                formals.len() == arguments.len(),
                "incorrect invocation arity"
            );
            (formals.as_slice(), None)
        };
        ensure!(
            arguments.len() >= fixed.len() && arguments.len() == conversions.len(),
            "incorrect invocation arity"
        );
        for ((argument, &formal), &conversion) in arguments.iter_mut().zip(fixed).zip(conversions) {
            self.convert_value(argument, formal, conversion)?;
        }
        if let Some(array) = variable {
            let element = array
                .strip_prefix('[')
                .context("varargs parameter must be an array")?;
            let mut trailing = arguments.split_off(fixed.len());
            for (argument, &conversion) in trailing.iter_mut().zip(&conversions[fixed.len()..]) {
                self.convert_value(argument, element, conversion)?;
            }
            arguments.push(self.array_values(array, trailing)?);
        }
        Ok(())
    }

    fn convert_bound_constructor(
        &mut self,
        arguments: &mut Vec<Value>,
        binding: &ConstructorBinding,
    ) -> Result<()> {
        self.convert_arguments(
            arguments,
            binding.phase,
            &binding.invocation_descriptor,
            &binding.argument_conversions,
        )
    }

    fn enclosing_argument(
        &mut self,
        binding: &ConstructorBinding,
        explicit: Option<Value>,
    ) -> Result<Option<Code>> {
        let code = match binding.enclosing_instance {
            Some(EnclosingInstance::Explicit(_)) => {
                let mut value = explicit.context("missing enclosing expression")?;
                self.check_nonnull_reference(&mut value.code)?;
                value.code
            }
            Some(EnclosingInstance::Lexical(id) | EnclosingInstance::ConstructorParameter(id)) => {
                self.lexical_this(id)?.code
            }
            None => return Ok(None),
        };
        Ok(Some(code))
    }

    fn check_nonnull_reference(&mut self, code: &mut Code) -> Result<()> {
        let require = self.pool.member(
            10,
            "java/util/Objects",
            "requireNonNull",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
        )?;
        code.op(&[0x59], 1, 2)?; // retain the qualifier's verification type
        code.indexed(0xb8, require, 1, 1)?;
        code.op(&[0x57], 1, 0)
    }

    fn lexical_receiver(&self, qualifier: Class) -> Option<TypeId> {
        let mut candidate = Class::Source(self.class.owner);
        while let Class::Source(id) = candidate {
            // Simple-name lookup already identified the lexical class. A
            // subclass nested in it does not inherit its private members.
            // Only a binary qualifier (e.g. Object) needs a subtype search.
            if candidate == qualifier
                || matches!(qualifier, Class::Binary(_))
                    && self.class.resolver.is_subclass(candidate, qualifier)
            {
                return Some(id);
            }
            candidate = self.class.resolver.constructor_outer(candidate)?;
        }
        None
    }

    fn lexical_this(&mut self, owner: TypeId) -> Result<Value> {
        ensure!(
            !self.static_context,
            "this is unavailable in a static context"
        );
        let mut code = Code::default();
        let mut current = Class::Source(self.class.owner);
        let target = Class::Source(owner);
        if self.before_super {
            ensure!(
                current != target,
                "this is unavailable before constructor delegation"
            );
            current = self
                .class
                .resolver
                .constructor_outer(current)
                .context("no enclosing instance before constructor delegation")?;
            code.op(&[0x2b], 0, 1)?; // enclosing constructor parameter
        } else if let Some(scope) = &mut self.lambda_scope {
            let root = scope
                .receiver_root
                .context("this is unavailable before constructor delegation")?;
            ensure!(
                root == self.class.owner || owner != self.class.owner,
                "this is unavailable before constructor delegation"
            );
            scope.uses_receiver = true;
            current = Class::Source(root);
            code.op(&[0x2a], 0, 1)?; // captured receiver
        } else {
            code.op(&[0x2a], 0, 1)?;
        }
        while current != target {
            let Class::Source(id) = current else {
                bail!("type is not lexically enclosing");
            };
            let outer = self
                .class
                .resolver
                .constructor_outer(current)
                .context("type is not lexically enclosing")?;
            let name = self
                .class
                .resolver
                .outer_instance_field(id)
                .context("missing synthetic enclosing field")?;
            let descriptor = format!("L{};", self.class.internal_name(outer));
            let field =
                self.pool
                    .member(9, &self.class.internal_name(current), &name, &descriptor)?;
            code.indexed(0xb4, field, 1, 1)?;
            current = outer;
        }
        let generic_type = self.class.resolver.source_class_type(owner);
        Ok(Value {
            descriptor: format!("L{};", self.class.internal_name(target)),
            generic_type: generic_type.requires_signature().then_some(generic_type),
            code,
        })
    }

    fn constructor_target(&self, binding: &ConstructorBinding) -> Result<(String, u16)> {
        let descriptor = self
            .class
            .captures
            .descriptor(binding.constructor.declaring_class, &binding.descriptor);
        let accessor = self.class.private_accessor(
            binding.constructor.declaring_class,
            binding.access,
            Access::Constructor,
            "<init>",
            &descriptor,
        )?;
        Ok(accessor.map_or_else(
            || (descriptor, 0),
            |accessor| (accessor.descriptor, accessor.extra_arguments),
        ))
    }

    fn assignment_conversion(&mut self, value: &mut Value, target: &str) -> Result<()> {
        let source = self.class.source;
        let resolver = self.class.resolver;
        let Some(conversion) = resolver
            .assignment_conversion(source, &value.descriptor, target)
            .or_else(|| {
                resolver
                    .intersection_widens(source, value.generic_type.as_ref(), target)
                    .then_some(InvocationConversion::WidenReference)
            })
        else {
            bail!("cannot assign JVM type {:?} to {target}", value.descriptor);
        };
        self.convert_value(value, target, conversion)
    }

    fn check_generic_assignment(&self, value: &Value, target: Option<&GenericType>) -> Result<()> {
        let Some(target) = target else {
            return Ok(());
        };
        let erased;
        let actual = if let Some(actual) = &value.generic_type {
            actual
        } else {
            erased = crate::java::compiler::signature::field(&value.descriptor);
            let Some(actual) = &erased else {
                return Ok(());
            }; // null
            actual
        };
        ensure!(
            self.class
                .resolver
                .scoped_generic_assignment(self.class.owner, self.type_scope().parameters, actual, target)?,
            "incompatible generic assignment from {} to {}",
            actual.signature(),
            target.signature()
        );
        Ok(())
    }

    fn convert_value(
        &mut self,
        value: &mut Value,
        target: &str,
        conversion: InvocationConversion,
    ) -> Result<()> {
        use InvocationConversion::{Box, BoxAndWidenReference, Unbox, UnboxAndWidenPrimitive};

        match conversion {
            InvocationConversion::WidenReference
                if self.intersection_verifier_cast(value, target) =>
            {
                let class = self.pattern_class_index(target)?;
                value.code.indexed(0xc0, class, 1, 1)?;
                value.descriptor = target.to_owned();
                Ok(())
            }
            Box | BoxAndWidenReference => {
                let &(primitive, reference, _) = WRAPPERS
                    .iter()
                    .find(|&&(primitive, _, _)| value.descriptor == primitive)
                    .context("invalid boxing source type")?;
                let owner = &reference[1..reference.len() - 1];
                let method =
                    self.pool
                        .member(10, owner, "valueOf", &format!("({primitive}){reference}"))?;
                value.code.indexed(0xb8, method, slots(primitive), 1)?;
                value.descriptor = target.into();
                Ok(())
            }
            Unbox | UnboxAndWidenPrimitive => {
                let &(primitive, reference, accessor) = WRAPPERS
                    .iter()
                    .find(|&&(_, reference, _)| value.descriptor == reference)
                    .context("invalid unboxing source type")?;
                let owner = &reference[1..reference.len() - 1];
                let method = self
                    .pool
                    .member(10, owner, accessor, &format!("(){primitive}"))?;
                value.code.indexed(0xb6, method, 1, slots(primitive))?;
                value.descriptor = primitive.into();
                if conversion == UnboxAndWidenPrimitive {
                    convert(value, target, InvocationConversion::WidenPrimitive)?;
                }
                Ok(())
            }
            _ => convert(value, target, conversion),
        }
    }

    fn intersection_verifier_cast(&self, value: &Value, target: &str) -> bool {
        let source = self.class.source;
        let resolver = self.class.resolver;
        matches!(value.generic_type, Some(GenericType::Intersection(_)))
            && resolver
                .assignment_conversion(source, &value.descriptor, target)
                .is_none()
            && resolver.intersection_widens(source, value.generic_type.as_ref(), target)
    }
}

fn has_final_modifier(modifiers: &[VariableModifier]) -> Result<bool> {
    let final_count = modifiers
        .iter()
        .filter(|modifier| matches!(modifier, VariableModifier::Final(_)))
        .count();
    ensure!(final_count <= 1, "duplicate final modifier");
    Ok(final_count == 1)
}

pub(super) fn parameter_slots(descriptor: &str) -> Result<u16> {
    let (parameters, _) = method_signature(descriptor).context("invalid method descriptor")?;
    let count: usize = parameters.iter().map(|ty| usize::from(slots(ty))).sum();
    ensure!(
        count <= 255,
        "method descriptor exceeds 255 parameter slots"
    );
    Ok(count as u16)
}

pub(super) fn slots(descriptor: &str) -> u16 {
    match descriptor {
        "V" => 0,
        "J" | "D" => 2,
        _ => 1,
    }
}

pub(super) fn type_offset(descriptor: &str) -> u8 {
    match descriptor {
        "J" => 1,
        "F" => 2,
        "D" => 3,
        "Z" | "B" | "C" | "S" | "I" => 0,
        _ => 4,
    }
}

fn discard(code: &mut Code, descriptor: &str) -> Result<()> {
    match slots(descriptor) {
        0 => Ok(()),
        1 => code.op(&[0x57], 1, 0),
        _ => code.op(&[0x58], 2, 0),
    }
}

fn move_receiver_below_value(code: &mut Code, width: u16) -> Result<()> {
    if width == 1 {
        code.op(&[0x5f], 2, 2) // swap
    } else {
        code.op(&[0x5b], 3, 4)?; // dup_x2
        code.op(&[0x57], 1, 0) // pop
    }
}

fn convert(value: &mut Value, target: &str, conversion: InvocationConversion) -> Result<()> {
    use InvocationConversion::{Identity, WidenPrimitive, WidenReference};
    match conversion {
        Identity | WidenReference => {}
        WidenPrimitive => {
            let opcode = match (type_offset(&value.descriptor), type_offset(target)) {
                (0, 0) => None,
                (0, 1..=3) => Some(0x84 + type_offset(target)),
                (1, 2..=3) => Some(0x87 + type_offset(target)),
                (2, 3) => Some(0x8d),
                _ => bail!("unsupported primitive conversion"),
            };
            if let Some(opcode) = opcode {
                value
                    .code
                    .op(&[opcode], slots(&value.descriptor), slots(target))?;
            }
        }
        _ => bail!("boxing and unboxing are unsupported in classfile generation"),
    }
    value.descriptor = target.into();
    Ok(())
}

fn append_arguments(
    pool: &mut Pool,
    code: &mut Code,
    arguments: Vec<Value>,
    mut prefix: Vec<VerificationType>,
) -> Result<()> {
    let needs_prefix = arguments.iter().any(|argument| argument.code.has_frames());
    for argument in arguments {
        code.append_with_stack(argument.code, &prefix)?;
        if needs_prefix {
            prefix.push(VerificationType::descriptor(pool, &argument.descriptor)?);
        }
    }
    Ok(())
}
