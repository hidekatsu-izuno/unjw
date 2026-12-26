//! Provider selection and SPI dispatch for JSSE factories.
use super::*;
use crate::wasm::bytecode::{
    documents::virtual_call_from, instant::static_call, link::NULL_REF,
    security_domain::Class as Security,
};
use W::*;

const SECURITY: Builtin = Builtin::SecurityDomain(Security::Security);
const PROVIDER: Builtin = Builtin::SecurityDomain(Security::Provider);
const EMPTY: BlockType = BlockType::Empty;
const NULL: W<'static> = RefNull(NULL_REF);

fn service(owner: Class) -> (&'static str, Builtin) {
    match owner {
        SslContext => ("SSLContext", Builtin::Crypto(SslContextSpi)),
        TrustFactory => ("TrustManagerFactory", Builtin::Crypto(TrustManagerSpi)),
        KeyFactory => ("KeyManagerFactory", Builtin::Crypto(KeyManagerSpi)),
        _ => unreachable!(),
    }
}

// Keep the native fields first. The last pair holds the provider and an
// optional Java implementation, independently of subsequent registry edits.
pub(super) fn provider_field(owner: Class) -> u32 {
    if owner == SslContext { 6 } else { 2 }
}

pub(super) fn construct(owner: Class, class: u32, c: &mut Vec<W<'static>>) {
    let slot = provider_field(owner);
    set_field(class, slot + 1, [LocalGet(1)], c);
    set_field(class, slot, [LocalGet(2)], c);
    set_field(class, u32::from(owner == SslContext), [LocalGet(3)], c);
}

pub(super) fn dispatch<R: Read + Seek>(
    op: Op,
    owner: Class,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let (name, descriptor, args) = match op {
        Op::TlsInit => (
            "engineInit",
            "([Ljavax/net/ssl/KeyManager;[Ljavax/net/ssl/TrustManager;Ljava/security/SecureRandom;)V",
            3,
        ),
        Op::TlsParameters(false) => (
            "engineGetDefaultSSLParameters",
            "()Ljavax/net/ssl/SSLParameters;",
            0,
        ),
        Op::TlsParameters(true) => (
            "engineGetSupportedSSLParameters",
            "()Ljavax/net/ssl/SSLParameters;",
            0,
        ),
        Op::Engine(engine::Op::Open(false)) => {
            ("engineCreateSSLEngine", "()Ljavax/net/ssl/SSLEngine;", 0)
        }
        Op::Engine(engine::Op::Open(true)) => (
            "engineCreateSSLEngine",
            "(Ljava/lang/String;I)Ljavax/net/ssl/SSLEngine;",
            2,
        ),
        Op::Socket(socket::Op::ContextFactory(false)) => (
            "engineGetSocketFactory",
            "()Ljavax/net/ssl/SSLSocketFactory;",
            0,
        ),
        Op::Socket(socket::Op::ContextFactory(true)) => (
            "engineGetServerSocketFactory",
            "()Ljavax/net/ssl/SSLServerSocketFactory;",
            0,
        ),
        Op::Session(session::Op::RootContext(server)) => (
            if server {
                "engineGetServerSessionContext"
            } else {
                "engineGetClientSessionContext"
            },
            "()Ljavax/net/ssl/SSLSessionContext;",
            0,
        ),
        Op::Trust(trust::Op::KeyInit) => ("engineInit", "(Ljava/security/KeyStore;[C)V", 2),
        Op::Trust(trust::Op::TrustInit) => ("engineInit", "(Ljava/security/KeyStore;)V", 1),
        Op::KeyParameters | Op::Trust(trust::Op::TrustPathInit) => (
            "engineInit",
            "(Ljavax/net/ssl/ManagerFactoryParameters;)V",
            1,
        ),
        Op::Trust(trust::Op::Managers(true)) => {
            ("engineGetKeyManagers", "()[Ljavax/net/ssl/KeyManager;", 0)
        }
        Op::Trust(trust::Op::Managers(false)) => (
            "engineGetTrustManagers",
            "()[Ljavax/net/ssl/TrustManager;",
            0,
        ),
        _ => return Ok(()),
    };
    let slot = provider_field(owner) + 1;
    field(class, slot, 0, c);
    c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
    field(class, slot, 0, c);
    c.extend((1..=args).map(LocalGet));
    c.extend([
        Call(virtual_call_from(
            class,
            service(owner).1,
            name,
            descriptor,
            l,
        )?),
        Return,
        End,
    ]);
    Ok(())
}

const SELECTED: u32 = 2;
const HANDLE: u32 = 6;
const SPI: u32 = 3;

pub(super) fn open<R: Read + Seek>(
    owner: Class,
    mode: u8,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const SELECTOR: u32 = 1;

    const PROVIDERS: u32 = 4;
    const INDEX: u32 = 5;

    // Register the concrete factory even when no application subclass is
    // linked. Virtual method dispatch is pruned against allocated types.
    let factory_type = instance(owner, l);
    let (name, spi) = service(owner);
    let missing = Builtin::Crypto(NoAlgorithm);
    let array = l.classes.load("[Ljava/security/Provider;")?;
    if l.classes.target_release() >= 11 {
        c.extend([LocalGet(0), RefIsNull, If(EMPTY)]);
        exceptions::throw_new_with_message(
            l.exception(Builtin::NullPointerException),
            literal(
                if owner == SslContext {
                    "null protocol name"
                } else {
                    "null algorithm name"
                },
                l,
            ),
            c,
        );
        c.push(End);
    } else {
        nonnull(0, l, c);
    }
    if mode == 0 {
        let all = static_call(
            class,
            SECURITY,
            "getProviders",
            "()[Ljava/security/Provider;",
            l,
        )?;
        c.extend([
            Call(all),
            LocalSet(PROVIDERS),
            Block(EMPTY),
            Loop(EMPTY),
            LocalGet(INDEX),
            LocalGet(PROVIDERS),
            cast(array),
            ArrayLen,
            I32GeU,
            BrIf(1),
            LocalGet(PROVIDERS),
            cast(array),
            LocalGet(INDEX),
            ArrayGet(array),
            LocalSet(SELECTED),
            LocalGet(INDEX),
            I32Const(1),
            I32Add,
            LocalSet(INDEX),
        ]);
    } else {
        let concat = virtual_call(
            Builtin::String,
            "concat",
            "(Ljava/lang/String;)Ljava/lang/String;",
            l,
        )?;
        factory::resolve_provider(class, mode, [SELECTOR, SELECTED, SPI], concat, l, c)?;
    }
    let native = l
        .classes
        .load_builtin(Builtin::SecurityDomain(Security::SunJsse));
    c.extend([
        LocalGet(SELECTED),
        RefTestNonNull(HeapType::Concrete(native)),
        If(EMPTY),
    ]);
    let peer_trust = owner == SslContext
        && l.classes
            .may_supply_spi("java/security/AlgorithmConstraints");
    if owner == SslContext {
        text(0, l, c)?;
        c.extend([
            I32Const(i32::from(default_cipher_order(l))),
            I32Const(i32::from(peer_trust)),
            I32Const(i32::from(l.classes.target_release())),
            Call(l.import(Import::TlsOpenConfigured)),
            LocalSet(HANDLE),
        ]);
    } else {
        c.push(I32Const(if owner == KeyFactory {
            jca::X509_KEY_MANAGER
        } else {
            jca::X509_TRUST_MANAGER
        }));
        text(0, l, c)?;
        c.push(Call(l.import(Import::TrustAlgorithm)));
    }
    c.extend([I32Eqz, If(EMPTY)]);
    // Only Default is initialized at construction. Other contexts select
    // their trust manager in SSLContext.init.
    if peer_trust {
        c.extend([
            LocalGet(HANDLE),
            RefAsNonNull,
            Call(l.import(Import::TlsProtocols)),
            If(BlockType::Result(PAYLOAD)),
        ]);
        trust::platform_manager(l, c);
        c.extend([Else, NULL, End, LocalSet(SPI)]);
    }
    result(owner, factory_type, None, peer_trust, c);
    c.push(End);
    if l.classes.may_supply_spi(spi.name()) {
        c.push(Else);
        let get = virtual_call(
            PROVIDER,
            "getService",
            "(Ljava/lang/String;Ljava/lang/String;)Ljava/security/Provider$Service;",
            l,
        )?;
        let create = virtual_call(
            Builtin::SecurityDomain(Security::ProviderService),
            "newInstance",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
            l,
        )?;
        c.extend([
            LocalGet(SELECTED),
            literal(name, l),
            LocalGet(0),
            Call(get),
            LocalTee(SPI),
            RefIsNull,
            I32Eqz,
            If(EMPTY),
            LocalGet(SPI),
            NULL,
            Call(create),
            LocalTee(SPI),
            RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(spi))),
            If(EMPTY),
        ]);
        result(owner, factory_type, Some(SPI), false, c);
        c.extend([End, End]);
    }
    c.push(End);
    if mode == 0 {
        c.extend([
            Br(0),
            End,
            End,
            LocalGet(0),
            literal(&format!(" {name} not available"), l),
            Call(l.concatenate_strings(2)),
            LocalSet(SPI),
        ]);
    } else {
        c.extend([
            literal("no such algorithm: ", l),
            LocalGet(0),
            literal(" for provider ", l),
            LocalGet(SELECTED),
            Call(virtual_call(PROVIDER, "getName", STRING, l)?),
            Call(l.concatenate_strings(4)),
            LocalSet(SPI),
        ]);
    }
    exceptions::throw_new_with_message(l.exception(missing), LocalGet(SPI), c);
    let mut locals = vec![PAYLOAD; if mode == 0 { 4 } else { 3 }];
    locals.extend([ValType::I32, EXTERN]);
    Ok(locals)
}

fn result(owner: Class, class: u32, spi: Option<u32>, peer_trust: bool, c: &mut Vec<W<'static>>) {
    if owner == SslContext {
        c.extend([
            LocalGet(HANDLE),
            LocalGet(0),
            NULL,
            NULL,
            NULL,
            if peer_trust { LocalGet(SPI) } else { NULL },
        ]);
    } else {
        c.extend([LocalGet(0), NULL]);
    }
    c.extend([
        LocalGet(SELECTED),
        spi.map_or(NULL, LocalGet),
        StructNew(class),
        Return,
    ]);
}
