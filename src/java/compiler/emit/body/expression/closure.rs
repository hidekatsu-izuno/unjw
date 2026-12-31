//! JVM call sites shared by lambda expressions and method references.

use crate::java::{
    classfile::{PRIVATE, PUBLIC, STATIC, SYNTHETIC},
    compiler::resolve::{Class, FunctionalMethod, InvocationValue},
};
use anyhow::Result;

use super::super::super::classfile::{Body, Member, MemberAnnotations};
use super::{BodyEmitter, Code, TypeAnnotations, Value};

impl BodyEmitter<'_, '_, '_> {
    pub(super) fn emit_function_object(
        &mut self,
        (start, reference): (usize, bool),
        target_type: &InvocationValue,
        function: &FunctionalMethod,
        captures: (&str, u16, Code),
        body: Body,
        type_uses: TypeAnnotations,
    ) -> Result<Value> {
        let (capture_type, capture_slots, mut code) = captures;
        let mut methods = self.class.closure_methods.borrow_mut();
        // The hyphen avoids collisions with Java source identifiers.
        let name = format!("closure-unjw${}", methods.len());
        let descriptor = format!("({capture_type}{}", &function.instantiated[1..]);
        let interface = self
            .class
            .resolver
            .is_interface_class(Class::Source(self.class.owner));
        let visibility = if interface && self.class.release.release() == 8 {
            PUBLIC
        } else {
            PRIVATE
        };
        methods.push(Member {
            annotations: MemberAnnotations {
                type_uses,
                ..Default::default()
            },
            exceptions: Vec::new(),
            access: visibility | STATIC | SYNTHETIC,
            name: name.clone(),
            descriptor: descriptor.clone(),
            body: Some(body),
            parameters: Vec::new(),
            signature: None,
        });
        let target = self.pool.member(
            if interface { 11 } else { 10 },
            &self.class.name,
            &name,
            &descriptor,
        )?;
        let target = self.pool.handle(6, target)?; // REF_invokeStatic
        let erased = self.pool.method_type(&function.erased)?;
        let instantiated = self.pool.method_type(&function.instantiated)?;
        let mut bootstrap_arguments = vec![erased, target, instantiated];
        const FLAG_MARKERS: i32 = 2;
        const FLAG_BRIDGES: i32 = 4;
        let markers = &function.additional_interfaces;
        let flags = if markers.is_empty() { 0 } else { FLAG_MARKERS }
            | if function.bridges.is_empty() {
                0
            } else {
                FLAG_BRIDGES
            };
        if let Some(trace) = self.class.trace && trace.borrow().options.lambdas {
            let kind = if reference { "method reference" } else { "lambda expression" };
            let mut note = format!("Translating {kind}\n  alternate metafactory = {}", flags != 0);
            if !reference {
                note.push_str(&format!("\n  synthetic method = {name}{descriptor}"));
            }
            trace.borrow_mut().notes.insert((self.class.source, start), note);
        }
        let bootstrap = if flags == 0 {
            self.pool.member(10, "java/lang/invoke/LambdaMetafactory", "metafactory",
                "(Ljava/lang/invoke/MethodHandles$Lookup;Ljava/lang/String;Ljava/lang/invoke/MethodType;Ljava/lang/invoke/MethodType;Ljava/lang/invoke/MethodHandle;Ljava/lang/invoke/MethodType;)Ljava/lang/invoke/CallSite;")?
        } else {
            bootstrap_arguments.push(self.pool.integer(flags)?);
            if !markers.is_empty() {
                bootstrap_arguments.push(self.pool.integer(i32::try_from(markers.len())?)?);
                for marker in markers {
                    bootstrap_arguments.push(self.pool.class(marker)?);
                }
            }
            if !function.bridges.is_empty() {
                bootstrap_arguments
                    .push(self.pool.integer(i32::try_from(function.bridges.len())?)?);
                for bridge in &function.bridges {
                    bootstrap_arguments.push(self.pool.method_type(bridge)?);
                }
            }
            self.pool.member(10, "java/lang/invoke/LambdaMetafactory", "altMetafactory",
                "(Ljava/lang/invoke/MethodHandles$Lookup;Ljava/lang/String;Ljava/lang/invoke/MethodType;[Ljava/lang/Object;)Ljava/lang/invoke/CallSite;")?
        };
        let bootstrap = self.pool.handle(6, bootstrap)?;
        let bootstrap = self.pool.bootstrap(bootstrap, bootstrap_arguments)?;
        let factory = format!("({capture_type}){}", target_type.descriptor);
        let dynamic = self
            .pool
            .dynamic_call(bootstrap, &function.name, &factory)?;
        let [high, low] = dynamic.to_be_bytes();
        code.op(&[0xba, high, low, 0, 0], capture_slots, 1)?;
        Ok(Value {
            descriptor: target_type.descriptor.clone(),
            generic_type: target_type.generic_type.clone(),
            code,
        })
    }
}
