//! Jakarta Authentication factory selection, shared by images in one runtime.
pub(super) mod module;
pub(super) mod registry;
use super::*;
use crate::wasm::bytecode::{Value, instant::static_call, security_domain};
const FACTORY: Builtin = Builtin::Sasl(AuthConfigFactory);
const SECURITY: Builtin = Builtin::SecurityDomain(security_domain::Class::Security);

pub(super) fn emit<R: Read + Seek>(
    method: Method,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if method.name == "<init>" {
        return Ok(vec![]);
    }
    let factory = l.classes.load_builtin(FACTORY);
    let slot = match l.auth_config_factory {
        Some(slot) => slot,
        None => {
            let slot = l.builtin_global(
                "jakarta/security/auth/message/config/AuthConfigFactory/factory",
                Value::Ref(factory),
            );
            l.auth_config_factory = Some(slot);
            slot
        }
    };
    if method.name == "setFactory" {
        l.publish_shared_object(0, c);
        c.extend([W::LocalGet(0), W::GlobalSet(slot)]);
        return Ok(vec![]);
    }
    const NAME: u32 = 0;
    const INSTANCE: u32 = 1;
    const CAUSE: u32 = 2;
    c.extend([
        W::GlobalGet(slot),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::GlobalGet(slot),
        W::Return,
        W::End,
        literal("authconfigprovider.factory", l),
        W::Call(static_call(
            class,
            SECURITY,
            "getProperty",
            "(Ljava/lang/String;)Ljava/lang/String;",
            l,
        )?),
        W::LocalTee(NAME),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    // The Servlet profile supplies a factory. Standalone API users still
    // see null when there is no system property or explicit factory.
    if l.servlet_deployment().is_some() {
        c.extend([
            W::StructNewDefault(ty(AuthFactoryImpl, l)),
            W::LocalSet(INSTANCE),
        ]);
        l.publish_shared_object(INSTANCE, c);
        c.extend([
            W::LocalGet(INSTANCE),
            W::GlobalSet(slot),
            W::GlobalGet(slot),
        ]);
    } else {
        c.push(NIL);
    }
    c.extend([W::Return, W::End]);

    let (lookup, create) = l.no_arg_constructor(class, false)?;
    exceptions::open_catch(c);
    let refs = l.classes.load("[Ljava/lang/Class;")?;
    c.extend([
        W::LocalGet(NAME),
        W::I32Const(1),
        W::Call(static_call(
            class,
            Builtin::Thread,
            "currentThread",
            "()Ljava/lang/Thread;",
            l,
        )?),
        W::Call(virtual_call(
            Builtin::Thread,
            "getContextClassLoader",
            "()Ljava/lang/ClassLoader;",
            l,
        )?),
        W::Call(static_call(
            class,
            Builtin::Class,
            "forName",
            "(Ljava/lang/String;ZLjava/lang/ClassLoader;)Ljava/lang/Class;",
            l,
        )?),
        W::ArrayNewFixed {
            array_type_index: refs,
            array_size: 0,
        },
        W::Call(lookup),
        NIL,
        W::Call(create),
    ]);
    l.checked_cast(factory, INSTANCE, c);
    c.push(W::LocalSet(INSTANCE));
    l.publish_shared_object(INSTANCE, c);
    c.extend([
        W::LocalGet(INSTANCE),
        W::GlobalSet(slot),
        W::GlobalGet(slot),
        W::Return,
    ]);
    exceptions::close_catch(c);
    c.push(W::LocalTee(CAUSE));
    let reflective = l
        .classes
        .load_builtin(Builtin::ReflectiveOperationException);
    l.type_test(reflective, c);
    c.extend([
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(CAUSE),
        W::Throw(exceptions::TAG),
        W::End,
    ]);
    c.extend([
        W::LocalGet(CAUSE),
        W::Call(l.object_to_string()?),
        W::LocalSet(NAME),
    ]);
    c.extend(exceptions::new_throwable(
        l.exception(Builtin::SecurityException),
        W::LocalGet(CAUSE),
        W::LocalGet(NAME),
        true,
    ));
    c.push(W::Throw(exceptions::TAG));
    Ok(vec![PAYLOAD; 3])
}
