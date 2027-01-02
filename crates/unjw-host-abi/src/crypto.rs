//! Java cryptography and TLS wire constants.
// Low three bits hold the provider count. Each subsequent field is a
// one-based registry position, or zero when that provider is absent.
pub mod provider_order {
    pub const BITS: i32 = 3;
    pub const MASK: i32 = (1 << BITS) - 1;
    pub const SUN: i32 = BITS;
    pub const RSA: i32 = 2 * BITS;
    pub const EC: i32 = 3 * BITS;
    pub const JSSE: i32 = 4 * BITS;
    pub const JCE: i32 = 5 * BITS;
}
pub const DES_FACTORY: i32 = 8;
pub const DESEDE_FACTORY: i32 = 9;
pub const PBE_FACTORY: i32 = 16;
pub const DES_COPY: i32 = 0;
pub const DES_ADJUST: i32 = 1;
pub const DES_PARITY: i32 = 2;
pub const DES_WEAK: i32 = 3;
/// Operations whose availability depends on the execution host.
pub mod asymmetric {
    pub const KEY_PAIR: i32 = 0;
    pub const AGREEMENT: i32 = 1;
    pub const PARAMETERS: i32 = 2;
}

pub mod path_validation {
    pub const OK: i32 = 0;
    pub const UNSPECIFIED: i32 = 1;
    pub const EXPIRED: i32 = 2;
    pub const NOT_YET_VALID: i32 = 3;
    pub const INVALID_SIGNATURE: i32 = 4;
    pub const ALGORITHM_CONSTRAINED: i32 = 5;
    pub const NAME_CHAINING: i32 = 6;
    pub const NO_TRUST_ANCHOR: i32 = 7;
    pub const NOT_CA: i32 = 8;
    pub const PATH_TOO_LONG: i32 = 9;
    pub const INVALID_KEY_USAGE: i32 = 10;
    pub const UNRECOGNIZED_CRITICAL: i32 = 11;
    pub const INVALID_NAME: i32 = 12;
    pub const REVOKED: i32 = 13;
    pub const REVOCATION_UNKNOWN: i32 = 14;
    pub const INVALID_POLICY: i32 = 15;
    pub const INVALID_POLICY_QUALIFIER: i32 = 16;
    pub const POLICY_EXPLICIT: i32 = 1;
    pub const POLICY_INHIBIT_MAPPING: i32 = 2;
    pub const POLICY_INHIBIT_ANY: i32 = 4;
    pub const POLICY_REJECT_QUALIFIERS: i32 = 8;
}

pub mod certificate_verify {
    pub const OK: i32 = 0;
    pub const KEY: i32 = 1;
    pub const MISMATCH: i32 = 2;
    pub const ALGORITHM: i32 = 3;
}

pub mod certificate_block {
    pub const BUFFER_SIZE: i32 = 16 * 1024;
    pub const EMPTY: i32 = -1;
    pub const MISSING_TAG: i32 = -2;
    pub const MISSING_LENGTH: i32 = -3;
    pub const INCOMPLETE_LENGTH: i32 = -4;
    pub const INCOMPLETE_CONTENT: i32 = -5;
    pub const LENGTH_TOO_LARGE: i32 = -6;
    pub const MULTI_OCTET_TAG: i32 = -7;
    pub const INDEFINITE_PRIMITIVE: i32 = -8;
    pub const PEM: i32 = -9;
}

pub mod signature {
    pub const DSA: i32 = 3;
    pub const DH: i32 = 10;
    pub const OK: i32 = 0;
    pub const ALGORITHM: i32 = 1;
    pub const NO_PROVIDER: i32 = 2;
    pub const KEY: i32 = 3;
    pub const STATE: i32 = 4;
    pub const FAILED: i32 = 5;
    pub const PARAMETERS: i32 = 6;
    pub const SIGN: i32 = 1;
    pub const VERIFY: i32 = 2;
    pub const PRIVATE: i32 = 1;
    pub const PUBLIC: i32 = 2;
}

pub mod cipher {
    pub const OK: i32 = 0;
    pub const ALGORITHM: i32 = 1;
    pub const PADDING: i32 = 2;
    pub const KEY: i32 = 3;
    pub const PARAMETERS: i32 = 4;
    pub const STATE: i32 = 5;
    pub const BUFFER: i32 = 6;
    pub const BLOCK: i32 = 7;
    pub const BAD_PADDING: i32 = 8;
    pub const BAD_TAG: i32 = 9;
    pub const PROVIDER: i32 = 10;
    pub const NO_PROVIDER: i32 = 11;

    pub const UPDATE: i32 = 0;
    pub const FINAL: i32 = 1;
    pub const AAD: i32 = 2;
    pub const WRAP: i32 = 3;
    pub const UNWRAP: i32 = 4;

    pub const BLOCK_SIZE: i32 = -1;
    pub const DEFAULT_IV_SIZE: i32 = -2;
    pub const READY: i32 = -3;
    pub const CLEAR: i32 = -4;

    pub const KEY_ONLY: i32 = 0;
    pub const SPEC_NULL: i32 = 1;
    pub const SPEC_IV: i32 = 2;
    pub const SPEC_GCM: i32 = 3;
    pub const PARAM_AES: i32 = 0;
    pub const PARAM_DSA: i32 = -4;
    pub const PARAM_DH: i32 = -3;
    pub const PARAM_SIGNATURE_PSS: i32 = -2;
    pub const PARAM_CERT_PSS: i32 = -1;
    pub const PARAM_GCM: i32 = 1;
}

pub const BIND_GET: i32 = 0;
pub const BIND_PUT: i32 = 1;
pub const BIND_REMOVE: i32 = 2;
pub const SNI_EQUALS: i32 = 0;
pub const SNI_HASH: i32 = 1;
pub const SNI_TEXT: i32 = 2;
pub const SNI_HOST: i32 = -1;
pub const SNI_REJECT: i32 = 0;
pub const SNI_ACCEPT: i32 = 1;
pub const SNI_FAILED: i32 = 2;
pub const SESSION_CREATION: i32 = 0;
pub const SESSION_VALID: i32 = 1;
pub const SESSION_INVALIDATE: i32 = 2;
pub const SESSION_LAST_ACCESS: i32 = 3;
pub const EXPORT_LABEL: i32 = 1;
pub const EXPORT_CONTEXT: i32 = 2;
pub const EXPORT_LENGTH: i32 = 3;
pub const EXPORT_MISSING: i32 = 4;
pub const EXPORT_UNSUPPORTED: i32 = 5;
pub const EXPORT_EXTENDED_MASTER_REQUIRED: i32 = 6;
pub const EXPORT_RESERVED_LABEL: i32 = 7;
pub const EXPORT_FAILED: i32 = 8;
pub const EXPORT_MEMORY: i32 = 9;
pub const CACHE_GET_SIZE: i32 = 0;
pub const CACHE_SET_SIZE: i32 = 1;
pub const CACHE_GET_TIMEOUT: i32 = 2;
pub const CACHE_SET_TIMEOUT: i32 = 3;
pub const HASH: i32 = 0;
pub const HMAC: i32 = 1;
pub const XML_DIGEST: i32 = 2;

pub const OK: i32 = 0;
pub const UNINITIALIZED: i32 = 1;
pub const INVALID_KEY: i32 = 2;
pub const FAILED: i32 = 3;
pub const UNSUPPORTED: i32 = 4;

pub const TLS_1_2: i32 = 1;
pub const TLS_1_3: i32 = 2;

pub const PARAMETERS_PROTOCOLS: usize = 0;
pub const PARAMETERS_ENDPOINT: usize = 1;
pub const PARAMETERS_CIPHERS: usize = 2;
pub const PARAMETERS_APPLICATION_PROTOCOLS: usize = 3;
pub const PARAMETERS_CLIENT_AUTH: usize = 4;
pub const PARAMETERS_SERVER_NAMES: usize = 5;
pub const PARAMETERS_SNI_MATCHERS: usize = 6;
pub const PARAMETERS_CIPHER_ORDER: usize = 7;
pub const PARAMETERS_PACKET_SIZE: usize = 8;
pub const PARAMETERS_RETRANSMISSIONS: usize = 9;
pub const PARAMETERS_CONSTRAINTS: usize = 10;
pub const PARAMETERS_SCHEMES: usize = 11;
pub const PARAMETERS_GROUPS: usize = 12;
pub const CIPHERS_CONTEXT_DEFAULT: i32 = 0;
pub const CIPHERS_CONTEXT_SUPPORTED: i32 = 1;
pub const CIPHERS_ENGINE_ENABLED: i32 = 2;
pub const CIPHERS_ENGINE_SUPPORTED: i32 = 3;
pub const PKCS12_KEYSTORE: i32 = 0;
pub const JKS_STORE_PASSWORD: i32 = 5;
pub const JKS_KEY_PASSWORD: i32 = 6;
pub const JKS_NULL_PASSWORD: i32 = 7;
pub const JKS_FORMAT: i32 = 8;
pub const PKCS12_STORE_PASSWORD: i32 = 9;
pub const KEYSTORE_JKS: i32 = 1;
pub const KEYSTORE_COMPATIBLE: i32 = 2;
pub const KEYSTORE_CASE_EXACT: i32 = 4;
pub const KEYSTORE_SIGNING: i32 = 8;
pub const OPAQUE_SIGNING_KEY: i32 = -2;
pub const ATTRIBUTE_TRUNCATED: i32 = 2;
pub const X509_CERTIFICATES: i32 = 1;
pub const X509_TRUST_MANAGER: i32 = 2;
pub const X509_KEY_MANAGER: i32 = 3;
pub const TRUST_REJECT: i32 = 0;
pub const TRUST_ACCEPT: i32 = 1;
pub const TRUST_ACCEPT_VERIFIED: i32 = 2;
pub const STORE_TRUSTED_CERTIFICATE: i32 = 1;
pub const STORE_PRIVATE_KEY: i32 = 2;

pub const ENGINE_BEGIN: i32 = 0;
pub const ENGINE_HANDSHAKE: i32 = 1;
pub const ENGINE_GET_MODE: i32 = 2;
pub const ENGINE_SET_SERVER: i32 = 3;
pub const ENGINE_SET_CLIENT: i32 = 4;
pub const ENGINE_CLOSE_INBOUND: i32 = 5;
pub const ENGINE_CLOSE_OUTBOUND: i32 = 6;
pub const ENGINE_INBOUND_DONE: i32 = 7;
pub const ENGINE_OUTBOUND_DONE: i32 = 8;
pub const ENGINE_PROTOCOLS: i32 = 9;
pub const ENGINE_SESSION_READY: i32 = 10;
pub const ENGINE_CLIENT_AUTH: i32 = 11;
pub const ENGINE_SET_CLIENT_AUTH: i32 = 12;
pub const ENGINE_SET_ALPN_SELECTOR: i32 = 15;
pub const ENGINE_CLEAR_ALPN_SELECTOR: i32 = 16;
pub const ENGINE_CIPHER_ORDER: i32 = 17;
pub const ENGINE_SET_SESSION_CREATION: i32 = 18;
pub const ENGINE_CONSTRAINT_PROTOCOLS: i32 = 20;
pub const ENGINE_CHECK_PEER_KEY: i32 = 21;
pub const ENGINE_REJECT_PEER_KEY: i32 = 22;
pub const ENGINE_ACCEPT_PEER_KEY: i32 = 23;
pub const ENGINE_PENDING_PEER_KEY: i32 = 24;
pub const ENGINE_HAS_PEER_KEY: i32 = 25;
pub const ENGINE_DECLINE_SHARE: i32 = 26;
pub const OPTIONS_CONSTRAINED: i32 = 2;
pub const TLS_KEY_TRY: i32 = 0;
pub const TLS_KEY_EMPTY: i32 = 1;
pub const TLS_KEY_ERROR: i32 = 2;
pub const SSL_CONTEXT_KEYS: u32 = 4;
pub const SSL_CONTEXT_TRUST: u32 = 5;
pub const CLIENT_AUTH_NONE: i32 = 0;
pub const CLIENT_AUTH_WANT: i32 = 1;
pub const CLIENT_AUTH_NEED: i32 = 2;

pub const TLS_STATE_ERROR: i32 = -1;
pub const TLS_FAILURE: i32 = -2;
pub const TLS_HANDSHAKE_FAILURE: i32 = -3;
pub const TLS_MODE_LOCKED: i32 = -4;

pub const UNDERFLOW: i32 = 0;
pub const OVERFLOW: i32 = 1;
pub const ENGINE_OK: i32 = 2;
pub const CLOSED: i32 = 3;
pub const NOT_HANDSHAKING: i32 = 0;
pub const FINISHED: i32 = 1;
pub const SESSION_PENDING: i32 = 1;
pub const SESSION_ESTABLISHED: i32 = 2;
pub const NEED_TASK: i32 = 2;
pub const NEED_WRAP: i32 = 3;
pub const NEED_UNWRAP: i32 = 4;
pub const APPLICATION_SIZE: i32 = 16 * 1024;
pub const PACKET_SIZE: i32 = 5 + APPLICATION_SIZE + 2048;
