use crate::java::compiler::signature::Type;
use anyhow::{Context, Result};

use crate::java::compiler::{
    resolve::MethodQualifier,
    syntax::statement::{Catch, Resource, StmtId, StmtKind},
};

use super::super::super::classfile::ExceptionHandler;
use super::super::has_final_modifier;
use super::{BodyEmitter, BodySyntax};

const CLOSEABLE: &str = "Ljava/lang/AutoCloseable;";
const THROWABLE: &str = "Ljava/lang/Throwable;";

impl BodyEmitter<'_, '_, '_> {
    pub(in crate::java::compiler::emit::body) fn try_statement(
        &mut self,
        tree: &dyn BodySyntax,
        resources: &[Resource],
        body: StmtId,
        catches: &[Catch],
        finally: Option<StmtId>,
    ) -> Result<()> {
        // An empty protected block has no exceptional or abrupt exits.
        // Generating a handler here would duplicate every nested finally.
        if resources.is_empty() && catches.is_empty()
            && let Some(cleanup) = finally
            && matches!(&tree.statement(body).kind, StmtKind::Block(items) if items.is_empty())
        {
            self.statement(tree, body)?;
            return self.statement(tree, cleanup);
        }
        let cleanup = finally.map(|_| self.begin_cleanup()).transpose()?;
        self.try_catches(tree, catches, |emitter| {
            emitter.try_resources(tree, resources, body)
        })?;
        if let (Some(cleanup), Some(finally)) = (cleanup, finally) {
            self.end_cleanup(cleanup, |emitter, _| emitter.statement(tree, finally))?;
        }
        Ok(())
    }

    fn try_resources(
        &mut self,
        tree: &dyn BodySyntax,
        resources: &[Resource],
        body: StmtId,
    ) -> Result<()> {
        let mut initialized = Vec::with_capacity(resources.len());
        for resource in resources {
            let scope = self.scope.len();
            let next_slot = self.next_slot;
            let (slot, cast) = self.acquire_resource(tree, resource)?;
            // Protect subsequent initializers only after this resource was acquired.
            let cleanup = self.begin_cleanup()?;
            initialized.push((scope, next_slot, slot, cast, cleanup));
        }
        self.statement(tree, body)?;
        for (scope, next_slot, slot, cast, cleanup) in initialized.into_iter().rev() {
            self.end_cleanup(cleanup, |emitter, primary| {
                emitter.close_resource(slot, cast, primary)
            })?;
            self.end_scope(scope, next_slot);
        }
        Ok(())
    }

    fn acquire_resource(
        &mut self,
        tree: &dyn BodySyntax,
        resource: &Resource,
    ) -> Result<(u16, bool)> {
        let hidden = format!("#resource{}", self.next_slot);
        match resource {
            Resource::Declaration(declaration) => {
                has_final_modifier(&declaration.modifiers)?;
                let variable = &declaration.declarators[0];
                let name = variable
                    .name
                    .as_ref()
                    .map_or(hidden.as_str(), |name| &name.text);
                let slot = self.declare_local(tree, declaration, variable, name, true, true)?;
                let descriptor = self.locals[name].descriptor.clone();
                let ty = self.locals[name].generic_type.clone();
                let cast = self.record_resource_close(&descriptor, ty.as_ref())?;
                Ok((slot, cast))
            }
            Resource::Access(expression) => {
                let value = self.load_resource_access(tree, *expression)?;
                let cast =
                    self.record_resource_close(&value.descriptor, value.generic_type.as_ref())?;
                self.code.append(value.code)?;
                let slot = self.add_local(&hidden, value.descriptor, true)?;
                self.code.local(0x3a, slot, 1, 0)?; // astore
                Ok((slot, cast))
            }
        }
    }

    fn record_resource_close(&mut self, descriptor: &str, ty: Option<&Type>) -> Result<bool> {
        let resolver = self.class.resolver;
        let closeable = |d: &str| {
            d.starts_with('L')
                && resolver
                    .assignment_conversion(self.class.source, d, CLOSEABLE)
                    .is_some()
        };
        let cast = !closeable(descriptor);
        let bound;
        let descriptor = if cast {
            bound = resolver.declared_bounds(self.class.owner, self.type_scope().parameters, ty)?
                .iter().filter_map(Type::descriptor).find(|d| closeable(d))
                .with_context(|| format!("try-with-resources requires an AutoCloseable resource, found {descriptor:?}"))?;
            bound.as_str()
        } else {
            descriptor
        };
        let name = &descriptor[1..descriptor.len() - 1];
        let class = resolver
            .class_from_descriptor(self.class.source, name)
            .context("unresolved resource type")?;
        let close = resolver
            .resolve_method(
                self.class.owner,
                MethodQualifier::Expression(class),
                "close",
                &[],
            )
            .map_err(|error| anyhow::anyhow!("cannot bind resource close: {error:?}"))?;
        self.record_method_exceptions(&close)?;
        Ok(cast)
    }

    fn close_resource(&mut self, slot: u16, cast: bool, primary: Option<u16>) -> Result<()> {
        let done = self.flow.label();
        self.code.local(0x19, slot, 0, 1)?; // aload
        self.branch(0xc6, 0xc7, 1, true, done)?; // ifnull
        let close = self
            .pool
            .member(11, "java/lang/AutoCloseable", "close", "()V")?;
        self.code.local(0x19, slot, 0, 1)?; // aload
        if cast {
            let class = self.pool.class("java/lang/AutoCloseable")?;
            self.code.indexed(0xc0, class, 1, 1)?;
        }
        let start = self.code.position();
        let [high, low] = close.to_be_bytes();
        self.code.op(&[0xb9, high, low, 1, 0], 1, 0)?; // invokeinterface
        let end = self.code.position();

        if let Some(primary) = primary {
            self.jump(done)?;
            let target = self.code.position();
            let throwable = self.verification_type(THROWABLE)?;
            self.frame(vec![throwable])?;
            self.code.enter_block(1);
            self.reachable = true;
            self.code.local(0x19, primary, 0, 1)?; // aload
            self.code.op(&[0x5f], 2, 2)?; // suppressed, primary -> primary, suppressed
            let add_suppressed = self.pool.member(
                10,
                "java/lang/Throwable",
                "addSuppressed",
                "(Ljava/lang/Throwable;)V",
            )?;
            self.code.indexed(0xb6, add_suppressed, 2, 0)?;
            self.handlers.push(ExceptionHandler {
                start,
                end,
                target,
                class: 0,
                annotations: Default::default(),
            });
        }
        self.mark(done)
    }
}
