//! The provider identity shared by the built-in TLS and key-generation factories.

use super::*;

const LEGACY_INFO: &str = "Sun JSSE provider(PKCS12, SunX509/PKIX key/trust factories, SSLv3/TLSv1/TLSv1.1/TLSv1.2/TLSv1.3)";
const INFO: &str = "Sun JSSE provider(PKCS12, SunX509/PKIX key/trust factories, SSLv3/TLSv1/TLSv1.1/TLSv1.2/TLSv1.3/DTLSv1.0/DTLSv1.2)";

pub(super) fn instance<R: Read + Seek>(
    owner: Class,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    const INSTANCE: u32 = 1;
    let release = linker.classes.target_release();
    let (owner, name, info, slot) = match owner {
        Class::SunJce => (
            owner,
            "SunJCE",
            "SunJCE Provider",
            "sunJceProvider",
        ),
        Class::SunRsaSign => (
            owner,
            "SunRsaSign",
            "SunRsaSign Provider",
            "sunRsaProvider",
        ),
        Class::SunEc => (owner, "SunEC", "SunEC Provider", "sunEcProvider"),
        _ => (
            if release <= 11 {
                Class::LegacySunJsse
            } else {
                owner
            },
            "SunJSSE",
            if release == 8 { LEGACY_INFO } else { INFO },
            "sunJsseProvider",
        ),
    };
    let provider = linker.builtin_instance(owner.builtin());
    let cache = linker.object_constant(LOOKUP, slot).index;
    let base = linker.classes.load_builtin(PROVIDER);
    let descriptor = if release == 8 {
        "(Ljava/lang/String;DLjava/lang/String;)V"
    } else {
        "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V"
    };
    let init = linker
        .construct(
            provider,
            &MethodRef {
                class: PROVIDER.name().into(),
                name: "<init>".into(),
                descriptor: descriptor.into(),
            },
            base,
            provider,
        )?
        .context("SunJSSE provider initializer")?;
    code.extend([
        W::GlobalGet(cache),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::StructNewDefault(provider),
        W::LocalTee(INSTANCE),
        W::Call(word(name, linker)),
    ]);
    code.push(if release == 8 {
        W::F64Const(1.8.into())
    } else {
        W::Call(word(&release.to_string(), linker))
    });
    code.extend([W::Call(word(info, linker)), W::Call(init)]);
    if matches!(owner, Class::SunEc | Class::SunJce) {
        agreements(owner, provider, linker, code)?;
    } else if matches!(owner, Class::SunJsse | Class::LegacySunJsse) {
        let (service, constructor) = collections::constructor(provider, SERVICE, SERVICE_CTOR, linker)?;
        let (put, _) = linker.special_call(
            provider,
            &MethodRef {
                class: PROVIDER.name().into(),
                name: "putService".into(),
                descriptor: "(Ljava/security/Provider$Service;)V".into(),
            },
            false,
        )?;
        for (kind, algorithm, implementation) in [
            ("KeyStore", "PKCS12", "sun.security.pkcs12.PKCS12KeyStore"),
            ("KeyManagerFactory", "SunX509", "sun.security.ssl.KeyManagerFactoryImpl$SunX509"),
            ("KeyManagerFactory", "NewSunX509", "sun.security.ssl.KeyManagerFactoryImpl$X509"),
            ("TrustManagerFactory", "PKIX", "sun.security.ssl.TrustManagerFactoryImpl$PKIXFactory"),
            ("SSLContext", "TLS", "sun.security.ssl.SSLContextImpl$TLSContext"),
        ] {
            code.extend([
                W::StructNewDefault(service),
                W::LocalTee(2),
                W::LocalGet(INSTANCE),
                W::Call(word(kind, linker)),
                W::Call(word(algorithm, linker)),
                W::Call(word(implementation, linker)),
                W::RefNull(NULL_REF),
                W::RefNull(NULL_REF),
                W::Call(constructor),
                W::LocalGet(INSTANCE),
                W::LocalGet(2),
                W::Call(put),
            ]);
        }
    }
    code.extend([
        W::LocalGet(INSTANCE),
        W::GlobalSet(cache),
        W::End,
        W::GlobalGet(cache),
    ]);
    Ok(())
}

fn agreements<R: Read + Seek>(
    owner: Class,
    provider: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    use crate::wasm::bytecode::crypto::Class::*;
    let (service, init) = collections::constructor(provider, SERVICE, SERVICE_CTOR, linker)?;
    let put = linker
        .special_call(
            provider,
            &MethodRef {
                class: PROVIDER.name().into(),
                name: "putService".into(),
                descriptor: "(Ljava/security/Provider$Service;)V".into(),
            },
            false,
        )?
        .0;
    let aliases = static_call(
        provider,
        COLLECTIONS,
        "singletonList",
        "(Ljava/lang/Object;)Ljava/util/List;",
        linker,
    )?;
    use crate::wasm::archive_runtime::{Import, crypto::asymmetric};
    for (algorithm, implementation, alias, since, kind) in [
        ("DiffieHellman", DhAgreement, Some("DH"), 8, 0),
        ("ECDH", EcAgreement, None, 8, 1),
        ("XDH", XdhAgreement, None, 11, 2),
        ("X25519", X25519Agreement, Some("1.3.101.110"), 11, 3),
        ("X448", X448Agreement, Some("1.3.101.111"), 11, 4),
    ] {
        if (owner == Class::SunJce) != (implementation == DhAgreement)
            || linker.classes.target_release() < since
        {
            continue;
        }
        code.extend([
            W::I32Const(asymmetric::AGREEMENT),
            W::I32Const(kind),
            W::Call(linker.import(Import::AsymmetricAvailable)),
            W::If(wasm_encoder::BlockType::Empty),
            W::StructNewDefault(service),
            W::LocalTee(2),
            W::LocalGet(1),
            W::Call(word("KeyAgreement", linker)),
            W::Call(word(algorithm, linker)),
            W::Call(word(&implementation.name().replace('/', "."), linker)),
        ]);
        if let Some(alias) = alias {
            code.extend([W::Call(word(alias, linker)), W::Call(aliases)]);
        } else {
            code.push(W::RefNull(NULL_REF));
        }
        code.extend([
            W::RefNull(NULL_REF),
            W::Call(init),
            W::LocalGet(1),
            W::LocalGet(2),
            W::Call(put),
            W::End,
        ]);
    }
    Ok(())
}
