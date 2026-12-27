//! Resolve client and SSE providers from application services or system properties.
use super::*;

pub(super) fn emit<R: Read + Seek>(
    owner: &str,
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if name == "<init>" {
        return Ok(vec![]);
    }
    if name == "keyStore" {
        c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            Call(virtual_call(Builtin::String, "toCharArray", "()[C", l)?),
            Call(virtual_call(
                builtin(BUILDER),
                name,
                "(Ljava/security/KeyStore;[C)Ljakarta/ws/rs/client/ClientBuilder;",
                l,
            )?),
        ]);
        return Ok(vec![]);
    }
    if name == "newClient" {
        let builder = builtin(BUILDER);
        c.push(Call(static_call(
            id,
            builder,
            "newBuilder",
            "()Ljakarta/ws/rs/client/ClientBuilder;",
            l,
        )?));
        if !desc.starts_with("()") {
            c.extend([
                LocalGet(0),
                Call(virtual_call(
                    builder,
                    "withConfig",
                    "(Ljakarta/ws/rs/core/Configuration;)Ljakarta/ws/rs/client/ClientBuilder;",
                    l,
                )?),
            ]);
        }
        c.push(Call(virtual_call(
            builder,
            "build",
            "()Ljakarta/ws/rs/client/Client;",
            l,
        )?));
        return Ok(vec![]);
    }
    let sse = owner == SOURCE;
    let ty = builtin(if sse { SSE_BUILDER } else { BUILDER });
    let temp = u32::from(sse);
    let key = if sse {
        "ws.rs.sse.SseEventSource.Builder"
    } else {
        "ws.rs.client.ClientBuilder"
    };
    resolve(id, ty, key, temp, None, l, c)?;
    if sse {
        c.extend([
            LocalGet(0),
            Call(crate::wasm::bytecode::documents::virtual_call_from(
                id, ty, "target", desc, l,
            )?),
        ]);
    }
    Ok(vec![PAYLOAD])
}

pub(in crate::wasm::bytecode::rest) fn resolve<R: Read + Seek>(
    id: u32,
    ty: Builtin,
    key: &str,
    temp: u32,
    fallback: Option<Builtin>,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let provider = l.classes.load_builtin(ty);
    let property = static_call(id, Builtin::System, "getProperty", SINGLE, l)?;
    let loader = builtin("java/util/ServiceLoader");
    let iter = builtin("java/util/Iterator");
    let declared = l.classes.declares_service(ty);
    if declared {
        c.extend([
            Call(l.class_mirror(provider).1),
            Call(static_call(
                id,
                loader,
                "load",
                "(Ljava/lang/Class;)Ljava/util/ServiceLoader;",
                l,
            )?),
            Call(virtual_call(
                loader,
                "iterator",
                "()Ljava/util/Iterator;",
                l,
            )?),
            LocalTee(temp),
            Call(virtual_call(iter, "hasNext", "()Z", l)?),
            If(REF),
            LocalGet(temp),
            Call(virtual_call(iter, "next", NO_ARGS, l)?),
            Else,
        ]);
    }
    c.extend([
        literal(&format!("jakarta.{key}"), l),
        Call(property),
        LocalTee(temp),
        RefIsNull,
        If(EMPTY),
        literal(&format!("javax.{key}"), l),
        Call(property),
        LocalSet(temp),
        End,
        LocalGet(temp),
        RefIsNull,
        If(if fallback.is_some() { REF } else { EMPTY }),
    ]);
    if let Some(default) = fallback {
        c.extend([StructNewDefault(l.builtin_instance(default)), Else]);
    } else {
        throw(Builtin::RuntimeException, l, c);
        c.push(End);
    }
    // Keep the property check even for closed applications. An explicit
    // missing provider must fail, but does not need reflective construction.
    if declared || l.classes.may_supply_spi(ty.name()) {
        c.extend([
            LocalGet(temp),
            Call(static_call(
                id,
                Builtin::Class,
                "forName",
                "(Ljava/lang/String;)Ljava/lang/Class;",
                l,
            )?),
            Call(virtual_call(Builtin::Class, "newInstance", NO_ARGS, l)?),
        ]);
    } else {
        throw(Builtin::RuntimeException, l, c);
    }
    if fallback.is_some() {
        c.push(End);
    }
    if declared {
        c.push(End);
    }
    c.push(LocalTee(temp));
    l.type_test(provider, c);
    c.extend([I32Eqz, If(EMPTY)]);
    throw(Builtin::LinkageError, l, c);
    c.extend([End, LocalGet(temp)]);
    Ok(())
}
