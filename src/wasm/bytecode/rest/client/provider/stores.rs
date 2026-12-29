//! Configure TLS using the guest JSSE provider. The builder retains manager
//! arrays, never a password or an additional copy of the key store.
use super::*;
use crate::wasm::bytecode::documents::nonnull;

pub(super) const KEYS: u32 = 6;
pub(super) const TRUST: u32 = 7;
const CTX: &str = "javax/net/ssl/SSLContext";

pub(super) fn configure<R: Read + Seek>(
    id: u32,
    keys: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    nonnull(1, l, c);
    if keys {
        nonnull(2, l, c);
    }
    let (slot, kind) = if keys {
        (KEYS, "Key")
    } else {
        (TRUST, "Trust")
    };
    let factory = builtin(&format!("javax/net/ssl/{kind}ManagerFactory"));
    let managers = if keys { 3 } else { 2 };
    let context = managers + 1;
    c.extend([
        Call(static_call(id, factory, "getDefaultAlgorithm", STR, l)?),
        Call(static_call(
            id,
            factory,
            "getInstance",
            &format!("(Ljava/lang/String;)L{};", factory.name()),
            l,
        )?),
        LocalTee(managers),
        LocalGet(1),
    ]);
    let init = if keys {
        c.push(LocalGet(2));
        "(Ljava/security/KeyStore;[C)V"
    } else {
        "(Ljava/security/KeyStore;)V"
    };
    c.extend([
        Call(virtual_call(factory, "init", init, l)?),
        LocalGet(managers),
        Call(virtual_call(
            factory,
            &format!("get{kind}Managers"),
            &format!("()[Ljavax/net/ssl/{kind}Manager;"),
            l,
        )?),
        LocalSet(managers),
        literal("TLS", l),
        Call(static_call(
            id,
            builtin(CTX),
            "getInstance",
            "(Ljava/lang/String;)Ljavax/net/ssl/SSLContext;",
            l,
        )?),
        LocalSet(context),
    ]);
    let legacy = l.classes.target_release() < 11;
    if legacy {
        native_legacy(id, slot, managers, context, l, c)?;
    }
    c.push(LocalGet(context));
    for index in [KEYS, TRUST] {
        if index == slot {
            c.push(LocalGet(managers));
        } else {
            field(id, index, 0, c);
        }
    }
    c.extend([NULL,v(CTX,"init","([Ljavax/net/ssl/KeyManager;[Ljavax/net/ssl/TrustManager;Ljava/security/SecureRandom;)V",l)?]);
    if legacy {
        c.push(End);
    }
    // Commit only after both the manager factory and SSLContext succeed.
    put(id, slot, [LocalGet(managers)], c);
    put(id, 1, [LocalGet(context)], c);
    c.push(LocalGet(0));
    let mut locals = vec![PAYLOAD; 2];
    if legacy {
        let handle = ValType::Ref(wasm_encoder::RefType::EXTERNREF);
        locals.extend([PAYLOAD, handle, handle]);
    }
    Ok(locals)
}

// The Java 8 URL transport cannot drive guest handshake callbacks.
// For the built-in single-manager factories initialize a native context
// directly. Keep the public JSSE path for other providers and arrays.
fn native_legacy<R: Read + Seek>(
    id: u32,
    slot: u32,
    managers: u32,
    context: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    use crate::wasm::{archive_runtime::Import, bytecode::crypto::Class};
    let ctx = l.classes.load_builtin(builtin(CTX));
    let scratch = context + 1;
    c.extend([Block(EMPTY), Block(EMPTY)]);
    field(ctx, 0, context, c);
    c.extend([RefIsNull, BrIf(0)]);
    for (index, kind, api, local) in [
        (
            TRUST,
            Class::TrustManagerImpl,
            "[Ljavax/net/ssl/TrustManager;",
            context + 2,
        ),
        (
            KEYS,
            Class::KeyManagerImpl,
            "[Ljavax/net/ssl/KeyManager;",
            context + 3,
        ),
    ] {
        if index == slot {
            c.push(LocalGet(managers));
        } else {
            field(id, index, 0, c);
        }
        l.classes.load(api)?;
        let array = l.classes.reference_array().expect("manager array");
        let manager = l.classes.load_builtin(Builtin::Crypto(kind));
        c.extend([
            LocalTee(scratch),
            RefIsNull,
            I32Eqz,
            If(EMPTY),
            LocalGet(scratch),
            cast(array),
            ArrayLen,
            I32Const(1),
            I32Ne,
            BrIf(1),
            LocalGet(scratch),
            cast(array),
            I32Const(0),
            ArrayGet(array),
            LocalTee(scratch),
        ]);
        l.type_test(manager, c);
        c.extend([I32Eqz, BrIf(1)]);
        field(manager, 0, scratch, c);
        c.extend([LocalTee(local), RefIsNull, BrIf(1), End]);
    }
    field(ctx, 0, context, c);
    c.extend([
        RefAsNonNull,
        LocalGet(context + 2),
        LocalGet(context + 2),
        RefIsNull,
        I32Eqz,
        LocalGet(context + 3),
        Call(l.import(Import::TlsInitManagers)),
        If(EMPTY),
    ]);
    throw(builtin("jakarta/ws/rs/ProcessingException"), l, c);
    c.extend([End, Br(1), End]);
    Ok(())
}
