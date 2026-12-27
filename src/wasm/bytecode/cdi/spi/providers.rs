//! CDI provider discovery and the protected fields exposed to container subclasses.
use super::*;
use crate::java::classfile::{FieldRef, PROTECTED, VOLATILE};
use crate::wasm::bytecode::link::FieldSlot;

pub(in crate::wasm::bytecode) const ACCESS: u16 = PROTECTED | STATIC | VOLATILE;
pub(in crate::wasm::bytecode) const FIELDS: &[(u16, &str, &str)] = &[
    (ACCESS, "discoveredProviders", "Ljava/util/Set;"),
    (
        ACCESS,
        "configuredProvider",
        "Ljakarta/enterprise/inject/spi/CDIProvider;",
    ),
];

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) struct Globals {
    discovered: u32,
    configured: u32,
    manual: u32,
}

fn globals<T: Read + Seek>(l: &mut Linker<T>) -> Globals {
    if let Some(g) = l.cdi_providers {
        return g;
    }
    let set = l.classes.load_builtin(java("java/util/Set"));
    let provider = l.classes.load_builtin(B(CDIProvider));
    let g = Globals {
        discovered: l.builtin_global(
            "jakarta/enterprise/inject/spi/CDI/discoveredProviders",
            Value::Ref(set),
        ),
        configured: l.builtin_global(
            "jakarta/enterprise/inject/spi/CDI/configuredProvider",
            Value::Ref(provider),
        ),
        manual: l.builtin_global(
            "jakarta/enterprise/inject/spi/CDI/providerSetManually",
            Value::Int,
        ),
    };
    l.cdi_providers = Some(g);
    g
}

pub(in crate::wasm::bytecode) fn field<T: Read + Seek>(
    l: &mut Linker<T>,
    owner: u32,
    reference: &FieldRef,
) -> Option<FieldSlot> {
    if l.classes.builtin(owner) != Some(B(CDI)) {
        return None;
    }
    let &(_, name, descriptor) = FIELDS.iter().find(|&&(_, name, descriptor)| {
        name == reference.name && descriptor == reference.descriptor
    })?;
    let g = globals(l);
    let index = if name == "configuredProvider" {
        g.configured
    } else {
        g.discovered
    };
    let class = l
        .classes
        .load_builtin(java(&descriptor[1..descriptor.len() - 1]));
    Some(FieldSlot {
        owner,
        index,
        kind: Value::Ref(class),
        receiver: owner,
        is_final: false,
        constraint: None,
    })
}

// TreeSet compares descending priorities and keeps the first provider on ties.
// Compare signed integers directly so the full i32 priority range is supported.
pub(super) fn compare<T: Read + Seek>(l: &mut Linker<T>, c: &mut Code) -> Result<Vec<ValType>> {
    let priority = call(CDIProvider, "getPriority", l)?;
    c.extend([
        W::LocalGet(1),
        priority.clone(),
        W::LocalSet(3),
        W::LocalGet(2),
        priority,
        W::LocalSet(4),
        W::LocalGet(3),
        W::LocalGet(4),
        W::I32LtS,
        W::LocalGet(3),
        W::LocalGet(4),
        W::I32GtS,
        W::I32Sub,
    ]);
    Ok(vec![I, I])
}

// current() locals: iterator, candidate, tree/set, pending exception.
const ITER: u32 = 0;
const CANDIDATE: u32 = 1;
const SET: u32 = 2;
const ERROR: u32 = 3;

fn discover<T: Read + Seek>(id: u32, g: Globals, l: &mut Linker<T>, c: &mut Code) -> Result<()> {
    let tree = java("java/util/TreeSet");
    let class = l.builtin_instance(tree);
    let api = l.classes.load_builtin(B(CDIProvider));
    let loader = java("java/util/ServiceLoader");
    let iter = java("java/util/Iterator");
    let more = virtual_call(iter, "hasNext", "()Z", l)?;
    let config = l.exception(Builtin::ServiceConfigurationError);
    let failure = l.exception(Builtin::IllegalStateException);
    c.extend([
        W::StructNewDefault(class),
        W::LocalTee(SET),
        W::StructNewDefault(l.builtin_instance(B(ProviderPriority))),
        ctor(id, class, class, tree, "(Ljava/util/Comparator;)V", l)?,
        W::Call(l.class_mirror(api).1),
        W::Call(l.class_mirror(id).1),
        W::Call(virtual_call(
            Builtin::Class,
            "getClassLoader",
            "()Ljava/lang/ClassLoader;",
            l,
        )?),
        W::Call(static_call(
            id,
            loader,
            "load",
            "(Ljava/lang/Class;Ljava/lang/ClassLoader;)Ljava/util/ServiceLoader;",
            l,
        )?),
        W::Call(virtual_call(
            loader,
            "iterator",
            "()Ljava/util/Iterator;",
            l,
        )?),
        W::LocalTee(ITER),
        W::Call(more),
        W::I32Eqz,
        W::If(E),
    ]);
    // A deployed servlet container supplies its own CDI context when
    // neither a configured nor a service-loaded provider is present.
    if l.servlet_deployment().is_some() {
        use crate::wasm::bytecode::{cdi, servlet::deployment::injection};
        let current = l.builtin_instance(Builtin::Cdi(cdi::Class::Current));
        c.extend(injection::manager_reference(0, l));
        c.extend(injection::manager_reference(0, l));
        c.extend([call(BeanContainer, "createInstance", l)?, W::StructNew(current), W::Return]);
    } else {
        error(
            Builtin::IllegalStateException,
            "Unable to locate CDIProvider",
            l,
            c,
        );
    }
    c.extend([W::End, W::Block(E)]);
    exceptions::open_catch(c);
    c.extend([
        W::Loop(E),
        W::LocalGet(SET),
        W::LocalGet(ITER),
        W::Call(virtual_call(iter, "next", "()Ljava/lang/Object;", l)?),
        W::Call(virtual_call(tree, "add", "(Ljava/lang/Object;)Z", l)?),
        W::Drop,
        W::LocalGet(ITER),
        W::Call(more),
        W::BrIf(0),
        W::End,
        W::Br(2),
    ]);
    exceptions::close_catch(c);
    c.extend([
        W::LocalTee(ERROR),
        W::RefTestNonNull(wasm_encoder::HeapType::Concrete(config)),
        W::If(E),
    ]);
    c.extend(exceptions::new_throwable(
        failure,
        W::LocalGet(ERROR),
        NIL,
        true,
    ));
    c.extend([
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(ERROR),
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(SET),
        W::Call(static_call(
            id,
            java("java/util/Collections"),
            "unmodifiableSet",
            "(Ljava/util/Set;)Ljava/util/Set;",
            l,
        )?),
        W::LocalSet(SET),
    ]);
    l.publish_shared_object(SET, c);
    c.extend([W::LocalGet(SET), W::GlobalSet(g.discovered)]);
    Ok(())
}

// If the active container disappeared, continue with the next provider.
// An exception from a provider installed explicitly by setCDIProvider propagates.
fn check<T: Read + Seek>(cached: bool, g: Globals, l: &mut Linker<T>, c: &mut Code) -> Result<()> {
    let get = call(CDIProvider, "getCDI", l)?;
    c.push(W::Block(E));
    exceptions::open_catch(c);
    c.extend([
        W::LocalGet(CANDIDATE),
        get,
        W::RefIsNull,
        W::BrIf(2),
        W::Br(4),
    ]);
    // A successful check must leave the catch region before invoking getCDI
    // again, as the provider can throw on that second call.
    exceptions::close_catch(c);
    c.push(W::LocalTee(ERROR));
    let illegal = l.classes.load_builtin(Builtin::IllegalStateException);
    l.type_test(illegal, c);
    if cached {
        c.extend([W::GlobalGet(g.manual), W::I32Eqz, W::I32And]);
    }
    c.extend([
        W::BrIf(0),
        W::LocalGet(ERROR),
        W::Throw(exceptions::TAG),
        W::End,
    ]);
    Ok(())
}

pub(super) fn emit<T: Read + Seek>(
    n: &str,
    id: u32,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let g = globals(l);
    if n == "setCDIProvider" {
        c.extend([W::LocalGet(0), W::RefIsNull, W::If(E)]);
        error(
            Builtin::IllegalArgumentException,
            "CDIProvider must not be null",
            l,
            c,
        );
        c.push(W::End);
        l.publish_shared_object(0, c);
        c.extend([
            W::I32Const(1),
            W::GlobalSet(g.manual),
            W::LocalGet(0),
            W::GlobalSet(g.configured),
        ]);
        return Ok(vec![]);
    }
    let iter = java("java/util/Iterator");
    c.extend([
        W::Block(E),
        W::GlobalGet(g.configured),
        W::LocalTee(CANDIDATE),
        W::RefIsNull,
        W::I32Eqz,
        W::If(E),
    ]);
    check(true, g, l, c)?;
    c.extend([
        W::End,
        NIL,
        W::GlobalSet(g.configured),
        W::GlobalGet(g.discovered),
        W::RefIsNull,
        W::If(E),
    ]);
    discover(id, g, l, c)?;
    c.extend([
        W::End,
        W::GlobalGet(g.discovered),
        W::Call(virtual_call(
            java("java/util/Set"),
            "iterator",
            "()Ljava/util/Iterator;",
            l,
        )?),
        W::LocalSet(ITER),
        W::Loop(E),
        W::LocalGet(ITER),
        W::Call(virtual_call(iter, "hasNext", "()Z", l)?),
        W::I32Eqz,
        W::If(E),
    ]);
    error(Builtin::IllegalStateException, "Unable to access CDI", l, c);
    c.extend([
        W::End,
        W::LocalGet(ITER),
        W::Call(virtual_call(iter, "next", "()Ljava/lang/Object;", l)?),
        W::LocalSet(CANDIDATE),
    ]);
    check(false, g, l, c)?;
    c.extend([W::Br(0), W::End, W::End]);
    l.publish_shared_object(CANDIDATE, c);
    c.extend([
        W::LocalGet(CANDIDATE),
        W::GlobalSet(g.configured),
        W::LocalGet(CANDIDATE),
        call(CDIProvider, "getCDI", l)?,
    ]);
    Ok(vec![R; 4])
}
