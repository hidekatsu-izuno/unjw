//! Platform Provider.Service instances have independent state. Delegate to
//! the provider-specific factories, which already select the native path.
use super::*;
use crate::wasm::bytecode::{Signature as Descriptor, collections::Class as Collection};
use W::*;

pub(super) fn signatures(owner: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
    let mut methods = Vec::new();
    match owner {
        PlatformKeyStore => methods.extend(trust::entry_signatures(KeyStoreSpi)),
        PlatformKeyManager | PlatformTrustManager | PlatformTls => {
            let Builtin::Crypto(parent) = owner.parent() else {
                unreachable!()
            };
            methods.extend(jsse::Op::operation_signatures(parent));
        }
        _ => {}
    }
    methods.into_iter().filter(move |(name, desc)| {
        // Use the public SPI's defaults for KeyStore entry operations.
        name.starts_with("engine")
            && (owner != PlatformKeyStore
                || Method::find(KeyStoreSpi, name, desc).is_some_and(|m| m.flags & ABSTRACT != 0))
    })
}

pub(super) fn forward<R: Read + Seek>(
    class: u32,
    owner: Class,
    name: &str,
    desc: &str,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let api = match owner {
        PlatformKeyStore => KeyStore,
        PlatformKeyManager => KeyFactory,
        PlatformTrustManager => TrustFactory,
        PlatformTls => SslContext,
        _ => unreachable!(),
    };
    let mut method = name["engine".len()..].to_owned();
    method[..1].make_ascii_lowercase();
    let args = Descriptor::parse(desc, |_| Ok(0))?.params.len() as u32;
    field(class, 0, 0, c);
    c.extend((1..=args).map(LocalGet));
    c.push(Call(virtual_call(Builtin::Crypto(api), &method, desc, l)?));
    Ok(())
}

pub(super) fn init_builder<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let error = Builtin::Crypto(InvalidParameters);
    let params = Builtin::Crypto(KeyStoreBuilderParams);
    let builder = Builtin::Crypto(KeyStoreBuilder);
    let password = Builtin::Crypto(PasswordProtection);
    let list = Builtin::Collections(Collection::List);
    field(class, 0, 0, c);
    c.extend([
        literal("SunX509", l),
        Call(virtual_call(
            Builtin::String,
            "equalsIgnoreCase",
            "(Ljava/lang/String;)Z",
            l,
        )?),
        LocalGet(1),
        RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(params))),
        I32Eqz,
        I32Or,
    ]);
    fail_if(error, l, c);
    c.extend([
        LocalGet(1),
        Call(virtual_call(
            params,
            "getParameters",
            "()Ljava/util/List;",
            l,
        )?),
        LocalTee(2),
        Call(virtual_call(list, "size", "()I", l)?),
        I32Const(1),
        I32Ne,
    ]);
    fail_if(error, l, c);
    c.extend([
        LocalGet(2),
        I32Const(0),
        Call(virtual_call(list, "get", "(I)Ljava/lang/Object;", l)?),
        // Only the platform builders guarantee alias-independent protection.
        LocalTee(2),
        RefTestNonNull(HeapType::Concrete(instance(LoadedStoreBuilder, l))),
        LocalGet(2),
        RefTestNonNull(HeapType::Concrete(instance(FileStoreBuilder, l))),
        I32Or,
        LocalGet(2),
        RefTestNonNull(HeapType::Concrete(instance(TypedStoreBuilder, l))),
        I32Or,
        I32Eqz,
    ]);
    fail_if(error, l, c);
    c.extend([
        LocalGet(2),
        Call(virtual_call(
            builder,
            "getKeyStore",
            "()Ljava/security/KeyStore;",
            l,
        )?),
        LocalSet(3),
        LocalGet(2),
        literal("", l),
        Call(virtual_call(
            builder,
            "getProtectionParameter",
            "(Ljava/lang/String;)Ljava/security/KeyStore$ProtectionParameter;",
            l,
        )?),
        LocalTee(2),
        RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(password))),
        I32Eqz,
    ]);
    fail_if(error, l, c);
    c.extend([
        LocalGet(0),
        LocalGet(3),
        LocalGet(2),
        Call(virtual_call(password, "getPassword", "()[C", l)?),
        Call(virtual_call(
            Builtin::Crypto(KeyFactory),
            "init",
            "(Ljava/security/KeyStore;[C)V",
            l,
        )?),
    ]);
    Ok(vec![PAYLOAD; 2])
}
