//! JAAS callbacks and SASL client mechanism selection.
mod api;
pub(super) mod authentication;
mod callbacks;
mod client;
mod factory;
use super::{
    Body, collections, concat, crypto,
    documents::{cast, field, nonnull, throw, virtual_call},
    exceptions::{self, Builtin, PAYLOAD},
    link::Linker,
};
use crate::java::classfile::{ABSTRACT, FINAL, INTERFACE, MethodRef, PUBLIC, STATIC};
use crate::wasm::bytecode::NIL;
use Class::*;
use anyhow::Result;
use std::io::{Read, Seek};
use wasm_encoder::{BlockType, Instruction as W, ValType};
const INT: ValType = ValType::I32;
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Class {
    AuthStatus,
    AuthException,
    ClientAuth,
    ServerAuth,
    ClientAuthModule,
    ServerAuthModule,
    AuthConfigFactory,
    RegistrationContext,
    AuthConfig,
    AuthConfigProvider,
    ClientAuthConfig,
    ServerAuthConfig,
    ClientAuthContext,
    ServerAuthContext,
    MessagePolicy,
    TargetPolicy,
    PolicyTarget,
    ProtectionPolicy,
    PrivateKeyCallback,
    PrivateKeyRequest,
    PrivateAliasRequest,
    SecretKeyCallback,
    SecretKeyRequest,
    SecretAliasRequest,
    DigestRequest,
    SubjectKeyIDRequest,
    IssuerSerialNumRequest,
    CertStoreCallback,
    TrustStoreCallback,
    MessageInfo,
    RegistrationListener,
    CallerPrincipalCallback,
    GroupPrincipalCallback,
    PasswordValidationCallback,
    CallbackHandler,
    UnsupportedCallbackException,
    NameCallback,
    LanguageCallback,
    ChoiceCallback,
    TextInputCallback,
    PasswordCallback,
    ConfirmationCallback,
    TextOutputCallback,
    Callback,
    SaslClient,
    RealmCallback,
    AuthenticationException,
    SaslServerFactory,
    SaslException,
    SaslClientFactory,
    SaslServer,
    RealmChoiceCallback,
    Sasl,
    AuthorizeCallback,
    ClientImpl,
    FactoryImpl,
    ServerImpl,
    ServerFactoryImpl,
    AuthFactoryImpl,
    AuthRegistration,
    AuthWatch,
    ModuleProvider,
    ModuleConfig,
    ModuleContext,
    SenderPolicy,
}
impl Class {
    pub(super) const ALL: &[Self] = &[
        AuthStatus,
        AuthException,
        ClientAuth,
        ServerAuth,
        ClientAuthModule,
        ServerAuthModule,
        AuthConfigFactory,
        RegistrationContext,
        AuthConfig,
        AuthConfigProvider,
        ClientAuthConfig,
        ServerAuthConfig,
        ClientAuthContext,
        ServerAuthContext,
        MessagePolicy,
        TargetPolicy,
        PolicyTarget,
        ProtectionPolicy,
        PrivateKeyCallback,
        PrivateKeyRequest,
        PrivateAliasRequest,
        SecretKeyCallback,
        SecretKeyRequest,
        SecretAliasRequest,
        DigestRequest,
        SubjectKeyIDRequest,
        IssuerSerialNumRequest,
        CertStoreCallback,
        TrustStoreCallback,
        MessageInfo,
        RegistrationListener,
        CallerPrincipalCallback,
        GroupPrincipalCallback,
        PasswordValidationCallback,
        CallbackHandler,
        UnsupportedCallbackException,
        NameCallback,
        LanguageCallback,
        ChoiceCallback,
        TextInputCallback,
        PasswordCallback,
        ConfirmationCallback,
        TextOutputCallback,
        Callback,
        SaslClient,
        RealmCallback,
        AuthenticationException,
        SaslServerFactory,
        SaslException,
        SaslClientFactory,
        SaslServer,
        RealmChoiceCallback,
        Sasl,
        AuthorizeCallback,
        ClientImpl,
        FactoryImpl,
        ServerImpl,
        ServerFactoryImpl,
        AuthFactoryImpl,
        AuthRegistration,
        AuthWatch,
        ModuleProvider,
        ModuleConfig,
        ModuleContext,
        SenderPolicy,
    ];
    pub(super) fn name(self) -> &'static str {
        match self {
            ModuleProvider => "unjw/internal/ServerModuleProvider",
            ModuleConfig => "unjw/internal/ServerModuleConfig",
            ModuleContext => "unjw/internal/ServerModuleContext",
            SenderPolicy => "unjw/internal/SenderPolicy",
            AuthFactoryImpl => "unjw/internal/AuthConfigFactory",
            AuthRegistration => "unjw/internal/AuthRegistration",
            AuthWatch => "unjw/internal/AuthWatch",
            AuthStatus => "jakarta/security/auth/message/AuthStatus",
            AuthException => "jakarta/security/auth/message/AuthException",
            ClientAuth => "jakarta/security/auth/message/ClientAuth",
            ServerAuth => "jakarta/security/auth/message/ServerAuth",
            ClientAuthModule => "jakarta/security/auth/message/module/ClientAuthModule",
            ServerAuthModule => "jakarta/security/auth/message/module/ServerAuthModule",
            AuthConfigFactory => "jakarta/security/auth/message/config/AuthConfigFactory",
            RegistrationContext => {
                "jakarta/security/auth/message/config/AuthConfigFactory$RegistrationContext"
            }
            AuthConfig => "jakarta/security/auth/message/config/AuthConfig",
            AuthConfigProvider => "jakarta/security/auth/message/config/AuthConfigProvider",
            ClientAuthConfig => "jakarta/security/auth/message/config/ClientAuthConfig",
            ServerAuthConfig => "jakarta/security/auth/message/config/ServerAuthConfig",
            ClientAuthContext => "jakarta/security/auth/message/config/ClientAuthContext",
            ServerAuthContext => "jakarta/security/auth/message/config/ServerAuthContext",
            MessagePolicy => "jakarta/security/auth/message/MessagePolicy",
            TargetPolicy => "jakarta/security/auth/message/MessagePolicy$TargetPolicy",
            PolicyTarget => "jakarta/security/auth/message/MessagePolicy$Target",
            ProtectionPolicy => "jakarta/security/auth/message/MessagePolicy$ProtectionPolicy",
            PrivateKeyCallback => "jakarta/security/auth/message/callback/PrivateKeyCallback",
            PrivateKeyRequest => {
                "jakarta/security/auth/message/callback/PrivateKeyCallback$Request"
            }
            PrivateAliasRequest => {
                "jakarta/security/auth/message/callback/PrivateKeyCallback$AliasRequest"
            }
            SecretKeyCallback => "jakarta/security/auth/message/callback/SecretKeyCallback",
            SecretKeyRequest => "jakarta/security/auth/message/callback/SecretKeyCallback$Request",
            SecretAliasRequest => {
                "jakarta/security/auth/message/callback/SecretKeyCallback$AliasRequest"
            }
            DigestRequest => {
                "jakarta/security/auth/message/callback/PrivateKeyCallback$DigestRequest"
            }
            SubjectKeyIDRequest => {
                "jakarta/security/auth/message/callback/PrivateKeyCallback$SubjectKeyIDRequest"
            }
            IssuerSerialNumRequest => {
                "jakarta/security/auth/message/callback/PrivateKeyCallback$IssuerSerialNumRequest"
            }
            CertStoreCallback => "jakarta/security/auth/message/callback/CertStoreCallback",
            TrustStoreCallback => "jakarta/security/auth/message/callback/TrustStoreCallback",
            MessageInfo => "jakarta/security/auth/message/MessageInfo",
            RegistrationListener => "jakarta/security/auth/message/config/RegistrationListener",
            CallerPrincipalCallback => {
                "jakarta/security/auth/message/callback/CallerPrincipalCallback"
            }
            GroupPrincipalCallback => {
                "jakarta/security/auth/message/callback/GroupPrincipalCallback"
            }
            PasswordValidationCallback => {
                "jakarta/security/auth/message/callback/PasswordValidationCallback"
            }
            CallbackHandler => "javax/security/auth/callback/CallbackHandler",
            UnsupportedCallbackException => {
                "javax/security/auth/callback/UnsupportedCallbackException"
            }
            NameCallback => "javax/security/auth/callback/NameCallback",
            LanguageCallback => "javax/security/auth/callback/LanguageCallback",
            ChoiceCallback => "javax/security/auth/callback/ChoiceCallback",
            TextInputCallback => "javax/security/auth/callback/TextInputCallback",
            PasswordCallback => "javax/security/auth/callback/PasswordCallback",
            ConfirmationCallback => "javax/security/auth/callback/ConfirmationCallback",
            TextOutputCallback => "javax/security/auth/callback/TextOutputCallback",
            Callback => "javax/security/auth/callback/Callback",
            SaslClient => "javax/security/sasl/SaslClient",
            RealmCallback => "javax/security/sasl/RealmCallback",
            AuthenticationException => "javax/security/sasl/AuthenticationException",
            SaslServerFactory => "javax/security/sasl/SaslServerFactory",
            SaslException => "javax/security/sasl/SaslException",
            SaslClientFactory => "javax/security/sasl/SaslClientFactory",
            SaslServer => "javax/security/sasl/SaslServer",
            RealmChoiceCallback => "javax/security/sasl/RealmChoiceCallback",
            Sasl => "javax/security/sasl/Sasl",
            AuthorizeCallback => "javax/security/sasl/AuthorizeCallback",
            ClientImpl => "unjw/internal/SaslClient",
            FactoryImpl => "unjw/internal/SaslClientFactory",
            ServerImpl => "unjw/internal/SaslServer",
            ServerFactoryImpl => "unjw/internal/SaslServerFactory",
        }
    }
    pub(super) fn access(self) -> u16 {
        match self {
            AuthFactoryImpl => PUBLIC | FINAL,
            AuthWatch | AuthRegistration | ModuleProvider | ModuleConfig | ModuleContext
            | SenderPolicy => FINAL,
            AuthConfigFactory => PUBLIC | ABSTRACT,
            RegistrationContext | ClientAuth | ServerAuth | ClientAuthModule | ServerAuthModule
            | AuthConfig | AuthConfigProvider | ClientAuthConfig | ServerAuthConfig
            | ClientAuthContext | ServerAuthContext | ProtectionPolicy | PolicyTarget
            | PrivateKeyRequest | SecretKeyRequest | MessageInfo | RegistrationListener
            | Callback | CallbackHandler | SaslClient | SaslServer | SaslClientFactory
            | SaslServerFactory => PUBLIC | INTERFACE | ABSTRACT,
            ClientImpl | FactoryImpl | ServerImpl | ServerFactoryImpl => FINAL,
            _ => PUBLIC,
        }
    }
    pub(super) fn parent(self) -> Builtin {
        match self {
            AuthFactoryImpl => Builtin::Sasl(AuthConfigFactory),
            AuthException => Builtin::Login(super::login::Class::LoginException),
            RealmCallback => Builtin::Sasl(TextInputCallback),
            RealmChoiceCallback => Builtin::Sasl(ChoiceCallback),
            UnsupportedCallbackException => Builtin::Exception,
            SaslException => Builtin::IOException,
            AuthenticationException => Builtin::Sasl(SaslException),
            _ => Builtin::Object,
        }
    }
    pub(super) fn interfaces(self) -> &'static [Builtin] {
        match self {
            AuthRegistration => &[Builtin::Sasl(RegistrationContext)],
            ModuleProvider => &[Builtin::Sasl(AuthConfigProvider)],
            ModuleConfig => &[Builtin::Sasl(ServerAuthConfig)],
            ModuleContext => &[Builtin::Sasl(ServerAuthContext)],
            SenderPolicy => &[Builtin::Sasl(ProtectionPolicy)],
            ClientAuthModule | ClientAuthContext => &[Builtin::Sasl(ClientAuth)],
            ServerAuthModule | ServerAuthContext => &[Builtin::Sasl(ServerAuth)],
            ClientAuthConfig | ServerAuthConfig => &[Builtin::Sasl(AuthConfig)],
            PrivateAliasRequest | DigestRequest | SubjectKeyIDRequest | IssuerSerialNumRequest => {
                &[Builtin::Sasl(PrivateKeyRequest)]
            }
            SecretAliasRequest => &[Builtin::Sasl(SecretKeyRequest)],
            PrivateKeyCallback
            | SecretKeyCallback
            | CertStoreCallback
            | TrustStoreCallback
            | CallerPrincipalCallback
            | GroupPrincipalCallback
            | PasswordValidationCallback => &[Builtin::Sasl(Callback)],
            AuthorizeCallback | ChoiceCallback | ConfirmationCallback | LanguageCallback
            | NameCallback | PasswordCallback | TextInputCallback | TextOutputCallback => {
                &[Builtin::Sasl(Callback), Builtin::Serializable]
            }
            ServerImpl => &[Builtin::Sasl(SaslServer)],
            ServerFactoryImpl => &[Builtin::Sasl(SaslServerFactory)],
            ClientImpl => &[Builtin::Sasl(SaslClient)],
            FactoryImpl => &[Builtin::Sasl(SaslClientFactory)],
            _ => &[],
        }
    }
    pub(super) fn since(self) -> u16 {
        8
    }
    pub(super) fn fields(self) -> &'static [ValType] {
        match self {
            AuthFactoryImpl => &[PAYLOAD, PAYLOAD, ValType::I64],
            AuthRegistration => &[PAYLOAD; 6],
            AuthWatch => &[PAYLOAD; 5],
            ModuleProvider => &[PAYLOAD; 3],
            ModuleConfig => &[PAYLOAD; 4],
            ModuleContext => &[PAYLOAD],
            AuthStatus => &[PAYLOAD],
            MessagePolicy => &[PAYLOAD, INT],
            TargetPolicy | DigestRequest | IssuerSerialNumRequest | SecretKeyCallback => {
                &[PAYLOAD; 2]
            }
            SubjectKeyIDRequest | PrivateAliasRequest | SecretAliasRequest | CertStoreCallback
            | TrustStoreCallback => &[PAYLOAD],
            PrivateKeyCallback | CallerPrincipalCallback => &[PAYLOAD; 3],
            GroupPrincipalCallback => &[PAYLOAD; 2],
            PasswordValidationCallback => &[PAYLOAD, PAYLOAD, PAYLOAD, INT],
            NameCallback | TextInputCallback => &[PAYLOAD; 3],
            LanguageCallback | UnsupportedCallbackException => &[PAYLOAD],
            PasswordCallback => &[PAYLOAD, INT, PAYLOAD],
            ChoiceCallback => &[PAYLOAD, PAYLOAD, INT, INT, PAYLOAD],
            ConfirmationCallback => &[PAYLOAD, INT, INT, PAYLOAD, INT, INT],
            AuthorizeCallback => &[PAYLOAD, PAYLOAD, INT, PAYLOAD],
            TextOutputCallback => &[INT, PAYLOAD],
            ServerImpl | ClientImpl => &[PAYLOAD, PAYLOAD, PAYLOAD, INT, INT],
            _ => &[],
        }
    }
}
#[derive(Clone, Copy)]
pub(super) struct Method {
    owner: Class,
    name: &'static str,
    desc: &'static str,
}
impl Method {
    pub(super) fn signatures(owner: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        api::entries(owner)
            .iter()
            .chain(if owner == ModuleConfig {
                api::entries(AuthConfig)
            } else {
                &[]
            })
            .copied()
            .filter(move |(name, _)| {
                owner != AuthFactoryImpl || !matches!(*name, "getFactory" | "setFactory")
            })
    }
    pub(super) fn find(owner: Class, name: &str, desc: &str) -> Option<Self> {
        let (name, desc) = Self::signatures(owner).find(|&(n, d)| (n, d) == (name, desc))?;
        Some(Self { owner, name, desc })
    }
    pub(super) fn access(self) -> u16 {
        PUBLIC
            | if self.owner == AuthConfigFactory {
                match self.name {
                    "getFactory" | "setFactory" => STATIC | crate::java::classfile::SYNCHRONIZED,
                    "<init>" => 0,
                    _ => ABSTRACT,
                }
            } else if self.owner == AuthFactoryImpl && self.name != "<init>" {
                crate::java::classfile::SYNCHRONIZED
            } else if self.owner == Sasl {
                STATIC
            } else if matches!(
                (self.owner, self.name),
                (ClientAuth, "validateResponse" | "cleanSubject")
                    | (ServerAuth, "secureResponse" | "cleanSubject")
            ) {
                0
            } else if self.owner.access() & INTERFACE != 0 {
                ABSTRACT
            } else {
                0
            }
    }
    pub(super) fn since(self) -> u16 {
        8
    }
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let c = &mut code;
        let locals = if self.access() & ABSTRACT != 0 {
            c.push(W::Unreachable);
            vec![]
        } else {
            match self.owner {
                Sasl | ClientImpl | FactoryImpl | ServerImpl | ServerFactoryImpl => {
                    client::emit(self, class, l, c)?
                }
                AuthFactoryImpl | AuthRegistration => factory::registry::emit(self, class, l, c)?,
                ModuleProvider | ModuleConfig | ModuleContext | SenderPolicy => {
                    factory::module::emit(self, class, l, c)?
                }
                AuthConfigFactory => factory::emit(self, class, l, c)?,
                AuthStatus
                | AuthException
                | ClientAuth
                | ServerAuth
                | MessagePolicy
                | TargetPolicy
                | PrivateAliasRequest
                | SecretAliasRequest
                | DigestRequest
                | SubjectKeyIDRequest
                | IssuerSerialNumRequest
                | PrivateKeyCallback
                | SecretKeyCallback
                | CertStoreCallback
                | TrustStoreCallback => authentication::emit(self, class, l, c),
                _ => callbacks::emit(self, class, l, c)?,
            }
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

fn literal<R: Read + Seek>(s: &str, l: &mut Linker<R>) -> W<'static> {
    W::Call(concat::word(s, l))
}
fn ty<R: Read + Seek>(kind: Class, l: &mut Linker<R>) -> u32 {
    l.builtin_instance(Builtin::Sasl(kind))
}
fn set(class: u32, index: u32, local: u32, c: &mut Vec<W<'static>>) {
    c.extend([
        W::LocalGet(0),
        cast(class),
        W::LocalGet(local),
        store(class, index),
    ]);
}
fn store(class: u32, index: u32) -> W<'static> {
    W::StructSet {
        struct_type_index: class,
        field_index: index,
    }
}

pub(crate) fn method_exceptions(owner: &str, name: &str) -> Option<&'static [&'static str]> {
    match (owner, name) {
        (
            "jakarta/security/auth/message/ClientAuth" | "jakarta/security/auth/message/ServerAuth",
            _,
        )
        | (
            "jakarta/security/auth/message/module/ClientAuthModule"
            | "jakarta/security/auth/message/module/ServerAuthModule",
            "initialize",
        )
        | (
            "jakarta/security/auth/message/config/ClientAuthConfig"
            | "jakarta/security/auth/message/config/ServerAuthConfig",
            "getAuthContext",
        )
        | (
            "jakarta/security/auth/message/config/AuthConfigProvider",
            "getClientAuthConfig" | "getServerAuthConfig",
        ) => Some(&["jakarta/security/auth/message/AuthException"]),
        ("javax/security/auth/callback/CallbackHandler", "handle") => Some(&[
            "java/io/IOException",
            "javax/security/auth/callback/UnsupportedCallbackException",
        ]),
        (
            s,
            "createSaslClient" | "createSaslServer" | "wrap" | "unwrap" | "dispose"
            | "evaluateChallenge" | "evaluateResponse",
        ) if s.starts_with("javax/security/sasl/") => Some(&["javax/security/sasl/SaslException"]),
        _ => None,
    }
}

fn fail_if<R: Read + Seek>(
    error: Builtin,
    msg: Option<&str>,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) {
    c.push(W::If(BlockType::Empty));
    if let Some(text) = msg {
        exceptions::throw_new_with_message(l.exception(error), literal(text, l), c)
    } else {
        throw(error, l, c)
    }
    c.push(W::End);
}
