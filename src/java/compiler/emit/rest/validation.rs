//! Link only constrained routes. Keep the resolved Method in the generated
//! servlet class and use the deployment validator after parameter binding.
use super::super::classfile::Member;
use super::*;
use crate::java::classfile::{FINAL, PRIVATE, RuntimeAnnotation, STATIC};

const VALIDATOR: &str = "jakarta/validation/Validator";
const EXEC: &str = "jakarta/validation/executable/ExecutableValidator";
const METHOD: &str = "Ljava/lang/reflect/Method;";
const CLASS: &str = "java/lang/Class";
pub(crate) const VALIDATION_ERROR: &str = "jakarta/validation/ValidationException";
pub(crate) const VIOLATION: &str = "jakarta/validation/ConstraintViolationException";

#[derive(Default)]
pub(crate) struct Validation {
    pub bean: bool,
    pub invalid_override: bool,
    pub parameters: bool,
    pub result: bool,
    pub types: Vec<String>,
}

pub(super) fn field(name: &str, descriptor: &str, access: u16) -> Member {
    Member {
        name: name.into(),
        descriptor: descriptor.into(),
        access,
        body: None,
        parameters: vec![],
        signature: None,
        exceptions: vec![],
        annotations: Default::default(),
    }
}

#[derive(Default)]
pub(super) struct Checks {
    fields: Vec<Member>,
    init: Code,
    init_locals: u16,
    validator: Option<u16>,
    patterns: BTreeMap<String, u16>,
    injection_plans: BTreeMap<(String, String, String, usize), u16>,
}

fn parameter_types(pool: &mut Pool, init: &mut Code, types: &[impl AsRef<str>]) -> Result<()> {
    init.indexed(0x13, pool.integer(types.len() as i32)?, 0, 1)?;
    init.indexed(0xbd, pool.class(CLASS)?, 1, 1)?;
    for (index, ty) in types.iter().enumerate() {
        init.op(&[0x59], 1, 2)?;
        init.indexed(0x13, pool.integer(index as i32)?, 0, 1)?;
        if let Some(wrapper) = parameter::wrapper(ty.as_ref()) {
            init.indexed(
                0xb2,
                pool.member(9, wrapper, "TYPE", "Ljava/lang/Class;")?,
                0,
                1,
            )?;
        } else {
            let ty = ty.as_ref();
            let owner = ty
                .strip_prefix('L')
                .and_then(|s| s.strip_suffix(';'))
                .unwrap_or(ty);
            init.indexed(0x13, pool.class(owner)?, 0, 1)?;
        }
        init.op(&[0x53], 3, 0)?;
    }
    Ok(())
}

pub(super) struct InjectionConverters<'a> {
    pub servlet: &'a str,
    pub checks: &'a mut Checks,
    pub enabled: bool,
}

impl InjectionConverters<'_> {
    pub(super) fn resolve(
        &mut self,
        pool: &mut Pool,
        owner: &str,
        name: &str,
        descriptor: &str,
        index: usize,
        binding: &Binding,
    ) -> Result<Option<u16>> {
        if !self.enabled
            || matches!(
                binding.input,
                Input::Bean(_) | Input::Sse | Input::EventSink
            )
        {
            return Ok(None);
        }
        // Multiple resource methods may inject the same member. Evaluate
        // its default once and keep the provider's instance for that site.
        let key = (
            owner.to_owned(),
            name.to_owned(),
            descriptor.to_owned(),
            index,
        );
        if let Some(&slot) = self.checks.injection_plans.get(&key) {
            return Ok(Some(slot));
        }
        let init = &mut self.checks.init;
        init.indexed(0x13, pool.class(owner)?, 0, 1)?;
        if name != "<init>" {
            literal(pool, init, name)?;
        }
        let (lookup, signature, count, prepare, member) = if descriptor.starts_with('(') {
            let (types, _) = crate::java::compiler::resolve::method_signature(descriptor)
                .ok_or_else(|| anyhow::anyhow!("invalid REST injection descriptor {descriptor}"))?;
            parameter_types(pool, init, &types)?;
            if name == "<init>" {
                (
                    "getConstructor",
                    "([Ljava/lang/Class;)Ljava/lang/reflect/Constructor;",
                    2,
                    "prepareRestConstructor",
                    "Constructor",
                )
            } else {
                (
                    "getDeclaredMethod",
                    "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;",
                    3,
                    "prepareRestSetter",
                    "Method",
                )
            }
        } else {
            (
                "getDeclaredField",
                "(Ljava/lang/String;)Ljava/lang/reflect/Field;",
                2,
                "prepareRestField",
                "Field",
            )
        };
        init.indexed(0xb6, pool.member(10, CLASS, lookup, signature)?, count, 1)?;
        let slot = self
            .checks
            .prepare(self.servlet, pool, prepare, member, index, binding)?;
        self.checks.injection_plans.insert(key, slot);
        Ok(Some(slot))
    }
}

pub(super) struct Bound {
    validator: u16,
    method: Option<u16>,
    receiver: u16,
    violations: Option<u16>,
}

impl Checks {
    // Pattern is immutable. Share it across HTTP verbs, retaining only
    // the request-specific matcher in the generated service method.
    pub(super) fn pattern(
        &mut self,
        servlet: &str,
        pool: &mut Pool,
        expression: &str,
    ) -> Result<u16> {
        if let Some(field) = self.patterns.get(expression) {
            return Ok(*field);
        }
        let name = format!("path{}", self.patterns.len());
        let descriptor = "Ljava/util/regex/Pattern;";
        let id = pool.member(9, servlet, &name, descriptor)?;
        self.fields
            .push(field(&name, descriptor, PRIVATE | STATIC | FINAL));
        literal(pool, &mut self.init, expression)?;
        self.init.indexed(
            0xb8,
            pool.member(
                10,
                "java/util/regex/Pattern",
                "compile",
                "(Ljava/lang/String;)Ljava/util/regex/Pattern;",
            )?,
            1,
            1,
        )?;
        self.init.indexed(0xb3, id, 1, 0)?;
        self.patterns.insert(expression.to_owned(), id);
        Ok(id)
    }

    // Build the selected offers once. A disabled entry has no line break,
    // so rest_media::resource skips it while preserving the invocation index.
    pub(super) fn selected_media(
        &mut self,
        pool: &mut Pool,
        servlet: &str,
        candidates: &[Endpoint],
    ) -> Result<u16> {
        use crate::wasm::archive_runtime::rest_media;
        let name = format!("media{}", self.fields.len());
        let desc = "Ljava/lang/String;";
        let id = pool.member(9, servlet, &name, desc)?;
        self.fields.push(field(&name, desc, PRIVATE | STATIC | FINAL));
        self.init_locals = 1;
        let code = &mut self.init;
        let locals = [VerificationType::Object(pool.class("[Ljava/lang/String;")?)];
        code.indexed(0x13, pool.integer(candidates.len() as i32)?, 0, 1)?;
        code.indexed(0xbd, pool.class(STRING)?, 1, 1)?;
        code.op(&[0x4b], 1, 0)?;
        for (i, endpoint) in candidates.iter().enumerate() {
            let index = pool.integer(i as i32)?;
            code.op(&[0x2a], 0, 1)?;
            code.indexed(0x13, index, 0, 1)?;
            literal(pool, code, "-")?;
            code.op(&[0x53], 3, 0)?;
            registration::enabled(pool, code, endpoint.registration.unwrap())?;
            emit_if(code, &locals, 0x9a, 1, |c| {
                c.op(&[0x2a], 0, 1)?;
                c.indexed(0x13, index, 0, 1)?;
                literal(pool, c, &rest_media::candidate(&endpoint.consumes, &endpoint.media))?;
                c.op(&[0x53], 3, 0)
            })?;
        }
        literal(pool, code, "\n\n")?;
        code.op(&[0x2a], 0, 1)?;
        code.indexed(0xb8, pool.member(10, STRING, "join",
            "(Ljava/lang/CharSequence;[Ljava/lang/CharSequence;)Ljava/lang/String;")?, 2, 1)?;
        code.indexed(0xb3, id, 1, 0)?;
        Ok(id)
    }

    pub(super) fn finish(self, methods: &mut Vec<Member>) -> Result<Vec<Member>> {
        if self.init.position() != 0 {
            let mut code = self.init;
            code.op(&[0xb1], 0, 0)?;
            let mut init = field("<clinit>", "()V", STATIC);
            init.body = Some(code.body(self.init_locals, vec![], vec![])?);
            methods.push(init);
        }
        Ok(self.fields)
    }

    // Share the class initializer lookup with message body writers.
    pub(super) fn resource_method(
        &mut self,
        servlet: &str,
        pool: &mut Pool,
        endpoint: &Endpoint,
    ) -> Result<Option<u16>> {
        let v = &endpoint.validation;
        if !v.parameters
            && !v.result
            && !endpoint.writers
            && !endpoint.readers
            && !endpoint.parameter_providers
        {
            return Ok(None);
        }
        let name = format!("endpoint{}", self.fields.len());
        let id = pool.member(9, servlet, &name, METHOD)?;
        self.fields
            .push(field(&name, METHOD, PRIVATE | STATIC | FINAL));
        let init = &mut self.init;
        init.indexed(0x13, pool.class(&endpoint.resource.class)?, 0, 1)?;
        literal(pool, init, &endpoint.name)?;
        parameter_types(pool, init, &v.types)?;
        init.indexed(
            0xb6,
            pool.member(
                10,
                CLASS,
                "getMethod",
                "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;",
            )?,
            3,
            1,
        )?;
        init.indexed(0xb3, id, 1, 0)?;
        Ok(Some(id))
    }

    pub(super) fn converter(
        &mut self,
        servlet: &str,
        pool: &mut Pool,
        method: u16,
        index: usize,
        binding: &Binding,
    ) -> Result<u16> {
        self.init.indexed(0xb2, method, 0, 1)?;
        self.prepare(
            servlet,
            pool,
            "prepareRestConverter",
            "Method",
            index,
            binding,
        )
    }

    fn prepare(
        &mut self,
        servlet: &str,
        pool: &mut Pool,
        operation: &str,
        member: &str,
        index: usize,
        binding: &Binding,
    ) -> Result<u16> {
        let name = format!("parameter{}", self.fields.len());
        let descriptor = "[Ljava/lang/Object;";
        let slot = pool.member(9, servlet, &name, descriptor)?;
        self.fields
            .push(field(&name, descriptor, PRIVATE | STATIC | FINAL));
        let init = &mut self.init;
        init.indexed(0x13, pool.integer(index as i32)?, 0, 1)?;
        if let Some(default) = &binding.default {
            literal(pool, init, default)?;
        } else {
            init.op(&[0x01], 0, 1)?;
        }
        let required = matches!(&binding.converter, Some(Converter::Required(_)));
        init.op(&[if required { 0x04 } else { 0x03 }], 0, 1)?;
        init.indexed(
            0xb8,
            pool.member(
                10,
                "unjw/internal/ArchiveServletRequest",
                operation,
                &format!("(Ljava/lang/reflect/{member};ILjava/lang/String;Z)[Ljava/lang/Object;"),
            )?,
            4,
            1,
        )?;
        init.indexed(0xb3, slot, 1, 0)?;
        Ok(slot)
    }

    pub(super) fn bind(
        &mut self,
        servlet: &str,
        method: Option<u16>,
        pool: &mut Pool,
        code: &mut Code,
        locals: &mut Vec<VerificationType>,
        next: &mut u16,
        endpoint: &Endpoint,
    ) -> Result<Option<Bound>> {
        let v = &endpoint.validation;
        if !v.bean && !v.parameters && !v.result {
            return Ok(None);
        }
        let validator = match self.validator {
            Some(id) => id,
            None => {
                let mut member = field("validator", "Ljakarta/validation/Validator;", PRIVATE);
                member
                    .annotations
                    .declaration
                    .visible
                    .push(RuntimeAnnotation {
                        descriptor: "Ljakarta/inject/Inject;".into(),
                        elements: Default::default(),
                    });
                let id = pool.member(9, servlet, &member.name, &member.descriptor)?;
                self.fields.push(member);
                self.validator = Some(id);
                id
            }
        };
        let receiver = *next;
        *next += 1;
        code.local(0x3a, receiver, 1, 0)?;
        locals.push(VerificationType::Object(
            pool.class(&endpoint.resource.class)?,
        ));
        // A broad Throwable mapper must not displace the built-in
        // ValidationException mapping. Retain the Set only when a matching
        // application mapper can observe it.
        let violations = if endpoint.mappers.iter().any(|mapper| {
            mapper.holder.is_some() && matches!(mapper.error.as_str(), VIOLATION | VALIDATION_ERROR)
        }) {
            let slot = *next;
            *next += 1;
            code.op(&[0x01], 0, 1)?;
            code.local(0x3a, slot, 1, 0)?;
            locals.push(VerificationType::Object(pool.class("java/util/Set")?));
            Some(slot)
        } else {
            None
        };
        Ok(Some(Bound {
            validator,
            method,
            receiver,
            violations,
        }))
    }
}

impl Bound {
    fn start(&self, pool: &mut Pool, c: &mut Code, executable: bool) -> Result<()> {
        c.op(&[0x2a], 0, 1)?;
        c.indexed(0xb4, self.validator, 1, 1)?;
        if executable {
            interface(
                c,
                pool.member(
                    11,
                    VALIDATOR,
                    "forExecutables",
                    "()Ljakarta/validation/executable/ExecutableValidator;",
                )?,
                1,
                1,
            )?;
        }
        c.local(0x19, self.receiver, 0, 1)?;
        if executable {
            c.indexed(0xb2, self.method.unwrap(), 0, 1)?;
        }
        Ok(())
    }

    fn check(
        &self,
        pool: &mut Pool,
        c: &mut Code,
        locals: &[VerificationType],
        operation: &str,
    ) -> Result<()> {
        c.op(&[0x03], 0, 1)?;
        c.indexed(0xbd, pool.class(CLASS)?, 1, 1)?;
        let (owner, descriptor, args, error) = match operation {
            "validate" => (
                VALIDATOR,
                "(Ljava/lang/Object;[Ljava/lang/Class;)Ljava/util/Set;",
                3,
                400,
            ),
            "validateParameters" => (
                EXEC,
                "(Ljava/lang/Object;Ljava/lang/reflect/Method;[Ljava/lang/Object;[Ljava/lang/Class;)Ljava/util/Set;",
                5,
                400,
            ),
            _ => (
                EXEC,
                "(Ljava/lang/Object;Ljava/lang/reflect/Method;Ljava/lang/Object;[Ljava/lang/Class;)Ljava/util/Set;",
                5,
                500,
            ),
        };
        interface(c, pool.member(11, owner, operation, descriptor)?, args, 1)?;
        if let Some(slot) = self.violations {
            c.op(&[0x59], 1, 2)?;
            c.local(0x3a, slot, 1, 0)?;
        }
        interface(c, pool.member(11, "java/util/Set", "isEmpty", "()Z")?, 1, 1)?;
        emit_if(c, locals, 0x99, 1, |c| {
            let Some(slot) = self.violations else {
                return status(pool, c, error);
            };
            c.indexed(0xbb, pool.class(VIOLATION)?, 0, 1)?;
            c.op(&[0x59], 1, 2)?;
            c.local(0x19, slot, 0, 1)?;
            c.indexed(
                0xb7,
                pool.member(10, VIOLATION, "<init>", "(Ljava/util/Set;)V")?,
                2,
                0,
            )?;
            c.op(&[0xbf], 1, 0)
        })
    }

    pub(super) fn before(
        &self,
        pool: &mut Pool,
        c: &mut Code,
        locals: &[VerificationType],
        v: &Validation,
        args: &[parameter::Argument],
    ) -> Result<()> {
        if v.bean {
            self.start(pool, c, false)?;
            self.check(pool, c, locals, "validate")?;
        }
        if v.parameters {
            self.start(pool, c, true)?;
            c.indexed(0x13, pool.integer(args.len() as i32)?, 0, 1)?;
            c.indexed(0xbd, pool.class("java/lang/Object")?, 1, 1)?;
            for (n, arg) in args.iter().enumerate() {
                c.op(&[0x59], 1, 2)?;
                c.indexed(0x13, pool.integer(n as i32)?, 0, 1)?;
                let width = arg.load(c)?;
                let ty = &v.types[n];
                if let Some(wrapper) = parameter::wrapper(ty) {
                    let descriptor = format!("({ty})L{wrapper};");
                    c.indexed(
                        0xb8,
                        pool.member(10, wrapper, "valueOf", &descriptor)?,
                        width,
                        1,
                    )?;
                }
                c.op(&[0x53], 3, 0)?;
            }
            self.check(pool, c, locals, "validateParameters")?;
        }
        c.local(0x19, self.receiver, 0, 1)
    }

    pub(super) fn after(
        &self,
        pool: &mut Pool,
        c: &mut Code,
        locals: &[VerificationType],
        slot: u16,
    ) -> Result<()> {
        self.start(pool, c, true)?;
        c.local(0x19, slot, 0, 1)?;
        self.check(pool, c, locals, "validateReturnValue")
    }
}
