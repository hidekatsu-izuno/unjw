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
        LocalTee(context),
    ]);
    for index in [KEYS, TRUST] {
        if index == slot {
            c.push(LocalGet(managers));
        } else {
            field(id, index, 0, c);
        }
    }
    c.extend([NULL,v(CTX,"init","([Ljavax/net/ssl/KeyManager;[Ljavax/net/ssl/TrustManager;Ljava/security/SecureRandom;)V",l)?]);
    // Commit only after both the manager factory and SSLContext succeed.
    put(id, slot, [LocalGet(managers)], c);
    put(id, 1, [LocalGet(context)], c);
    c.push(LocalGet(0));
    Ok(vec![PAYLOAD; 2])
}
