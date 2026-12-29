use super::{Class, Class::*};
pub(super) fn entries(kind: Class) -> &'static [(&'static str, &'static str)] {
    match kind {
        AuthStatus => &[("toString", "()Ljava/lang/String;")],
        AuthException => &[
            ("<init>", "()V"),
            ("<init>", "(Ljava/lang/String;)V"),
            ("<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V"),
            ("<init>", "(Ljava/lang/Throwable;)V"),
        ],
        ClientAuth => &[
            (
                "secureRequest",
                "(Ljakarta/security/auth/message/MessageInfo;Ljavax/security/auth/Subject;)Ljakarta/security/auth/message/AuthStatus;",
            ),
            (
                "validateResponse",
                "(Ljakarta/security/auth/message/MessageInfo;Ljavax/security/auth/Subject;Ljavax/security/auth/Subject;)Ljakarta/security/auth/message/AuthStatus;",
            ),
            (
                "cleanSubject",
                "(Ljakarta/security/auth/message/MessageInfo;Ljavax/security/auth/Subject;)V",
            ),
        ],
        ServerAuth | ModuleContext => &[
            (
                "validateRequest",
                "(Ljakarta/security/auth/message/MessageInfo;Ljavax/security/auth/Subject;Ljavax/security/auth/Subject;)Ljakarta/security/auth/message/AuthStatus;",
            ),
            (
                "secureResponse",
                "(Ljakarta/security/auth/message/MessageInfo;Ljavax/security/auth/Subject;)Ljakarta/security/auth/message/AuthStatus;",
            ),
            (
                "cleanSubject",
                "(Ljakarta/security/auth/message/MessageInfo;Ljavax/security/auth/Subject;)V",
            ),
        ],
        ClientAuthModule | ServerAuthModule => &[
            (
                "initialize",
                "(Ljakarta/security/auth/message/MessagePolicy;Ljakarta/security/auth/message/MessagePolicy;Ljavax/security/auth/callback/CallbackHandler;Ljava/util/Map;)V",
            ),
            ("getSupportedMessageTypes", "()[Ljava/lang/Class;"),
        ],
        AuthWatch => &[],
        AuthConfigFactory | AuthFactoryImpl => &[
            ("<init>", "()V"),
            (
                "getFactory",
                "()Ljakarta/security/auth/message/config/AuthConfigFactory;",
            ),
            (
                "setFactory",
                "(Ljakarta/security/auth/message/config/AuthConfigFactory;)V",
            ),
            (
                "getConfigProvider",
                "(Ljava/lang/String;Ljava/lang/String;Ljakarta/security/auth/message/config/RegistrationListener;)Ljakarta/security/auth/message/config/AuthConfigProvider;",
            ),
            (
                "registerConfigProvider",
                "(Ljava/lang/String;Ljava/util/Map;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
            ),
            (
                "registerConfigProvider",
                "(Ljakarta/security/auth/message/config/AuthConfigProvider;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
            ),
            (
                "registerServerAuthModule",
                "(Ljakarta/security/auth/message/module/ServerAuthModule;Ljava/lang/Object;)Ljava/lang/String;",
            ),
            ("removeServerAuthModule", "(Ljava/lang/Object;)V"),
            ("removeRegistration", "(Ljava/lang/String;)Z"),
            (
                "detachListener",
                "(Ljakarta/security/auth/message/config/RegistrationListener;Ljava/lang/String;Ljava/lang/String;)[Ljava/lang/String;",
            ),
            (
                "getRegistrationIDs",
                "(Ljakarta/security/auth/message/config/AuthConfigProvider;)[Ljava/lang/String;",
            ),
            (
                "getRegistrationContext",
                "(Ljava/lang/String;)Ljakarta/security/auth/message/config/AuthConfigFactory$RegistrationContext;",
            ),
            ("refresh", "()V"),
        ],
        RegistrationContext | AuthRegistration => &[
            ("getMessageLayer", "()Ljava/lang/String;"),
            ("getAppContext", "()Ljava/lang/String;"),
            ("getDescription", "()Ljava/lang/String;"),
            ("isPersistent", "()Z"),
        ],
        AuthConfig => &[
            ("getMessageLayer", "()Ljava/lang/String;"),
            ("getAppContext", "()Ljava/lang/String;"),
            (
                "getAuthContextID",
                "(Ljakarta/security/auth/message/MessageInfo;)Ljava/lang/String;",
            ),
            ("refresh", "()V"),
            ("isProtected", "()Z"),
        ],
        AuthConfigProvider | ModuleProvider => &[
            (
                "getClientAuthConfig",
                "(Ljava/lang/String;Ljava/lang/String;Ljavax/security/auth/callback/CallbackHandler;)Ljakarta/security/auth/message/config/ClientAuthConfig;",
            ),
            (
                "getServerAuthConfig",
                "(Ljava/lang/String;Ljava/lang/String;Ljavax/security/auth/callback/CallbackHandler;)Ljakarta/security/auth/message/config/ServerAuthConfig;",
            ),
            ("refresh", "()V"),
        ],
        ClientAuthConfig => &[(
            "getAuthContext",
            "(Ljava/lang/String;Ljavax/security/auth/Subject;Ljava/util/Map;)Ljakarta/security/auth/message/config/ClientAuthContext;",
        )],
        ServerAuthConfig | ModuleConfig => &[(
            "getAuthContext",
            "(Ljava/lang/String;Ljavax/security/auth/Subject;Ljava/util/Map;)Ljakarta/security/auth/message/config/ServerAuthContext;",
        )],
        ServerAuthContext | ClientAuthContext => &[],
        MessagePolicy => &[
            (
                "<init>",
                "([Ljakarta/security/auth/message/MessagePolicy$TargetPolicy;Z)V",
            ),
            (
                "getTargetPolicies",
                "()[Ljakarta/security/auth/message/MessagePolicy$TargetPolicy;",
            ),
            ("isMandatory", "()Z"),
        ],
        TargetPolicy => &[
            (
                "<init>",
                "([Ljakarta/security/auth/message/MessagePolicy$Target;Ljakarta/security/auth/message/MessagePolicy$ProtectionPolicy;)V",
            ),
            (
                "getTargets",
                "()[Ljakarta/security/auth/message/MessagePolicy$Target;",
            ),
            (
                "getProtectionPolicy",
                "()Ljakarta/security/auth/message/MessagePolicy$ProtectionPolicy;",
            ),
        ],
        ProtectionPolicy | SenderPolicy => &[("getID", "()Ljava/lang/String;")],
        PolicyTarget => &[
            (
                "get",
                "(Ljakarta/security/auth/message/MessageInfo;)Ljava/lang/Object;",
            ),
            (
                "put",
                "(Ljakarta/security/auth/message/MessageInfo;Ljava/lang/Object;)V",
            ),
            ("remove", "(Ljakarta/security/auth/message/MessageInfo;)V"),
        ],
        PrivateKeyRequest | SecretKeyRequest => &[],
        PrivateAliasRequest | SecretAliasRequest => &[
            ("<init>", "(Ljava/lang/String;)V"),
            ("getAlias", "()Ljava/lang/String;"),
        ],
        DigestRequest => &[
            ("<init>", "([BLjava/lang/String;)V"),
            ("getDigest", "()[B"),
            ("getAlgorithm", "()Ljava/lang/String;"),
        ],
        SubjectKeyIDRequest => &[("<init>", "([B)V"), ("getSubjectKeyID", "()[B")],
        IssuerSerialNumRequest => &[
            (
                "<init>",
                "(Ljavax/security/auth/x500/X500Principal;Ljava/math/BigInteger;)V",
            ),
            ("getIssuer", "()Ljavax/security/auth/x500/X500Principal;"),
            ("getSerialNum", "()Ljava/math/BigInteger;"),
        ],
        PrivateKeyCallback => &[
            (
                "<init>",
                "(Ljakarta/security/auth/message/callback/PrivateKeyCallback$Request;)V",
            ),
            (
                "getRequest",
                "()Ljakarta/security/auth/message/callback/PrivateKeyCallback$Request;",
            ),
            (
                "setKey",
                "(Ljava/security/PrivateKey;[Ljava/security/cert/Certificate;)V",
            ),
            ("getKey", "()Ljava/security/PrivateKey;"),
            ("getChain", "()[Ljava/security/cert/Certificate;"),
        ],
        SecretKeyCallback => &[
            (
                "<init>",
                "(Ljakarta/security/auth/message/callback/SecretKeyCallback$Request;)V",
            ),
            (
                "getRequest",
                "()Ljakarta/security/auth/message/callback/SecretKeyCallback$Request;",
            ),
            ("setKey", "(Ljavax/crypto/SecretKey;)V"),
            ("getKey", "()Ljavax/crypto/SecretKey;"),
        ],
        CertStoreCallback => &[
            ("<init>", "()V"),
            ("setCertStore", "(Ljava/security/cert/CertStore;)V"),
            ("getCertStore", "()Ljava/security/cert/CertStore;"),
        ],
        TrustStoreCallback => &[
            ("<init>", "()V"),
            ("setTrustStore", "(Ljava/security/KeyStore;)V"),
            ("getTrustStore", "()Ljava/security/KeyStore;"),
        ],
        MessageInfo => &[
            ("getRequestMessage", "()Ljava/lang/Object;"),
            ("getResponseMessage", "()Ljava/lang/Object;"),
            ("setRequestMessage", "(Ljava/lang/Object;)V"),
            ("setResponseMessage", "(Ljava/lang/Object;)V"),
            ("getMap", "()Ljava/util/Map;"),
        ],
        RegistrationListener => &[("notify", "(Ljava/lang/String;Ljava/lang/String;)V")],
        CallerPrincipalCallback => &[
            (
                "<init>",
                "(Ljavax/security/auth/Subject;Ljava/security/Principal;)V",
            ),
            (
                "<init>",
                "(Ljavax/security/auth/Subject;Ljava/lang/String;)V",
            ),
            ("getSubject", "()Ljavax/security/auth/Subject;"),
            ("getPrincipal", "()Ljava/security/Principal;"),
            ("getName", "()Ljava/lang/String;"),
        ],
        GroupPrincipalCallback => &[
            (
                "<init>",
                "(Ljavax/security/auth/Subject;[Ljava/lang/String;)V",
            ),
            ("getSubject", "()Ljavax/security/auth/Subject;"),
            ("getGroups", "()[Ljava/lang/String;"),
        ],
        PasswordValidationCallback => &[
            (
                "<init>",
                "(Ljavax/security/auth/Subject;Ljava/lang/String;[C)V",
            ),
            ("getSubject", "()Ljavax/security/auth/Subject;"),
            ("getUsername", "()Ljava/lang/String;"),
            ("getPassword", "()[C"),
            ("clearPassword", "()V"),
            ("setResult", "(Z)V"),
            ("getResult", "()Z"),
        ],
        CallbackHandler => &[("handle", "([Ljavax/security/auth/callback/Callback;)V")],
        UnsupportedCallbackException => &[
            ("<init>", "(Ljavax/security/auth/callback/Callback;)V"),
            (
                "<init>",
                "(Ljavax/security/auth/callback/Callback;Ljava/lang/String;)V",
            ),
            ("getCallback", "()Ljavax/security/auth/callback/Callback;"),
        ],
        NameCallback => &[
            ("<init>", "(Ljava/lang/String;)V"),
            ("<init>", "(Ljava/lang/String;Ljava/lang/String;)V"),
            ("getPrompt", "()Ljava/lang/String;"),
            ("getDefaultName", "()Ljava/lang/String;"),
            ("setName", "(Ljava/lang/String;)V"),
            ("getName", "()Ljava/lang/String;"),
        ],
        LanguageCallback => &[
            ("<init>", "()V"),
            ("setLocale", "(Ljava/util/Locale;)V"),
            ("getLocale", "()Ljava/util/Locale;"),
        ],
        ChoiceCallback => &[
            ("<init>", "(Ljava/lang/String;[Ljava/lang/String;IZ)V"),
            ("getPrompt", "()Ljava/lang/String;"),
            ("getChoices", "()[Ljava/lang/String;"),
            ("getDefaultChoice", "()I"),
            ("allowMultipleSelections", "()Z"),
            ("setSelectedIndex", "(I)V"),
            ("setSelectedIndexes", "([I)V"),
            ("getSelectedIndexes", "()[I"),
        ],
        TextInputCallback => &[
            ("<init>", "(Ljava/lang/String;)V"),
            ("<init>", "(Ljava/lang/String;Ljava/lang/String;)V"),
            ("getPrompt", "()Ljava/lang/String;"),
            ("getDefaultText", "()Ljava/lang/String;"),
            ("setText", "(Ljava/lang/String;)V"),
            ("getText", "()Ljava/lang/String;"),
        ],
        PasswordCallback => &[
            ("<init>", "(Ljava/lang/String;Z)V"),
            ("getPrompt", "()Ljava/lang/String;"),
            ("isEchoOn", "()Z"),
            ("setPassword", "([C)V"),
            ("getPassword", "()[C"),
            ("clearPassword", "()V"),
        ],
        ConfirmationCallback => &[
            ("<init>", "(III)V"),
            ("<init>", "(I[Ljava/lang/String;I)V"),
            ("<init>", "(Ljava/lang/String;III)V"),
            ("<init>", "(Ljava/lang/String;I[Ljava/lang/String;I)V"),
            ("getPrompt", "()Ljava/lang/String;"),
            ("getMessageType", "()I"),
            ("getOptionType", "()I"),
            ("getOptions", "()[Ljava/lang/String;"),
            ("getDefaultOption", "()I"),
            ("setSelectedIndex", "(I)V"),
            ("getSelectedIndex", "()I"),
        ],
        TextOutputCallback => &[
            ("<init>", "(ILjava/lang/String;)V"),
            ("getMessageType", "()I"),
            ("getMessage", "()Ljava/lang/String;"),
        ],
        Callback => &[],
        SaslClient | ClientImpl => &[
            ("getMechanismName", "()Ljava/lang/String;"),
            ("hasInitialResponse", "()Z"),
            ("evaluateChallenge", "([B)[B"),
            ("isComplete", "()Z"),
            ("unwrap", "([BII)[B"),
            ("wrap", "([BII)[B"),
            (
                "getNegotiatedProperty",
                "(Ljava/lang/String;)Ljava/lang/Object;",
            ),
            ("dispose", "()V"),
        ],
        RealmCallback => &[
            ("<init>", "(Ljava/lang/String;)V"),
            ("<init>", "(Ljava/lang/String;Ljava/lang/String;)V"),
        ],
        AuthenticationException => &[
            ("<init>", "()V"),
            ("<init>", "(Ljava/lang/String;)V"),
            ("<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V"),
        ],
        SaslServerFactory | ServerFactoryImpl => &[
            (
                "createSaslServer",
                "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/util/Map;Ljavax/security/auth/callback/CallbackHandler;)Ljavax/security/sasl/SaslServer;",
            ),
            ("getMechanismNames", "(Ljava/util/Map;)[Ljava/lang/String;"),
        ],
        SaslException => &[
            ("<init>", "()V"),
            ("<init>", "(Ljava/lang/String;)V"),
            ("<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V"),
            ("getCause", "()Ljava/lang/Throwable;"),
            ("initCause", "(Ljava/lang/Throwable;)Ljava/lang/Throwable;"),
            ("toString", "()Ljava/lang/String;"),
        ],
        SaslClientFactory | FactoryImpl => &[
            (
                "createSaslClient",
                "([Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/util/Map;Ljavax/security/auth/callback/CallbackHandler;)Ljavax/security/sasl/SaslClient;",
            ),
            ("getMechanismNames", "(Ljava/util/Map;)[Ljava/lang/String;"),
        ],
        SaslServer | ServerImpl => &[
            ("getMechanismName", "()Ljava/lang/String;"),
            ("evaluateResponse", "([B)[B"),
            ("isComplete", "()Z"),
            ("getAuthorizationID", "()Ljava/lang/String;"),
            ("unwrap", "([BII)[B"),
            ("wrap", "([BII)[B"),
            (
                "getNegotiatedProperty",
                "(Ljava/lang/String;)Ljava/lang/Object;",
            ),
            ("dispose", "()V"),
        ],
        RealmChoiceCallback => &[("<init>", "(Ljava/lang/String;[Ljava/lang/String;IZ)V")],
        Sasl => &[
            (
                "createSaslClient",
                "([Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/util/Map;Ljavax/security/auth/callback/CallbackHandler;)Ljavax/security/sasl/SaslClient;",
            ),
            (
                "createSaslServer",
                "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/util/Map;Ljavax/security/auth/callback/CallbackHandler;)Ljavax/security/sasl/SaslServer;",
            ),
            ("getSaslClientFactories", "()Ljava/util/Enumeration;"),
            ("getSaslServerFactories", "()Ljava/util/Enumeration;"),
        ],
        AuthorizeCallback => &[
            ("<init>", "(Ljava/lang/String;Ljava/lang/String;)V"),
            ("getAuthenticationID", "()Ljava/lang/String;"),
            ("getAuthorizationID", "()Ljava/lang/String;"),
            ("isAuthorized", "()Z"),
            ("setAuthorized", "(Z)V"),
            ("getAuthorizedID", "()Ljava/lang/String;"),
            ("setAuthorizedID", "(Ljava/lang/String;)V"),
        ],
    }
}
