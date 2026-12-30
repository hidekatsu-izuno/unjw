use std::collections::HashMap;

use anyhow::{Context, Result, ensure};

use crate::java::classfile::{BRIDGE, PRIVATE, PROTECTED, PUBLIC, STATIC, SYNTHETIC};

use super::{
    ClassEmitter,
    body::{slots, type_offset},
    classfile::{Code, Member, Pool},
    method_signature,
};

impl ClassEmitter<'_, '_> {
    pub(super) fn add_bridges(
        &self,
        pool: &mut Pool,
        methods: &mut Vec<Member>,
        is_interface: bool,
    ) -> Result<()> {
        let mut bridges = Vec::new();
        let mut targets = HashMap::new();
        let diamond = self.anonymous.uses_diamond(self.owner);
        for method in methods.iter() {
            let requires_override = method.annotations.declaration.requires_override
                || (diamond && method.access & PRIVATE == 0 && !method.name.starts_with('<'));
            if method.access & (STATIC | PRIVATE) != 0 || method.name.starts_with('<') {
                ensure!(
                    !requires_override,
                    "method {} cannot override a supertype method",
                    method.name
                );
                continue;
            }
            let (descriptors, deprecated_override) = self.resolver.override_bridges(
                self.owner,
                &method.name,
                (&method.descriptor, method.signature.as_deref()),
                method.access,
                &method.exceptions,
                requires_override,
                self.deprecation.is_some(),
            )?;
            if let (Some(warnings), Some(start)) = (self.deprecation, deprecated_override) {
                let span = crate::java::compiler::Span {
                    start,
                    end: start + method.name.encode_utf16().count(),
                };
                warnings.borrow_mut().push((self.source, span));
            }
            for descriptor in descriptors {
                ensure!(
                    !methods
                        .iter()
                        .any(|other| other.name == method.name && other.descriptor == descriptor),
                    "bridge for {} conflicts with declared method {descriptor}",
                    method.name
                );
                if let Some(target) = targets.insert(
                    (method.name.as_str(), descriptor.clone()),
                    &method.descriptor,
                ) {
                    ensure!(
                        target == &method.descriptor,
                        "conflicting erased overrides of {}",
                        method.name
                    );
                    continue;
                }
                bridges.push(self.bridge(pool, method, descriptor, is_interface)?);
            }
        }
        methods.extend(bridges);
        Ok(())
    }

    fn bridge(
        &self,
        pool: &mut Pool,
        target: &Member,
        descriptor: String,
        is_interface: bool,
    ) -> Result<Member> {
        let (formals, result) =
            method_signature(&descriptor).context("invalid bridge descriptor")?;
        let (parameters, output) =
            method_signature(&target.descriptor).context("invalid bridge target")?;
        let mut code = Code::default();
        code.op(&[0x2a], 0, 1)?; // aload_0
        let mut slot = 1_u16;
        for (from, to) in formals.into_iter().zip(parameters) {
            let width = slots(from);
            code.local(0x15 + type_offset(from), slot, 0, width)?;
            slot += width;
            if from != to {
                bridge_cast(&mut code, pool, to)?;
            }
        }
        let tag = if is_interface { 11 } else { 10 };
        let method = pool.member(tag, &self.name, &target.name, &target.descriptor)?;
        if is_interface {
            let [high, low] = method.to_be_bytes();
            code.op(
                &[0xb9, high, low, u8::try_from(slot)?, 0],
                slot,
                slots(output),
            )?;
        } else {
            code.indexed(0xb6, method, slot, slots(output))?;
        }
        if output != result
            && self
                .resolver
                .assignment_conversion(self.source, output, result)
                .is_none()
        {
            bridge_cast(&mut code, pool, result)?;
        }
        let opcode = if result == "V" {
            0xb1
        } else {
            0xac + type_offset(result)
        };
        code.op(&[opcode], slots(result), 0)?;
        Ok(Member {
            annotations: target.annotations.clone(),
            exceptions: target.exceptions.clone(),
            access: target.access & (PUBLIC | PROTECTED) | BRIDGE | SYNTHETIC,
            name: target.name.clone(),
            descriptor,
            body: Some(code.body(slot, Vec::new(), Vec::new())?),
            parameters: target
                .parameters
                .iter()
                .map(|(name, flags)| (name.clone(), flags | SYNTHETIC))
                .collect(),
            signature: None,
        })
    }
}

fn bridge_cast(code: &mut Code, pool: &mut Pool, descriptor: &str) -> Result<()> {
    let name = if descriptor.starts_with('[') {
        descriptor
    } else {
        descriptor
            .strip_prefix('L')
            .and_then(|name| name.strip_suffix(';'))
            .context("bridge requires a reference cast")?
    };
    code.indexed(0xc0, pool.class(name)?, 1, 1) // checkcast
}
