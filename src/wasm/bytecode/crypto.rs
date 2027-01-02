//! Java cryptography APIs whose state lives in the platform OpenSSL runtime.

mod alternate_names;
mod anchor;
mod big_decimal;
pub(super) mod float16;
mod big_integer;
mod cert_details;
pub(super) mod cert_path;
mod cert_selector;
mod crl;
mod cert_store;
mod cert_verify;
mod cipher;
mod cipher_streams;
mod constraints;
mod digest;
pub(super) mod engine;
mod factory;
mod factory_native;
mod key_selection;
mod key_rep;
mod interface_specs;
mod cipher_specs;
mod jsse;
mod jsse_provider;
mod platform_spi;
mod jce;
mod security_interfaces;
mod key_specs;
mod asymmetric_specs;
mod matcher;
pub(super) mod math_context;
mod path_builder;
mod pkcs12_attribute;
pub(super) mod pkix_error;
mod pkix_parameters;
mod revocation;
mod cert_text;
mod policy_qualifier;
mod random;
mod drbg;
pub(super) mod revoked;
mod rmi;
pub(super) mod session;
mod signature;
mod sni;
mod socket;
mod socket_impl;
mod trust;
mod validator;
mod verification;
mod xml_signature;
mod xml_spec;

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{AbstractHeapType, BlockType, HeapType, Instruction as W, RefType, ValType};

use crate::java::classfile::{ABSTRACT, ENUM, FINAL, INTERFACE, PUBLIC, STATIC};
use crate::wasm::archive_runtime::{Import, crypto as jca};

use super::{
    Body,
    documents::{field, nonnull, nonnull_with, throw, virtual_call},
    exceptions::{self, Builtin, PAYLOAD},
    link::Linker,
    nio::{self, Layout},
    standard,
};

const EXTERN: ValType = ValType::Ref(RefType::EXTERNREF);
const STRING: &str = "()Ljava/lang/String;";
const PROTOCOLS: &str = "()[Ljava/lang/String;";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Class {
    KeyRep,
    KeyRepType,
    SignedObject,
    Signature,
    SignatureSpi,
    SignatureImpl,
    SignatureException,
    AsymmetricKey,
    DerEncodable,
    PublicKey,
    PublicKeyImpl,
    KeyPair,
    KeyPairGenerator,
    KeyPairGeneratorImpl,
    KeyPairGeneratorSpi,
    AsymmetricKeyFactory,
    AsymmetricKeyFactorySpi,
    DsaGenParameterSpec,
    DsaPrivateKeySpec,
    DsaPublicKeySpec,
    EcPrivateKeySpec,
    EcPublicKeySpec,
    EdDsaParameterSpec,
    EdEcPrivateKeySpec,
    EdEcPublicKeySpec,
    RsaKeyGenParameterSpec,
    RsaMultiPrimePrivateCrtKeySpec,
    RsaPrivateCrtKeySpec,
    RsaPrivateKeySpec,
    RsaPublicKeySpec,
    XecPrivateKeySpec,
    XecPublicKeySpec,
    EncodedKeySpec,
    Pkcs8KeySpec,
    X509KeySpec,
    EcGenParameterSpec,
    NamedParameterSpec,
    PssParameterSpec,
    MgfParameterSpec,
    InvalidKeySpec,
    BigDecimal,
    Float16,
    MathContext,
    RoundingMode,
    BigInteger,
    Comparable,
    MessageDigest,
    MessageDigestSpi,
    MessageDigestImpl,
    Mac,
    MacSpi,
    Cipher,
    CipherSpi,
    NullCipher,
    CipherInputStream,
    CipherOutputStream,
    SealedObject,
    EncryptedPrivateKeyInfo,
    IvParameterSpec,
    GcmParameterSpec,
    NoProvider,
    NoPadding,
    BadPadding,
    BadTag,
    IllegalBlockSize,
    InvalidParameter,
    Key,
    DsaKey,
    DsaKeyPairGenerator,
    DsaParams,
    DsaPrivateKey,
    DsaPublicKey,
    EcKey,
    EcPrivateKey,
    EcPublicKey,
    EdEcKey,
    EdEcPrivateKey,
    EdEcPublicKey,
    RsaKey,
    RsaMultiPrimePrivateCrtKey,
    RsaPrivateCrtKey,
    RsaPrivateKey,
    RsaPublicKey,
    XecKey,
    XecPrivateKey,
    XecPublicKey,
    DsaPrivateImpl,
    DsaPublicImpl,
    EcPrivateImpl,
    EcPublicImpl,
    EdEcPrivateImpl,
    EdEcPublicImpl,
    RsaSimplePrivateImpl,
    RsaPrivateImpl,
    RsaPublicImpl,
    XecPrivateImpl,
    XecPublicImpl,
    DsaParameterSpec,
    EcParameterSpec,
    EcPoint,
    EcField,
    EcFieldF2m,
    EcFieldFp,
    EllipticCurve,
    EdEcPoint,
    RsaOtherPrimeInfo,
    DhKey,
    DhPublicKey,
    DhPrivateKey,
    PbeKey,
    DhPublicImpl,
    DhPrivateImpl,
    DhParameters,
    DhGenParameters,
    DhPublicSpec,
    DhPrivateSpec,
    KeyGenerator,
    KeyGeneratorSpi,
    KeyAgreement,
    KeyAgreementSpi,
    DhAgreement,
    EcAgreement,
    XdhAgreement,
    X25519Agreement,
    X448Agreement,
    SecretKeyFactorySpi,
    ExemptionMechanism,
    ExemptionMechanismSpi,
    ExemptionMechanismException,
    DecapsulateException,
    Kdf,
    KdfParameters,
    KdfSpi,
    Kem,
    KemEncapsulator,
    KemDecapsulator,
    KemSpi,
    EncapsulatorSpi,
    DecapsulatorSpi,
    Encapsulated,
    ChaCha20Spec,
    OaepSpec,
    PSource,
    PSpecified,
    Rc2Spec,
    Rc5Spec,
    HkdfSpec,
    HkdfBuilder,
    HkdfExpand,
    HkdfExtract,
    HkdfBoth,
    DesKeySpec,
    DesEdeKeySpec,
    PbeKeySpec,
    PbeParameters,
    PbeKeyImpl,
    RawSecretKey,
    SecretKeyFactory,
    SecretKey,
    SecretKeySpec,
    KeySpec,
    AlgorithmConstraints,
    AlgorithmParameterSpec,
    AlgorithmParameters,
    AlgorithmParameterGeneratorSpi,
    AlgorithmParameterGenerator,
    AlgorithmParametersSpi,
    InvalidParameterSpec,
    SecurityException,
    KeyException,
    NoAlgorithm,
    InvalidKey,
    InvalidParameters,
    KeyManagement,
    ProviderException,
    DigestException,
    ShortBuffer,
    XmlMethod,
    XmlMethodImpl,
    XmlTransform,
    XmlTransformImpl,
    XmlCanonical,
    XmlCanonicalImpl,
    XmlReference,
    XmlReferenceImpl,
    XmlData,
    XmlNodeSet,
    XmlOctets,
    XmlDereferencer,
    XmlUriError,
    XmlDomUri,
    XmlTransformError,
    XmlTransformService,
    XmlManifest,
    XmlManifestImpl,
    XmlProperties,
    XmlPropertiesImpl,
    XmlProperty,
    XmlPropertyImpl,
    XmlObject,
    XmlObjectImpl,
    XmlUriReference,
    XmlInfo,
    XmlInfoImpl,
    XmlSignature,
    XmlSignatureImpl,
    XmlSigValue,
    XmlSigValueImpl,
    XmlKeyFactory,
    XmlKeyFactoryImpl,
    XmlKeyInfoImpl,
    XmlKeyValue,
    XmlPgpData,
    XmlRetrieval,
    XmlDsigProvider,
    XmlPgpImpl,
    XmlRetrievalImpl,
    XmlDereferencerImpl,
    XmlNodeSetImpl,
    XmlKeyValueImpl,
    XmlKeySelector,
    XmlKeySelectorResult,
    XmlSelectorPurpose,
    XmlSingletonSelector,
    XmlKeySelectorError,
    XmlKeyInfo,
    XmlXPathType,
    XmlXPathFilter,
    XmlXPath1,
    XmlXPath2,
    XmlExcC14N,
    XmlXSLT,
    XmlHMAC,
    XmlRSAPSS,
    XmlTransformParameters,
    XmlCanonicalParameters,
    XmlMethodParameters,
    XmlContext,
    XmlSignContext,
    XmlVerifyContext,
    XmlDomContext,
    XmlDomSign,
    XmlDomVerify,
    XmlMarshalError,
    XmlSignatureError,
    XmlFactory,
    XmlFactoryImpl,
    XmlStructure,
    AlgorithmMethod,
    DigestMethod,
    DigestParameters,
    XmlDigest,
    NoMechanism,
    HandshakeEvent,
    HandshakeListener,
    HttpsConnection,
    DefaultVerifier,
    HostnameVerifier,
    PlatformKeyStore,
    PlatformKeyManager,
    PlatformTrustManager,
    PlatformTls,
    KeyManagerSpi,
    TrustManagerSpi,
    SslContextSpi,
    KeyStoreBuilderParams,
    SslProtocolException,
    SslConstants,
    SslContext,
    SslParameters,
    SslEngine,
    SslEngineImpl,
    EngineResult,
    CryptoPrimitive,
    EngineStatus,
    HandshakeStatus,
    SslSession,
    ExtendedSslSession,
    SessionImpl,
    HttpSessionImpl,
    SslSessionContext,
    SessionContextImpl,
    SslSessionValues,
    SslSessionValueEntry,
    SslSessionBindingListener,
    SslSessionBindingEvent,
    SniServerName,
    SniHostName,
    RawSniServerName,
    SniMatcher,
    SniHostNameMatcher,
    ClientHelloTask,
    TlsTask,
    KeySelectionTask,
    TrustCheckTask,
    SslException,
    SslKeyException,
    HandshakeException,
    PeerUnverifiedException,
    KeyManager,
    X509KeyManager,
    X509ExtendedKeyManager,
    KeyManagerImpl,
    KeyFactory,
    PrivateKey,
    PrivateKeyImpl,
    UnrecoverableEntry,
    UnrecoverableKey,
    TrustManager,
    X509TrustManager,
    X509ExtendedTrustManager,
    TrustManagerImpl,
    PkixTrustManager,
    TrustFactory,
    ManagerFactoryParameters,
    CertPathTrustManagerParameters,
    KeyStore,
    KeyStoreSpi,
    KeyStoreEntry,
    KeyStoreEntryAttribute,
    TrustedCertificateEntry,
    PrivateKeyEntry,
    SecretKeyEntry,
    CallbackProtection,
    KeyStoreBuilder,
    LoadedStoreBuilder,
    TypedStoreBuilder,
    SimpleStoreParameter,
    FileStoreBuilder,
    Pkcs12Attribute,
    LoadStoreParameter,
    ProtectionParameter,
    DomainLoadStoreParameter,
    PasswordProtection,
    Destroyable,
    DestroyFailed,
    KeyStoreException,
    Crl,
    X509Crl,
    X509CrlImpl,
    X509CrlSelector,
    CrlEntry,
    CrlEntryImpl,
    CrlError,
    XmlKeyName,
    XmlKeyNameImpl,
    XmlX509Data,
    XmlX509DataImpl,
    XmlIssuerSerial,
    XmlIssuerSerialImpl,
    XmlDomStructure,
    CertificateFactory,
    CertificateFactorySpi,
    X509Factory,
    Certificate,
    X509Certificate,
    X509Extension,
    CertificateImpl,
    CertificateState,
    CertificateException,
    CertificateEncodingException,
    CertificateParsingException,
    CertificateExpired,
    CertificateNotYetValid,
    CertPath,
    CertPathRep,
    CertificateRep,
    CertStore,
    CertStoreSpi,
    CertStoreParameters,
    LdapStoreParams,
    UriStoreParams,
    CollectionCertStoreParameters,
    CollectionCertStore,
    CertStoreError,
    CertSelector,
    X509CertSelector,
    CrlSelector,
    CrlReason,
    CertificateRevoked,
    CertExtension,
    CrlReasonExtension,
    TrustAnchor,
    CertPathParameters,
    CertPathChecker,
    PkixChecker,
    PkixRevocationChecker,
    ProviderRevocationChecker,
    PkixRevocationOption,
    PkixParameters,
    PkixBuilderParameters,
    CertPathBuilder,
    CertPathBuilderSpi,
    PkixBuilderSpi,
    CertPathBuilderResult,
    PkixBuilderResult,
    CertPathBuilderError,
    SunCertPathBuilderError,
    CertPathValidatorError,
    CertPathValidationReason,
    CertPathBasicReason,
    PkixReason,
    CertPathValidator,
    CertPathValidatorSpi,
    PkixValidatorSpi,
    CertPathValidatorResult,
    PkixValidatorResult,
    PolicyNode,
    PolicyQualifierInfo,
    PkixPolicyRoot,
    PkixNamedAnchor,
    X509CertPath,
    Principal,
    X500Principal,
    SecureRandom,
    SecureRandomSpi,
    SecureRandomParameters,
    DrbgParameters,
    DrbgCapability,
    DrbgInstantiation,
    DrbgNextBytes,
    DrbgReseed,
    Socket,
    SocketState,
    SocketImpl,
    SocketImplFactory,
    DatagramSocketImpl,
    DatagramSocketImplFactory,
    SocketOptions,
    SslSocket,
    SslSocketImpl,
    SslRmiClient,
    SslRmiServer,
    SocketFactory,
    PlainSocketFactory,
    SslSocketFactory,
    SslSocketFactoryImpl,
    ServerSocket,
    SslServerSocket,
    SslServerSocketImpl,
    ServerSocketFactory,
    PlainServerSocketFactory,
    SslServerSocketFactory,
    SslServerSocketFactoryImpl,
    SocketAddress,
    InetSocketAddress,
    SocketInput,
    SocketOutput,
    SocketException,
    InterruptedIo,
    SocketTimeout,
    ConnectException,
    BindException,
    PortUnreachableException,
    NoRouteToHostException,
    UnknownHostException,
}

use Class::*;

pub(super) const SIGNED_OBJECT_FILTER: u32 = 3;

pub(super) use signature::parameters::{MGF_CONSTANTS, emit_constant as emit_signature_constant};

impl Class {
    pub const ALL: &[Self] = &[
        KeyRep,
        KeyRepType,
        SignedObject,
        Signature,
        SignatureSpi,
        SignatureImpl,
        SignatureException,
        AsymmetricKey,
        DerEncodable,
        PublicKey,
        PublicKeyImpl,
        KeyPair,
        KeyPairGenerator,
        KeyPairGeneratorImpl,
        KeyPairGeneratorSpi,
        AsymmetricKeyFactory,
        AsymmetricKeyFactorySpi,
        DsaGenParameterSpec,
        DsaPrivateKeySpec,
        DsaPublicKeySpec,
        EcPrivateKeySpec,
        EcPublicKeySpec,
        EdDsaParameterSpec,
        EdEcPrivateKeySpec,
        EdEcPublicKeySpec,
        RsaKeyGenParameterSpec,
        RsaMultiPrimePrivateCrtKeySpec,
        RsaPrivateCrtKeySpec,
        RsaPrivateKeySpec,
        RsaPublicKeySpec,
        XecPrivateKeySpec,
        XecPublicKeySpec,
        EncodedKeySpec,
        Pkcs8KeySpec,
        X509KeySpec,
        EcGenParameterSpec,
        NamedParameterSpec,
        PssParameterSpec,
        MgfParameterSpec,
        InvalidKeySpec,
        BigDecimal,
        Float16,
        MathContext,
        RoundingMode,
        BigInteger,
        Comparable,
        MessageDigest,
        MessageDigestSpi,
        MessageDigestImpl,
        Mac,
        MacSpi,
        Cipher,
        CipherSpi,
        NullCipher,
        CipherInputStream,
        CipherOutputStream,
        SealedObject,
        EncryptedPrivateKeyInfo,
        IvParameterSpec,
        GcmParameterSpec,
        NoProvider,
        NoPadding,
        BadPadding,
        BadTag,
        IllegalBlockSize,
        InvalidParameter,
        Key,
        DsaKey,
        DsaKeyPairGenerator,
        DsaParams,
        DsaPrivateKey,
        DsaPublicKey,
        EcKey,
        EcPrivateKey,
        EcPublicKey,
        EdEcKey,
        EdEcPrivateKey,
        EdEcPublicKey,
        RsaKey,
        RsaMultiPrimePrivateCrtKey,
        RsaPrivateCrtKey,
        RsaPrivateKey,
        RsaPublicKey,
        XecKey,
        XecPrivateKey,
        XecPublicKey,
        DsaPrivateImpl,
        DsaPublicImpl,
        EcPrivateImpl,
        EcPublicImpl,
        EdEcPrivateImpl,
        EdEcPublicImpl,
        RsaSimplePrivateImpl,
        RsaPrivateImpl,
        RsaPublicImpl,
        XecPrivateImpl,
        XecPublicImpl,
        DsaParameterSpec,
        EcParameterSpec,
        EcPoint,
        EcField,
        EcFieldF2m,
        EcFieldFp,
        EllipticCurve,
        EdEcPoint,
        RsaOtherPrimeInfo,
        DhKey,
        DhPublicKey,
        DhPrivateKey,
        PbeKey,
        DhPublicImpl,
        DhPrivateImpl,
        DhParameters,
        DhGenParameters,
        DhPublicSpec,
        DhPrivateSpec,
        KeyGenerator,
        KeyGeneratorSpi,
        KeyAgreement,
        KeyAgreementSpi,
        DhAgreement,
        EcAgreement,
        XdhAgreement,
        X25519Agreement,
        X448Agreement,
        SecretKeyFactorySpi,
        ExemptionMechanism,
        ExemptionMechanismSpi,
        ExemptionMechanismException,
        DecapsulateException,
        Kdf,
        KdfParameters,
        KdfSpi,
        Kem,
        KemEncapsulator,
        KemDecapsulator,
        KemSpi,
        EncapsulatorSpi,
        DecapsulatorSpi,
        Encapsulated,
        ChaCha20Spec,
        OaepSpec,
        PSource,
        PSpecified,
        Rc2Spec,
        Rc5Spec,
        HkdfSpec,
        HkdfBuilder,
        HkdfExpand,
        HkdfExtract,
        HkdfBoth,
        DesKeySpec,
        DesEdeKeySpec,
        PbeKeySpec,
        PbeParameters,
        PbeKeyImpl,
        RawSecretKey,
        SecretKeyFactory,
        SecretKey,
        SecretKeySpec,
        KeySpec,
        AlgorithmConstraints,
        AlgorithmParameterSpec,
        AlgorithmParameters,
        AlgorithmParameterGeneratorSpi,
        AlgorithmParameterGenerator,
        AlgorithmParametersSpi,
        InvalidParameterSpec,
        SecurityException,
        KeyException,
        NoAlgorithm,
        InvalidKey,
        InvalidParameters,
        KeyManagement,
        ProviderException,
        DigestException,
        ShortBuffer,
        XmlMethod,
        XmlMethodImpl,
        XmlTransform,
        XmlTransformImpl,
        XmlCanonical,
        XmlCanonicalImpl,
        XmlReference,
        XmlReferenceImpl,
        XmlData,
        XmlNodeSet,
        XmlOctets,
        XmlDereferencer,
        XmlUriError,
        XmlDomUri,
        XmlTransformError,
        XmlTransformService,
        XmlManifest,
        XmlManifestImpl,
        XmlProperties,
        XmlPropertiesImpl,
        XmlProperty,
        XmlPropertyImpl,
        XmlObject,
        XmlObjectImpl,
        XmlUriReference,
        XmlInfo,
        XmlInfoImpl,
        XmlSignature,
        XmlSignatureImpl,
        XmlSigValue,
        XmlSigValueImpl,
        XmlKeyFactory,
        XmlKeyFactoryImpl,
        XmlKeyInfoImpl,
        XmlKeyValue,
        XmlPgpData,
        XmlRetrieval,
        XmlDsigProvider,
        XmlPgpImpl,
        XmlRetrievalImpl,
        XmlDereferencerImpl,
        XmlNodeSetImpl,
        XmlKeyValueImpl,
        XmlKeySelector,
        XmlKeySelectorResult,
        XmlSelectorPurpose,
        XmlSingletonSelector,
        XmlKeySelectorError,
        XmlKeyInfo,
        XmlXPathType,
        XmlXPathFilter,
        XmlXPath1,
        XmlXPath2,
        XmlExcC14N,
        XmlXSLT,
        XmlHMAC,
        XmlRSAPSS,
        XmlTransformParameters,
        XmlCanonicalParameters,
        XmlMethodParameters,
        XmlContext,
        XmlSignContext,
        XmlVerifyContext,
        XmlDomContext,
        XmlDomSign,
        XmlDomVerify,
        XmlMarshalError,
        XmlSignatureError,
        XmlFactory,
        XmlFactoryImpl,
        XmlStructure,
        AlgorithmMethod,
        DigestMethod,
        DigestParameters,
        XmlDigest,
        NoMechanism,
        HandshakeEvent,
        HandshakeListener,
        HttpsConnection,
        DefaultVerifier,
        HostnameVerifier,
        PlatformKeyStore,
        PlatformKeyManager,
        PlatformTrustManager,
        PlatformTls,
        KeyManagerSpi,
        TrustManagerSpi,
        SslContextSpi,
        KeyStoreBuilderParams,
        SslProtocolException,
        SslConstants,
        SslContext,
        SslParameters,
        SslEngine,
        SslEngineImpl,
        EngineResult,
        CryptoPrimitive,
        EngineStatus,
        HandshakeStatus,
        SslSession,
        ExtendedSslSession,
        SessionImpl,
        HttpSessionImpl,
        SslSessionContext,
        SessionContextImpl,
        SslSessionValues,
        SslSessionValueEntry,
        SslSessionBindingListener,
        SslSessionBindingEvent,
        SniServerName,
        SniHostName,
        RawSniServerName,
        SniMatcher,
        SniHostNameMatcher,
        ClientHelloTask,
        TlsTask,
        KeySelectionTask,
        TrustCheckTask,
        SslException,
        SslKeyException,
        HandshakeException,
        PeerUnverifiedException,
        KeyManager,
        X509KeyManager,
        X509ExtendedKeyManager,
        KeyManagerImpl,
        KeyFactory,
        PrivateKey,
        PrivateKeyImpl,
        UnrecoverableEntry,
        UnrecoverableKey,
        TrustManager,
        X509TrustManager,
        X509ExtendedTrustManager,
        TrustManagerImpl,
        PkixTrustManager,
        TrustFactory,
        ManagerFactoryParameters,
        CertPathTrustManagerParameters,
        KeyStore,
        KeyStoreSpi,
        KeyStoreEntry,
        KeyStoreEntryAttribute,
        TrustedCertificateEntry,
        PrivateKeyEntry,
        SecretKeyEntry,
        CallbackProtection,
        KeyStoreBuilder,
        LoadedStoreBuilder,
        TypedStoreBuilder,
        SimpleStoreParameter,
        FileStoreBuilder,
        Pkcs12Attribute,
        LoadStoreParameter,
        ProtectionParameter,
        DomainLoadStoreParameter,
        PasswordProtection,
        Destroyable,
        DestroyFailed,
        KeyStoreException,
        Crl,
        X509Crl,
        X509CrlImpl,
        X509CrlSelector,
        CrlEntry,
        CrlEntryImpl,
        CrlError,
        XmlKeyName,
        XmlKeyNameImpl,
        XmlX509Data,
        XmlX509DataImpl,
        XmlIssuerSerial,
        XmlIssuerSerialImpl,
        XmlDomStructure,
        CertificateFactory,
        CertificateFactorySpi,
        X509Factory,
        Certificate,
        X509Certificate,
        X509Extension,
        CertificateImpl,
        CertificateState,
        CertificateException,
        CertificateEncodingException,
        CertificateParsingException,
        CertificateExpired,
        CertificateNotYetValid,
        CertPath,
        CertPathRep,
        CertificateRep,
        CertStore,
        CertStoreSpi,
        CertStoreParameters,
        LdapStoreParams,
        UriStoreParams,
        CollectionCertStoreParameters,
        CollectionCertStore,
        CertStoreError,
        CertSelector,
        X509CertSelector,
        CrlSelector,
        CrlReason,
        CertificateRevoked,
        CertExtension,
        CrlReasonExtension,
        TrustAnchor,
        CertPathParameters,
        CertPathChecker,
        PkixChecker,
        PkixRevocationChecker,
        ProviderRevocationChecker,
        PkixRevocationOption,
        PkixParameters,
        PkixBuilderParameters,
        CertPathBuilder,
        CertPathBuilderSpi,
        PkixBuilderSpi,
        CertPathBuilderResult,
        PkixBuilderResult,
        CertPathBuilderError,
        SunCertPathBuilderError,
        CertPathValidatorError,
        CertPathValidationReason,
        CertPathBasicReason,
        PkixReason,
        CertPathValidator,
        CertPathValidatorSpi,
        PkixValidatorSpi,
        CertPathValidatorResult,
        PkixValidatorResult,
        PolicyNode,
        PolicyQualifierInfo,
        PkixPolicyRoot,
        PkixNamedAnchor,
        X509CertPath,
        Principal,
        X500Principal,
        SecureRandom,
        SecureRandomSpi,
        SecureRandomParameters,
        DrbgParameters,
        DrbgCapability,
        DrbgInstantiation,
        DrbgNextBytes,
        DrbgReseed,
        Socket,
        SocketState,
        SocketImpl,
        SocketImplFactory,
        DatagramSocketImpl,
        DatagramSocketImplFactory,
        SocketOptions,
        SslSocket,
        SslSocketImpl,
        SslRmiClient,
        SslRmiServer,
        SocketFactory,
        PlainSocketFactory,
        SslSocketFactory,
        SslSocketFactoryImpl,
        ServerSocket,
        SslServerSocket,
        SslServerSocketImpl,
        ServerSocketFactory,
        PlainServerSocketFactory,
        SslServerSocketFactory,
        SslServerSocketFactoryImpl,
        SocketAddress,
        InetSocketAddress,
        SocketInput,
        SocketOutput,
        SocketException,
        InterruptedIo,
        SocketTimeout,
        ConnectException,
        BindException,
        PortUnreachableException,
        NoRouteToHostException,
        UnknownHostException,
    ];

    pub fn name(self) -> &'static str {
        match self {
            KeyRep => "java/security/KeyRep",
            KeyRepType => "java/security/KeyRep$Type",
            SignedObject => "java/security/SignedObject",
            Signature => "java/security/Signature",
            SignatureSpi => "java/security/SignatureSpi",
            SignatureImpl => "unjw/internal/OpenSslSignature",
            SignatureException => "java/security/SignatureException",
            AsymmetricKey => "java/security/AsymmetricKey",
            DerEncodable => "java/security/DEREncodable",
            PublicKey => "java/security/PublicKey",
            PublicKeyImpl => "unjw/internal/OpenSslPublicKey",
            KeyPair => "java/security/KeyPair",
            KeyPairGenerator => "java/security/KeyPairGenerator",
            KeyPairGeneratorImpl => "unjw/internal/OpenSslKeyPairGenerator",
            KeyPairGeneratorSpi => "java/security/KeyPairGeneratorSpi",
            AsymmetricKeyFactory => "java/security/KeyFactory",
            AsymmetricKeyFactorySpi => "java/security/KeyFactorySpi",
            DsaGenParameterSpec => "java/security/spec/DSAGenParameterSpec",
            DsaPrivateKeySpec => "java/security/spec/DSAPrivateKeySpec",
            DsaPublicKeySpec => "java/security/spec/DSAPublicKeySpec",
            EcPrivateKeySpec => "java/security/spec/ECPrivateKeySpec",
            EcPublicKeySpec => "java/security/spec/ECPublicKeySpec",
            EdDsaParameterSpec => "java/security/spec/EdDSAParameterSpec",
            EdEcPrivateKeySpec => "java/security/spec/EdECPrivateKeySpec",
            EdEcPublicKeySpec => "java/security/spec/EdECPublicKeySpec",
            RsaKeyGenParameterSpec => "java/security/spec/RSAKeyGenParameterSpec",
            RsaMultiPrimePrivateCrtKeySpec => "java/security/spec/RSAMultiPrimePrivateCrtKeySpec",
            RsaPrivateCrtKeySpec => "java/security/spec/RSAPrivateCrtKeySpec",
            RsaPrivateKeySpec => "java/security/spec/RSAPrivateKeySpec",
            RsaPublicKeySpec => "java/security/spec/RSAPublicKeySpec",
            XecPrivateKeySpec => "java/security/spec/XECPrivateKeySpec",
            XecPublicKeySpec => "java/security/spec/XECPublicKeySpec",
            EncodedKeySpec => "java/security/spec/EncodedKeySpec",
            Pkcs8KeySpec => "java/security/spec/PKCS8EncodedKeySpec",
            X509KeySpec => "java/security/spec/X509EncodedKeySpec",
            EcGenParameterSpec => "java/security/spec/ECGenParameterSpec",
            NamedParameterSpec => "java/security/spec/NamedParameterSpec",
            PssParameterSpec => "java/security/spec/PSSParameterSpec",
            MgfParameterSpec => "java/security/spec/MGF1ParameterSpec",
            InvalidKeySpec => "java/security/spec/InvalidKeySpecException",
            BigDecimal => "java/math/BigDecimal",
            Float16 => "jdk/incubator/vector/Float16",
            MathContext => "java/math/MathContext",
            RoundingMode => "java/math/RoundingMode",
            BigInteger => "java/math/BigInteger",
            Comparable => "java/lang/Comparable",
            MessageDigest => "java/security/MessageDigest",
            MessageDigestSpi => "java/security/MessageDigestSpi",
            MessageDigestImpl => "unjw/internal/OpenSslMessageDigest",
            Mac => "javax/crypto/Mac",
            MacSpi => "javax/crypto/MacSpi",
            Cipher => "javax/crypto/Cipher",
            CipherSpi => "javax/crypto/CipherSpi",
            NullCipher => "javax/crypto/NullCipher",
            CipherInputStream => "javax/crypto/CipherInputStream",
            CipherOutputStream => "javax/crypto/CipherOutputStream",
            SealedObject => "javax/crypto/SealedObject",
            EncryptedPrivateKeyInfo => "javax/crypto/EncryptedPrivateKeyInfo",
            IvParameterSpec => "javax/crypto/spec/IvParameterSpec",
            GcmParameterSpec => "javax/crypto/spec/GCMParameterSpec",
            NoProvider => "java/security/NoSuchProviderException",
            NoPadding => "javax/crypto/NoSuchPaddingException",
            BadPadding => "javax/crypto/BadPaddingException",
            BadTag => "javax/crypto/AEADBadTagException",
            IllegalBlockSize => "javax/crypto/IllegalBlockSizeException",
            InvalidParameter => "java/security/InvalidParameterException",
            Key => "java/security/Key",
            DsaKey => "java/security/interfaces/DSAKey",
            DsaKeyPairGenerator => "java/security/interfaces/DSAKeyPairGenerator",
            DsaParams => "java/security/interfaces/DSAParams",
            DsaPrivateKey => "java/security/interfaces/DSAPrivateKey",
            DsaPublicKey => "java/security/interfaces/DSAPublicKey",
            EcKey => "java/security/interfaces/ECKey",
            EcPrivateKey => "java/security/interfaces/ECPrivateKey",
            EcPublicKey => "java/security/interfaces/ECPublicKey",
            EdEcKey => "java/security/interfaces/EdECKey",
            EdEcPrivateKey => "java/security/interfaces/EdECPrivateKey",
            EdEcPublicKey => "java/security/interfaces/EdECPublicKey",
            RsaKey => "java/security/interfaces/RSAKey",
            RsaMultiPrimePrivateCrtKey => "java/security/interfaces/RSAMultiPrimePrivateCrtKey",
            RsaPrivateCrtKey => "java/security/interfaces/RSAPrivateCrtKey",
            RsaPrivateKey => "java/security/interfaces/RSAPrivateKey",
            RsaPublicKey => "java/security/interfaces/RSAPublicKey",
            XecKey => "java/security/interfaces/XECKey",
            XecPrivateKey => "java/security/interfaces/XECPrivateKey",
            XecPublicKey => "java/security/interfaces/XECPublicKey",
            DsaPrivateImpl => "unjw/internal/OpenSslDsaPrivateKey",
            DsaPublicImpl => "unjw/internal/OpenSslDsaPublicKey",
            EcPrivateImpl => "unjw/internal/OpenSslEcPrivateKey",
            EcPublicImpl => "unjw/internal/OpenSslEcPublicKey",
            EdEcPrivateImpl => "unjw/internal/OpenSslEdEcPrivateKey",
            EdEcPublicImpl => "unjw/internal/OpenSslEdEcPublicKey",
            RsaSimplePrivateImpl => "unjw/internal/OpenSslRsaSimplePrivateKey",
            RsaPrivateImpl => "unjw/internal/OpenSslRsaPrivateKey",
            RsaPublicImpl => "unjw/internal/OpenSslRsaPublicKey",
            XecPrivateImpl => "unjw/internal/OpenSslXecPrivateKey",
            XecPublicImpl => "unjw/internal/OpenSslXecPublicKey",
            DsaParameterSpec => "java/security/spec/DSAParameterSpec",
            EcParameterSpec => "java/security/spec/ECParameterSpec",
            EcPoint => "java/security/spec/ECPoint",
            EcField => "java/security/spec/ECField",
            EcFieldF2m => "java/security/spec/ECFieldF2m",
            EcFieldFp => "java/security/spec/ECFieldFp",
            EllipticCurve => "java/security/spec/EllipticCurve",
            EdEcPoint => "java/security/spec/EdECPoint",
            RsaOtherPrimeInfo => "java/security/spec/RSAOtherPrimeInfo",
            DhKey => "javax/crypto/interfaces/DHKey",
            DhPublicKey => "javax/crypto/interfaces/DHPublicKey",
            DhPrivateKey => "javax/crypto/interfaces/DHPrivateKey",
            PbeKey => "javax/crypto/interfaces/PBEKey",
            DhPublicImpl => "unjw/internal/OpenSslDhPublicKey",
            DhPrivateImpl => "unjw/internal/OpenSslDhPrivateKey",
            DhParameters => "javax/crypto/spec/DHParameterSpec",
            DhGenParameters => "javax/crypto/spec/DHGenParameterSpec",
            DhPublicSpec => "javax/crypto/spec/DHPublicKeySpec",
            DhPrivateSpec => "javax/crypto/spec/DHPrivateKeySpec",
            KeyGenerator => "javax/crypto/KeyGenerator",
            KeyGeneratorSpi => "javax/crypto/KeyGeneratorSpi",
            KeyAgreement => "javax/crypto/KeyAgreement",
            DhAgreement => "unjw/internal/OpenSslDhAgreement",
            EcAgreement => "unjw/internal/OpenSslEcAgreement",
            XdhAgreement => "unjw/internal/OpenSslXdhAgreement",
            X25519Agreement => "unjw/internal/OpenSslX25519Agreement",
            X448Agreement => "unjw/internal/OpenSslX448Agreement",
            KeyAgreementSpi => "javax/crypto/KeyAgreementSpi",
            SecretKeyFactorySpi => "javax/crypto/SecretKeyFactorySpi",
            ExemptionMechanism => "javax/crypto/ExemptionMechanism",
            ExemptionMechanismSpi => "javax/crypto/ExemptionMechanismSpi",
            ExemptionMechanismException => "javax/crypto/ExemptionMechanismException",
            DecapsulateException => "javax/crypto/DecapsulateException",
            Kdf => "javax/crypto/KDF",
            KdfParameters => "javax/crypto/KDFParameters",
            KdfSpi => "javax/crypto/KDFSpi",
            Kem => "javax/crypto/KEM",
            KemEncapsulator => "javax/crypto/KEM$Encapsulator",
            KemDecapsulator => "javax/crypto/KEM$Decapsulator",
            KemSpi => "javax/crypto/KEMSpi",
            EncapsulatorSpi => "javax/crypto/KEMSpi$EncapsulatorSpi",
            DecapsulatorSpi => "javax/crypto/KEMSpi$DecapsulatorSpi",
            Encapsulated => "javax/crypto/KEM$Encapsulated",
            ChaCha20Spec => "javax/crypto/spec/ChaCha20ParameterSpec",
            OaepSpec => "javax/crypto/spec/OAEPParameterSpec",
            PSource => "javax/crypto/spec/PSource",
            PSpecified => "javax/crypto/spec/PSource$PSpecified",
            Rc2Spec => "javax/crypto/spec/RC2ParameterSpec",
            Rc5Spec => "javax/crypto/spec/RC5ParameterSpec",
            HkdfSpec => "javax/crypto/spec/HKDFParameterSpec",
            HkdfBuilder => "javax/crypto/spec/HKDFParameterSpec$Builder",
            HkdfExpand => "javax/crypto/spec/HKDFParameterSpec$Expand",
            HkdfExtract => "javax/crypto/spec/HKDFParameterSpec$Extract",
            HkdfBoth => "javax/crypto/spec/HKDFParameterSpec$ExtractThenExpand",
            DesKeySpec => "javax/crypto/spec/DESKeySpec",
            DesEdeKeySpec => "javax/crypto/spec/DESedeKeySpec",
            PbeKeySpec => "javax/crypto/spec/PBEKeySpec",
            PbeParameters => "javax/crypto/spec/PBEParameterSpec",
            RawSecretKey => "unjw/internal/SunJceRawSecretKey",
            PbeKeyImpl => "unjw/internal/OpenSslPbkdf2Key",
            SecretKeyFactory => "javax/crypto/SecretKeyFactory",
            SecretKey => "javax/crypto/SecretKey",
            SecretKeySpec => "javax/crypto/spec/SecretKeySpec",
            KeySpec => "java/security/spec/KeySpec",
            AlgorithmConstraints => "java/security/AlgorithmConstraints",
            AlgorithmParameterSpec => "java/security/spec/AlgorithmParameterSpec",
            AlgorithmParametersSpi => "java/security/AlgorithmParametersSpi",
            AlgorithmParameterGenerator => "java/security/AlgorithmParameterGenerator",
            AlgorithmParameterGeneratorSpi => "java/security/AlgorithmParameterGeneratorSpi",
            AlgorithmParameters => "java/security/AlgorithmParameters",
            InvalidParameterSpec => "java/security/spec/InvalidParameterSpecException",
            SecurityException => "java/security/GeneralSecurityException",
            KeyException => "java/security/KeyException",
            NoAlgorithm => "java/security/NoSuchAlgorithmException",
            InvalidKey => "java/security/InvalidKeyException",
            InvalidParameters => "java/security/InvalidAlgorithmParameterException",
            KeyManagement => "java/security/KeyManagementException",
            ProviderException => "java/security/ProviderException",
            DigestException => "java/security/DigestException",
            ShortBuffer => "javax/crypto/ShortBufferException",
            XmlMethod => "javax/xml/crypto/dsig/SignatureMethod",
            XmlMethodImpl => "unjw/internal/OpenSslXmlSignatureMethod",
            XmlTransform => "javax/xml/crypto/dsig/Transform",
            XmlTransformImpl => "unjw/internal/XmlTransform",
            XmlCanonical => "javax/xml/crypto/dsig/CanonicalizationMethod",
            XmlCanonicalImpl => "unjw/internal/XmlCanonicalizationMethod",
            XmlReference => "javax/xml/crypto/dsig/Reference",
            XmlReferenceImpl => "unjw/internal/XmlSignatureReference",
            XmlData => "javax/xml/crypto/Data",
            XmlNodeSet => "javax/xml/crypto/NodeSetData",
            XmlOctets => "javax/xml/crypto/OctetStreamData",
            XmlDereferencer => "javax/xml/crypto/URIDereferencer",
            XmlUriError => "javax/xml/crypto/URIReferenceException",
            XmlDomUri => "javax/xml/crypto/dom/DOMURIReference",
            XmlTransformError => "javax/xml/crypto/dsig/TransformException",
            XmlTransformService => "javax/xml/crypto/dsig/TransformService",
            XmlManifest => "javax/xml/crypto/dsig/Manifest",
            XmlManifestImpl => "unjw/internal/XmlManifest",
            XmlProperties => "javax/xml/crypto/dsig/SignatureProperties",
            XmlPropertiesImpl => "unjw/internal/XmlProperties",
            XmlProperty => "javax/xml/crypto/dsig/SignatureProperty",
            XmlPropertyImpl => "unjw/internal/XmlProperty",
            XmlObject => "javax/xml/crypto/dsig/XMLObject",
            XmlObjectImpl => "unjw/internal/XmlObject",
            XmlUriReference => "javax/xml/crypto/URIReference",
            XmlInfo => "javax/xml/crypto/dsig/SignedInfo",
            XmlInfoImpl => "unjw/internal/XmlSignedInfo",
            XmlSignature => "javax/xml/crypto/dsig/XMLSignature",
            XmlSignatureImpl => "unjw/internal/OpenSslXmlSignature",
            XmlSigValue => "javax/xml/crypto/dsig/XMLSignature$SignatureValue",
            XmlSigValueImpl => "unjw/internal/XmlSignatureValue",
            XmlKeyFactory => "javax/xml/crypto/dsig/keyinfo/KeyInfoFactory",
            XmlKeyFactoryImpl => "unjw/internal/XmlKeyInfoFactory",
            XmlKeyInfoImpl => "unjw/internal/XmlKeyInfo",
            XmlKeyValue => "javax/xml/crypto/dsig/keyinfo/KeyValue",
            XmlPgpData => "javax/xml/crypto/dsig/keyinfo/PGPData",
            XmlRetrieval => "javax/xml/crypto/dsig/keyinfo/RetrievalMethod",
            XmlDsigProvider => "org/jcp/xml/dsig/internal/dom/XMLDSigRI",
            XmlPgpImpl => "unjw/internal/XmlPGPData",
            XmlRetrievalImpl => "unjw/internal/XmlRetrievalMethod",
            XmlDereferencerImpl => "unjw/internal/XmlDereferencer",
            XmlNodeSetImpl => "unjw/internal/XmlNodeSet",
            XmlKeyValueImpl => "unjw/internal/XmlKeyValue",
            XmlKeySelector => "javax/xml/crypto/KeySelector",
            XmlKeySelectorResult => "javax/xml/crypto/KeySelectorResult",
            XmlSelectorPurpose => "javax/xml/crypto/KeySelector$Purpose",
            XmlSingletonSelector => "unjw/internal/XmlSingletonKeySelector",
            XmlKeySelectorError => "javax/xml/crypto/KeySelectorException",
            XmlKeyInfo => "javax/xml/crypto/dsig/keyinfo/KeyInfo",
            XmlXPathType => "javax/xml/crypto/dsig/spec/XPathType",
            XmlXPathFilter => "javax/xml/crypto/dsig/spec/XPathType$Filter",
            XmlXPath1 => "javax/xml/crypto/dsig/spec/XPathFilterParameterSpec",
            XmlXPath2 => "javax/xml/crypto/dsig/spec/XPathFilter2ParameterSpec",
            XmlExcC14N => "javax/xml/crypto/dsig/spec/ExcC14NParameterSpec",
            XmlXSLT => "javax/xml/crypto/dsig/spec/XSLTTransformParameterSpec",
            XmlHMAC => "javax/xml/crypto/dsig/spec/HMACParameterSpec",
            XmlRSAPSS => "javax/xml/crypto/dsig/spec/RSAPSSParameterSpec",
            XmlTransformParameters => "javax/xml/crypto/dsig/spec/TransformParameterSpec",
            XmlCanonicalParameters => "javax/xml/crypto/dsig/spec/C14NMethodParameterSpec",
            XmlMethodParameters => "javax/xml/crypto/dsig/spec/SignatureMethodParameterSpec",
            XmlContext => "javax/xml/crypto/XMLCryptoContext",
            XmlSignContext => "javax/xml/crypto/dsig/XMLSignContext",
            XmlVerifyContext => "javax/xml/crypto/dsig/XMLValidateContext",
            XmlDomContext => "javax/xml/crypto/dom/DOMCryptoContext",
            XmlDomSign => "javax/xml/crypto/dsig/dom/DOMSignContext",
            XmlDomVerify => "javax/xml/crypto/dsig/dom/DOMValidateContext",
            XmlMarshalError => "javax/xml/crypto/MarshalException",
            XmlSignatureError => "javax/xml/crypto/dsig/XMLSignatureException",
            XmlFactory => "javax/xml/crypto/dsig/XMLSignatureFactory",
            XmlFactoryImpl => "unjw/internal/OpenSslXmlSignatureFactory",
            XmlStructure => "javax/xml/crypto/XMLStructure",
            AlgorithmMethod => "javax/xml/crypto/AlgorithmMethod",
            DigestMethod => "javax/xml/crypto/dsig/DigestMethod",
            DigestParameters => "javax/xml/crypto/dsig/spec/DigestMethodParameterSpec",
            XmlDigest => "unjw/internal/OpenSslDigestMethod",
            NoMechanism => "javax/xml/crypto/NoSuchMechanismException",
            HandshakeEvent => "javax/net/ssl/HandshakeCompletedEvent",
            HandshakeListener => "javax/net/ssl/HandshakeCompletedListener",
            HttpsConnection => "javax/net/ssl/HttpsURLConnection",
            DefaultVerifier => "javax/net/ssl/HttpsURLConnection$DefaultHostnameVerifier",
            HostnameVerifier => "javax/net/ssl/HostnameVerifier",
            PlatformKeyStore => "unjw/internal/PlatformKeyStore",
            PlatformKeyManager => "unjw/internal/PlatformKeyManager",
            PlatformTrustManager => "unjw/internal/PlatformTrustManager",
            PlatformTls => "unjw/internal/PlatformTls",
            KeyManagerSpi => "javax/net/ssl/KeyManagerFactorySpi",
            TrustManagerSpi => "javax/net/ssl/TrustManagerFactorySpi",
            SslContextSpi => "javax/net/ssl/SSLContextSpi",
            KeyStoreBuilderParams => "javax/net/ssl/KeyStoreBuilderParameters",
            SslProtocolException => "javax/net/ssl/SSLProtocolException",
            SslConstants => "javax/net/ssl/StandardConstants",
            SslContext => "javax/net/ssl/SSLContext",
            SslParameters => "javax/net/ssl/SSLParameters",
            SslEngine => "javax/net/ssl/SSLEngine",
            SslEngineImpl => "unjw/internal/OpenSslEngine",
            EngineResult => "javax/net/ssl/SSLEngineResult",
            CryptoPrimitive => "java/security/CryptoPrimitive",
            EngineStatus => "javax/net/ssl/SSLEngineResult$Status",
            HandshakeStatus => "javax/net/ssl/SSLEngineResult$HandshakeStatus",
            SslSession => "javax/net/ssl/SSLSession",
            ExtendedSslSession => "javax/net/ssl/ExtendedSSLSession",
            SessionImpl => "unjw/internal/OpenSslSession",
            HttpSessionImpl => "unjw/internal/HttpSslSession",
            SslSessionContext => "javax/net/ssl/SSLSessionContext",
            SessionContextImpl => "unjw/internal/OpenSslSessionContext",
            SslSessionValues => "unjw/internal/SslSessionValues",
            SslSessionValueEntry => "unjw/internal/SslSessionValueEntry",
            SslSessionBindingListener => "javax/net/ssl/SSLSessionBindingListener",
            SslSessionBindingEvent => "javax/net/ssl/SSLSessionBindingEvent",
            SniServerName => "javax/net/ssl/SNIServerName",
            SniHostName => "javax/net/ssl/SNIHostName",
            RawSniServerName => "unjw/internal/RawSniServerName",
            SniMatcher => "javax/net/ssl/SNIMatcher",
            SniHostNameMatcher => "javax/net/ssl/SNIHostName$SNIHostNameMatcher",
            ClientHelloTask => "unjw/internal/ClientHelloTask",
            TlsTask => "unjw/internal/TlsTask",
            KeySelectionTask => "unjw/internal/TlsKeySelectionTask",
            TrustCheckTask => "unjw/internal/TlsTrustCheckTask",
            SslException => "javax/net/ssl/SSLException",
            SslKeyException => "javax/net/ssl/SSLKeyException",
            HandshakeException => "javax/net/ssl/SSLHandshakeException",
            PeerUnverifiedException => "javax/net/ssl/SSLPeerUnverifiedException",
            KeyManager => "javax/net/ssl/KeyManager",
            X509KeyManager => "javax/net/ssl/X509KeyManager",
            X509ExtendedKeyManager => "javax/net/ssl/X509ExtendedKeyManager",
            KeyManagerImpl => "unjw/internal/OpenSslKeyManager",
            KeyFactory => "javax/net/ssl/KeyManagerFactory",
            PrivateKey => "java/security/PrivateKey",
            PrivateKeyImpl => "unjw/internal/OpenSslPrivateKey",
            UnrecoverableEntry => "java/security/UnrecoverableEntryException",
            UnrecoverableKey => "java/security/UnrecoverableKeyException",
            TrustManager => "javax/net/ssl/TrustManager",
            X509TrustManager => "javax/net/ssl/X509TrustManager",
            X509ExtendedTrustManager => "javax/net/ssl/X509ExtendedTrustManager",
            TrustManagerImpl => "unjw/internal/OpenSslTrustManager",
            PkixTrustManager => "unjw/internal/PkixTrustManager",
            TrustFactory => "javax/net/ssl/TrustManagerFactory",
            ManagerFactoryParameters => "javax/net/ssl/ManagerFactoryParameters",
            CertPathTrustManagerParameters => "javax/net/ssl/CertPathTrustManagerParameters",
            KeyStore => "java/security/KeyStore",
            KeyStoreSpi => "java/security/KeyStoreSpi",
            KeyStoreEntry => "java/security/KeyStore$Entry",
            KeyStoreEntryAttribute => "java/security/KeyStore$Entry$Attribute",
            TrustedCertificateEntry => "java/security/KeyStore$TrustedCertificateEntry",
            SecretKeyEntry => "java/security/KeyStore$SecretKeyEntry",
            CallbackProtection => "java/security/KeyStore$CallbackHandlerProtection",
            KeyStoreBuilder => "java/security/KeyStore$Builder",
            FileStoreBuilder => "java/security/KeyStore$Builder$FileBuilder",
            LoadedStoreBuilder => "java/security/KeyStore$Builder$1",
            TypedStoreBuilder => "java/security/KeyStore$Builder$2",
            SimpleStoreParameter => "java/security/KeyStore$SimpleLoadStoreParameter",
            PrivateKeyEntry => "java/security/KeyStore$PrivateKeyEntry",
            Pkcs12Attribute => "java/security/PKCS12Attribute",
            LoadStoreParameter => "java/security/KeyStore$LoadStoreParameter",
            ProtectionParameter => "java/security/KeyStore$ProtectionParameter",
            DomainLoadStoreParameter => "java/security/DomainLoadStoreParameter",
            PasswordProtection => "java/security/KeyStore$PasswordProtection",
            Destroyable => "javax/security/auth/Destroyable",
            DestroyFailed => "javax/security/auth/DestroyFailedException",
            KeyStoreException => "java/security/KeyStoreException",
            Crl => "java/security/cert/CRL",
            X509Crl => "java/security/cert/X509CRL",
            X509CrlSelector => "java/security/cert/X509CRLSelector",
            CrlEntry => "java/security/cert/X509CRLEntry",
            CrlEntryImpl => "unjw/internal/OpenSslCrlEntry",
            X509CrlImpl => "unjw/internal/OpenSslX509CRL",
            CrlError => "java/security/cert/CRLException",
            XmlKeyName => "javax/xml/crypto/dsig/keyinfo/KeyName",
            XmlKeyNameImpl => "unjw/internal/XmlKeyName",
            XmlX509Data => "javax/xml/crypto/dsig/keyinfo/X509Data",
            XmlX509DataImpl => "unjw/internal/XmlX509Data",
            XmlIssuerSerial => "javax/xml/crypto/dsig/keyinfo/X509IssuerSerial",
            XmlIssuerSerialImpl => "unjw/internal/XmlX509IssuerSerial",
            XmlDomStructure => "javax/xml/crypto/dom/DOMStructure",
            CertificateFactory => "java/security/cert/CertificateFactory",
            CertificateFactorySpi => "java/security/cert/CertificateFactorySpi",
            X509Factory => "sun/security/provider/X509Factory",
            Certificate => "java/security/cert/Certificate",
            X509Certificate => "java/security/cert/X509Certificate",
            X509Extension => "java/security/cert/X509Extension",
            CertificateImpl => "unjw/internal/OpenSslCertificate",
            CertificateState => "unjw/internal/CertificateState",
            CertificateException => "java/security/cert/CertificateException",
            CertificateEncodingException => "java/security/cert/CertificateEncodingException",
            CertificateParsingException => "java/security/cert/CertificateParsingException",
            CertificateExpired => "java/security/cert/CertificateExpiredException",
            CertificateNotYetValid => "java/security/cert/CertificateNotYetValidException",
            CertPath => "java/security/cert/CertPath",
            CertPathRep => "java/security/cert/CertPath$CertPathRep",
            CertificateRep => "java/security/cert/Certificate$CertificateRep",
            CertStore => "java/security/cert/CertStore",
            CertStoreSpi => "java/security/cert/CertStoreSpi",
            CertStoreParameters => "java/security/cert/CertStoreParameters",
            LdapStoreParams => "java/security/cert/LDAPCertStoreParameters",
            UriStoreParams => "java/security/cert/URICertStoreParameters",
            CollectionCertStoreParameters => "java/security/cert/CollectionCertStoreParameters",
            CollectionCertStore => "sun/security/provider/certpath/CollectionCertStore",
            CertStoreError => "java/security/cert/CertStoreException",
            CertSelector => "java/security/cert/CertSelector",
            X509CertSelector => "java/security/cert/X509CertSelector",
            CrlSelector => "java/security/cert/CRLSelector",
            CrlReason => "java/security/cert/CRLReason",
            CertificateRevoked => "java/security/cert/CertificateRevokedException",
            CertExtension => "java/security/cert/Extension",
            CrlReasonExtension => "unjw/internal/CrlReasonExtension",
            TrustAnchor => "java/security/cert/TrustAnchor",
            CertPathParameters => "java/security/cert/CertPathParameters",
            CertPathChecker => "java/security/cert/CertPathChecker",
            PkixChecker => "java/security/cert/PKIXCertPathChecker",
            ProviderRevocationChecker => "sun/security/provider/certpath/RevocationChecker",
            PkixRevocationChecker => "java/security/cert/PKIXRevocationChecker",
            PkixRevocationOption => "java/security/cert/PKIXRevocationChecker$Option",
            PkixParameters => "java/security/cert/PKIXParameters",
            PkixBuilderParameters => "java/security/cert/PKIXBuilderParameters",
            CertPathBuilder => "java/security/cert/CertPathBuilder",
            CertPathBuilderSpi => "java/security/cert/CertPathBuilderSpi",
            PkixBuilderSpi => "sun/security/provider/certpath/SunCertPathBuilder",
            CertPathBuilderResult => "java/security/cert/CertPathBuilderResult",
            PkixBuilderResult => "java/security/cert/PKIXCertPathBuilderResult",
            CertPathBuilderError => "java/security/cert/CertPathBuilderException",
            SunCertPathBuilderError => "sun/security/provider/certpath/SunCertPathBuilderException",
            CertPathValidatorError => "java/security/cert/CertPathValidatorException",
            CertPathValidationReason => "java/security/cert/CertPathValidatorException$Reason",
            CertPathBasicReason => "java/security/cert/CertPathValidatorException$BasicReason",
            PkixReason => "java/security/cert/PKIXReason",
            CertPathValidator => "java/security/cert/CertPathValidator",
            CertPathValidatorSpi => "java/security/cert/CertPathValidatorSpi",
            PkixValidatorSpi => "sun/security/provider/certpath/PKIXCertPathValidator",
            CertPathValidatorResult => "java/security/cert/CertPathValidatorResult",
            PkixValidatorResult => "java/security/cert/PKIXCertPathValidatorResult",
            PolicyNode => "java/security/cert/PolicyNode",
            PolicyQualifierInfo => "java/security/cert/PolicyQualifierInfo",
            PkixPolicyRoot => "sun/security/provider/certpath/PolicyNodeImpl",
            PkixNamedAnchor => "unjw/internal/PkixNamedAnchor",
            X509CertPath => "sun/security/provider/certpath/X509CertPath",
            Principal => "java/security/Principal",
            X500Principal => "javax/security/auth/x500/X500Principal",
            SecureRandom => "java/security/SecureRandom",
            SecureRandomSpi => "java/security/SecureRandomSpi",
            SecureRandomParameters => "java/security/SecureRandomParameters",
            DrbgParameters => "java/security/DrbgParameters",
            DrbgCapability => "java/security/DrbgParameters$Capability",
            DrbgInstantiation => "java/security/DrbgParameters$Instantiation",
            DrbgNextBytes => "java/security/DrbgParameters$NextBytes",
            DrbgReseed => "java/security/DrbgParameters$Reseed",
            Socket => "java/net/Socket",
            SocketState => "unjw/internal/SocketState",
            SocketImpl => "java/net/SocketImpl",
            SocketImplFactory => "java/net/SocketImplFactory",
            DatagramSocketImpl => "java/net/DatagramSocketImpl",
            DatagramSocketImplFactory => "java/net/DatagramSocketImplFactory",
            SocketOptions => "java/net/SocketOptions",
            SslSocket => "javax/net/ssl/SSLSocket",
            SslSocketImpl => "unjw/internal/OpenSslSocket",
            SslRmiClient => "javax/rmi/ssl/SslRMIClientSocketFactory",
            SslRmiServer => "javax/rmi/ssl/SslRMIServerSocketFactory",
            PlainSocketFactory => "unjw/internal/PlainSocketFactory",
            SocketFactory => "javax/net/SocketFactory",
            SslSocketFactory => "javax/net/ssl/SSLSocketFactory",
            SslSocketFactoryImpl => "unjw/internal/OpenSslSocketFactory",
            ServerSocket => "java/net/ServerSocket",
            SslServerSocket => "javax/net/ssl/SSLServerSocket",
            SslServerSocketImpl => "unjw/internal/OpenSslServerSocket",
            PlainServerSocketFactory => "unjw/internal/PlainServerSocketFactory",
            ServerSocketFactory => "javax/net/ServerSocketFactory",
            SslServerSocketFactory => "javax/net/ssl/SSLServerSocketFactory",
            SslServerSocketFactoryImpl => "unjw/internal/OpenSslServerSocketFactory",
            SocketAddress => "java/net/SocketAddress",
            InetSocketAddress => "java/net/InetSocketAddress",
            SocketInput => "unjw/internal/SocketInput",
            SocketOutput => "unjw/internal/SocketOutput",
            SocketException => "java/net/SocketException",
            InterruptedIo => "java/io/InterruptedIOException",
            SocketTimeout => "java/net/SocketTimeoutException",
            ConnectException => "java/net/ConnectException",
            BindException => "java/net/BindException",
            PortUnreachableException => "java/net/PortUnreachableException",
            NoRouteToHostException => "java/net/NoRouteToHostException",
            UnknownHostException => "java/net/UnknownHostException",
        }
    }

    pub fn parent(self) -> Builtin {
        use Builtin::Crypto as Api;
        match self {
            PlatformKeyStore => Api(KeyStoreSpi),
            PlatformKeyManager => Api(KeyManagerSpi),
            PlatformTrustManager => Api(TrustManagerSpi),
            PlatformTls => Api(SslContextSpi),
            TypedStoreBuilder | LoadedStoreBuilder | FileStoreBuilder => Api(KeyStoreBuilder),
            CipherInputStream => Builtin::FilterInputStream,
            CipherOutputStream => Builtin::FilterOutputStream,
            HttpsConnection => Builtin::HttpUrlConnection,
            SecurityException => Builtin::Exception,
            DestroyFailed => Builtin::Exception,
            BigDecimal | BigInteger | Float16 => Builtin::Number,
            SecureRandom => super::collections::random::OWNER,
            SignatureImpl => Api(Signature),
            Signature => Api(SignatureSpi),
            DsaPublicImpl | EcPublicImpl | EdEcPublicImpl | RsaPublicImpl | XecPublicImpl => Api(PublicKeyImpl),
            DsaPrivateImpl | EcPrivateImpl | EdEcPrivateImpl | RsaPrivateImpl
            | RsaSimplePrivateImpl | XecPrivateImpl => Api(PrivateKeyImpl),
            DhAgreement | EcAgreement | XdhAgreement | X25519Agreement | X448Agreement => Api(KeyAgreementSpi),
            DhPublicImpl => Api(PublicKeyImpl),
            DhPrivateImpl => Api(PrivateKeyImpl),
            KeyPairGeneratorImpl => Api(KeyPairGenerator),
            KeyPairGenerator => Api(KeyPairGeneratorSpi),
            RsaMultiPrimePrivateCrtKeySpec | RsaPrivateCrtKeySpec => Api(RsaPrivateKeySpec),
            Pkcs8KeySpec | X509KeySpec => Api(EncodedKeySpec),
            MessageDigestImpl => Api(MessageDigest),
            MessageDigest => Api(MessageDigestSpi),
            XmlFactoryImpl => Api(XmlFactory),
            XmlDsigProvider => Builtin::SecurityDomain(super::security_domain::Class::Provider),
            XmlKeyFactoryImpl => Api(XmlKeyFactory),
            XmlSingletonSelector => Api(XmlKeySelector),
            XmlDomSign | XmlDomVerify => Api(XmlDomContext),
            XmlMarshalError | XmlSignatureError | XmlKeySelectorError | XmlUriError | XmlTransformError => Builtin::Exception,
            SslEngineImpl => Api(SslEngine),
            SessionImpl => Api(ExtendedSslSession),
            HttpSessionImpl => Api(SessionImpl),
            SniHostName | RawSniServerName => Api(SniServerName),
            SniHostNameMatcher => Api(SniMatcher),
            ClientHelloTask | KeySelectionTask | TrustCheckTask => Api(TlsTask),
            KeyManagerImpl => Api(X509ExtendedKeyManager),
            TrustManagerImpl | PkixTrustManager => Api(X509ExtendedTrustManager),
            NullCipher => Api(Cipher),
            InvalidParameter => Builtin::IllegalArgumentException,
            HandshakeEvent | SslSessionBindingEvent => Builtin::Beans(super::beans::Class::EventObject),
            KeyRepType | DrbgCapability | CryptoPrimitive | EngineStatus | HandshakeStatus | RoundingMode | CertPathBasicReason | PkixReason | PkixRevocationOption
            | CrlReason => Builtin::Enum,
            SslException => Builtin::IOException,
            SslProtocolException | HandshakeException | PeerUnverifiedException | SslKeyException => Api(SslException),
            InvalidKey | KeyManagement => Api(KeyException),
            KeyStoreException | CertificateException | UnrecoverableEntry => Api(SecurityException),
            CertPathValidatorError | CertStoreError => Api(SecurityException),
            CollectionCertStore => Api(CertStoreSpi),
            PkixValidatorSpi => Api(CertPathValidatorSpi),
            PkixBuilderParameters => Api(PkixParameters),
            ProviderRevocationChecker => Api(PkixRevocationChecker),
            PkixRevocationChecker => Api(PkixChecker),
            PkixBuilderSpi => Api(CertPathBuilderSpi),
            PkixBuilderResult => Api(PkixValidatorResult),
            CertPathBuilderError => Api(SecurityException),
            SunCertPathBuilderError => Api(CertPathBuilderError),
            CertificateEncodingException
            | CertificateParsingException
            | CertificateExpired
            | CertificateNotYetValid
            | CertificateRevoked => Api(CertificateException),
            X509CertPath => Api(CertPath),
            X509Factory => Api(CertificateFactorySpi),
            UnrecoverableKey => Api(UnrecoverableEntry),
            X509Certificate => Api(Certificate),
            X509Crl => Api(Crl),
            X509CrlImpl => Api(X509Crl),
            CrlEntryImpl => Api(CrlEntry),
            CrlError => Api(SecurityException),
            CertificateImpl => Api(X509Certificate),
            KeyException | InvalidParameters | NoAlgorithm | DigestException | ShortBuffer
            | NoProvider | NoPadding | BadPadding | IllegalBlockSize | InvalidParameterSpec
            | SignatureException | InvalidKeySpec => Api(SecurityException),
            DecapsulateException | ExemptionMechanismException => Api(SecurityException),
            PSpecified => Api(PSource),
            BadTag => Api(BadPadding),
            NoMechanism | ProviderException => Builtin::RuntimeException,
            SslSocket => Api(Socket),
            SslSocketImpl => Api(SslSocket),
            PlainSocketFactory | SslSocketFactory => Api(SocketFactory),
            SslSocketFactoryImpl => Api(SslSocketFactory),
            SslServerSocket => Api(ServerSocket),
            SslServerSocketImpl => Api(SslServerSocket),
            PlainServerSocketFactory | SslServerSocketFactory => Api(ServerSocketFactory),
            SslServerSocketFactoryImpl => Api(SslServerSocketFactory),
            InetSocketAddress => Api(SocketAddress),
            SocketInput => Builtin::InputStream,
            SocketOutput => Builtin::OutputStream,
            SocketException | InterruptedIo | UnknownHostException => Builtin::IOException,
            ConnectException | BindException | PortUnreachableException | NoRouteToHostException => Api(SocketException),
            SocketTimeout => Api(InterruptedIo),
            _ => Builtin::Object,
        }
    }

    pub fn access(self) -> u16 {
        match self {
            DsaGenParameterSpec | EdEcPrivateKeySpec | EdEcPublicKeySpec | EdDsaParameterSpec => PUBLIC | FINAL,
            XmlXPath1 | XmlXPath2 | XmlExcC14N | XmlXSLT | XmlHMAC | XmlRSAPSS => PUBLIC | FINAL,
            SocketImplFactory | DatagramSocketImplFactory | SocketOptions
            | ManagerFactoryParameters
            | CertPathParameters
            | CertPathChecker
            | CertPathValidationReason
            | CertPathValidatorResult
            | CertPathBuilderResult
            | PolicyNode
            | SecureRandomParameters
            | CertStoreParameters
            | CertSelector
            | CrlSelector
            | CertExtension
            | X509Extension => PUBLIC | INTERFACE | ABSTRACT,
            UriStoreParams => PUBLIC | FINAL,
            Key
            | Comparable
            | AsymmetricKey
            | DerEncodable
            | PublicKey
            | DsaKey | DsaKeyPairGenerator | DsaParams | DsaPrivateKey | DsaPublicKey
            | EcKey | EcPrivateKey | EcPublicKey | EdEcKey | EdEcPrivateKey | EdEcPublicKey
            | RsaKey | RsaMultiPrimePrivateCrtKey | RsaPrivateCrtKey | RsaPrivateKey | RsaPublicKey
            | XecKey | XecPrivateKey | XecPublicKey | EcField
            | DhKey | DhPublicKey | DhPrivateKey | PbeKey
            | SecretKey
            | KeySpec
            | AlgorithmConstraints
            | AlgorithmParameterSpec
            | XmlMethod
            | XmlTransform
            | XmlCanonical
            | XmlReference
            | XmlData | XmlNodeSet | XmlDereferencer | XmlDomUri
            | XmlManifest | XmlProperties | XmlProperty | XmlObject
            | XmlUriReference
            | XmlInfo
            | XmlSignature
            | XmlSigValue
            | XmlKeyInfo | XmlPgpData | XmlRetrieval
            | XmlKeyName
            | XmlX509Data
            | XmlIssuerSerial
            | XmlKeyValue
            | XmlKeySelectorResult
            | XmlTransformParameters
            | XmlCanonicalParameters
            | XmlMethodParameters
            | XmlContext
            | XmlSignContext
            | XmlVerifyContext
            | XmlStructure
            | AlgorithmMethod
            | DigestMethod
            | DigestParameters
            | KeyManager
            | X509KeyManager
            | PrivateKey
            | TrustManager
            | X509TrustManager
            | LoadStoreParameter
            | ProtectionParameter
            | Destroyable
            | KeyStoreEntry
            | KeyStoreEntryAttribute
            | Principal
            | SslSession
            | SslSessionBindingListener
            | SslSessionContext => PUBLIC | ABSTRACT | INTERFACE,
            MessageDigest
            | XmlFactory
            | XmlKeyFactory
            | XmlKeySelector
            | XmlTransformService
            | XmlDomContext
            | Signature
            | SignatureSpi
            | KeyPairGenerator
            | KeyPairGeneratorSpi
            | AlgorithmParametersSpi | AlgorithmParameterGeneratorSpi
            | AsymmetricKeyFactorySpi
            | EncodedKeySpec
            | SslEngine
            | ExtendedSslSession
            | X509ExtendedKeyManager
            | X509ExtendedTrustManager
            | SniServerName
            | SniMatcher
            | Certificate
            | X509Certificate
            | CertPath
            | CertificateFactorySpi
            | CertPathValidatorSpi
            | PkixChecker | PkixRevocationChecker
            | CertPathBuilderSpi
            | CertStoreSpi
            | Crl
            | X509Crl
            | CrlEntry
            | SocketFactory
            | ServerSocketFactory
            | SslSocketFactory
            | SslServerSocketFactory
            | SslSocket
            | SslServerSocket
            | SocketImpl | DatagramSocketImpl | SocketAddress
            | MessageDigestSpi
            | SecureRandomSpi => PUBLIC | ABSTRACT,
            KeyRepType | DrbgCapability | CryptoPrimitive | EngineStatus | HandshakeStatus | RoundingMode | CertPathBasicReason | PkixReason | PkixRevocationOption
            | CrlReason => PUBLIC | FINAL | ENUM,
            X500Principal
            | SniHostName
            | SignedObject
            | KeyPair
            | MathContext
            | Float16
            | X509CertPath
            | DomainLoadStoreParameter
            | TrustedCertificateEntry
            | PrivateKeyEntry
            | SecretKeyEntry
            | CallbackProtection
            | DrbgParameters | DrbgInstantiation | DrbgNextBytes | DrbgReseed
            | Pkcs12Attribute => PUBLIC | FINAL,
            SignatureImpl | DhPublicImpl | DhPrivateImpl | PbeKeyImpl | RawSecretKey | KeyPairGeneratorImpl | MessageDigestImpl
            | XmlFactoryImpl | SslEngineImpl | HttpSessionImpl | SessionContextImpl | XmlDigest
            | CertificateImpl | TrustManagerImpl | PkixTrustManager
            | KeyManagerImpl | SslSessionValues | SslSessionValueEntry | RawSniServerName
            | SniHostNameMatcher | ClientHelloTask | KeySelectionTask | TrustCheckTask => FINAL,
            DsaPublicImpl | DsaPrivateImpl | EcPublicImpl | EcPrivateImpl | EdEcPublicImpl
            | EdEcPrivateImpl | RsaPublicImpl | RsaPrivateImpl | RsaSimplePrivateImpl
            | XecPublicImpl | XecPrivateImpl => FINAL,
            PlatformKeyStore | PlatformKeyManager | PlatformTrustManager | PlatformTls => FINAL,
            KeyStoreBuilder | KeyStoreSpi => PUBLIC | ABSTRACT,
            SimpleStoreParameter | TypedStoreBuilder | LoadedStoreBuilder | FileStoreBuilder | DefaultVerifier => FINAL,
            HttpsConnection | SslContextSpi | KeyManagerSpi | TrustManagerSpi => PUBLIC | ABSTRACT,
            HostnameVerifier | HandshakeListener => PUBLIC | ABSTRACT | INTERFACE,
            SslConstants => PUBLIC | FINAL,
            DhAgreement | EcAgreement | XdhAgreement | X25519Agreement | X448Agreement => PUBLIC | FINAL,
            CipherSpi | MacSpi | KdfSpi | KeyGeneratorSpi | KeyAgreementSpi | SecretKeyFactorySpi | ExemptionMechanismSpi => PUBLIC | ABSTRACT,
            Kdf | Kem | KemEncapsulator | KemDecapsulator | Encapsulated => PUBLIC | FINAL,
            KdfParameters | KemSpi | EncapsulatorSpi | DecapsulatorSpi | HkdfSpec => PUBLIC | ABSTRACT | INTERFACE,
            PSpecified | HkdfBuilder | HkdfExtract | HkdfExpand | HkdfBoth | ChaCha20Spec | EdEcPoint => PUBLIC | FINAL,
            PublicKeyImpl | PrivateKeyImpl => 0,
            TlsTask => ABSTRACT,
            SessionImpl => 0,
            SocketState | SocketInput
            | SocketOutput
            | SslSocketImpl
            | PlainSocketFactory
            | PlainServerSocketFactory
            | SslSocketFactoryImpl
            | SslServerSocketImpl
            | SslServerSocketFactoryImpl => FINAL,
            // These provider APIs use a runtime implementation with a native handle.
            _ => PUBLIC,
        }
    }

    pub fn interfaces(self, release: u16) -> &'static [Builtin] {
        use Builtin::Crypto as Api;
        match self {
            Key => &[Builtin::Serializable],
            KeyPair => &[Builtin::Serializable],
            KeyRep | SignedObject | CertPath | CertificateRep | CertPathRep => &[Builtin::Serializable],
            SecureRandomSpi => &[Builtin::Serializable],
            DrbgInstantiation | DrbgNextBytes | DrbgReseed => &[Api(SecureRandomParameters)],
            CertPathParameters | CertStoreParameters | CertSelector | CrlSelector => {
                &[Builtin::Cloneable]
            }
            LdapStoreParams | UriStoreParams | CollectionCertStoreParameters => &[Api(CertStoreParameters)],
            X509CertSelector => &[Api(CertSelector)],
            CrlReasonExtension => &[Api(CertExtension)],
            CertPathValidatorResult | CertPathBuilderResult => &[Builtin::Cloneable],
            PkixBuilderResult => &[Api(CertPathBuilderResult)],
            PkixValidatorResult => &[Api(CertPathValidatorResult)],
            PkixPolicyRoot => &[Api(PolicyNode)],
            CertPathValidationReason => &[Builtin::Serializable],
            CertPathBasicReason | PkixReason => &[Api(CertPathValidationReason)],
            PkixChecker => &[Api(CertPathChecker), Builtin::Cloneable],
            PkixParameters => &[Api(CertPathParameters)],
            CertPathTrustManagerParameters => &[Api(ManagerFactoryParameters)],
            SimpleStoreParameter | DomainLoadStoreParameter => &[Api(LoadStoreParameter)],
            PasswordProtection => &[Api(ProtectionParameter), Api(Destroyable)],
            CallbackProtection => &[Api(ProtectionParameter)],
            TrustedCertificateEntry | SecretKeyEntry | PrivateKeyEntry => &[Api(KeyStoreEntry)],
            Pkcs12Attribute => &[Api(KeyStoreEntryAttribute)],
            AsymmetricKey => &[Api(Key), Api(DerEncodable)],
            PublicKey if release >= 25 => &[Api(AsymmetricKey)],
            PublicKey => &[Api(Key)],
            BigDecimal | BigInteger | Float16 => &[Api(Comparable)],
            MathContext => &[Builtin::Serializable],
            PublicKeyImpl => &[Api(PublicKey)],
            DsaGenParameterSpec | RsaKeyGenParameterSpec | EdDsaParameterSpec => &[Api(AlgorithmParameterSpec)],
            DsaPrivateKeySpec | DsaPublicKeySpec | EcPrivateKeySpec | EcPublicKeySpec
            | EdEcPrivateKeySpec | EdEcPublicKeySpec | RsaPrivateKeySpec | RsaPublicKeySpec
            | XecPrivateKeySpec | XecPublicKeySpec | EncodedKeySpec => &[Api(KeySpec)],
            EcGenParameterSpec | NamedParameterSpec | PssParameterSpec | MgfParameterSpec => {
                &[Api(AlgorithmParameterSpec)]
            }
            DsaParams if release >= 25 => &[Api(AlgorithmParameterSpec)],
            DsaParameterSpec => &[Api(AlgorithmParameterSpec), Api(DsaParams)],
            EcParameterSpec => &[Api(AlgorithmParameterSpec)],
            EcFieldF2m | EcFieldFp => &[Api(EcField)],
            DsaPrivateKey => &[Api(DsaKey), Api(PrivateKey)],
            DsaPublicKey => &[Api(DsaKey), Api(PublicKey)],
            EcPrivateKey => &[Api(PrivateKey), Api(EcKey)],
            EcPublicKey => &[Api(PublicKey), Api(EcKey)],
            EdEcPrivateKey => &[Api(EdEcKey), Api(PrivateKey)],
            EdEcPublicKey => &[Api(EdEcKey), Api(PublicKey)],
            RsaPrivateKey => &[Api(PrivateKey), Api(RsaKey)],
            RsaPublicKey => &[Api(PublicKey), Api(RsaKey)],
            RsaPrivateCrtKey | RsaMultiPrimePrivateCrtKey => &[Api(RsaPrivateKey)],
            XecPrivateKey => &[Api(XecKey), Api(PrivateKey)],
            XecPublicKey => &[Api(XecKey), Api(PublicKey)],
            DsaPrivateImpl => &[Api(DsaPrivateKey)],
            DsaPublicImpl => &[Api(DsaPublicKey)],
            EcPrivateImpl => &[Api(EcPrivateKey)],
            EcPublicImpl => &[Api(EcPublicKey)],
            EdEcPrivateImpl => &[Api(EdEcPrivateKey)],
            EdEcPublicImpl => &[Api(EdEcPublicKey)],
            RsaSimplePrivateImpl => &[Api(RsaPrivateKey)],
            RsaPrivateImpl => &[Api(RsaPrivateCrtKey)],
            RsaPublicImpl => &[Api(RsaPublicKey)],
            XecPrivateImpl => &[Api(XecPrivateKey)],
            XecPublicImpl => &[Api(XecPublicKey)],
            DhPublicKey => &[Api(DhKey), Api(PublicKey)],
            DhPrivateKey => &[Api(DhKey), Api(PrivateKey)],
            DhPublicImpl => &[Api(DhPublicKey)],
            DhPrivateImpl => &[Api(DhPrivateKey)],
            DhPrivateSpec | DhPublicSpec | DesKeySpec | DesEdeKeySpec | PbeKeySpec => &[Api(KeySpec)],
            HkdfExtract | HkdfExpand | HkdfBoth => &[Api(HkdfSpec)],
            HkdfSpec | OaepSpec | ChaCha20Spec | Rc2Spec | Rc5Spec |
            DhParameters | DhGenParameters | PbeParameters => &[Api(AlgorithmParameterSpec)],
            PbeKey => &[Api(SecretKey)],
            RawSecretKey => &[Api(SecretKey)],
            PbeKeyImpl => &[Api(PbeKey)],
            SecretKey => &[Api(Key), Api(Destroyable)],
            SecretKeySpec => &[Api(SecretKey), Api(KeySpec)],
            Mac | MessageDigestImpl => &[Builtin::Cloneable],
            SealedObject => &[Builtin::Serializable],
            EncryptedPrivateKeyInfo if release >= 25 => &[Api(DerEncodable)],
            IvParameterSpec | GcmParameterSpec => &[Api(AlgorithmParameterSpec)],
            DigestMethod => &[Api(AlgorithmMethod), Api(XmlStructure)],
            DigestParameters => &[Api(AlgorithmParameterSpec)],
            XmlDigest => &[Api(DigestMethod)],
            XmlMethod => &[Api(AlgorithmMethod), Api(XmlStructure)],
            XmlManifest | XmlProperties | XmlProperty | XmlObject => &[Api(XmlStructure)],
            XmlManifestImpl => &[Api(XmlManifest)],
            XmlPropertyImpl => &[Api(XmlProperty)],
            XmlPropertiesImpl => &[Api(XmlProperties)],
            XmlObjectImpl => &[Api(XmlObject)],
            XmlPgpData => &[Api(XmlStructure)],
            XmlRetrieval => &[Api(XmlUriReference), Api(XmlStructure)],
            XmlPgpImpl => &[Api(XmlPgpData)],
            XmlRetrievalImpl => &[Api(XmlRetrieval), Api(XmlDomUri)],
            XmlDereferencerImpl => &[Api(XmlDereferencer)],
            XmlNodeSetImpl => &[Api(XmlNodeSet)],
            XmlNodeSet => &[Api(XmlData), Builtin::Collections(super::collections::Class::Iterable)],
            XmlOctets => &[Api(XmlData)],
            XmlDomUri => &[Api(XmlUriReference)],
            XmlTransformService => &[Api(XmlTransform)],
            XmlTransform => &[Api(AlgorithmMethod), Api(XmlStructure)],
            XmlCanonical => &[Api(XmlTransform)],
            XmlReference => &[Api(XmlUriReference), Api(XmlStructure)],
            XmlInfo | XmlSignature | XmlSigValue | XmlKeyInfo | XmlKeyValue => &[Api(XmlStructure)],
            XmlTransformParameters | XmlMethodParameters => &[Api(AlgorithmParameterSpec)],
            XmlXPath1 | XmlXPath2 | XmlXSLT | XmlCanonicalParameters => &[Api(XmlTransformParameters)],
            XmlExcC14N => &[Api(XmlCanonicalParameters)],
            XmlHMAC | XmlRSAPSS => &[Api(XmlMethodParameters)],
            XmlSignContext | XmlVerifyContext => &[Api(XmlContext)],
            XmlDomContext => &[Api(XmlContext)],
            XmlDomSign => &[Api(XmlSignContext)],
            XmlDomVerify => &[Api(XmlVerifyContext)],
            XmlMethodImpl => &[Api(XmlMethod)],
            XmlTransformImpl => &[Api(XmlTransform)],
            XmlCanonicalImpl => &[Api(XmlCanonical)],
            XmlReferenceImpl => &[Api(XmlReference)],
            XmlInfoImpl => &[Api(XmlInfo)],
            XmlSignatureImpl => &[Api(XmlSignature)],
            XmlSigValueImpl => &[Api(XmlSigValue)],
            XmlKeyValueImpl => &[Api(XmlKeyValue)],
            XmlKeyInfoImpl => &[Api(XmlKeyInfo)],
            XmlKeyNameImpl => &[Api(XmlKeyName)],
            XmlX509DataImpl => &[Api(XmlX509Data)],
            XmlIssuerSerialImpl => &[Api(XmlIssuerSerial)],
            XmlKeyName | XmlX509Data | XmlIssuerSerial | XmlDomStructure => &[Api(XmlStructure)],
            XmlSingletonSelector => &[Api(XmlKeySelectorResult)],
            ExtendedSslSession => &[Api(SslSession)],
            TlsTask => &[Builtin::Sam(super::sam::RUNNABLE)],
            SessionContextImpl => &[Api(SslSessionContext)],
            KeyStoreBuilderParams => &[Api(ManagerFactoryParameters)],
            DefaultVerifier => &[Api(HostnameVerifier)],
            HandshakeListener | SslSessionBindingListener => &[Builtin::Servlet(super::servlet::Class::EventListener)],
            X509TrustManager => &[Api(TrustManager)],
            X509ExtendedTrustManager => &[Api(X509TrustManager)],
            X509KeyManager => &[Api(KeyManager)],
            X509ExtendedKeyManager => &[Api(X509KeyManager)],
            PrivateKey if release >= 25 => &[Api(AsymmetricKey), Api(Destroyable)],
            PrivateKey => &[Api(Key), Api(Destroyable)],
            PrivateKeyImpl => &[Api(PrivateKey)],
            SocketImpl | DatagramSocketImpl => &[Api(SocketOptions)],
            Certificate | SocketAddress => &[Builtin::Serializable],
            X509Certificate | X509Crl | CrlEntry => &[Api(X509Extension)],
            X509CrlSelector => &[Api(CrlSelector)],
            X500Principal => &[Api(Principal), Builtin::Serializable],
            SslRmiClient => const {
                use super::language::management::rmi::{builtin, Class::ClientSockets};
                &[builtin(ClientSockets), Builtin::Serializable]
            },
            SslRmiServer => const {
                use super::language::management::rmi::{builtin, Class::ServerSockets};
                &[builtin(ServerSockets)]
            },
            Socket | ServerSocket => &[Builtin::Closeable],
            _ => &[],
        }
    }

    pub fn fields(self) -> &'static [ValType] {
        match self {
            InterruptedIo => &[ValType::I32],
            HttpsConnection => &[PAYLOAD; 2],
            KeyRep => &[PAYLOAD; 4],
            SignedObject => &[PAYLOAD; 4],
            SignatureSpi => &[EXTERN, PAYLOAD],
            Signature => &[PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD],
            DsaParameterSpec | EcParameterSpec | EcPoint | EcField | EcFieldFp | EllipticCurve
            | EdEcPoint | RsaOtherPrimeInfo => interface_specs::fields(self),
            PublicKeyImpl => &[EXTERN],
            KeyPair => &[PAYLOAD, PAYLOAD],
            KeyPairGenerator => &[PAYLOAD, ValType::I32, ValType::I32, EXTERN, PAYLOAD, PAYLOAD, PAYLOAD],
            AsymmetricKeyFactory => &[PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD],
            EdDsaParameterSpec => &[ValType::I32,PAYLOAD],
            DsaGenParameterSpec => &[ValType::I32; 3],
            DsaPrivateKeySpec | DsaPublicKeySpec => &[PAYLOAD; 4],
            EcFieldF2m | RsaKeyGenParameterSpec => &[ValType::I32, PAYLOAD, PAYLOAD],
            RsaPrivateKeySpec | RsaPublicKeySpec => &[PAYLOAD; 3],
            RsaMultiPrimePrivateCrtKeySpec => &[PAYLOAD; 7],
            RsaPrivateCrtKeySpec => &[PAYLOAD; 6],
            EcPrivateKeySpec | EcPublicKeySpec | EdEcPrivateKeySpec | EdEcPublicKeySpec
            | XecPrivateKeySpec | XecPublicKeySpec | EncodedKeySpec => &[PAYLOAD; 2],
            EcGenParameterSpec | NamedParameterSpec | MgfParameterSpec => {
                &[PAYLOAD]
            }
            PssParameterSpec => &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, ValType::I32],
            BigDecimal => &[EXTERN, ValType::I32],
            Float16 => &[ValType::I32],
            MathContext => math_context::FIELDS,
            SecureRandom => random::FIELDS,
            DrbgInstantiation => &[ValType::I32, PAYLOAD, PAYLOAD],
            DrbgNextBytes => &[ValType::I32, ValType::I32, PAYLOAD],
            DrbgReseed => &[ValType::I32, PAYLOAD],
            XmlNodeSetImpl => &[PAYLOAD],
            XmlPgpImpl => &[EXTERN, PAYLOAD],
            XmlRetrievalImpl => &[EXTERN],
            BigInteger | Certificate | Crl | XmlKeyNameImpl | XmlX509DataImpl
            | XmlIssuerSerialImpl => &[EXTERN],
            XmlDomStructure => &[PAYLOAD],
            MessageDigest => &[EXTERN, PAYLOAD, ValType::I32, PAYLOAD, ValType::I32, PAYLOAD],
            Mac => &[
                EXTERN,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                ValType::I32, // SunJCE provider selection pending
            ],
            Cipher => &[EXTERN, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, ValType::I32],
            SealedObject => &[PAYLOAD; 4],
            EncryptedPrivateKeyInfo => &[PAYLOAD; 6],
            Kdf | Kem => &[PAYLOAD; 3],
            KemEncapsulator | KemDecapsulator => &[PAYLOAD; 2],
            CipherInputStream => cipher_streams::INPUT_FIELDS,
            CipherOutputStream => &[PAYLOAD],
            IvParameterSpec => &[PAYLOAD],
            GcmParameterSpec => &[PAYLOAD, ValType::I32],
            AlgorithmParameters => &[PAYLOAD, ValType::I32, PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD],
            AlgorithmParameterGenerator => &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, ValType::I32, ValType::I32],
            XmlDigest | XmlInfoImpl => &[EXTERN, PAYLOAD],
            XmlSignatureImpl => &[EXTERN, PAYLOAD, PAYLOAD],
            XmlReferenceImpl => &[EXTERN, PAYLOAD, ValType::I32],
            XmlHMAC => &[ValType::I32],
            XmlXPathType => &[PAYLOAD; 3],
            XmlMethodImpl | XmlTransformImpl | XmlCanonicalImpl | XmlXPath1 => &[PAYLOAD; 2],
            XmlXPathFilter | XmlXPath2 | XmlExcC14N | XmlXSLT | XmlRSAPSS | XmlSelectorPurpose
            | XmlSingletonSelector => &[PAYLOAD],
            XmlSigValueImpl
            | XmlKeyInfoImpl | XmlKeyValueImpl => &[EXTERN],
            XmlManifestImpl | XmlPropertiesImpl => &[PAYLOAD; 2],
            XmlTransformService | XmlPropertyImpl | XmlOctets => &[PAYLOAD; 3],
            XmlObjectImpl => &[PAYLOAD; 4],
            XmlUriError => &[PAYLOAD],
            XmlDomContext => &[PAYLOAD, PAYLOAD, EXTERN, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD],
            XmlDomSign => &[PAYLOAD, PAYLOAD],
            XmlDomVerify => &[PAYLOAD],
            SslContext => &[EXTERN, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD],
            SessionContextImpl => &[EXTERN],
            KeyStore => &[EXTERN, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32],
            TypedStoreBuilder => &[PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD],
            SimpleStoreParameter => &[PAYLOAD],
            LoadedStoreBuilder => &[PAYLOAD, PAYLOAD, ValType::I32],
            FileStoreBuilder => &[PAYLOAD; 7],
            CallbackProtection => &[PAYLOAD],
            SecretKeyEntry | TrustedCertificateEntry => &[PAYLOAD; 2],
            PrivateKeyEntry | Pkcs12Attribute => &[PAYLOAD; 3],
            DomainLoadStoreParameter => &[PAYLOAD; 2],
            PasswordProtection => &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32],
            CertificateFactory => &[PAYLOAD; 3],
            CertificateState => &[PAYLOAD, ValType::I32],
            CertPathRep | CertificateRep => &[PAYLOAD, PAYLOAD],
            CertPath => cert_path::BASE_FIELDS,
            CertStore => cert_store::FIELDS,
            X509CertSelector => cert_selector::FIELDS,
            X509CrlSelector => &[PAYLOAD; 6],
            CrlEntryImpl => &[EXTERN],
            CertificateRevoked => revoked::FIELDS,
            CrlReasonExtension => &[ValType::I32; 2],
            LdapStoreParams => &[PAYLOAD,ValType::I32],
            UriStoreParams | CollectionCertStore | CollectionCertStoreParameters => &[PAYLOAD],
            TrustAnchor => anchor::FIELDS,
            PkixRevocationChecker => &[PAYLOAD; 5],
            PkixParameters => pkix_parameters::FIELDS,
            PkixBuilderParameters => &[ValType::I32],
            CertPathBuilder => &[PAYLOAD; 3],
            PkixBuilderSpi => &[EXTERN],
            PkixBuilderResult => &[PAYLOAD],
            CertPathValidator => validator::FACTORY_FIELDS,
            PkixValidatorResult => validator::RESULT_FIELDS,
            PkixPolicyRoot => validator::policy_tree::FIELDS,
            PolicyQualifierInfo => policy_qualifier::FIELDS,
            PkixNamedAnchor => validator::named::FIELDS,
            CertPathValidatorError => pkix_error::FIELDS,
            X509CertPath => cert_path::X509_FIELDS,
            PlatformKeyStore | PlatformKeyManager | PlatformTrustManager | PlatformTls => &[PAYLOAD],
            TrustFactory | KeyFactory => &[PAYLOAD; 4],
            CertPathTrustManagerParameters => &[PAYLOAD],
            PkixTrustManager => &[PAYLOAD, PAYLOAD],
            TrustManagerImpl | KeyManagerImpl | PrivateKeyImpl | X500Principal => &[EXTERN],
            DhParameters => &[PAYLOAD, PAYLOAD, ValType::I32],
            DhGenParameters => &[ValType::I32; 2],
            DhPrivateSpec | DhPublicSpec => &[PAYLOAD; 3],
            PbeParameters => &[PAYLOAD, ValType::I32, PAYLOAD],
            PSource | PSpecified | DesKeySpec | DesEdeKeySpec => &[PAYLOAD],
            Encapsulated => &[PAYLOAD;3],
            DhAgreement | EcAgreement | XdhAgreement | X25519Agreement | X448Agreement => &[PAYLOAD; 2],
            KeyAgreement => &[PAYLOAD; 3],
            ExemptionMechanism => &[PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32],
            KeyGenerator => &[PAYLOAD,PAYLOAD,PAYLOAD,PAYLOAD,PAYLOAD,ValType::I32,ValType::I32],
            OaepSpec => &[PAYLOAD;4],
            ChaCha20Spec | Rc2Spec => &[PAYLOAD, ValType::I32],
            Rc5Spec => &[PAYLOAD, ValType::I32, ValType::I32, ValType::I32],
            HkdfBuilder | HkdfExtract => &[PAYLOAD;2],
            HkdfExpand => &[PAYLOAD, PAYLOAD, ValType::I32],
            HkdfBoth => &[PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD],
            PbeKeySpec => &[PAYLOAD, PAYLOAD, ValType::I32, ValType::I32],
            SecretKeyFactory => &[PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD],
            PbeKeyImpl => &[PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD],
            RawSecretKey => &[PAYLOAD, PAYLOAD, ValType::I32],
            SecretKeySpec => &[PAYLOAD, PAYLOAD],
            SslParameters => &[
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                ValType::I32,
                PAYLOAD, // AlgorithmConstraints
                PAYLOAD, // signature schemes
                PAYLOAD, // named groups
            ],
            SslEngine => &[
                EXTERN,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                PAYLOAD, // AlgorithmConstraints
                PAYLOAD, // signature schemes
                PAYLOAD, // named groups
            ],
            EngineResult => engine::result::FIELDS,
            SessionImpl => &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, EXTERN, PAYLOAD],
            KeyStoreBuilderParams | HandshakeEvent | SslSessionValues | SslSessionBindingEvent => &[PAYLOAD],
            SslSessionValueEntry => &[PAYLOAD, PAYLOAD, PAYLOAD],
            SniServerName => &[ValType::I32, PAYLOAD],
            SniHostName => &[PAYLOAD],
            SniMatcher => &[ValType::I32],
            SniHostNameMatcher => &[EXTERN],
            TlsTask => &[EXTERN, PAYLOAD],
            ClientHelloTask => &[PAYLOAD; 3],
            KeySelectionTask | TrustCheckTask => &[PAYLOAD; 4],
            Socket => &[EXTERN, PAYLOAD, PAYLOAD],
            SslSocket => &[
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                PAYLOAD, // handshake listener set
                ValType::I32, // handshake completion published
                PAYLOAD, // AlgorithmConstraints
                PAYLOAD, // signature schemes
                PAYLOAD, // named groups
            ],
            SslRmiServer => &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32],
            ServerSocket => &[EXTERN],
            SocketInput | SocketOutput => &[EXTERN, PAYLOAD, PAYLOAD],
            SslServerSocket => &[
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                PAYLOAD, // AlgorithmConstraints
                PAYLOAD, // signature schemes
                PAYLOAD, // named groups
            ],
            SslSocketFactoryImpl | SslServerSocketFactoryImpl => &[PAYLOAD],
            SslEngineImpl | SslSocketImpl | SslServerSocketImpl => &[ValType::I32], // session creation
            SocketState => &[PAYLOAD, ValType::I32],
            SocketImpl => &[PAYLOAD, PAYLOAD, ValType::I32, ValType::I32],
            DatagramSocketImpl => &[PAYLOAD, ValType::I32],
            InetSocketAddress => &[PAYLOAD, ValType::I32, PAYLOAD],
            _ => &[],
        }
    }
}

#[derive(Clone, Copy)]
enum Op {
    DigestSpi(digest::Op),
    Algorithm,
    Length,
    InitMac(bool),
    UpdateByte,
    UpdateArray(bool),
    UpdateBuffer,
    Finish(bool),
    FinishInto,
    Reset,
    KeyRep(bool),
    KeyInit(bool),
    KeyBytes,
    KeyFormat,
    Abstract,
    XmlFactory(bool),
    Mechanism,
    XmlDigest,
    XmlParameters,
    Feature,
    TlsOpen(u8),
    TlsConstruct,
    TlsProvider,
    KeyParameters,
    TlsDefault,
    TlsSetDefault,
    TlsInit,
    TlsParameters(bool),
    ParametersInit(u8),
    ParameterArray(usize),
    SetParameterArray(usize),
    Constraints(bool),
    ParameterClientAuth(i32, bool),
    ParameterCipherOrder(bool),
    PacketParameter(usize, bool),
    Endpoint,
    SetEndpoint,
    Engine(engine::Op),
    Session(session::Op),
    Sni(sni::Op),
    Matcher(matcher::Op),
    Trust(trust::Op),
    KeyEntry(trust::key_entry::Method),
    Pkcs12Attribute(pkcs12_attribute::Method),
    PasswordProtection(trust::password_protection::Operation),
    CertPath(cert_path::Method),
    Crl(crl::Method),
    CertStore(cert_store::Method),
    CertSelector(cert_selector::Method),
    Revoked(revoked::Method),
    CertDetails(cert_details::Method),
    AlternateNames(alternate_names::Method),
    TrustAnchor(anchor::Method),
    PkixParameters(pkix_parameters::Method),
    PkixError(pkix_error::Method),
    Revocation(revocation::Method),
    CertText(cert_text::Method),
    Validator(validator::Method),
    PathBuilder(path_builder::Method),
    PolicyQualifier(policy_qualifier::Method),
    CertificateFactory(factory::Method),
    Rmi(rmi::Method),
    SocketImplOp(socket_impl::Method),
    Socket(socket::Op),
    Cipher(cipher::Op),
    CipherStream(cipher_streams::Method),
    Random(random::Method),
    Drbg(drbg::Method),
    BigDecimal(big_decimal::Op),
    Half(float16::Op),
    MathContext(math_context::Op),
    BigInteger(big_integer::Op),
    InterfaceSpecs(interface_specs::Op),
    CipherSpecs(cipher_specs::Op),
    PlatformSpi(&'static str, &'static str),
    Jsse(jsse::Op),
    Jce(jce::Op),
    SecurityInterfaces(security_interfaces::Op),
    AsymmetricSpecs(asymmetric_specs::Op),
    KeySpecs(key_specs::Op),
    Signature(signature::Op),
    XmlSignature(xml_signature::Op),
    XmlSpec(xml_spec::Op),
}

#[derive(Clone, Copy)]
pub(super) struct Method {
    op: Op,
    pub flags: u16,
}

impl Method {
    runtime_methods! {
        class, name, descriptor => Op;
        (MessageDigest | Mac | XmlDigest, "getAlgorithm", STRING) => Op::Algorithm,
        (MessageDigest, "getDigestLength", "()I") => Op::Length,
        (Mac, "getMacLength", "()I") => Op::Length,
        (Mac, "init", "(Ljava/security/Key;)V") => Op::InitMac(false),
        (Mac, "init", "(Ljava/security/Key;Ljava/security/spec/AlgorithmParameterSpec;)V") => Op::InitMac(true),
        (MessageDigest | Mac, "update", "(B)V") => Op::UpdateByte,
        (MessageDigest | Mac, "update", "([B)V") => Op::UpdateArray(false),
        (MessageDigest | Mac, "update", "([BII)V") => Op::UpdateArray(true),
        (MessageDigest | Mac, "update", "(Ljava/nio/ByteBuffer;)V") => Op::UpdateBuffer,
        (MessageDigest, "digest", "()[B") => Op::Finish(false),
        (MessageDigest, "digest", "([B)[B") => Op::Finish(true),
        (MessageDigest, "digest", "([BII)I") => Op::FinishInto,
        (Mac, "doFinal", "()[B") => Op::Finish(false),
        (Mac, "doFinal", "([B)[B") => Op::Finish(true),
        (Mac, "doFinal", "([BI)V") => Op::FinishInto,
        (MessageDigest | Mac, "reset", "()V") => Op::Reset,
        (Key | AlgorithmMethod, "getAlgorithm", STRING) => Op::Abstract,
        (Key, "getFormat", STRING) => Op::Abstract,
        (Key, "getEncoded", "()[B") => Op::Abstract,
        (KeyRep, "<init>", "(Ljava/security/KeyRep$Type;Ljava/lang/String;Ljava/lang/String;[B)V") => Op::KeyRep(false),
        (KeyRep, "readResolve", "()Ljava/lang/Object;") => Op::KeyRep(true),
        (SecretKeySpec, "<init>", "([BLjava/lang/String;)V") => Op::KeyInit(false),
        (SecretKeySpec, "<init>", "([BIILjava/lang/String;)V") => Op::KeyInit(true),
        (SecretKeySpec | RawSecretKey, "getAlgorithm", STRING) => Op::Algorithm,
        (SecretKeySpec | RawSecretKey, "getFormat", STRING) => Op::KeyFormat,
        (SecretKeySpec | RawSecretKey, "getEncoded", "()[B") => Op::KeyBytes,
        (XmlFactory, "getInstance", "()Ljavax/xml/crypto/dsig/XMLSignatureFactory;") => Op::XmlFactory(false),
        (XmlFactory, "getInstance", "(Ljava/lang/String;)Ljavax/xml/crypto/dsig/XMLSignatureFactory;") => Op::XmlFactory(true),
        (XmlFactory, "getMechanismType", STRING) => Op::Mechanism,
        (XmlFactory, "newDigestMethod", "(Ljava/lang/String;Ljavax/xml/crypto/dsig/spec/DigestMethodParameterSpec;)Ljavax/xml/crypto/dsig/DigestMethod;") => Op::XmlDigest,
        (AlgorithmMethod, "getParameterSpec", "()Ljava/security/spec/AlgorithmParameterSpec;") => Op::Abstract,
        (XmlStructure, "isFeatureSupported", "(Ljava/lang/String;)Z") => Op::Abstract,
        (XmlDigest, "getParameterSpec", "()Ljava/security/spec/AlgorithmParameterSpec;") => Op::XmlParameters,
        (XmlDigest, "isFeatureSupported", "(Ljava/lang/String;)Z") => Op::Feature,
        (SslContext, "getInstance", "(Ljava/lang/String;)Ljavax/net/ssl/SSLContext;") => Op::TlsOpen(0),
        (SslContext, "getInstance", "(Ljava/lang/String;Ljava/lang/String;)Ljavax/net/ssl/SSLContext;") => Op::TlsOpen(1),
        (SslContext, "getInstance", "(Ljava/lang/String;Ljava/security/Provider;)Ljavax/net/ssl/SSLContext;") => Op::TlsOpen(2),
        (SslContext, "<init>", "(Ljavax/net/ssl/SSLContextSpi;Ljava/security/Provider;Ljava/lang/String;)V") => Op::TlsConstruct,
        (KeyFactory, "getInstance", "(Ljava/lang/String;)Ljavax/net/ssl/KeyManagerFactory;") => Op::TlsOpen(0),
        (KeyFactory, "getInstance", "(Ljava/lang/String;Ljava/lang/String;)Ljavax/net/ssl/KeyManagerFactory;") => Op::TlsOpen(1),
        (KeyFactory, "getInstance", "(Ljava/lang/String;Ljava/security/Provider;)Ljavax/net/ssl/KeyManagerFactory;") => Op::TlsOpen(2),
        (KeyFactory, "<init>", "(Ljavax/net/ssl/KeyManagerFactorySpi;Ljava/security/Provider;Ljava/lang/String;)V") => Op::TlsConstruct,
        (TrustFactory, "getInstance", "(Ljava/lang/String;)Ljavax/net/ssl/TrustManagerFactory;") => Op::TlsOpen(0),
        (TrustFactory, "getInstance", "(Ljava/lang/String;Ljava/lang/String;)Ljavax/net/ssl/TrustManagerFactory;") => Op::TlsOpen(1),
        (TrustFactory, "getInstance", "(Ljava/lang/String;Ljava/security/Provider;)Ljavax/net/ssl/TrustManagerFactory;") => Op::TlsOpen(2),
        (TrustFactory, "<init>", "(Ljavax/net/ssl/TrustManagerFactorySpi;Ljava/security/Provider;Ljava/lang/String;)V") => Op::TlsConstruct,
        (SslContext | KeyFactory | TrustFactory, "getProvider", "()Ljava/security/Provider;") => Op::TlsProvider,
        (KeyFactory, "init", "(Ljavax/net/ssl/ManagerFactoryParameters;)V") => Op::KeyParameters,
        (SslContext, "getDefault", "()Ljavax/net/ssl/SSLContext;") => Op::TlsDefault,
        (SslContext, "setDefault", "(Ljavax/net/ssl/SSLContext;)V") => Op::TlsSetDefault,
        (SslContext, "getProtocol", STRING) => Op::Algorithm,
        (SslContext, "init", "([Ljavax/net/ssl/KeyManager;[Ljavax/net/ssl/TrustManager;Ljava/security/SecureRandom;)V") => Op::TlsInit,
        (SslContext, "getDefaultSSLParameters", "()Ljavax/net/ssl/SSLParameters;") => Op::TlsParameters(false),
        (SslContext, "getSupportedSSLParameters", "()Ljavax/net/ssl/SSLParameters;") => Op::TlsParameters(true),
        (SslParameters, "<init>", "()V") => Op::ParametersInit(0),
        (SslParameters, "<init>", "([Ljava/lang/String;)V") => Op::ParametersInit(1),
        (SslParameters, "<init>", "([Ljava/lang/String;[Ljava/lang/String;)V") => Op::ParametersInit(2),
        (SslParameters, "getMaximumPacketSize", "()I") => Op::PacketParameter(jca::PARAMETERS_PACKET_SIZE, false),
        (SslParameters, "setMaximumPacketSize", "(I)V") => Op::PacketParameter(jca::PARAMETERS_PACKET_SIZE, true),
        (SslParameters, "getEnableRetransmissions", "()Z") => Op::PacketParameter(jca::PARAMETERS_RETRANSMISSIONS, false),
        (SslParameters, "setEnableRetransmissions", "(Z)V") => Op::PacketParameter(jca::PARAMETERS_RETRANSMISSIONS, true),
        (AlgorithmConstraints, "permits", "(Ljava/util/Set;Ljava/lang/String;Ljava/security/AlgorithmParameters;)Z"
            | "(Ljava/util/Set;Ljava/security/Key;)Z"
            | "(Ljava/util/Set;Ljava/lang/String;Ljava/security/Key;Ljava/security/AlgorithmParameters;)Z") => Op::Abstract,
        (SslParameters, "getAlgorithmConstraints", "()Ljava/security/AlgorithmConstraints;") => Op::Constraints(false),
        (SslParameters, "setAlgorithmConstraints", "(Ljava/security/AlgorithmConstraints;)V") => Op::Constraints(true),
        (SslParameters, "getSignatureSchemes", PROTOCOLS) => Op::ParameterArray(jca::PARAMETERS_SCHEMES),
        (SslParameters, "setSignatureSchemes", "([Ljava/lang/String;)V") => Op::SetParameterArray(jca::PARAMETERS_SCHEMES),
        (SslParameters, "getNamedGroups", PROTOCOLS) => Op::ParameterArray(jca::PARAMETERS_GROUPS),
        (SslParameters, "setNamedGroups", "([Ljava/lang/String;)V") => Op::SetParameterArray(jca::PARAMETERS_GROUPS),
        (SslParameters, "getProtocols", PROTOCOLS) => Op::ParameterArray(jca::PARAMETERS_PROTOCOLS),
        (SslParameters, "setProtocols", "([Ljava/lang/String;)V") => Op::SetParameterArray(jca::PARAMETERS_PROTOCOLS),
        (SslParameters, "getCipherSuites", PROTOCOLS) => Op::ParameterArray(jca::PARAMETERS_CIPHERS),
        (SslParameters, "setCipherSuites", "([Ljava/lang/String;)V") => Op::SetParameterArray(jca::PARAMETERS_CIPHERS),
        (SslParameters, "getApplicationProtocols", PROTOCOLS) => Op::ParameterArray(jca::PARAMETERS_APPLICATION_PROTOCOLS),
        (SslParameters, "setApplicationProtocols", "([Ljava/lang/String;)V") => Op::SetParameterArray(jca::PARAMETERS_APPLICATION_PROTOCOLS),
        (SslParameters, "getNeedClientAuth", "()Z") => Op::ParameterClientAuth(jca::CLIENT_AUTH_NEED, false),
        (SslParameters, "getWantClientAuth", "()Z") => Op::ParameterClientAuth(jca::CLIENT_AUTH_WANT, false),
        (SslParameters, "setNeedClientAuth", "(Z)V") => Op::ParameterClientAuth(jca::CLIENT_AUTH_NEED, true),
        (SslParameters, "setWantClientAuth", "(Z)V") => Op::ParameterClientAuth(jca::CLIENT_AUTH_WANT, true),
        (SslParameters, "getUseCipherSuitesOrder", "()Z") => Op::ParameterCipherOrder(false),
        (SslParameters, "setUseCipherSuitesOrder", "(Z)V") => Op::ParameterCipherOrder(true),
        (SslParameters, "getEndpointIdentificationAlgorithm", STRING) => Op::Endpoint,
        (SslParameters, "setEndpointIdentificationAlgorithm", "(Ljava/lang/String;)V") => Op::SetEndpoint,
    }

    pub fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        if let Some((n, d)) = platform_spi::signatures(class).find(|&(n, d)| n == name && d == descriptor) {
            return Some(Self { op: Op::PlatformSpi(n, d), flags: PUBLIC });
        }
        let Some(op) = Self::operation(class, name, descriptor) else {
            if let Some(digest) = digest::Op::operation(class, name, descriptor) {
                return Some(Self {
                    op: Op::DigestSpi(digest),
                    flags: digest.access(),
                });
            }
            if let Some(half) = float16::Op::operation(class, name, descriptor) {
                return Some(Self { op: Op::Half(half), flags: half.flags() });
            }
            if let Some(decimal) = big_decimal::Op::find(class, name, descriptor) {
                return Some(Self {
                    op: Op::BigDecimal(decimal),
                    flags: decimal.flags(),
                });
            }
            if let Some(integer) = big_integer::Op::find(class, name, descriptor) {
                return Some(Self {
                    op: Op::BigInteger(integer),
                    flags: integer.flags(class),
                });
            }
            if let Some(context) = math_context::Op::operation(class, name, descriptor) {
                return Some(Self {
                    op: Op::MathContext(context),
                    flags: PUBLIC,
                });
            }
            if let Some(op) = xml_spec::Op::operation(class, name, descriptor) {
                return Some(Self { op: Op::XmlSpec(op), flags: PUBLIC });
            }
            if let Some(operation) = xml_signature::Op::find(class, name, descriptor) {
                return Some(Self {
                    op: Op::XmlSignature(operation),
                    flags: operation.flags(class),
                });
            }
            if let Some(method) = jce::Op::find(class, name, descriptor) {
                return Some(Self { op: Op::Jce(method), flags: method.flags() });
            }
            if let Some(method) = jsse::Op::operation(class, name, descriptor) {
                return Some(Self { op: Op::Jsse(method), flags: method.flags(class) });
            }
            if let Some(method) = cipher_specs::Op::operation(class, name, descriptor) {
                return Some(Self { op: Op::CipherSpecs(method), flags: method.flags() });
            }
            if let Some(method) = interface_specs::Op::operation(class, name, descriptor) {
                return Some(Self { op: Op::InterfaceSpecs(method), flags: method.flags(class) });
            }
            if let Some(method) = security_interfaces::Op::operation(class, name, descriptor) {
                return Some(Self { op: Op::SecurityInterfaces(method), flags: method.flags() });
            }
            if let Some(method) = asymmetric_specs::Op::operation(class, name, descriptor) {
                return Some(Self { op: Op::AsymmetricSpecs(method), flags: method.flags() });
            }
            if let Some(method) = key_specs::Op::operation(class, name, descriptor) {
                return Some(Self { op: Op::KeySpecs(method), flags: method.flags(class) });
            }
            if let Some(signature) = signature::Op::find(class, name, descriptor) {
                return Some(Self {
                    op: Op::Signature(signature),
                    flags: signature.flags(),
                });
            }
            if let Some(stream) = cipher_streams::Method::operation(class, name, descriptor) {
                return Some(Self { op: Op::CipherStream(stream), flags: stream.flags() });
            }
            if let Some(cipher) = cipher::Op::find(class, name, descriptor) {
                return Some(Self {
                    op: Op::Cipher(cipher),
                    flags: cipher.flags(),
                });
            }
            if let Some(method) = drbg::Method::operation(class, name, descriptor) {
                return Some(Self { op: Op::Drbg(method), flags: if class == DrbgParameters || matches!(method, drbg::Method::Values | drbg::Method::ValueOf) { PUBLIC | STATIC } else { PUBLIC } });
            }
            if let Some(random) = random::Method::operation(class, name, descriptor) {
                return Some(Self {
                    op: Op::Random(random),
                    flags: random.flags(),
                });
            }
            if let Some(engine) = engine::Op::find(class, name, descriptor) {
                return Some(Self {
                    op: Op::Engine(engine),
                    flags: engine.flags(),
                });
            }
            if let Some(session) = session::Op::find(class, name, descriptor) {
                return Some(Self {
                    op: Op::Session(session),
                    flags: session.flags(),
                });
            }
            if let Some(sni) = sni::Op::find(class, name, descriptor) {
                return Some(Self {
                    op: Op::Sni(sni),
                    flags: sni.flags(),
                });
            }
            if let Some(matcher) = matcher::Op::find(class, name, descriptor) {
                return Some(Self {
                    op: Op::Matcher(matcher),
                    flags: matcher.flags(),
                });
            }
            if let Some(entry) = trust::key_entry::Method::operation(class, name, descriptor) {
                return Some(Self {
                    op: Op::KeyEntry(entry),
                    flags: entry.access(),
                });
            }
            if let Some(attribute) = pkcs12_attribute::Method::operation(class, name, descriptor) {
                return Some(Self {
                    op: Op::Pkcs12Attribute(attribute),
                    flags: PUBLIC,
                });
            }
            if let Some(trust) = trust::Op::find(class, name, descriptor) {
                return Some(Self {
                    op: Op::Trust(trust),
                    flags: trust.flags(),
                });
            }
            if let Some(method) =
                trust::password_protection::Operation::operation(class, name, descriptor)
            {
                return Some(Self {
                    op: Op::PasswordProtection(method),
                    flags: method.flags(),
                });
            }
            if let Some(method) = cert_path::Method::operation(class, name, descriptor) {
                return Some(Self {
                    op: Op::CertPath(method),
                    flags: method.access(),
                });
            }
            if let Some(method) = crl::Method::operation(class,name,descriptor) {
                return Some(Self{op:Op::Crl(method),flags:method.access()});
            }
            if let Some(method) = cert_store::Method::operation(class, name, descriptor) {
                return Some(Self {
                    op: Op::CertStore(method),
                    flags: method.access(),
                });
            }
            if let Some(method) = cert_selector::Method::operation(class, name, descriptor) {
                return Some(Self {
                    op: Op::CertSelector(method),
                    flags: method.access(),
                });
            }
            if let Some(method) = revoked::Method::operation(class, name, descriptor) {
                return Some(Self {
                    op: Op::Revoked(method),
                    flags: method.access(),
                });
            }
            if let Some(method) = cert_details::Method::operation(class, name, descriptor) {
                return Some(Self {
                    op: Op::CertDetails(method),
                    flags: method.access(),
                });
            }
            if let Some(method) = alternate_names::Method::operation(class, name, descriptor) {
                return Some(Self {
                    op: Op::AlternateNames(method),
                    flags: method.access(),
                });
            }
            if let Some(method) = anchor::Method::operation(class, name, descriptor) {
                return Some(Self {
                    op: Op::TrustAnchor(method),
                    flags: method.access(),
                });
            }
            if let Some(method) = pkix_parameters::Method::operation(class, name, descriptor) {
                return Some(Self {
                    op: Op::PkixParameters(method),
                    flags: method.access(),
                });
            }
            if let Some(method) = cert_text::Method::operation(class, name, descriptor) {
                return Some(Self {op: Op::CertText(method), flags: PUBLIC});
            }
            if let Some(method) = revocation::Method::operation(class, name, descriptor) {
                return Some(Self {
                    op: Op::Revocation(method),
                    flags: method.access(),
                });
            }
            if let Some(method) = pkix_error::Method::operation(class, name, descriptor) {
                return Some(Self {
                    op: Op::PkixError(method),
                    flags: method.access(),
                });
            }
            if let Some(method) = path_builder::Method::operation(class, name, descriptor) {
                return Some(Self {
                    op: Op::PathBuilder(method),
                    flags: method.access(class),
                });
            }
            if let Some(method) = validator::Method::operation(class, name, descriptor) {
                return Some(Self {
                    op: Op::Validator(method),
                    flags: method.access(class),
                });
            }
            if let Some(method) = policy_qualifier::Method::operation(class, name, descriptor) {
                return Some(Self {
                    op: Op::PolicyQualifier(method),
                    flags: method.access(),
                });
            }
            if let Some(method) = factory::Method::operation(class, name, descriptor) {
                return Some(Self {
                    op: Op::CertificateFactory(method),
                    flags: method.access(),
                });
            }
            if let Some(method) = rmi::Method::operation(class, name, descriptor) {
                return Some(Self {
                    op: Op::Rmi(method),
                    flags: method.flags(),
                });
            }
            if let Some(method) = socket_impl::Method::operation(class,name,descriptor) {
                return Some(Self { op: Op::SocketImplOp(method), flags: method.flags() });
            }
            let socket = socket::Op::find(class, name, descriptor)?;
            return Some(Self {
                op: Op::Socket(socket),
                flags: socket.flags(),
            });
        };
        if matches!(op, Op::TlsConstruct | Op::KeyRep(true)) {
            return Some(Self { op, flags: crate::java::classfile::PROTECTED });
        }
        let flags = PUBLIC
            | match op {
                Op::TlsOpen(_) if class == SslContext => STATIC,
                Op::TlsOpen(_) => STATIC | FINAL,
                Op::TlsInit | Op::TlsParameters(_) | Op::Algorithm if class == SslContext => FINAL,
                Op::TlsProvider | Op::KeyParameters => FINAL,
                Op::XmlFactory(_)
                | Op::TlsDefault
                | Op::TlsSetDefault => STATIC,
                Op::Abstract => ABSTRACT,
                Op::Length | Op::UpdateBuffer if class == MessageDigest => FINAL,
                Op::Algorithm
                | Op::Length
                | Op::InitMac(_)
                | Op::UpdateByte
                | Op::UpdateArray(_)
                | Op::UpdateBuffer
                | Op::Finish(_)
                | Op::FinishInto
                | Op::Reset
                    if class == Mac =>
                {
                    FINAL
                }
                _ => 0,
            };
        Some(Self { op, flags })
    }

    pub fn signatures(class: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(class)
            .chain(platform_spi::signatures(class))
            .chain(big_decimal::Op::operation_signatures(class))
            .chain(float16::Op::operation_signatures(class))
            .chain(digest::Op::operation_signatures(class))
            .chain(math_context::Op::operation_signatures(class))
            .chain(big_integer::Op::operation_signatures(class))
            .chain(cipher::Op::signatures(class))
            .chain(cipher_streams::Method::operation_signatures(class))
            .chain(random::Method::operation_signatures(class))
            .chain(drbg::Method::operation_signatures(class))
            .chain(jce::Op::signatures(class))
            .chain(jsse::Op::operation_signatures(class))
            .chain(cipher_specs::Op::operation_signatures(class))
            .chain(asymmetric_specs::Op::operation_signatures(class))
            .chain(interface_specs::Op::operation_signatures(class))
            .chain(security_interfaces::Op::operation_signatures(class))
            .chain(
                key_specs::Op::operation_signatures(class)
                    .filter(move |&(name, _)| !(class == SecretKeyFactory && name == "getInstance")),
            )
            .chain(signature::Op::signatures(class))
            .chain(xml_signature::Op::operation_signatures(class))
            .chain(xml_spec::Op::operation_signatures(class))
            .chain(engine::Op::operation_signatures(class))
            .chain(session::Op::operation_signatures(class))
            .chain(sni::Op::operation_signatures(class))
            .chain(matcher::Op::operation_signatures(class))
            .chain(trust::Op::operation_signatures(class))
            .chain(trust::entry_signatures(class))
            .chain(pkcs12_attribute::Method::operation_signatures(class))
            .chain(trust::password_signatures(class))
            .chain(cert_path::Method::operation_signatures(class))
            .chain(crl::Method::operation_signatures(class))
            .chain(cert_store::Method::operation_signatures(class))
            .chain(cert_selector::Method::operation_signatures(class))
            .chain(revoked::Method::operation_signatures(class))
            .chain(cert_details::Method::operation_signatures(class))
            .chain(alternate_names::Method::operation_signatures(class))
            .chain(anchor::Method::operation_signatures(class))
            .chain(pkix_parameters::Method::operation_signatures(class))
            .chain(pkix_error::Method::operation_signatures(class))
            .chain(revocation::Method::operation_signatures(class))
            .chain(cert_text::Method::operation_signatures(class))
            .chain(validator::Method::operation_signatures(class))
            .chain(path_builder::Method::operation_signatures(class))
            .chain(policy_qualifier::Method::operation_signatures(class))
            .chain(factory::Method::operation_signatures(class))
            .chain(rmi::Method::operation_signatures(class))
            .chain(socket_impl::Method::operation_signatures(class))
            .chain(socket::Op::operation_signatures(class))
    }

    pub fn since(self) -> u16 {
        match self.op {
            Op::Jsse(jsse::Op::HttpsSession) => 12,
            Op::Drbg(_) => 9,
            Op::Half(_) => 24,
            Op::Random(method) => method.since(),
            Op::KeyEntry(trust::key_entry::Method::StoreAttributes | trust::key_entry::Method::SpiAttributes) => 18,
            Op::KeyEntry(trust::key_entry::Method::SpiProbe) => 9,
            Op::KeyEntry(trust::key_entry::Method::FileOpen(_) | trust::key_entry::Method::FileBuilder(false)) => 9,
            Op::Socket(socket::Op::CustomInit(true)) => 12,
            Op::SocketImplOp(method) => method.since(),
            Op::Session(operation) => operation.since(),
            Op::PacketParameter(..) => 9,
            Op::ParameterArray(jca::PARAMETERS_SCHEMES) | Op::SetParameterArray(jca::PARAMETERS_SCHEMES) => 19,
            Op::ParameterArray(jca::PARAMETERS_GROUPS) | Op::SetParameterArray(jca::PARAMETERS_GROUPS) => 20,
            Op::SecurityInterfaces(operation) => operation.since(),
            Op::AsymmetricSpecs(method) => method.since(),
            Op::KeySpecs(key_specs::Op::DefaultParams | key_specs::Op::Bridge) => 25,
            Op::Jce(operation) => operation.since(),
            Op::BigInteger(operation) => operation.since(),
            Op::BigDecimal(big_decimal::Op::Context(crate::wasm::archive_runtime::big_decimal::SQRT)) => 9,
            Op::Engine(
                engine::Op::Selector(_) | engine::Op::ResultInit(true) | engine::Op::ResultSequence,
            )
            | Op::Socket(
                socket::Op::Selector(_)
                | socket::Op::GenericOption(_)
                | socket::Op::SupportedOptions,
            ) => 9,
            _ => 8,
        }
    }

    pub fn access(self, release: u16) -> u16 {
        if release == 8 && matches!(self.op, Op::Random(random::Method::SeedBytes)) {
            return self.flags | crate::java::classfile::SYNCHRONIZED;
        }
        self.flags
    }

    pub fn emit<R: Read + Seek>(
        self,
        class: u32,
        owner: Class,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let mut locals = Vec::new();
        let mac = owner == Mac;
        if matches!(owner, SslContext | TrustFactory | KeyFactory) {
            jsse_provider::dispatch(self.op, owner, class, linker, &mut code)?;
        }
        if owner == KeyStore {
            trust::store_spi::dispatch(self.op, class, linker, &mut code)?;
        }
        if owner == MessageDigest {
            digest::dispatch(self.op, class, linker, &mut code)?;
        }
        if owner == Mac {
            jce::spi::dispatch_mac(self.op, class, linker, &mut code)?;
        }
        if owner == SecretKeyFactory {
            jce::spi::dispatch_secret_key_factory(self.op, class, linker, &mut code)?;
        }
        match self.op {
            Op::DigestSpi(op) => locals.extend(op.emit(class, linker, &mut code)?),
            Op::BigDecimal(op) => locals.extend(op.emit(class, linker, &mut code)?),
            Op::Half(op) => locals.extend(op.emit(class, linker, &mut code)?),
            Op::MathContext(op) => locals.extend(op.emit(class, linker, &mut code)?),
            Op::BigInteger(op) => locals.extend(op.emit(class, owner, linker, &mut code)?),
            Op::Cipher(op) => locals.extend(op.emit(class, owner, linker, &mut code)?),
            Op::CipherStream(op) => locals.extend(op.emit(class, owner, linker, &mut code)?),
            Op::Random(op) => locals.extend(op.emit(class, linker, &mut code)?),
            Op::Drbg(op) => locals.extend(op.emit(class, linker, &mut code)?),
            Op::Jce(op) => locals.extend(op.emit(class, linker, &mut code)?),
            Op::PlatformSpi(name, desc) => platform_spi::forward(class, owner, name, desc, linker, &mut code)?,
            Op::Jsse(op) => locals.extend(op.emit(class, linker, &mut code)?),
            Op::CipherSpecs(op) => locals.extend(op.emit(class, owner, linker, &mut code)?),
            Op::InterfaceSpecs(op) => locals.extend(op.emit(class, owner, linker, &mut code)?),
            Op::SecurityInterfaces(op) => locals.extend(op.emit(class, owner, linker, &mut code)?),
            Op::AsymmetricSpecs(op) => locals.extend(op.emit(class, owner, linker, &mut code)?),
            Op::KeySpecs(op) => locals.extend(op.emit(class, owner, linker, &mut code)?),
            Op::Signature(op) => locals.extend(op.emit(class, owner, linker, &mut code)?),
            Op::XmlSpec(op) => locals.extend(op.emit(class, owner, linker, &mut code)?),
            Op::XmlSignature(op) => locals.extend(op.emit(class, owner, linker, &mut code)?),
            Op::Engine(op) => locals.extend(op.emit(class, owner, linker, &mut code)?),
            Op::Session(op) => locals.extend(op.emit(class, linker, &mut code)?),
            Op::Sni(op) => locals.extend(op.emit(class, linker, &mut code)?),
            Op::Matcher(op) => locals.extend(op.emit(class, linker, &mut code)?),
            Op::Trust(op) => locals.extend(op.emit(class, linker, &mut code)?),
            Op::KeyEntry(op) => locals.extend(op.emit(class, linker, &mut code)?),
            Op::Pkcs12Attribute(op) => locals.extend(op.emit(class, linker, &mut code)?),
            Op::PasswordProtection(op) => op.emit(class, linker, &mut code)?,
            Op::CertPath(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::Crl(method) => locals.extend(method.emit(class,linker,&mut code)?),
            Op::CertStore(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::CertSelector(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::Revoked(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::CertDetails(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::AlternateNames(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::TrustAnchor(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::PkixParameters(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::Revocation(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::CertText(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::PkixError(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::Validator(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::PathBuilder(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::PolicyQualifier(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::CertificateFactory(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::Rmi(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::SocketImplOp(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::Socket(op) => locals.extend(op.emit(class, owner, linker, &mut code)?),
            Op::Algorithm => field(class, 1, 0, &mut code),
            Op::Length => field(class, 2, 0, &mut code),
            Op::InitMac(with_parameters) => {
                let key = if with_parameters { 3 } else { 2 };
                locals.extend([PAYLOAD, PAYLOAD, ValType::I32]);
                if with_parameters {
                    code.extend([W::LocalGet(2), W::RefIsNull, W::I32Eqz]);
                    fail_if(Builtin::Crypto(InvalidParameters), linker, &mut code);
                }
                let secret_key = linker.classes.load_builtin(Builtin::Crypto(SecretKey));
                code.push(W::LocalGet(1));
                linker.type_test(secret_key, &mut code);
                code.push(W::I32Eqz);
                fail_if(Builtin::Crypto(InvalidKey), linker, &mut code);
                code.extend([
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        Builtin::Crypto(Key),
                        "getEncoded",
                        "()[B",
                        linker,
                    )?),
                    W::LocalSet(key),
                ]);
                nonnull_with(key, Builtin::Crypto(InvalidKey), linker, &mut code);
                native(class, &mut code);
                let bytes = linker.classes.load("[B")?;
                code.extend([
                    W::LocalGet(key),
                    cast(bytes),
                    W::Call(linker.import(Import::DigestInit)),
                ]);
                fail_if(Builtin::Crypto(InvalidKey), linker, &mut code);
                clone_array(bytes, key, key + 1, key + 2, false, &mut code);
                set_field(class, jce::spi::MAC_KEY_BYTES, [W::LocalGet(key + 1)], &mut code);
                set_field(class, jce::spi::MAC_DIRTY, [W::I32Const(0)], &mut code);
                set_field(class, 3, [W::I32Const(1)], &mut code);
            }
            Op::UpdateByte => {
                require_mac(mac, class, linker, &mut code);
                native(class, &mut code);
                code.extend([
                    W::RefNull(HeapType::Abstract {
                        shared: false,
                        ty: AbstractHeapType::Array,
                    }),
                    W::LocalGet(1),
                    W::I32Const(1),
                    W::Call(linker.import(Import::DigestUpdate)),
                ]);
                fail_if(Builtin::Crypto(ProviderException), linker, &mut code);
                if mac {
                    set_field(class, jce::spi::MAC_DIRTY, [W::I32Const(1)], &mut code);
                }
            }
            Op::UpdateArray(range) => {
                require_mac(mac, class, linker, &mut code);
                let bytes = linker.classes.load("[B")?;
                update(class, bytes, range, mac, false, linker, &mut code);
            }
            Op::UpdateBuffer => {
                require_mac(mac, class, linker, &mut code);
                nonnull(1, linker, &mut code);
                let buffer = Layout::load(linker)?;
                native(class, &mut code);
                buffer.positioned_contents(1, &mut code);
                buffer.remaining(1, &mut code);
                code.push(W::Call(linker.import(Import::DigestUpdate)));
                fail_if(Builtin::Crypto(ProviderException), linker, &mut code);
                buffer.set(1, nio::POSITION, &mut code, |code| {
                    buffer.get(1, nio::LIMIT, code);
                });
                if mac {
                    set_field(class, jce::spi::MAC_DIRTY, [W::I32Const(1)], &mut code);
                }
            }
            Op::Finish(with_input) => {
                require_mac(mac, class, linker, &mut code);
                let bytes = linker.classes.load("[B")?;
                if with_input {
                    update(class, bytes, false, mac, true, linker, &mut code);
                }
                let buffer = if with_input { 2 } else { 1 };
                locals.push(PAYLOAD);
                finish(class, bytes, buffer, linker, &mut code);
                if mac {
                    set_field(class, jce::spi::MAC_DIRTY, [W::I32Const(0)], &mut code);
                }
                code.push(W::LocalGet(buffer));
            }
            Op::FinishInto => {
                require_mac(mac, class, linker, &mut code);
                let bytes = linker.classes.load("[B")?;
                let (result, length) = if mac { (3, 4) } else { (4, 5) };
                locals.extend([PAYLOAD, ValType::I32]);
                nonnull_with(
                    1,
                    if mac {
                        Builtin::Crypto(ShortBuffer)
                    } else {
                        Builtin::IllegalArgumentException
                    },
                    linker,
                    &mut code,
                );
                field(class, 2, 0, &mut code);
                code.push(W::LocalSet(length));
                if !mac {
                    verify_range(
                        bytes,
                        2,
                        3,
                        Builtin::IllegalArgumentException,
                        linker,
                        &mut code,
                    );
                    code.extend([W::LocalGet(3), W::LocalGet(length), W::I32LtU]);
                    fail_if(Builtin::Crypto(DigestException), linker, &mut code);
                } else {
                    verify_range(
                        bytes,
                        2,
                        length,
                        Builtin::Crypto(ShortBuffer),
                        linker,
                        &mut code,
                    );
                }
                finish(class, bytes, result, linker, &mut code);
                if mac {
                    set_field(class, jce::spi::MAC_DIRTY, [W::I32Const(0)], &mut code);
                }
                code.extend([
                    W::LocalGet(1),
                    cast(bytes),
                    W::LocalGet(2),
                    W::LocalGet(result),
                    cast(bytes),
                    W::I32Const(0),
                    W::LocalGet(length),
                    copy(bytes),
                ]);
                if !mac {
                    code.push(W::LocalGet(length));
                }
            }
            Op::Reset => {
                native(class, &mut code);
                code.push(W::Call(linker.import(Import::DigestReset)));
                fail_if(Builtin::Crypto(ProviderException), linker, &mut code);
                if mac {
                    set_field(class, jce::spi::MAC_DIRTY, [W::I32Const(0)], &mut code);
                }
            }
            Op::KeyRep(read) => locals.extend(key_rep::emit(class,read,linker,&mut code)?),
            Op::KeyInit(range) => {
                let bytes = linker.classes.load("[B")?;
                let (algorithm, length, buffer) = if range { (4, 3, 5) } else { (2, 3, 4) };
                if !range {
                    locals.push(ValType::I32);
                }
                locals.push(PAYLOAD);
                nonnull_with(1, Builtin::IllegalArgumentException, linker, &mut code);
                nonnull_with(
                    algorithm,
                    Builtin::IllegalArgumentException,
                    linker,
                    &mut code,
                );
                array_length(1, bytes, &mut code);
                code.push(W::I32Eqz);
                fail_if(Builtin::IllegalArgumentException, linker, &mut code);
                if range {
                    digest_range(bytes, linker, &mut code);
                } else {
                    array_length(1, bytes, &mut code);
                    code.push(W::LocalSet(length));
                }
                code.extend([
                    W::LocalGet(length),
                    W::ArrayNewDefault(bytes),
                    W::LocalTee(buffer),
                    cast(bytes),
                    W::I32Const(0),
                    W::LocalGet(1),
                    cast(bytes),
                    if range {
                        W::LocalGet(2)
                    } else {
                        W::I32Const(0)
                    },
                    W::LocalGet(length),
                    copy(bytes),
                ]);
                set_field(class, 0, [W::LocalGet(buffer)], &mut code);
                set_field(class, 1, [W::LocalGet(algorithm)], &mut code);
            }
            Op::KeyBytes | Op::ParameterArray(_) => {
                let bytes = matches!(owner, SecretKeySpec | RawSecretKey);
                let index = match self.op {
                    Op::ParameterArray(index) => index,
                    _ => 0,
                };
                let array =
                    linker
                        .classes
                        .load(if bytes { "[B" } else { "[Ljava/lang/String;" })?;
                locals.extend([PAYLOAD, PAYLOAD, ValType::I32]);
                field(class, index as u32, 0, &mut code);
                code.push(W::LocalSet(1));
                clone_array(array, 1, 2, 3, !bytes, &mut code);
                if index == jca::PARAMETERS_APPLICATION_PROTOCOLS {
                    code.extend([
                        W::LocalGet(2),
                        W::RefIsNull,
                        W::If(BlockType::Empty),
                        W::I32Const(0),
                        W::ArrayNewDefault(array),
                        W::LocalSet(2),
                        W::End,
                    ]);
                }
                code.push(W::LocalGet(2));
            }
            Op::KeyFormat => code.push(literal("RAW", linker)),
            Op::Abstract => code.push(W::Unreachable),
            Op::XmlFactory(named) => {
                if named {
                    nonnull(0, linker, &mut code);
                    code.extend([
                        W::LocalGet(0),
                        literal("DOM", linker),
                        W::Call(linker.string_equals()),
                        W::I32Eqz,
                    ]);
                    fail_if(Builtin::Crypto(NoMechanism), linker, &mut code);
                }
                code.push(W::StructNew(instance(XmlFactoryImpl, linker)));
            }
            Op::Mechanism => code.push(literal("DOM", linker)),
            Op::XmlDigest => {
                locals.extend([ValType::I32, EXTERN]);
                nonnull(1, linker, &mut code);
                open_digest(1, 3, 4, jca::XML_DIGEST, linker, &mut code)?;
                code.extend([W::LocalGet(2), W::RefIsNull, W::I32Eqz]);
                fail_if(Builtin::Crypto(InvalidParameters), linker, &mut code);
                code.extend([
                    W::LocalGet(4),
                    W::LocalGet(1),
                    W::StructNew(instance(XmlDigest, linker)),
                ]);
            }
            Op::XmlParameters => code.push(W::RefNull(RefType::EQREF.heap_type)),
            Op::Feature => {
                nonnull(1, linker, &mut code);
                code.push(W::I32Const(0));
            }
            Op::TlsOpen(mode) => {
                locals.extend(jsse_provider::open(owner, mode, class, linker, &mut code)?);
            }
            Op::TlsConstruct => jsse_provider::construct(owner, class, &mut code),
            Op::TlsProvider => field(class, jsse_provider::provider_field(owner), 0, &mut code),
            Op::KeyParameters => {
                locals.extend(platform_spi::init_builder(class, linker, &mut code)?);
            }
            Op::TlsDefault => {
                let default = linker.ssl_default();
                let open = super::instant::static_call(
                    class, Builtin::Crypto(SslContext), "getInstance",
                    "(Ljava/lang/String;)Ljavax/net/ssl/SSLContext;", linker,
                )?;
                code.extend([
                    W::GlobalGet(default), W::RefIsNull, W::If(BlockType::Empty),
                    literal("Default", linker), W::Call(open), cast(class),
                    W::GlobalSet(default), W::End, W::GlobalGet(default),
                ]);
            }
            Op::TlsSetDefault => {
                nonnull(0, linker, &mut code);
                linker.publish_shared_object(0, &mut code);
                let default = linker.ssl_default();
                let class = instance(SslContext, linker);
                code.extend([W::LocalGet(0), cast(class), W::GlobalSet(default)]);
            }
            Op::TlsInit => {
                locals.extend(trust::initialize_context(class, linker, &mut code)?);
            }
            Op::TlsParameters(supported) => {
                locals.push(ValType::I32);
                native(class, &mut code);
                code.extend([
                    W::Call(linker.import(Import::TlsProtocols)),
                    W::LocalTee(1),
                    W::I32Eqz,
                ]);
                fail_if(Builtin::IllegalStateException, linker, &mut code);
                if supported {
                    code.extend([W::I32Const(jca::TLS_1_2 | jca::TLS_1_3), W::LocalSet(1)]);
                }
                engine::protocol_array(1, linker, &mut code)?;
                code.push(W::RefNull(RefType::EQREF.heap_type));
                engine::cipher_suites(
                    class,
                    if supported {
                        jca::CIPHERS_CONTEXT_SUPPORTED
                    } else {
                        jca::CIPHERS_CONTEXT_DEFAULT
                    },
                    linker,
                    &mut code,
                )?;
                code.extend([
                    W::RefNull(RefType::EQREF.heap_type),
                    W::I32Const(jca::CLIENT_AUTH_NONE),
                    W::RefNull(RefType::EQREF.heap_type),
                    W::RefNull(RefType::EQREF.heap_type),
                    W::I32Const(i32::from(default_cipher_order(linker))),
                    W::I32Const(DEFAULT_TLS_PACKET_SIZE),
                    W::I32Const(0),
                    W::RefNull(RefType::EQREF.heap_type),
                    W::RefNull(RefType::EQREF.heap_type),
                    W::RefNull(RefType::EQREF.heap_type),
                    W::StructNew(instance(SslParameters, linker)),
                ]);
            }
            Op::PacketParameter(index, set) => {
                if set {
                    if index == jca::PARAMETERS_PACKET_SIZE {
                        code.extend([
                            W::LocalGet(1),
                            W::I32Const(0),
                            W::I32LtS,
                            W::If(BlockType::Empty),
                        ]);
                        exceptions::throw_new_with_message(
                            linker.exception(Builtin::IllegalArgumentException),
                            literal("The maximum packet size cannot be negative", linker),
                            &mut code,
                        );
                        code.push(W::End);
                    }
                    set_field(class, index as u32, [W::LocalGet(1)], &mut code);
                } else {
                    field(class, index as u32, 0, &mut code);
                }
            }
            Op::ParametersInit(args) => {
                set_field(
                    class,
                    jca::PARAMETERS_RETRANSMISSIONS as u32,
                    [W::I32Const(1)],
                    &mut code,
                );
                if args != 0 {
                    let array = linker.classes.load("[Ljava/lang/String;")?;
                    let buffer = u32::from(args) + 1;
                    let length = buffer + 1;
                    locals.extend([PAYLOAD, ValType::I32]);
                    clone_array(array, 1, buffer, length, true, &mut code);
                    set_field(
                        class,
                        jca::PARAMETERS_CIPHERS as u32,
                        [W::LocalGet(buffer)],
                        &mut code,
                    );
                    if args == 2 {
                        code.extend([W::RefNull(RefType::EQREF.heap_type), W::LocalSet(buffer)]);
                        clone_array(array, 2, buffer, length, true, &mut code);
                        set_field(
                            class,
                            jca::PARAMETERS_PROTOCOLS as u32,
                            [W::LocalGet(buffer)],
                            &mut code,
                        );
                    }
                }
            }
            Op::Endpoint => field(class, 1, 0, &mut code),
            Op::SetEndpoint => set_field(class, 1, [W::LocalGet(1)], &mut code),
            Op::ParameterCipherOrder(set) => {
                let index = jca::PARAMETERS_CIPHER_ORDER as u32;
                if set {
                    set_field(class, index, [W::LocalGet(1)], &mut code);
                } else {
                    field(class, index, 0, &mut code);
                }
            }
            Op::Constraints(set) => {
                let index = jca::PARAMETERS_CONSTRAINTS as u32;
                if set {
                    set_field(class, index, [W::LocalGet(1)], &mut code);
                } else {
                    field(class, index, 0, &mut code);
                }
            }
            Op::SetParameterArray(index) => {
                locals.extend([PAYLOAD, ValType::I32]);
                let array = linker.classes.load("[Ljava/lang/String;")?;
                let application = index == jca::PARAMETERS_APPLICATION_PROTOCOLS;
                if application {
                    nonnull_with(1, Builtin::IllegalArgumentException, linker, &mut code);
                }
                clone_array(array, 1, 2, 3, !application, &mut code);
                if application {
                    locals.extend([ValType::I32, PAYLOAD]);
                    validate_application_protocols(array, linker, &mut code)?;
                } else if matches!(index, jca::PARAMETERS_SCHEMES | jca::PARAMETERS_GROUPS) {
                    locals.extend([ValType::I32, PAYLOAD, PAYLOAD]);
                    validate_tls_names(array, index == jca::PARAMETERS_GROUPS, class, linker, &mut code)?;
                }
                set_field(class, index as u32, [W::LocalGet(2)], &mut code);
            }
            Op::ParameterClientAuth(mode, setter) => {
                let index = jca::PARAMETERS_CLIENT_AUTH as u32;
                if setter {
                    set_field(
                        class,
                        index,
                        [
                            W::I32Const(mode),
                            W::I32Const(jca::CLIENT_AUTH_NONE),
                            W::LocalGet(1),
                            W::Select,
                        ],
                        &mut code,
                    );
                } else {
                    field(class, index, 0, &mut code);
                    code.extend([W::I32Const(mode), W::I32Eq]);
                }
            }
        }
        if owner == MessageDigest {
            digest::progress(self.op, class, &mut code);
        }
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

fn instance<R: Read + Seek>(class: Class, linker: &mut Linker<R>) -> u32 {
    linker.builtin_instance(Builtin::Crypto(class))
}

// JSSE's default stream TLS record limit. A fresh SSLParameters instead
// starts with zero (let the provider choose) and retransmissions enabled.
const DEFAULT_TLS_PACKET_SIZE: i32 = 16_709;

fn copy_packet_parameters(class: u32, offset: u32, params: u32, code: &mut Vec<W<'static>>) {
    for (slot, source) in [
        (offset, jca::PARAMETERS_PACKET_SIZE),
        (offset + 1, jca::PARAMETERS_RETRANSMISSIONS),
    ] {
        code.extend([W::LocalGet(0), cast(class)]);
        field(params, source as u32, 1, code);
        code.push(W::StructSet {
            struct_type_index: class,
            field_index: slot,
        });
    }
}

fn literal<R: Read + Seek>(value: &str, linker: &mut Linker<R>) -> W<'static> {
    W::Call(
        linker
            .string_literal(&value.encode_utf16().collect::<Vec<_>>())
            .1,
    )
}

fn cast(class: u32) -> W<'static> {
    W::RefCastNonNull(HeapType::Concrete(class))
}

fn fail_if<R: Read + Seek>(error: Builtin, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.push(W::If(BlockType::Empty));
    throw(error, linker, code);
    code.push(W::End);
}

fn native(class: u32, code: &mut Vec<W<'static>>) {
    field(class, 0, 0, code);
    code.push(W::RefAsNonNull);
}

fn set_field(
    class: u32,
    index: u32,
    value: impl IntoIterator<Item = W<'static>>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([W::LocalGet(0), cast(class)]);
    code.extend(value);
    code.push(W::StructSet {
        struct_type_index: class,
        field_index: index,
    });
}

fn text<R: Read + Seek>(
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend(standard::text(
        local,
        linker.runtime_string(),
        linker.classes.load("[C")?,
    ));
    Ok(())
}

fn open_digest<R: Read + Seek>(
    algorithm: u32,
    length: u32,
    handle: u32,
    family: i32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.push(W::I32Const(family));
    text(algorithm, linker, code)?;
    code.extend([
        W::Call(linker.import(Import::DigestOpen)),
        W::LocalSet(handle),
        W::LocalSet(length),
    ]);
    nonnull_with(handle, Builtin::Crypto(NoAlgorithm), linker, code);
    Ok(())
}

fn default_cipher_order<R: Read + Seek>(linker: &Linker<R>) -> bool {
    linker.classes.target_release() >= 11
}

fn require_mac<R: Read + Seek>(
    mac: bool,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    if mac {
        field(class, 3, 0, code);
        code.push(W::I32Eqz);
        fail_if(Builtin::IllegalStateException, linker, code);
    }
}

fn update<R: Read + Seek>(
    class: u32,
    bytes: u32,
    range: bool,
    mac: bool,
    finalizing: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    if mac {
        code.extend([W::LocalGet(1), W::RefIsNull, W::If(BlockType::Empty)]);
        if !finalizing {
            code.push(W::Return);
        }
        code.push(W::Else);
    } else {
        nonnull_with(
            1,
            if range {
                Builtin::IllegalArgumentException
            } else {
                Builtin::NullPointerException
            },
            linker,
            code,
        );
    }
    if range {
        if mac {
            verify_range(bytes, 2, 3, Builtin::IllegalArgumentException, linker, code);
        } else {
            digest_range(bytes, linker, code);
        }
    }
    native(class, code);
    code.extend([W::LocalGet(1), cast(bytes)]);
    if range {
        code.extend([W::LocalGet(2), W::LocalGet(3)]);
    } else {
        code.push(W::I32Const(0));
        array_length(1, bytes, code);
    }
    code.push(W::Call(linker.import(Import::DigestUpdate)));
    fail_if(Builtin::Crypto(ProviderException), linker, code);
    if mac {
        if !finalizing {
            set_field(class, jce::spi::MAC_DIRTY, [W::I32Const(1)], code);
        }
        code.push(W::End);
    }
}

fn finish<R: Read + Seek>(
    class: u32,
    bytes: u32,
    output: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    native(class, code);
    code.extend([
        W::I32Const(0),
        W::ArrayNewDefault(bytes),
        W::Call(linker.import(Import::DigestFinish)),
        W::LocalSet(output),
    ]);
    fail_if(Builtin::Crypto(ProviderException), linker, code);
}

fn array_length(local: u32, array: u32, code: &mut Vec<W<'static>>) {
    code.extend([W::LocalGet(local), cast(array), W::ArrayLen]);
}

fn verify_range<R: Read + Seek>(
    array: u32,
    start: u32,
    count: u32,
    error: Builtin,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    array_length(1, array, code);
    code.extend([W::LocalGet(start), W::I32LtU]);
    fail_if(error, linker, code);
    array_length(1, array, code);
    code.extend([W::LocalGet(start), W::I32Sub, W::LocalGet(count), W::I32LtU]);
    fail_if(error, linker, code);
}

fn digest_range<R: Read + Seek>(array: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(2),
        W::LocalGet(3),
        W::I32Or,
        W::I32Const(0),
        W::I32LtS,
    ]);
    fail_if(Builtin::ArrayIndexOutOfBoundsException, linker, code);
    verify_range(array, 2, 3, Builtin::IllegalArgumentException, linker, code);
}

fn copy(array: u32) -> W<'static> {
    W::ArrayCopy {
        array_type_index_dst: array,
        array_type_index_src: array,
    }
}

pub(super) fn clone_array(
    array: u32,
    source: u32,
    target: u32,
    length: u32,
    nullable: bool,
    code: &mut Vec<W<'static>>,
) {
    if nullable {
        code.extend([
            W::LocalGet(source),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
    }
    array_length(source, array, code);
    code.extend([
        W::LocalTee(length),
        W::ArrayNewDefault(array),
        W::LocalTee(target),
        cast(array),
        W::I32Const(0),
        W::LocalGet(source),
        cast(array),
        W::I32Const(0),
        W::LocalGet(length),
        copy(array),
    ]);
    if nullable {
        code.push(W::End);
    }
}

fn validate_application_protocols<R: Read + Seek>(
    array: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    const VALUES: u32 = 2;
    const LENGTH: u32 = 3;
    const INDEX: u32 = 4;
    const PROTOCOL: u32 = 5;
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(LENGTH),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(VALUES),
        cast(array),
        W::LocalGet(INDEX),
        W::ArrayGet(array),
        W::LocalSet(PROTOCOL),
    ]);
    nonnull_with(PROTOCOL, Builtin::IllegalArgumentException, linker, code);
    text(PROTOCOL, linker, code)?;
    code.extend([W::ArrayLen, W::I32Eqz]);
    fail_if(Builtin::IllegalArgumentException, linker, code);
    code.extend([
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
    ]);
    Ok(())
}

// The three additional settings follow the existing fields. Arrays may be
// shared here because SSLParameters clones on input and output.
const ENGINE_SECURITY: u32 = 18;
const SOCKET_SECURITY: u32 = 18;
const SERVER_SECURITY: u32 = 9;

fn security_fields(class: u32, offset: u32, code: &mut Vec<W<'static>>) {
    for i in 0..3 {
        field(class, offset + i, 0, code);
    }
}

fn copy_security_parameters(class: u32, offset: u32, params: u32, code: &mut Vec<W<'static>>) {
    for (i, source) in [jca::PARAMETERS_CONSTRAINTS, jca::PARAMETERS_SCHEMES, jca::PARAMETERS_GROUPS].into_iter().enumerate() {
        // A null named group list restores provider defaults. For constraints
        // and signature schemes, null leaves earlier selections untouched.
        if source != jca::PARAMETERS_GROUPS {
            field(params, source as u32, 1, code);
            code.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
        }
        code.extend([W::LocalGet(0), cast(class)]);
        field(params, source as u32, 1, code);
        code.push(W::StructSet { struct_type_index: class, field_index: offset + i as u32 });
        if source != jca::PARAMETERS_GROUPS { code.push(W::End); }
    }
}

fn validate_tls_names<R: Read + Seek>(
    array: u32, groups: bool, class: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>,
) -> Result<()> {
    use super::collections::{self,Class as Collection};
    use W::*;
    let set = Builtin::Collections(Collection::HashSet);
    let empty = BlockType::Empty;
    if groups {
        let (ty, ctor) = collections::constructor(class, set, "()V", linker)?;
        code.extend([StructNewDefault(ty), LocalTee(6), Call(ctor)]);
    }
    // Validate the private copy before publishing it. clone_array leaves
    // length at zero for null, so both null and empty arrays are accepted.
    code.extend([Block(empty), Loop(empty), LocalGet(4), LocalGet(3), I32GeU, BrIf(1),
        LocalGet(2), cast(array), LocalGet(4), ArrayGet(array), LocalTee(5), RefIsNull,
        If(BlockType::Result(ValType::I32)), I32Const(1), Else, LocalGet(5),
        Call(virtual_call(Builtin::String, "isBlank", "()Z", linker)?), End, If(empty)]);
    let message = if groups { "An element of namedGroups is null or blank" }
        else { "An element of signatureSchemes is null or blank" };
    exceptions::throw_new_with_message(linker.exception(Builtin::IllegalArgumentException), literal(message, linker), code);
    code.push(End);
    if groups {
        code.extend([LocalGet(6), LocalGet(5), Call(virtual_call(set, "add", "(Ljava/lang/Object;)Z", linker)?),
            I32Eqz, If(empty)]);
        exceptions::throw_new_with_detail(linker.exception(Builtin::IllegalArgumentException),
            [literal("Duplicate element of namedGroups: ", linker), LocalGet(5), Call(linker.concatenate_strings(2))], code);
        code.push(End);
    }
    code.extend([LocalGet(4), I32Const(1), I32Add, LocalSet(4), Br(0), End, End]);
    Ok(())
}
