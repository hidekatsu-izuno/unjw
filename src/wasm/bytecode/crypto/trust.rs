mod certificate_alias;
mod certificate_values;
mod constraints;
mod domain_parameter;
mod domain_store;
pub(super) mod key_entry;

pub(super) fn entry_signatures(class: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
    key_entry::Method::operation_signatures(class)
}
mod key_store;
pub(super) mod store_spi;
pub(super) mod password_protection;
mod path_parameters;
mod pkix_manager;
mod principal;

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{AbstractHeapType, BlockType, HeapType, Instruction as W, RefType, ValType};

use crate::{
    java::classfile::{ABSTRACT, FINAL, PROTECTED, PUBLIC, STATIC},
    wasm::{
        archive_runtime::{Import, crypto as jca},
        bytecode::{documents::read_stream, exceptions},
    },
};

use super::{
    Builtin, Class,
    Class::*,
    EXTERN, Linker, PAYLOAD, STRING, array_length, cast, fail_if, field, instance,
    key_selection::{ChainLocals, prepare_chain, private_key_parts},
    literal, native, nonnull, nonnull_with,
    session::handshake::Connection,
    set_field, text,
    verification::endpoint,
};

pub(super) fn password_signatures(
    class: Class,
) -> impl Iterator<Item = (&'static str, &'static str)> {
    password_protection::Operation::operation_signatures(class)
}

const ARRAY: HeapType = HeapType::Abstract {
    shared: false,
    ty: AbstractHeapType::Array,
};
const NULL: W<'static> = W::RefNull(RefType::EQREF.heap_type);
const NULL_HANDLE: W<'static> = W::RefNull(RefType::EXTERNREF.heap_type);
const CERT: &str = "(Ljava/lang/String;)Ljava/security/cert/Certificate;";
const ALIAS: &str = "(Ljava/lang/String;)Z";
const PROTECTION: &str = "()Ljava/security/KeyStore$ProtectionParameter;";
pub(super) const CHAIN: &str = "([Ljava/security/cert/X509Certificate;Ljava/lang/String;)V";
pub(super) const CHAIN_ENGINE: &str =
    "([Ljava/security/cert/X509Certificate;Ljava/lang/String;Ljavax/net/ssl/SSLEngine;)V";
pub(super) const CHAIN_SOCKET: &str =
    "([Ljava/security/cert/X509Certificate;Ljava/lang/String;Ljava/net/Socket;)V";
pub(super) const GET_CHAIN: &str = "(Ljava/lang/String;)[Ljava/security/cert/X509Certificate;";
pub(super) const PRIVATE_KEY: &str = "(Ljava/lang/String;)Ljava/security/PrivateKey;";
const ALIASES: &str = "(Ljava/lang/String;[Ljava/security/Principal;)[Ljava/lang/String;";
pub(super) const CLIENT_ENGINE: &str =
    "([Ljava/lang/String;[Ljava/security/Principal;Ljavax/net/ssl/SSLEngine;)Ljava/lang/String;";
pub(super) const SERVER_ENGINE: &str =
    "(Ljava/lang/String;[Ljava/security/Principal;Ljavax/net/ssl/SSLEngine;)Ljava/lang/String;";
pub(super) const CLIENT_SOCKET: &str =
    "([Ljava/lang/String;[Ljava/security/Principal;Ljava/net/Socket;)Ljava/lang/String;";
pub(super) const SERVER_SOCKET: &str =
    "(Ljava/lang/String;[Ljava/security/Principal;Ljava/net/Socket;)Ljava/lang/String;";

#[derive(Clone, Copy)]
pub(super) enum Op {
    OpenKeyStore(key_store::Selection),
    KeyStoreDefault,
    KeyStoreProvider,
    DomainParameter,
    DomainField(u32),
    DomainProtection,
    Algorithm(u32),
    ManagerDefault(bool),
    Literal(&'static str),
    Load(bool),
    Store,
    Size,
    StoreAliases,
    FindCertificate,
    FindCertificateAlias,
    CreationDate,
    AliasType(i32),
    StorePrivateKey,
    SetPrivateKey,
    KeyChain(bool),
    ManagerPrivateKey,
    ProtectedConstructor,
    PublicConstructor,
    NullAlias,
    Aliases { choose: bool, multiple_types: bool },
    PrivateKeyData(bool),
    SetCertificate(bool),
    Read(bool),
    CertificateTypeInit { x509: bool, crl: bool },
    CertificateType(bool),
    Encode(Import),
    CrlRevoked,
    EncodedPrincipal { crl: bool, issuer: bool },
    CrlIssuer,
    SerialNumber,
    PrincipalEqual,
    Hash(bool),
    CertificateEqual,
    CertificateHash,
    CertificatePrincipal(bool),
    BasicConstraints,
    X500Stream,
    X500Mapped(bool),
    X500Read(bool),
    X500Name(i32),
    TrustInit,
    TrustPathInit,
    PathParameters(bool),
    Managers(bool),
    KeyInit,
    Issuers,
    Verify(bool, Option<Connection>),
    PkixIssuers,
    PkixVerify(bool, Option<Connection>),
    PrincipalImplies,
    Abstract,
}

impl Op {
    runtime_methods! {
        class, name, descriptor => Self;
        (KeyStore, "getInstance", "(Ljava/lang/String;)Ljava/security/KeyStore;") => Self::OpenKeyStore(key_store::Selection::Preferred),
        (KeyStore, "getInstance", "(Ljava/lang/String;Ljava/lang/String;)Ljava/security/KeyStore;") => Self::OpenKeyStore(key_store::Selection::Named),
        (KeyStore, "getInstance", "(Ljava/lang/String;Ljava/security/Provider;)Ljava/security/KeyStore;") => Self::OpenKeyStore(key_store::Selection::Supplied),
        (KeyStore, "getDefaultType", STRING) => Self::KeyStoreDefault,
        (KeyStore, "getProvider", "()Ljava/security/Provider;") => Self::KeyStoreProvider,
        (LoadStoreParameter, "getProtectionParameter", PROTECTION) => Self::Abstract,
        (DomainLoadStoreParameter, "<init>", "(Ljava/net/URI;Ljava/util/Map;)V") => Self::DomainParameter,
        (DomainLoadStoreParameter, "getConfiguration", "()Ljava/net/URI;") => Self::DomainField(domain_parameter::CONFIGURATION),
        (DomainLoadStoreParameter, "getProtectionParams", "()Ljava/util/Map;") => Self::DomainField(domain_parameter::PROTECTIONS),
        (DomainLoadStoreParameter, "getProtectionParameter", PROTECTION) => Self::DomainProtection,
        (KeyStore, "getType", STRING) => Self::Algorithm(1),
        (KeyStore, "load", "(Ljava/io/InputStream;[C)V") => Self::Load(false),
        (KeyStore, "load", "(Ljava/security/KeyStore$LoadStoreParameter;)V") => Self::Load(true),
        (KeyStore, "store", "(Ljava/io/OutputStream;[C)V") => Self::Store,
        (KeyStore, "size", "()I") => Self::Size,
        (KeyStore, "aliases", "()Ljava/util/Enumeration;") => Self::StoreAliases,
        (KeyStore, "getCertificate", CERT) => Self::FindCertificate,
        (KeyStore, "getCertificateAlias", "(Ljava/security/cert/Certificate;)Ljava/lang/String;") => Self::FindCertificateAlias,
        (KeyStore, "getCreationDate", "(Ljava/lang/String;)Ljava/util/Date;") => Self::CreationDate,
        (KeyStore, "containsAlias", ALIAS) => Self::AliasType(0),
        (KeyStore, "isCertificateEntry", ALIAS) => Self::AliasType(jca::STORE_TRUSTED_CERTIFICATE),
        (KeyStore, "isKeyEntry", ALIAS) => Self::AliasType(jca::STORE_PRIVATE_KEY),
        (KeyStore, "getKey", "(Ljava/lang/String;[C)Ljava/security/Key;") => Self::StorePrivateKey,
        (KeyStore, "setKeyEntry", "(Ljava/lang/String;Ljava/security/Key;[C[Ljava/security/cert/Certificate;)V") => Self::SetPrivateKey,
        (KeyStore, "getCertificateChain", "(Ljava/lang/String;)[Ljava/security/cert/Certificate;") => Self::KeyChain(false),
        (KeyStore, "setCertificateEntry", "(Ljava/lang/String;Ljava/security/cert/Certificate;)V") => Self::SetCertificate(false),
        (KeyStore, "deleteEntry", "(Ljava/lang/String;)V") => Self::SetCertificate(true),
        (X509Factory, "engineGenerateCertificate", "(Ljava/io/InputStream;)Ljava/security/cert/Certificate;") => Self::Read(false),
        (X509Factory, "engineGenerateCRL", "(Ljava/io/InputStream;)Ljava/security/cert/CRL;") => Self::Read(true),
        (X509Certificate, "getSerialNumber", "()Ljava/math/BigInteger;") => Self::Abstract,
        (CertificateImpl, "getSerialNumber", "()Ljava/math/BigInteger;") => Self::SerialNumber,
        (Crl | Certificate, "<init>", "(Ljava/lang/String;)V") => Self::CertificateTypeInit { x509: false, crl: class == Crl },
        (X509Crl | X509Certificate, "<init>", "()V") => Self::CertificateTypeInit { x509: true, crl: class == X509Crl },
        (Crl | Certificate, "getType", STRING) => Self::CertificateType(class == Crl),
        (Crl, "isRevoked", "(Ljava/security/cert/Certificate;)Z") => Self::Abstract,
        (X509CrlImpl, "isRevoked", "(Ljava/security/cert/Certificate;)Z") => Self::CrlRevoked,
        (X509Crl, "getEncoded", "()[B") => Self::Abstract,
        (X509CrlImpl, "getEncoded", "()[B") => Self::Encode(Import::CrlEncode),
        (X509Crl, "getIssuerX500Principal", "()Ljavax/security/auth/x500/X500Principal;") => Self::EncodedPrincipal { crl: true, issuer: true },
        (X509CrlImpl, "getIssuerX500Principal", "()Ljavax/security/auth/x500/X500Principal;") => Self::CrlIssuer,

        (Certificate | X509Certificate, "getEncoded", "()[B") => Self::Abstract,
        (Certificate | CertificateImpl, "equals", "(Ljava/lang/Object;)Z") => Self::CertificateEqual,
        (Certificate, "hashCode", "()I") => Self::CertificateHash,
        (CertificateImpl, "getEncoded", "()[B") => Self::Encode(Import::CertificateEncode),
        (CertificateImpl, "hashCode", "()I") => Self::Hash(false),
        (X509Certificate, "getSubjectX500Principal" | "getIssuerX500Principal", "()Ljavax/security/auth/x500/X500Principal;") => Self::EncodedPrincipal { crl: false, issuer: name == "getIssuerX500Principal" },
        (X509Certificate, "getBasicConstraints", "()I") => Self::Abstract,
        (CertificateImpl, "getBasicConstraints", "()I") => Self::BasicConstraints,
        (X509Certificate, "getIssuerDN" | "getSubjectDN", "()Ljava/security/Principal;") => Self::Abstract,
        (CertificateImpl, "getIssuerDN" | "getSubjectDN", "()Ljava/security/Principal;") => Self::CertificatePrincipal(name=="getIssuerDN"),
        (CertificateImpl, "getSubjectX500Principal", "()Ljavax/security/auth/x500/X500Principal;") => Self::CertificatePrincipal(false),
        (CertificateImpl, "getIssuerX500Principal", "()Ljavax/security/auth/x500/X500Principal;") => Self::CertificatePrincipal(true),
        (Principal,"implies","(Ljavax/security/auth/Subject;)Z")=>Self::PrincipalImplies,
        (Principal, "getName", STRING) => Self::Abstract,
        (Principal, "toString", STRING) => Self::Abstract,
        (Principal, "equals", "(Ljava/lang/Object;)Z") => Self::Abstract,
        (Principal, "hashCode", "()I") => Self::Abstract,
        (X500Principal, "<init>", "(Ljava/io/InputStream;)V") => Self::X500Stream,
        (X500Principal, "<init>", "(Ljava/lang/String;Ljava/util/Map;)V") => Self::X500Mapped(true),
        (X500Principal, "getName", "(Ljava/lang/String;Ljava/util/Map;)Ljava/lang/String;") => Self::X500Mapped(false),
        (X500Principal, "<init>", "([B)V") => Self::X500Read(false),
        (X500Principal, "<init>", "(Ljava/lang/String;)V") => Self::X500Read(true),
        (X500Principal, "getName", STRING) => Self::X500Name(0),
        (X500Principal, "getName", "(Ljava/lang/String;)Ljava/lang/String;") => Self::X500Name(1),
        (X500Principal, "toString", STRING) => Self::X500Name(2),
        (X500Principal, "getEncoded", "()[B") => Self::Encode(Import::X500Encode),
        (X500Principal, "equals", "(Ljava/lang/Object;)Z") => Self::PrincipalEqual,
        (X500Principal, "hashCode", "()I") => Self::Hash(true),
        (TrustFactory, "getDefaultAlgorithm", STRING) => Self::ManagerDefault(false),
        (TrustFactory, "getAlgorithm", STRING) => Self::Algorithm(0),
        (TrustFactory, "init", "(Ljava/security/KeyStore;)V") => Self::TrustInit,
        (TrustFactory, "init", "(Ljavax/net/ssl/ManagerFactoryParameters;)V") => Self::TrustPathInit,
        (TrustFactory, "getTrustManagers", "()[Ljavax/net/ssl/TrustManager;") => Self::Managers(false),
        (CertPathTrustManagerParameters, "<init>", "(Ljava/security/cert/CertPathParameters;)V") => Self::PathParameters(true),
        (CertPathTrustManagerParameters, "getParameters", "()Ljava/security/cert/CertPathParameters;") => Self::PathParameters(false),
        (KeyFactory, "getDefaultAlgorithm", STRING) => Self::ManagerDefault(true),
        (KeyFactory, "getAlgorithm", STRING) => Self::Algorithm(0),
        (KeyFactory, "init", "(Ljava/security/KeyStore;[C)V") => Self::KeyInit,
        (KeyFactory, "getKeyManagers", "()[Ljavax/net/ssl/KeyManager;") => Self::Managers(true),
        (X509ExtendedKeyManager, "<init>", "()V") => Self::ProtectedConstructor,
        (X509ExtendedKeyManager, "chooseEngineClientAlias", CLIENT_ENGINE) => Self::NullAlias,
        (X509ExtendedKeyManager, "chooseEngineServerAlias", SERVER_ENGINE) => Self::NullAlias,
        (X509KeyManager, "chooseClientAlias", CLIENT_SOCKET) => Self::Abstract,
        (X509KeyManager, "chooseServerAlias", SERVER_SOCKET) => Self::Abstract,
        (X509KeyManager, "getClientAliases" | "getServerAliases", ALIASES) => Self::Abstract,
        (X509KeyManager, "getCertificateChain", GET_CHAIN) => Self::Abstract,
        (X509KeyManager, "getPrivateKey", PRIVATE_KEY) => Self::Abstract,
        (KeyManagerImpl, "getCertificateChain", GET_CHAIN) => Self::KeyChain(true),
        (KeyManagerImpl, "getPrivateKey", PRIVATE_KEY) => Self::ManagerPrivateKey,
        (KeyManagerImpl, "getClientAliases" | "getServerAliases", ALIASES) => Self::Aliases { choose: false, multiple_types: false },
        (KeyManagerImpl, "chooseEngineClientAlias", CLIENT_ENGINE) => Self::Aliases { choose: true, multiple_types: true },
        (KeyManagerImpl, "chooseClientAlias", CLIENT_SOCKET) => Self::Aliases { choose: true, multiple_types: true },
        (KeyManagerImpl, "chooseEngineServerAlias", SERVER_ENGINE) => Self::Aliases { choose: true, multiple_types: false },
        (KeyManagerImpl, "chooseServerAlias", SERVER_SOCKET) => Self::Aliases { choose: true, multiple_types: false },
        (PrivateKeyImpl, "getAlgorithm", STRING) => Self::PrivateKeyData(false),
        (PrivateKeyImpl, "getEncoded", "()[B") => Self::PrivateKeyData(true),
        (PrivateKeyImpl, "getFormat", STRING) => Self::Literal("PKCS#8"),
        (X509TrustManager, "getAcceptedIssuers", "()[Ljava/security/cert/X509Certificate;") => Self::Abstract,
        (X509TrustManager, "checkClientTrusted" | "checkServerTrusted", CHAIN) => Self::Abstract,
        (X509ExtendedTrustManager, "<init>", "()V") => Self::PublicConstructor,
        (X509ExtendedTrustManager, "checkClientTrusted" | "checkServerTrusted", CHAIN_ENGINE | CHAIN_SOCKET) => Self::Abstract,
        (TrustManagerImpl, "getAcceptedIssuers", "()[Ljava/security/cert/X509Certificate;") => Self::Issuers,
        (TrustManagerImpl, "checkClientTrusted", CHAIN) => Self::Verify(true, None),
        (TrustManagerImpl, "checkServerTrusted", CHAIN) => Self::Verify(false, None),
        (TrustManagerImpl, "checkClientTrusted", CHAIN_ENGINE) => Self::Verify(true, Some(Connection::Engine)),
        (TrustManagerImpl, "checkServerTrusted", CHAIN_ENGINE) => Self::Verify(false, Some(Connection::Engine)),
        (TrustManagerImpl, "checkClientTrusted", CHAIN_SOCKET) => Self::Verify(true, Some(Connection::Socket)),
        (TrustManagerImpl, "checkServerTrusted", CHAIN_SOCKET) => Self::Verify(false, Some(Connection::Socket)),
        (PkixTrustManager, "getAcceptedIssuers", "()[Ljava/security/cert/X509Certificate;") => Self::PkixIssuers,
        (PkixTrustManager, "checkClientTrusted" | "checkServerTrusted", CHAIN | CHAIN_ENGINE | CHAIN_SOCKET) => Self::PkixVerify(
            name == "checkClientTrusted",
            match descriptor {
                CHAIN_ENGINE => Some(Connection::Engine),
                CHAIN_SOCKET => Some(Connection::Socket),
                _ => None,
            },
        ),
    }

    pub(super) fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(class, name, descriptor)
    }

    pub(super) fn flags(self) -> u16 {
        if matches!(
            self,
            Self::ProtectedConstructor | Self::CertificateTypeInit { .. }
        ) {
            return PROTECTED;
        }
        PUBLIC
            | match self {
                Self::ManagerDefault(_) | Self::KeyStoreDefault => STATIC | FINAL,
                Self::OpenKeyStore(_) => STATIC,
                Self::CertificateType(_)
                | Self::Algorithm(_)
                | Self::KeyStoreProvider
                | Self::FindCertificateAlias
                | Self::CreationDate
                | Self::KeyInit
                | Self::TrustInit
                | Self::TrustPathInit
                | Self::Managers(_) => FINAL,
                Self::Abstract => ABSTRACT,
                _ => 0,
            }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let mut locals = Vec::new();
        let key_store_error = Builtin::Crypto(KeyStoreException);
        let cert_error = Builtin::Crypto(CertificateException);
        if matches!(&self, Self::Literal(_) | Self::PrivateKeyData(true)) {
            native(class, code);
            code.extend([
                W::I32Const(1),
                W::Call(linker.import(Import::SecurityKeyKind)),
                W::I32Const(jca::OPAQUE_SIGNING_KEY),
                W::I32Eq,
                W::If(BlockType::Empty),
                NULL.clone(),
                W::Return,
                W::End,
            ]);
        }
        match self {
            Self::OpenKeyStore(selection) => {
                return key_store::open(selection, class, linker, code);
            }
            Self::KeyStoreDefault => {
                use crate::wasm::bytecode::security_domain::{
                    KEY_STORE_TYPE_PROPERTY, default_security_property,
                };
                return default_security_property(
                    class,
                    KEY_STORE_TYPE_PROPERTY,
                    if linker.classes.target_release() >= 25 { "pkcs12" } else { "jks" },
                    linker,
                    code,
                );
            }
            Self::KeyStoreProvider => field(class, key_store::PROVIDER_FIELD, 0, code),
            Self::DomainParameter => return domain_parameter::construct(class, linker, code),
            Self::DomainField(index) => field(class, index, 0, code),
            Self::DomainProtection => code.push(NULL.clone()),
            Self::Algorithm(index) => field(class, index, 0, code),
            Self::ManagerDefault(key) => {
                use crate::wasm::bytecode::security_domain::{
                    KEY_MANAGER_ALGORITHM, TRUST_MANAGER_ALGORITHM, default_security_property,
                };
                let property = if key {
                    KEY_MANAGER_ALGORITHM
                } else {
                    TRUST_MANAGER_ALGORITHM
                };
                return default_security_property(class, property, "SunX509", linker, code);
            }
            Self::Literal(value) => code.push(literal(value, linker)),
            Self::Load(parameter) => {
                if parameter {
                    domain_store::is_domain(class, linker, code)?;
                    code.push(W::If(BlockType::Empty));
                    locals.extend(domain_store::load(class, linker, code)?);
                    code.extend([W::Return, W::End]);
                }
                native(class, code);
                if parameter {
                    code.extend([W::LocalGet(1), W::RefIsNull, W::I32Eqz]);
                    fail_if(Builtin::UnsupportedOperationException, linker, code);
                    code.extend([NULL_HANDLE.clone(), W::RefNull(ARRAY)]);
                } else {
                    locals.extend([PAYLOAD, EXTERN, ValType::I32]);
                    code.extend([
                        W::LocalGet(1),
                        W::RefIsNull,
                        W::If(BlockType::Result(EXTERN)),
                        NULL_HANDLE.clone(),
                        W::Else,
                    ]);
                    read_stream(1, 3, false, linker, code)?;
                    code.extend([W::End, W::LocalGet(2), W::RefCastNullable(ARRAY)]);
                }
                let status = (if parameter { 2 } else { 3 }) + locals.len() as u32;
                locals.push(ValType::I32);
                code.extend([
                    W::Call(linker.import(Import::KeyStoreLoad)),
                    W::LocalSet(status),
                ]);
                key_store::load_status(status, linker, code);
            }
            Self::Store => return store(class, linker, code),
            Self::Size => {
                locals.push(ValType::I32);
                native(class, code);
                code.extend([
                    W::Call(linker.import(Import::KeyStoreSize)),
                    W::LocalTee(1),
                    W::I32Const(0),
                    W::I32LtS,
                ]);
                fail_if(key_store_error, linker, code);
                code.push(W::LocalGet(1));
            }
            Self::StoreAliases => {
                check_store(class, linker, code);
                native(class, code);
                array_template("[C", linker, code)?;
                array_template("[Ljava/lang/String;", linker, code)?;
                code.extend([
                    W::StructNewDefault(linker.runtime_string()),
                    W::Call(linker.import(Import::KeyStoreAliases)),
                ]);
                let arrays = Builtin::Streams(crate::wasm::bytecode::streams::Class::Arrays);
                let collections =
                    Builtin::Collections(crate::wasm::bytecode::collections::Class::Collections);
                let as_list = super::super::instant::static_call(
                    class,
                    arrays,
                    "asList",
                    "([Ljava/lang/Object;)Ljava/util/List;",
                    linker,
                )?;
                let enumerate = super::super::instant::static_call(
                    class,
                    collections,
                    "enumeration",
                    "(Ljava/util/Collection;)Ljava/util/Enumeration;",
                    linker,
                )?;
                code.extend([W::Call(as_list), W::Call(enumerate)]);
            }
            Self::FindCertificate => {
                check_store(class, linker, code);
                nonnull(1, linker, code);
                native(class, code);
                text(1, linker, code)?;
                code.push(W::Call(linker.import(Import::KeyStoreCertificate)));
                locals.push(EXTERN);
                nullable_wrapper(2, CertificateImpl, linker, code);
            }
            Self::FindCertificateAlias => return certificate_alias::emit(class, linker, code),
            Self::CreationDate => {
                check_store(class, linker, code);
                nonnull(1, linker, code);
                native(class, code);
                text(1, linker, code)?;
                let date = linker.builtin_instance(Builtin::Date);
                code.extend([
                    W::Call(linker.import(Import::KeyStoreCreationDate)),
                    W::LocalSet(2),
                    W::If(BlockType::Result(PAYLOAD)),
                    W::LocalGet(2),
                    crate::wasm::bytecode::date::EMPTY_PENDING,
                    W::StructNew(date),
                    W::Else,
                    NULL.clone(),
                    W::End,
                ]);
                locals.push(ValType::I64);
            }
            Self::AliasType(expected) => {
                check_store(class, linker, code);
                nonnull(1, linker, code);
                native(class, code);
                text(1, linker, code)?;
                code.extend([
                    W::Call(linker.import(Import::KeyStoreEntryType)),
                    W::I32Const(expected),
                    if expected == 0 { W::I32Ne } else { W::I32Eq },
                ]);
            }
            Self::StorePrivateKey => {
                locals.extend([EXTERN, ValType::I32]);
                check_store(class, linker, code);
                nonnull(1, linker, code);
                native(class, code);
                text(1, linker, code)?;
                code.extend([
                    W::LocalGet(2),
                    W::RefCastNullable(ARRAY),
                    W::Call(linker.import(Import::KeyStorePrivateKey)),
                    W::LocalSet(3),
                    W::LocalSet(4),
                ]);
                key_store::recover_status(4, linker, code);
                code.push(W::LocalGet(3));
                nullable_wrapper(3, PrivateKeyImpl, linker, code);
            }
            Self::SetPrivateKey => return set_private_key(class, linker, code),
            Self::KeyChain(manager) => {
                if manager {
                    return_null_for_null_alias(code);
                } else {
                    check_store(class, linker, code);
                    nonnull(1, linker, code);
                }
                native(class, code);
                code.push(W::I32Const(i32::from(manager)));
                text(1, linker, code)?;
                let descriptor = if manager {
                    "[Ljava/security/cert/X509Certificate;"
                } else {
                    "[Ljava/security/cert/Certificate;"
                };
                array_template(descriptor, linker, code)?;
                code.extend([
                    NULL_HANDLE.clone(),
                    W::StructNew(instance(CertificateImpl, linker)),
                    W::Call(linker.import(Import::KeyCertificateChain)),
                ]);
            }
            Self::ProtectedConstructor | Self::PublicConstructor => {}
            Self::NullAlias => code.push(NULL.clone()),
            Self::Aliases {
                choose,
                multiple_types,
            } => {
                let strings = linker.classes.load("[Ljava/lang/String;")?;
                native(class, code);
                code.push(W::LocalGet(1));
                if multiple_types {
                    code.push(W::RefCastNullable(HeapType::Concrete(strings)));
                } else {
                    code.push(W::ArrayNewFixed {
                        array_type_index: strings,
                        array_size: 1,
                    });
                }
                code.extend([
                    W::LocalGet(2),
                    W::RefCastNullable(ARRAY),
                    W::I32Const(i32::from(choose)),
                    W::I32Const(0),
                    W::ArrayNewDefault(strings),
                    literal("", linker),
                    cast(linker.runtime_string()),
                    W::Call(linker.import(Import::KeyManagerAliases)),
                ]);
                if choose {
                    locals.push(PAYLOAD);
                    code.extend([
                        W::LocalTee(4),
                        W::RefIsNull,
                        W::If(BlockType::Result(PAYLOAD)),
                        NULL.clone(),
                        W::Else,
                        W::LocalGet(4),
                        cast(strings),
                        W::I32Const(0),
                        W::ArrayGet(strings),
                        W::End,
                    ]);
                }
            }
            Self::ManagerPrivateKey => {
                return_null_for_null_alias(code);
                native(class, code);
                text(1, linker, code)?;
                code.push(W::Call(linker.import(Import::KeyManagerPrivateKey)));
                locals.push(EXTERN);
                nullable_wrapper(2, PrivateKeyImpl, linker, code);
            }
            Self::PrivateKeyData(encoded) => {
                native(class, code);
                array_template(if encoded { "[B" } else { "[C" }, linker, code)?;
                code.push(W::Call(linker.import(if encoded {
                    Import::PrivateKeyEncode
                } else {
                    Import::PrivateKeyAlgorithm
                })));
                if !encoded {
                    code.push(W::StructNew(linker.runtime_string()));
                }
            }
            Self::SetCertificate(delete) => {
                check_store(class, linker, code);
                nonnull(1, linker, code);
                native(class, code);
                text(1, linker, code)?;
                if delete {
                    code.push(NULL_HANDLE.clone());
                } else {
                    nonnull(2, linker, code);
                    let certificate = instance(CertificateImpl, linker);
                    code.extend([
                        W::LocalGet(2),
                        W::RefTestNonNull(HeapType::Concrete(certificate)),
                        W::I32Eqz,
                    ]);
                    fail_if(key_store_error, linker, code);
                    field(certificate, 0, 2, code);
                }
                code.push(W::Call(linker.import(Import::KeyStoreSetCertificate)));
                fail_if(key_store_error, linker, code);
            }
            Self::Read(crl) => return super::factory_native::one(crl, linker, code),
            Self::CertificateTypeInit { x509, crl } => {
                // Application subclasses store the Java type string in the same slot
                // that holds the OpenSSL handle for runtime-created X.509 objects.
                let name = if x509 {
                    literal("X.509", linker)
                } else {
                    W::LocalGet(1)
                };
                if crl {
                    set_field(class, 0, [name, W::ExternConvertAny], code);
                } else {
                    certificate_values::initialize(class, name, linker, code);
                }
            }
            Self::CertificateType(crl) => {
                let native_class =
                    instance(if crl { X509CrlImpl } else { CertificateImpl }, linker);
                code.extend([
                    W::LocalGet(0),
                    W::RefTestNonNull(HeapType::Concrete(native_class)),
                    W::If(BlockType::Result(PAYLOAD)),
                    literal("X.509", linker),
                    W::Else,
                ]);
                field(class, 0, 0, code);
                if crl {
                    code.extend([
                        W::AnyConvertExtern,
                        W::RefCastNullable(HeapType::Concrete(linker.runtime_string())),
                    ]);
                } else {
                    certificate_values::certificate_type(linker, code);
                }
                code.push(W::End);
            }
            Self::SerialNumber => {
                native(class, code);
                code.extend([
                    W::Call(linker.import(Import::CertificateSerial)),
                    W::StructNew(instance(BigInteger, linker)),
                ]);
            }
            Self::EncodedPrincipal { crl, issuer } => {
                // Subclasses need only implement getEncoded(). Decode with the
                // same X.509 reader as CertificateFactory, without assuming a
                // native handle in the user-defined object.
                use crate::wasm::bytecode::{collections, documents::virtual_call};
                let api = Builtin::Crypto(if crl { X509Crl } else { X509Certificate });
                let (stream, init) = collections::constructor(
                    class, Builtin::ByteArrayInputStream, "([B)V", linker,
                )?;
                code.extend([
                    W::StructNewDefault(stream), W::LocalTee(1), W::LocalGet(0),
                    W::Call(virtual_call(api, "getEncoded", "()[B", linker)?), W::Call(init),
                ]);
                locals.push(PAYLOAD);
                locals.extend(super::factory_native::one(crl, linker, code)?);
                let decoded = instance(if crl { X509CrlImpl } else { CertificateImpl }, linker);
                code.extend([
                    W::StructGet { struct_type_index: decoded, field_index: 0 },
                    W::RefAsNonNull,
                ]);
                if crl {
                    code.push(W::Call(linker.import(Import::CrlIssuer)));
                } else {
                    code.extend([W::I32Const(i32::from(issuer)),
                        W::Call(linker.import(Import::CertificatePrincipal))]);
                }
                code.push(W::StructNew(instance(X500Principal, linker)));
            }
            Self::CrlIssuer => {
                native(class, code);
                code.extend([
                    W::Call(linker.import(Import::CrlIssuer)),
                    W::StructNew(instance(X500Principal, linker)),
                ]);
            }
            Self::CrlRevoked => {
                let certificate = instance(CertificateImpl, linker);
                code.extend([
                    W::LocalGet(1),
                    W::RefTestNonNull(HeapType::Concrete(certificate)),
                    W::If(BlockType::Result(ValType::I32)),
                ]);
                native(class, code);
                field(certificate, 0, 1, code);
                code.extend([
                    W::RefAsNonNull,
                    W::Call(linker.import(Import::CrlRevoked)),
                    W::Else,
                    W::I32Const(0),
                    W::End,
                ]);
            }
            Self::Encode(import) => {
                native(class, code);
                array_template("[B", linker, code)?;
                code.push(W::Call(linker.import(import)));
            }
            Self::PrincipalEqual => {
                code.extend([
                    W::LocalGet(1),
                    W::RefTestNonNull(HeapType::Concrete(class)),
                    W::If(BlockType::Result(ValType::I32)),
                ]);
                native(class, code);
                field(class, 0, 1, code);
                code.extend([
                    W::RefAsNonNull,
                    W::Call(linker.import(Import::X500Equal)),
                    W::Else,
                    W::I32Const(0),
                    W::End,
                ]);
            }
            Self::CertificateEqual => return certificate_values::equal(class, linker, code),
            Self::CertificateHash => return certificate_values::hash(class, linker, code),
            Self::Hash(principal) => {
                native(class, code);
                code.push(W::Call(linker.import(if principal {
                    Import::X500Hash
                } else {
                    Import::CertificateHash
                })));
            }
            Self::CertificatePrincipal(issuer) => {
                native(class, code);
                code.extend([
                    W::I32Const(i32::from(issuer)),
                    W::Call(linker.import(Import::CertificatePrincipal)),
                    W::StructNew(instance(X500Principal, linker)),
                ]);
            }
            Self::BasicConstraints => {
                native(class, code);
                code.push(W::Call(linker.import(Import::CertificateBasicConstraints)));
            }
            Self::X500Stream => return principal::stream(class, linker, code),
            Self::X500Mapped(construct) => {
                return principal::mapped(construct, class, linker, code);
            }
            Self::X500Read(from_text) => {
                locals.push(EXTERN);
                if from_text {
                    nonnull(1, linker, code);
                    text(1, linker, code)?;
                    code.push(W::Call(linker.import(Import::X500Parse)));
                } else {
                    nonnull_with(1, Builtin::IllegalArgumentException, linker, code);
                    code.extend([
                        W::LocalGet(1),
                        cast(linker.classes.load("[B")?),
                        W::Call(linker.import(Import::X500Read)),
                    ]);
                }
                code.extend([W::LocalTee(2), W::RefIsNull]);
                fail_if(Builtin::IllegalArgumentException, linker, code);
                set_field(class, 0, [W::LocalGet(2)], code);
            }
            Self::X500Name(mode) => {
                let result = if mode == 1 { 2 } else { 1 };
                locals.push(PAYLOAD);
                native(class, code);
                code.push(W::I32Const(mode));
                if mode == 1 {
                    super::engine::optional_text(1, linker, code)?;
                } else {
                    code.push(W::RefNull(ARRAY));
                }
                array_template("[C", linker, code)?;
                code.extend([
                    W::Call(linker.import(Import::X500Name)),
                    W::LocalTee(result),
                    W::RefIsNull,
                ]);
                fail_if(Builtin::IllegalArgumentException, linker, code);
                code.extend([W::LocalGet(result), W::StructNew(linker.runtime_string())]);
            }
            Self::TrustInit => {
                locals.push(EXTERN);
                load_store(1, linker, code);
                code.extend([
                    W::Call(linker.import(Import::TlsTrustManager)),
                    W::LocalTee(2),
                    W::RefIsNull,
                ]);
                fail_if(key_store_error, linker, code);
                let manager = instance(TrustManagerImpl, linker);
                set_field(class, 1, [W::LocalGet(2), W::StructNew(manager)], code);
            }
            Self::PathParameters(initialize) => {
                return path_parameters::emit(class, initialize, linker, code);
            }
            Self::TrustPathInit => return path_parameters::factory_init(class, linker, code),
            Self::PkixIssuers => return pkix_manager::issuers(class, linker, code),
            Self::PkixVerify(client, connection) => {
                return pkix_manager::verify(class, client, connection, linker, code);
            }
            Self::KeyInit => {
                locals.extend([ValType::I32, EXTERN]);
                load_store(1, linker, code);
                code.extend([
                    W::LocalGet(2),
                    W::RefCastNullable(ARRAY),
                    W::Call(linker.import(Import::KeyManagerOpen)),
                    W::LocalSet(4),
                    W::LocalTee(3),
                    W::I32Const(jca::UNINITIALIZED),
                    W::I32Eq,
                ]);
                fail_if(key_store_error, linker, code);
                code.push(W::LocalGet(3));
                fail_if(Builtin::Crypto(UnrecoverableKey), linker, code);
                let manager = instance(KeyManagerImpl, linker);
                set_field(class, 1, [W::LocalGet(4), W::StructNew(manager)], code);
            }
            Self::Managers(key) => {
                locals.push(PAYLOAD);
                let array = linker.classes.load(if key {
                    "[Ljavax/net/ssl/KeyManager;"
                } else {
                    "[Ljavax/net/ssl/TrustManager;"
                })?;
                field(class, 1, 0, code);
                code.extend([W::LocalTee(1), W::RefIsNull]);
                fail_if(Builtin::IllegalStateException, linker, code);
                code.extend([
                    W::LocalGet(1),
                    W::ArrayNewFixed {
                        array_type_index: array,
                        array_size: 1,
                    },
                ]);
            }
            Self::Issuers => {
                native(class, code);
                array_template("[Ljava/security/cert/X509Certificate;", linker, code)?;
                code.extend([
                    NULL_HANDLE.clone(),
                    W::StructNew(instance(CertificateImpl, linker)),
                    W::Call(linker.import(Import::TlsTrustIssuers)),
                ]);
            }
            Self::Verify(client, connection) => {
                let invalid = Builtin::IllegalArgumentException;
                nonnull_with(1, invalid, linker, code);
                nonnull_with(2, invalid, linker, code);
                let array = linker
                    .classes
                    .load("[Ljava/security/cert/X509Certificate;")?;
                array_length(1, array, code);
                code.push(W::I32Eqz);
                fail_if(invalid, linker, code);
                text(2, linker, code)?;
                code.extend([W::ArrayLen, W::I32Eqz]);
                fail_if(invalid, linker, code);
                let prepared = 3 + u32::from(connection.is_some());
                locals.extend([PAYLOAD, ValType::I32, ValType::I32, PAYLOAD, EXTERN]);
                prepare_chain(
                    ChainLocals {
                        source: 1,
                        prepared,
                        count: prepared + 1,
                        index: prepared + 2,
                        certificate: prepared + 3,
                        handle: prepared + 4,
                    },
                    linker,
                    code,
                )?;
                code.push(W::LocalSet(prepared));
                if let Some(connection) = connection {
                    locals.extend(constraints::verify(
                        class,
                        connection,
                        constraints::Path::Native { client, array },
                        linker,
                        code,
                    )?);
                    code.push(W::Else);
                }
                native(class, code);
                code.extend([
                    W::LocalGet(prepared),
                    cast(array),
                    W::I32Const(i32::from(client)),
                    W::Call(linker.import(Import::TlsTrustCheck)),
                ]);
                fail_if(cert_error, linker, code);
                if let Some(connection) = connection {
                    code.push(W::End);
                    endpoint::validate(
                        connection,
                        3,
                        prepared,
                        W::I32Const(i32::from(!client)),
                        endpoint::Locals::new(prepared + 5),
                        linker,
                        code,
                    )?;
                }
            }
            Self::PrincipalImplies => {
                use crate::wasm::bytecode::{auth, collections, documents::virtual_call};
                code.extend([
                    W::LocalGet(1),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::I32Const(0),
                    W::Return,
                    W::End,
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        Builtin::Auth(auth::Class::Subject),
                        "getPrincipals",
                        "()Ljava/util/Set;",
                        linker,
                    )?),
                    W::LocalGet(0),
                    W::Call(virtual_call(
                        Builtin::Collections(collections::Class::Set),
                        "contains",
                        "(Ljava/lang/Object;)Z",
                        linker,
                    )?),
                ]);
            }
            Self::Abstract => code.push(W::Unreachable),
        }
        Ok(locals)
    }
}

fn return_null_for_null_alias(code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(1),
        W::RefIsNull,
        W::If(BlockType::Empty),
        NULL.clone(),
        W::Return,
        W::End,
    ]);
}

fn load_store<R: Read + Seek>(local: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    let store = instance(KeyStore, linker);
    code.extend([
        W::LocalGet(local),
        W::RefIsNull,
        W::If(BlockType::Result(EXTERN)),
        NULL_HANDLE.clone(),
        W::Else,
    ]);
    field(store, 0, local, code);
    code.push(W::End);
}

fn nullable_wrapper<R: Read + Seek>(
    local: u32,
    class: Class,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::LocalTee(local),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        NULL.clone(),
        W::Else,
    ]);
    if class == PrivateKeyImpl {
        super::signature::wrap_key(local, true, linker, code);
    } else {
        code.extend([W::LocalGet(local), W::StructNew(instance(class, linker))]);
    }
    code.push(W::End);
}

fn store<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use crate::wasm::bytecode::documents::virtual_call;
    check_store(class, linker, code);
    domain_store::is_domain(class, linker, code)?;
    code.push(W::If(BlockType::Empty));
    exceptions::throw_new_with_message(
        linker.exception(Builtin::UnsupportedOperationException),
        literal(domain_store::STORE_ARGUMENT, linker),
        code,
    );
    code.push(W::End);
    nonnull(1, linker, code);
    native(class, code);
    code.extend([W::LocalGet(2), W::RefCastNullable(ARRAY)]);
    array_template("[B", linker, code)?;
    code.extend([
        W::Call(linker.import(Import::KeyStoreStore)),
        W::LocalSet(3),
        W::LocalTee(4),
        W::I32Const(jca::JKS_NULL_PASSWORD),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::IllegalArgumentException),
        literal("password can't be null", linker),
        code,
    );
    code.extend([W::End, W::LocalGet(4)]);
    fail_if(Builtin::IOException, linker, code);
    let write = virtual_call(Builtin::OutputStream, "write", "([B)V", linker)?;
    let flush = virtual_call(Builtin::OutputStream, "flush", "()V", linker)?;
    code.extend([
        W::LocalGet(1),
        W::LocalGet(3),
        W::Call(write),
        W::LocalGet(1),
        W::Call(flush),
    ]);
    Ok(vec![PAYLOAD, ValType::I32])
}

fn set_private_key<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use crate::wasm::bytecode::{concat::word, exceptions};
    const CHAIN: u32 = 4;
    let error = linker.exception(Builtin::Crypto(KeyStoreException));
    check_store(class, linker, code);
    nonnull(1, linker, code);
    let private = linker.classes.load("java/security/PrivateKey")?;
    code.push(W::LocalGet(2));
    linker.type_test(private, code);
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    exceptions::throw_new_with_message(
        error,
        W::Call(word("Only private keys are supported", linker)),
        code,
    );
    code.push(W::End);
    code.extend([
        W::LocalGet(CHAIN),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(1),
        W::Else,
    ]);
    code.extend([
        W::LocalGet(CHAIN),
        W::RefCastNonNull(ARRAY),
        W::ArrayLen,
        W::I32Eqz,
        W::End,
        W::If(BlockType::Empty),
    ]);
    exceptions::throw_new_with_message(
        error,
        W::Call(word(
            "Private key must be accompanied by certificate chain",
            linker,
        )),
        code,
    );
    code.push(W::End);

    native(class, code);
    text(1, linker, code)?;
    private_key_parts(2, linker, code)?;
    code.extend([W::LocalGet(3), W::RefCastNullable(ARRAY)]);
    prepare_chain(
        ChainLocals {
            source: CHAIN,
            prepared: 5,
            count: 6,
            index: 7,
            certificate: 8,
            handle: 9,
        },
        linker,
        code,
    )?;
    code.extend([
        W::Call(linker.import(Import::KeyStoreSetPrivateKey)),
        W::If(BlockType::Empty),
    ]);
    exceptions::throw_new_with_message(
        error,
        W::Call(word("Cannot store private key", linker)),
        code,
    );
    code.push(W::End);
    Ok(vec![PAYLOAD, ValType::I32, ValType::I32, PAYLOAD, EXTERN])
}

fn check_store<R: Read + Seek>(class: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    native(class, code);
    code.extend([
        W::Call(linker.import(Import::KeyStoreSize)),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    super::cert_path::fail(
        Builtin::Crypto(KeyStoreException),
        "Uninitialized keystore",
        linker,
        code,
    );
    code.push(W::End);
}

fn array_template<R: Read + Seek>(
    name: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let array = linker.classes.load(name)?;
    code.extend([W::I32Const(0), W::ArrayNewDefault(array)]);
    Ok(())
}

pub(super) fn platform_manager<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.extend([
        NULL_HANDLE.clone(),
        W::Call(linker.import(Import::TlsTrustManager)),
        W::StructNew(instance(TrustManagerImpl, linker)),
    ]);
}

pub(super) fn initialize_context<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const TRUST: u32 = 6;
    const KEYS: u32 = 7;
    const IDENTITIES: u32 = 8;
    let unsupported = Builtin::Crypto(KeyManagement);
    // OpenSSL owns TLS randomness. Accept the platform default but never
    // silently substitute it for an application-supplied RNG implementation.
    super::random::require_native_default(3, linker, code)?;
    first_manager(
        1,
        KEYS,
        "[Ljavax/net/ssl/KeyManager;",
        X509KeyManager,
        linker,
        code,
    )?;
    first_manager(
        2,
        TRUST,
        "[Ljavax/net/ssl/TrustManager;",
        X509TrustManager,
        linker,
        code,
    )?;
    // Only a null array requests the platform trust store. An explicit
    // array without an X509 manager must still reject the peer.
    if linker
        .classes
        .may_supply_spi("java/security/AlgorithmConstraints")
    {
        code.extend([W::LocalGet(2), W::RefIsNull, W::If(BlockType::Empty)]);
        platform_manager(linker, code);
        code.extend([W::LocalSet(TRUST), W::End]);
    }
    // Keep supplied trust managers available to the handshake. Even the
    // built-in manager may need to call application constraints installed
    // later on a particular engine or socket.
    unwrap_native_manager(instance(KeyManagerImpl, linker), KEYS, IDENTITIES, code);
    code.extend([
        W::LocalGet(TRUST),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
    ]);
    code.extend([
        W::LocalGet(KEYS),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
    ]);
    init_arguments(class, code);
    code.extend([
        W::LocalGet(IDENTITIES),
        W::Call(linker.import(Import::TlsInitManagers)),
        W::Else,
    ]);
    init_arguments(class, code);
    code.extend([
        W::Call(linker.import(Import::TlsInitJavaKeys)),
        W::End,
        W::Else,
    ]);
    // Sockets still use the JSSE callbacks for per-socket constraints.
    // URL connections can use a native snapshot only for two built-in managers.
    let builtin = instance(TrustManagerImpl, linker);
    code.extend([
        W::LocalGet(TRUST),
        W::RefTestNonNull(HeapType::Concrete(builtin)),
        W::LocalGet(KEYS),
        W::RefIsNull,
        W::I32And,
        W::If(BlockType::Result(ValType::I32)),
    ]);
    native(class, code);
    code.push(W::LocalGet(IDENTITIES));
    field(builtin, 0, TRUST, code);
    code.extend([
        W::RefAsNonNull,
        W::Call(linker.import(Import::TlsInitBuiltinPeerTrust)),
        W::Else,
    ]);
    native(class, code);
    code.extend([
        W::LocalGet(IDENTITIES),
        W::LocalGet(KEYS),
        W::RefIsNull,
        W::I32Eqz,
        W::Call(linker.import(Import::TlsInitJavaPeerTrust)),
        W::End,
        W::End,
    ]);
    fail_if(unsupported, linker, code);
    set_field(class, jca::SSL_CONTEXT_KEYS, [W::LocalGet(KEYS)], code);
    set_field(class, jca::SSL_CONTEXT_TRUST, [W::LocalGet(TRUST)], code);
    Ok(vec![ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD, EXTERN])
}

fn unwrap_native_manager(class: u32, object: u32, handle: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(object),
        W::RefTestNonNull(HeapType::Concrete(class)),
        W::If(BlockType::Empty),
    ]);
    field(class, 0, object, code);
    code.extend([
        W::LocalSet(handle),
        NULL.clone(),
        W::LocalSet(object),
        W::End,
    ]);
}

fn init_arguments(class: u32, code: &mut Vec<W<'static>>) {
    native(class, code);
    code.extend([NULL_HANDLE, W::LocalGet(2), W::RefIsNull, W::I32Eqz]);
}

fn first_manager<R: Read + Seek>(
    local: u32,
    target: u32,
    descriptor: &str,
    interface: Class,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    const POSITION: u32 = 4;
    const OBJECT: u32 = 5;
    linker.classes.load(descriptor)?;
    let array = linker.classes.reference_array().expect("reference array");
    let x509 = linker.classes.load_builtin(Builtin::Crypto(interface));
    code.extend([
        W::LocalGet(local),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::LocalSet(POSITION),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(POSITION),
    ]);
    array_length(local, array, code);
    code.extend([
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(local),
        cast(array),
        W::LocalGet(POSITION),
        W::ArrayGet(array),
        W::LocalTee(OBJECT),
    ]);
    linker.type_test(x509, code);
    code.extend([
        W::If(BlockType::Empty),
        W::LocalGet(OBJECT),
        W::LocalSet(target),
        W::Br(2),
        W::End,
        W::LocalGet(POSITION),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(POSITION),
        W::Br(0),
        W::End,
        W::End,
        W::End,
    ]);
    Ok(())
}
