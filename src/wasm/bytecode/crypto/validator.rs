//! Java PKIX certification-path validation through the OpenSSL runtime.

pub(super) mod named;
pub(super) mod policy_tree;
pub(super) mod provider;
mod revocation;

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::java::classfile::{ABSTRACT, FINAL, PUBLIC, STATIC};
use crate::wasm::archive_runtime::crypto::path_validation as status;
use crate::wasm::bytecode::{
    collections::{self, Class as Collection},
    concat::word,
    documents::{nonnull, virtual_call},
    instant::static_call,
    link::NULL_REF,
    security_domain::Class as Security,
};

use super::{
    Builtin, Class, EXTERN, Import, Linker, PAYLOAD, STRING, cast,
    cert_path::fail,
    field, instance,
    key_selection::{ChainLocals, prepare_chain},
    set_field,
};

pub(super) const FACTORY_FIELDS: &[ValType] = &[PAYLOAD; 3];
pub(super) const RESULT_FIELDS: &[ValType] = &[PAYLOAD; 3];

const SPI: Builtin = Builtin::Crypto(Class::CertPathValidatorSpi);
const VALIDATE: &str = "(Ljava/security/cert/CertPath;Ljava/security/cert/CertPathParameters;)Ljava/security/cert/CertPathValidatorResult;";
const PARAMS: Builtin = Builtin::Crypto(Class::PkixParameters);
const PATH: Builtin = Builtin::Crypto(Class::CertPath);
const ANCHOR: Builtin = Builtin::Crypto(Class::TrustAnchor);
const SET: Builtin = Builtin::Collections(Collection::Set);
const LIST: Builtin = Builtin::Collections(Collection::List);
const PARAMETERS_ERROR: Builtin = Builtin::Crypto(Class::InvalidParameters);
const ANCHOR_ARRAY: &str = "[Ljava/security/cert/TrustAnchor;";
const CERT_ARRAY: &str = "[Ljava/security/cert/X509Certificate;";
const OBJECT_RESULT: &str = "()Ljava/lang/Object;";
const TO_ARRAY: &str = "([Ljava/lang/Object;)[Ljava/lang/Object;";
const CONSTRUCTOR: &str = "(Ljava/lang/String;Ljava/lang/Throwable;Ljava/security/cert/CertPath;ILjava/security/cert/CertPathValidatorException$Reason;)V";

#[derive(Clone, Copy)]
pub(super) enum Policy {
    Parent,
    Children,
    Depth,
    Identifier,
    Qualifiers,
    Expected,
    Critical,
    Text,
}

#[derive(Clone, Copy)]
pub(super) enum Method {
    Open(u8),
    Default,
    Validate,
    NativeValidate,
    Init,
    Empty,
    Field(u32),
    InitResult,
    Clone(bool),
    Policy(Policy),
    Abstract,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Class::CertPathValidator, "getInstance", "(Ljava/lang/String;)Ljava/security/cert/CertPathValidator;") => Self::Open(0),
        (Class::CertPathValidator, "getInstance", "(Ljava/lang/String;Ljava/lang/String;)Ljava/security/cert/CertPathValidator;") => Self::Open(1),
        (Class::CertPathValidator, "getInstance", "(Ljava/lang/String;Ljava/security/Provider;)Ljava/security/cert/CertPathValidator;") => Self::Open(2),
        (Class::CertPathValidator, "getDefaultType", STRING) => Self::Default,
        (Class::CertPathValidator, "getAlgorithm", STRING) => Self::Field(0),
        (Class::CertPathValidator, "getProvider", "()Ljava/security/Provider;") => Self::Field(1),
        (Class::CertPathValidator, "validate", VALIDATE) => Self::Validate,
        (Class::CertPathValidator, "<init>", "(Ljava/security/cert/CertPathValidatorSpi;Ljava/security/Provider;Ljava/lang/String;)V") => Self::Init,
        (Class::CertPathValidatorSpi | Class::PkixValidatorSpi, "<init>", "()V") => Self::Empty,
        (Class::CertPathValidatorSpi, "engineValidate", VALIDATE) => Self::Abstract,
        (Class::PkixValidatorSpi, "engineValidate", VALIDATE) => Self::NativeValidate,
        (Class::PkixValidatorResult, "<init>", "(Ljava/security/cert/TrustAnchor;Ljava/security/cert/PolicyNode;Ljava/security/PublicKey;)V") => Self::InitResult,
        (Class::PkixValidatorResult, "getTrustAnchor", "()Ljava/security/cert/TrustAnchor;") => Self::Field(0),
        (Class::PkixValidatorResult, "getPolicyTree", "()Ljava/security/cert/PolicyNode;") => Self::Field(1),
        (Class::PkixValidatorResult, "getPublicKey", "()Ljava/security/PublicKey;") => Self::Field(2),
        (Class::CertPathValidatorResult | Class::PkixValidatorResult, "clone", OBJECT_RESULT) => Self::Clone(class == Class::CertPathValidatorResult),
        (Class::PolicyNode | Class::PkixPolicyRoot, "getParent", "()Ljava/security/cert/PolicyNode;") => if class == Class::PolicyNode { Self::Abstract } else { Self::Policy(Policy::Parent) },
        (Class::PolicyNode | Class::PkixPolicyRoot, "getChildren", "()Ljava/util/Iterator;") => if class == Class::PolicyNode { Self::Abstract } else { Self::Policy(Policy::Children) },
        (Class::PolicyNode | Class::PkixPolicyRoot, "getDepth", "()I") => if class == Class::PolicyNode { Self::Abstract } else { Self::Policy(Policy::Depth) },
        (Class::PolicyNode | Class::PkixPolicyRoot, "getValidPolicy", STRING) => if class == Class::PolicyNode { Self::Abstract } else { Self::Policy(Policy::Identifier) },
        (Class::PolicyNode | Class::PkixPolicyRoot, "getPolicyQualifiers", "()Ljava/util/Set;") => if class == Class::PolicyNode { Self::Abstract } else { Self::Policy(Policy::Qualifiers) },
        (Class::PolicyNode | Class::PkixPolicyRoot, "getExpectedPolicies", "()Ljava/util/Set;") => if class == Class::PolicyNode { Self::Abstract } else { Self::Policy(Policy::Expected) },
        (Class::PolicyNode | Class::PkixPolicyRoot, "isCritical", "()Z") => if class == Class::PolicyNode { Self::Abstract } else { Self::Policy(Policy::Critical) },
        (Class::PkixPolicyRoot, "toString", STRING) => Self::Policy(Policy::Text),
    }

    pub(super) fn access(self, class: Class) -> u16 {
        PUBLIC
            | match self {
                Self::Open(_) | Self::Default => STATIC,
                Self::Init => return crate::java::classfile::PROTECTED,
                Self::Validate => FINAL,
                Self::Field(_) if class == Class::CertPathValidator => FINAL,
                Self::Clone(true) | Self::Abstract => ABSTRACT,
                _ => 0,
            }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Open(mode) => {
                return provider::open(class, provider::Engine::Validator, mode, linker, code);
            }
            Self::Default => {
                return crate::wasm::bytecode::security_domain::default_security_property(
                    class,
                    "certpathvalidator.type",
                    "PKIX",
                    linker,
                    code,
                );
            }
            Self::Field(slot) => field(class, slot, 0, code),
            Self::NativeValidate => return validate(class, linker, code),
            Self::Validate => {
                field(class, 2, 0, code);
                code.extend([
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::Call(virtual_call(SPI, "engineValidate", VALIDATE, linker)?),
                ]);
            }
            Self::Init => {
                set_field(class, 0, [W::LocalGet(3)], code);
                set_field(class, 1, [W::LocalGet(2)], code);
                set_field(class, 2, [W::LocalGet(1)], code);
            }
            Self::Empty => {}
            Self::InitResult => {
                for (local, message) in [
                    (1, "trustAnchor must be non-null"),
                    (3, "subjectPublicKey must be non-null"),
                ] {
                    code.extend([W::LocalGet(local), W::RefIsNull, W::If(BlockType::Empty)]);
                    fail(Builtin::NullPointerException, message, linker, code);
                    code.push(W::End);
                }
                for slot in 0..3 {
                    set_field(class, slot, [W::LocalGet(slot + 1)], code);
                }
            }
            Self::Clone(true) | Self::Abstract => code.push(W::Unreachable),
            Self::Clone(false) => code.extend([W::LocalGet(0), W::Call(linker.object_clone())]),
            Self::Policy(operation) => {
                policy(operation, class, linker, code)?;
                if matches!(operation, Policy::Expected) {
                    return Ok(vec![PAYLOAD]);
                }
            }
        }
        Ok(Vec::new())
    }
}

const SOURCE: u32 = 3;
const NATIVE_CHAIN: u32 = 9;
const ANCHORS: u32 = 10;
const DATE: u32 = 11;
const STATUS: u32 = 12;
const INVALID_INDEX: u32 = 13;
const ANCHOR_INDEX: u32 = 14;
const PUBLIC_KEY: u32 = 15;
const ERROR: u32 = 16;
const EMPTY_PATH: u32 = 21;
const TARGET_CERT: u32 = 22;
const TARGET_SELECTOR: u32 = 23;

fn check_parameters<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let params = linker.classes.load_builtin(PARAMS);
    code.extend([
        W::LocalGet(2),
        W::RefTestNonNull(HeapType::Concrete(params)),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    fail(
        PARAMETERS_ERROR,
        "inappropriate params, must be an instance of PKIXParameters",
        linker,
        code,
    );
    code.push(W::End);
    nonnull(1, linker, code);
    let path_type = virtual_call(PATH, "getType", STRING, linker)?;
    let equals = virtual_call(Builtin::String, "equals", "(Ljava/lang/Object;)Z", linker)?;
    code.extend([
        W::LocalGet(1),
        W::Call(path_type),
        W::LocalSet(SOURCE),
        W::LocalGet(SOURCE),
        W::Call(word("X.509", linker)),
        W::Call(equals),
        W::LocalGet(SOURCE),
        W::Call(word("X509", linker)),
        W::Call(equals),
        W::I32Or,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    fail(
        PARAMETERS_ERROR,
        "inappropriate CertPath type specified, must be X.509 or X509",
        linker,
        code,
    );
    code.push(W::End);
    let provider = virtual_call(PARAMS, "getSigProvider", STRING, linker)?;
    code.extend([
        W::LocalGet(2),
        W::Call(provider),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    fail(
        PARAMETERS_ERROR,
        "Explicit PKIX signature provider is unsupported",
        linker,
        code,
    );
    code.push(W::End);
    Ok(())
}

fn normalize<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) -> Result<()> {
    prepare_chain(
        ChainLocals {
            source: SOURCE,
            prepared: 4,
            count: 5,
            index: 6,
            certificate: 7,
            handle: 8,
        },
        linker,
        code,
    )
}

fn collect_anchors<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<(u32, u32)> {
    const LENGTH: u32 = 5;
    const INDEX: u32 = 6;
    const VALUE: u32 = 7;
    let anchors = linker.classes.load(ANCHOR_ARRAY)?;
    let certificates = linker.classes.load(CERT_ARRAY)?;
    let names = linker.classes.load(named::ARRAY)?;
    code.extend([
        W::LocalGet(NATIVE_CHAIN),
        cast(certificates),
        W::ArrayLen,
        W::I32Eqz,
        W::LocalSet(EMPTY_PATH),
    ]);
    let get_anchors = virtual_call(PARAMS, "getTrustAnchors", "()Ljava/util/Set;", linker)?;
    let to_array = virtual_call(SET, "toArray", TO_ARRAY, linker)?;
    let get_cert = virtual_call(
        ANCHOR,
        "getTrustedCert",
        "()Ljava/security/cert/X509Certificate;",
        linker,
    )?;
    let constraints = virtual_call(ANCHOR, "getNameConstraints", "()[B", linker)?;
    code.extend([
        W::LocalGet(2),
        W::Call(get_anchors),
        W::I32Const(0),
        W::ArrayNewDefault(anchors),
        W::Call(to_array),
        W::LocalTee(ANCHORS),
        cast(anchors),
        W::ArrayLen,
        W::LocalTee(LENGTH),
        W::ArrayNewDefault(certificates),
        W::LocalSet(SOURCE),
        W::LocalGet(LENGTH),
        W::ArrayNewDefault(names),
        W::LocalSet(named::ANCHORS_LOCAL),
        W::I32Const(0),
        W::LocalSet(INDEX),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(LENGTH),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(ANCHORS),
        cast(anchors),
        W::LocalGet(INDEX),
        W::ArrayGet(anchors),
        W::LocalTee(VALUE),
        W::Call(constraints),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    fail(
        PARAMETERS_ERROR,
        "name constraints in trust anchor not supported",
        linker,
        code,
    );
    code.extend([
        W::End,
        W::LocalGet(SOURCE),
        cast(certificates),
        W::LocalGet(INDEX),
        W::LocalGet(VALUE),
        W::Call(get_cert),
        W::ArraySet(certificates),
        W::LocalGet(EMPTY_PATH),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    named::append(names, INDEX, VALUE, linker, code)?;
    code.extend([
        W::End,
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
    ]);
    Ok((anchors, names))
}

fn empty_result<R: Read + Seek>(
    anchor_type: u32,
    certs: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    const ANCHOR_VALUE: u32 = 7;
    const CERTIFICATE: u32 = 4;
    let ca_key = virtual_call(
        ANCHOR,
        "getCAPublicKey",
        "()Ljava/security/PublicKey;",
        linker,
    )?;
    let certificate_key = virtual_call(
        Builtin::Crypto(Class::Certificate),
        "getPublicKey",
        "()Ljava/security/PublicKey;",
        linker,
    )?;
    code.extend([
        W::LocalGet(EMPTY_PATH),
        W::If(BlockType::Empty),
        W::LocalGet(ANCHORS),
        cast(anchor_type),
        W::I32Const(0),
        W::ArrayGet(anchor_type),
        W::LocalTee(ANCHOR_VALUE),
        W::StructNewDefault(instance(Class::PkixPolicyRoot, linker)),
        W::LocalGet(SOURCE),
        cast(certs),
        W::I32Const(0),
        W::ArrayGet(certs),
        W::LocalTee(CERTIFICATE),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(ANCHOR_VALUE),
        W::Call(ca_key),
        W::Else,
        W::LocalGet(CERTIFICATE),
        W::Call(certificate_key),
        W::End,
        W::StructNew(instance(Class::PkixValidatorResult, linker)),
        W::Return,
        W::End,
    ]);
    Ok(())
}

fn validation_time<R: Read + Seek>(
    caller: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let date = virtual_call(PARAMS, "getDate", "()Ljava/util/Date;", linker)?;
    let time = virtual_call(Builtin::Date, "getTime", "()J", linker)?;
    let now = static_call(caller, Builtin::System, "currentTimeMillis", "()J", linker)?;
    code.extend([
        W::LocalGet(2),
        W::Call(date),
        W::LocalTee(DATE),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I64)),
        W::Call(now),
        W::Else,
        W::LocalGet(DATE),
        W::Call(time),
        W::End,
    ]);
    Ok(())
}

fn validate<R: Read + Seek>(
    caller: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    check_parameters(linker, code)?;
    let certs = linker.classes.load(CERT_ARRAY)?;
    let list = virtual_call(PATH, "getCertificates", "()Ljava/util/List;", linker)?;
    let to_array = virtual_call(LIST, "toArray", TO_ARRAY, linker)?;
    code.extend([
        W::LocalGet(1),
        W::Call(list),
        W::I32Const(0),
        W::ArrayNewDefault(certs),
        W::Call(to_array),
        W::LocalTee(SOURCE),
        cast(certs),
        W::ArrayLen,
        W::If(BlockType::Empty),
        W::LocalGet(SOURCE),
        cast(certs),
        W::I32Const(0),
        W::ArrayGet(certs),
        W::LocalSet(TARGET_CERT),
        W::End,
    ]);
    normalize(linker, code)?;
    code.push(W::LocalSet(NATIVE_CHAIN));
    let (anchor_type, names) = collect_anchors(linker, code)?;
    empty_result(anchor_type, certs, linker, code)?;
    code.extend([W::LocalGet(NATIVE_CHAIN), cast(certs)]);
    normalize(linker, code)?;
    code.extend([W::LocalTee(revocation::CERT_ANCHORS), cast(certs)]);
    code.extend([W::LocalGet(named::ANCHORS_LOCAL), cast(names)]);
    validation_time(caller, linker, code)?;
    code.extend([
        W::LocalTee(revocation::TIME),
        W::I32Const(0),
        W::Call(linker.import(Import::CertificatePathValidateAnchors)),
        W::LocalSet(PUBLIC_KEY),
        W::LocalSet(ANCHOR_INDEX),
        W::LocalSet(INVALID_INDEX),
        W::LocalSet(STATUS),
    ]);
    check_target(caller, linker, code)?;
    policy_tree::build(caller, linker, code)?;
    // Keep one snapshot: PKIXParameters clones its checkers on each read.
    let base = 34 + policy_tree::LOCALS.len() as u32;
    revocation::check(caller, certs, names, base, linker, code)?;
    code.extend([
        W::LocalGet(STATUS),
        W::I32Const(status::OK),
        W::I32Ne,
        W::If(BlockType::Empty),
    ]);
    failure(caller, linker, code)?;
    code.push(W::End);
    // OpenSSL has already checked all built-in critical extensions.
    // Application checkers can reject the chain but cannot waive native errors.
    let mut locals = vec![
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        EXTERN,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        EXTERN,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I64,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I64,
        ValType::I32,
        EXTERN,
    ];
    locals.extend_from_slice(policy_tree::LOCALS);
    checkers(caller, 3 + locals.len() as u32, linker, code)?;
    locals.extend([
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
    ]);
    code.extend([
        W::LocalGet(ANCHORS),
        cast(anchor_type),
        W::LocalGet(ANCHOR_INDEX),
        W::ArrayGet(anchor_type),
        W::LocalGet(policy_tree::RESULT),
    ]);
    super::signature::wrap_key(PUBLIC_KEY, false, linker, code);
    code.extend([W::StructNew(instance(Class::PkixValidatorResult, linker))]);
    Ok(locals)
}

fn check_target<R: Read + Seek>(
    caller: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let get = virtual_call(
        PARAMS,
        "getTargetCertConstraints",
        "()Ljava/security/cert/CertSelector;",
        linker,
    )?;
    let matches = virtual_call(
        Builtin::Crypto(Class::CertSelector),
        "match",
        "(Ljava/security/cert/Certificate;)Z",
        linker,
    )?;
    // The target name and key constraints run after algorithm checks and before
    // policy, validity, signature, revocation, and extension checks at depth zero.
    code.extend([W::LocalGet(INVALID_INDEX), W::I32Eqz, W::I32Const(0)]);
    for later in [
        status::EXPIRED,
        status::NOT_YET_VALID,
        status::INVALID_SIGNATURE,
        status::NAME_CHAINING,
        status::UNRECOGNIZED_CRITICAL,
        status::INVALID_NAME,
        status::INVALID_POLICY,
        status::REVOKED,
        status::REVOCATION_UNKNOWN,
    ] {
        code.extend([W::LocalGet(STATUS), W::I32Const(later), W::I32Eq, W::I32Or]);
    }
    code.extend([
        W::I32And,
        W::LocalGet(STATUS),
        W::I32Eqz,
        W::I32Or,
        W::If(BlockType::Empty),
        W::LocalGet(2),
        W::Call(get),
        W::LocalTee(TARGET_SELECTOR),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(TARGET_SELECTOR),
        W::LocalGet(TARGET_CERT),
        W::Call(matches),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::LocalSet(INVALID_INDEX),
    ]);
    let (exception, init) = collections::constructor(
        caller,
        Builtin::Crypto(Class::CertPathValidatorError),
        CONSTRUCTOR,
        linker,
    )?;
    raise(
        exception,
        init,
        Class::CertPathBasicReason,
        "UNSPECIFIED",
        "target certificate constraints check failed",
        linker,
        code,
    )?;
    code.extend([W::End, W::End, W::End]);
    Ok(())
}

fn failure<R: Read + Seek>(
    caller: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let (exception, init) = collections::constructor(
        caller,
        Builtin::Crypto(Class::CertPathValidatorError),
        CONSTRUCTOR,
        linker,
    )?;
    let basic = Class::CertPathBasicReason;
    let pkix = Class::PkixReason;
    for (code_value, class, reason, message) in [
        (status::EXPIRED, basic, "EXPIRED", "validity check failed"),
        (
            status::NOT_YET_VALID,
            basic,
            "NOT_YET_VALID",
            "validity check failed",
        ),
        (
            status::INVALID_SIGNATURE,
            basic,
            "INVALID_SIGNATURE",
            "signature check failed",
        ),
        (
            status::ALGORITHM_CONSTRAINED,
            basic,
            "ALGORITHM_CONSTRAINED",
            "Algorithm constraints check failed",
        ),
        (
            status::NAME_CHAINING,
            pkix,
            "NAME_CHAINING",
            "subject/issuer name chaining check failed",
        ),
        (
            status::NO_TRUST_ANCHOR,
            pkix,
            "NO_TRUST_ANCHOR",
            "Path does not chain with any of the trust anchors",
        ),
        (
            status::NOT_CA,
            pkix,
            "NOT_CA_CERT",
            "basic constraints check failed: this is not a CA certificate",
        ),
        (
            status::PATH_TOO_LONG,
            pkix,
            "PATH_TOO_LONG",
            "basic constraints check failed: pathLenConstraint violated",
        ),
        (
            status::INVALID_KEY_USAGE,
            pkix,
            "INVALID_KEY_USAGE",
            "CA key usage check failed: keyCertSign bit is not set",
        ),
        (
            status::UNRECOGNIZED_CRITICAL,
            pkix,
            "UNRECOGNIZED_CRIT_EXT",
            "unrecognized critical extension(s)",
        ),
        (
            status::INVALID_NAME,
            pkix,
            "INVALID_NAME",
            "name constraints check failed",
        ),
        (
            status::REVOKED,
            basic,
            "REVOKED",
            "Certificate has been revoked",
        ),
        (
            status::REVOCATION_UNKNOWN,
            basic,
            "UNDETERMINED_REVOCATION_STATUS",
            "Could not determine revocation status",
        ),
        (
            status::INVALID_POLICY,
            pkix,
            "INVALID_POLICY",
            "non-null policy tree required and policy tree is null",
        ),
        (
            status::INVALID_POLICY_QUALIFIER,
            pkix,
            "INVALID_POLICY",
            "critical policy qualifiers present in certificate",
        ),
    ] {
        code.extend([
            W::LocalGet(STATUS),
            W::I32Const(code_value),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        raise(exception, init, class, reason, message, linker, code)?;
        code.push(W::End);
    }
    raise(
        exception,
        init,
        basic,
        "UNSPECIFIED",
        "certification path check failed",
        linker,
        code,
    )?;
    Ok(())
}

fn raise<R: Read + Seek>(
    exception: u32,
    init: u32,
    reason_class: Class,
    reason: &str,
    message: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let kind = Builtin::Crypto(reason_class);
    let owner = linker.classes.load_builtin(kind);
    let initialize = linker.initialize(owner);
    let value = linker.object_constant(kind, reason).index;
    code.extend([
        W::Call(initialize),
        W::StructNewDefault(exception),
        W::LocalTee(ERROR),
    ]);
    if reason == "REVOKED" {
        revocation::cause(exception, linker, code)?;
        let detail = virtual_call(Builtin::Throwable, "getMessage", STRING, linker)?;
        code.extend([W::Call(detail), W::LocalGet(revocation::CAUSE)]);
    } else if message == "target certificate constraints check failed"
        || matches!(
            reason,
            "UNDETERMINED_REVOCATION_STATUS" | "ALGORITHM_CONSTRAINED"
        )
    {
        if reason == "ALGORITHM_CONSTRAINED" {
            algorithm_detail(message, linker, code)?;
        } else {
            code.push(W::Call(word(message, linker)));
        }
        code.extend([
            W::LocalTee(SOURCE),
            W::StructNewDefault(exception),
            W::LocalTee(TARGET_SELECTOR),
            W::LocalGet(SOURCE),
            W::RefNull(NULL_REF),
            W::RefNull(NULL_REF),
            W::I32Const(-1),
            W::GlobalGet(value),
            W::Call(init),
            W::LocalGet(TARGET_SELECTOR),
        ]);
    } else {
        code.push(W::Call(word(message, linker)));
        validation_cause(reason, linker, code)?;
    }
    code.extend([
        if reason == "NO_TRUST_ANCHOR" {
            W::RefNull(NULL_REF)
        } else {
            W::LocalGet(1)
        },
        W::LocalGet(INVALID_INDEX),
        W::GlobalGet(value),
        W::Call(init),
        W::LocalGet(ERROR),
        W::Throw(super::super::exceptions::TAG),
    ]);
    Ok(())
}

fn algorithm_detail<R: Read + Seek>(
    generic: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let array = linker.classes.load(CERT_ARRAY)?;
    let certificate = Builtin::Crypto(Class::X509Certificate);
    let signature = virtual_call(certificate, "getSigAlgName", STRING, linker)?;
    let starts = virtual_call(
        Builtin::String,
        "startsWith",
        "(Ljava/lang/String;)Z",
        linker,
    )?;
    let concat = virtual_call(
        Builtin::String,
        "concat",
        "(Ljava/lang/String;)Ljava/lang/String;",
        linker,
    )?;
    code.extend([
        W::Block(BlockType::Result(PAYLOAD)),
        W::LocalGet(INVALID_INDEX),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
        W::Call(word(generic, linker)),
        W::Br(1),
        W::End,
        W::LocalGet(NATIVE_CHAIN),
        cast(array),
        W::LocalGet(INVALID_INDEX),
        W::ArrayGet(array),
        W::LocalTee(TARGET_SELECTOR),
        W::Call(signature),
        W::LocalSet(SOURCE),
    ]);
    for digest in ["MD2", "MD5"] {
        code.extend([
            W::LocalGet(SOURCE),
            W::Call(word(digest, linker)),
            W::Call(starts),
            W::If(BlockType::Empty),
        ]);
        if linker.classes.target_release() >= 21 {
            let subject = virtual_call(
                certificate,
                "getSubjectX500Principal",
                "()Ljavax/security/auth/x500/X500Principal;",
                linker,
            )?;
            let text = virtual_call(
                Builtin::Crypto(Class::X500Principal),
                "toString",
                STRING,
                linker,
            )?;
            code.extend([
                W::Call(word(
                    "Algorithm constraints check failed on disabled algorithm: ",
                    linker,
                )),
                W::Call(word(digest, linker)),
                W::Call(concat),
                W::Call(word(" used with certificate: ", linker)),
                W::Call(concat),
                W::LocalGet(TARGET_SELECTOR),
                W::Call(subject),
                W::Call(text),
                W::Call(concat),
            ]);
        } else {
            code.extend([
                W::Call(word(
                    "Algorithm constraints check failed on signature algorithm: ",
                    linker,
                )),
                W::LocalGet(SOURCE),
                W::Call(concat),
            ]);
        }
        code.extend([W::Br(1), W::End]);
    }
    code.extend([W::Call(word(generic, linker)), W::End]);
    Ok(())
}

fn policy<R: Read + Seek>(
    operation: Policy,
    caller: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    const COLLECTIONS: Builtin = Builtin::Collections(Collection::Collections);
    const ANY: &str = "2.5.29.32.0";
    policy_tree::is_empty(caller, code);
    code.push(W::If(BlockType::Empty));
    match operation {
        Policy::Parent => code.push(W::RefNull(NULL_REF)),
        Policy::Depth | Policy::Critical => code.push(W::I32Const(0)),
        Policy::Identifier => code.push(W::Call(word(ANY, linker))),
        Policy::Text => code.push(W::Call(word("anyPolicy  ROOT\n", linker))),
        Policy::Children => code.push(W::Call(static_call(
            caller,
            COLLECTIONS,
            "emptyIterator",
            "()Ljava/util/Iterator;",
            linker,
        )?)),
        Policy::Qualifiers => code.push(W::Call(static_call(
            caller,
            COLLECTIONS,
            "emptySet",
            "()Ljava/util/Set;",
            linker,
        )?)),
        Policy::Expected => code.extend([
            W::Call(word(ANY, linker)),
            W::Call(static_call(
                caller,
                COLLECTIONS,
                "singleton",
                "(Ljava/lang/Object;)Ljava/util/Set;",
                linker,
            )?),
        ]),
    }
    code.extend([W::Return, W::End]);
    policy_tree::node(operation, caller, linker, code)
}

fn validation_cause<R: Read + Seek>(
    reason: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    use super::super::exceptions;
    let (class, message) = match reason {
        "INVALID_SIGNATURE" => (
            Class::SignatureException,
            W::Call(word("Signature does not match.", linker)),
        ),
        "EXPIRED" => (
            Class::CertificateExpired,
            validity_message(true, linker, code)?,
        ),
        "NOT_YET_VALID" => (
            Class::CertificateNotYetValid,
            validity_message(false, linker, code)?,
        ),
        _ => {
            code.push(W::RefNull(NULL_REF));
            return Ok(());
        }
    };
    let class = linker.exception(Builtin::Crypto(class));
    code.extend(exceptions::new_throwable(
        class,
        W::RefNull(NULL_REF),
        message,
        false,
    ));
    Ok(())
}

fn validity_message<R: Read + Seek>(
    expired: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<W<'static>> {
    let bound = if expired {
        "getNotAfter"
    } else {
        "getNotBefore"
    };
    let label = if expired { "NotAfter: " } else { "NotBefore: " };
    let certs = linker.classes.load(CERT_ARRAY)?;
    let cert = Builtin::Crypto(Class::X509Certificate);
    let date = virtual_call(cert, bound, "()Ljava/util/Date;", linker)?;
    let format = virtual_call(Builtin::Date, "toString", STRING, linker)?;
    let concat = virtual_call(
        Builtin::String,
        "concat",
        "(Ljava/lang/String;)Ljava/lang/String;",
        linker,
    )?;
    code.extend([
        W::Call(word(label, linker)),
        W::LocalGet(NATIVE_CHAIN),
        cast(certs),
        W::LocalGet(INVALID_INDEX),
        W::ArrayGet(certs),
        W::Call(date),
        W::Call(format),
        W::Call(concat),
        W::LocalSet(SOURCE),
    ]);
    Ok(W::LocalGet(SOURCE))
}

// PKIX traverses from the trust anchor towards the target. Expose the original
// path's target-first index when a checker rejects a certificate.
fn checkers<R: Read + Seek>(
    caller: u32,
    base: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    use crate::wasm::bytecode::exceptions;
    use W::*;
    const E: BlockType = BlockType::Empty;
    let (list, certs, checker, extensions, error) = (base, base + 1, base + 2, base + 3, base + 4);
    let (index, j, count, wrapped, cause) = (base + 5, base + 6, base + 7, base + 8, base + 9);
    let api = Builtin::Crypto(Class::PkixChecker);
    let failure = Builtin::Crypto(Class::CertPathValidatorError);
    let (ex, init) = collections::constructor(caller, failure, CONSTRUCTOR, l)?;
    let (set, new_set) =
        collections::constructor(caller, Builtin::Collections(Collection::HashSet), "()V", l)?;
    let size = virtual_call(LIST, "size", "()I", l)?;
    let get = virtual_call(LIST, "get", "(I)Ljava/lang/Object;", l)?;
    c.extend([
        LocalGet(list),
        Call(size),
        LocalTee(count),
        If(E),
        LocalGet(1),
        Call(virtual_call(
            PATH,
            "getCertificates",
            "()Ljava/util/List;",
            l,
        )?),
        LocalTee(certs),
        Call(size),
        LocalSet(index),
        Block(E),
        Loop(E),
        LocalGet(index),
        I32Eqz,
        BrIf(1),
        LocalGet(index),
        I32Const(1),
        I32Sub,
        LocalSet(index),
        StructNewDefault(set),
        LocalTee(extensions),
        Call(new_set),
        I32Const(0),
        LocalSet(j),
        Loop(E),
        LocalGet(list),
        LocalGet(j),
        Call(get),
        LocalSet(checker),
        // The built-in checker needs the entire path and its trust anchor.
        // It was already run above, before the application callbacks.
        LocalGet(checker),
        RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(
            Builtin::Crypto(Class::ProviderRevocationChecker)))),
        I32Eqz,
        If(E),
        LocalGet(index),
        I32Const(1),
        I32Add,
        LocalGet(certs),
        Call(size),
        I32Eq,
        If(E),
        LocalGet(checker),
        I32Const(0),
        Call(virtual_call(api, "init", "(Z)V", l)?),
        End,
        Block(E),
    ]);
    exceptions::open_catch(c);
    c.extend([
        LocalGet(checker),
        LocalGet(certs),
        LocalGet(index),
        Call(get),
        LocalGet(extensions),
        Call(virtual_call(
            api,
            "check",
            "(Ljava/security/cert/Certificate;Ljava/util/Collection;)V",
            l,
        )?),
        Br(2),
    ]);
    exceptions::close_catch(c);
    c.extend([
        LocalTee(error),
        RefTestNonNull(HeapType::Concrete(ex)),
        I32Eqz,
        If(E),
        LocalGet(error),
        Throw(exceptions::TAG),
        End,
        StructNewDefault(ex),
        LocalTee(wrapped),
        LocalGet(error),
        Call(virtual_call(Builtin::Throwable, "getMessage", STRING, l)?),
        LocalGet(error),
        Call(virtual_call(
            Builtin::Throwable,
            "getCause",
            "()Ljava/lang/Throwable;",
            l,
        )?),
        LocalTee(cause),
        RefIsNull,
        If(BlockType::Result(PAYLOAD)),
        LocalGet(error),
        Else,
        LocalGet(cause),
        End,
        LocalGet(1),
        LocalGet(index),
        LocalGet(error),
        Call(virtual_call(
            failure,
            "getReason",
            "()Ljava/security/cert/CertPathValidatorException$Reason;",
            l,
        )?),
        Call(init),
        LocalGet(wrapped),
        Throw(exceptions::TAG),
        End,
        End,
        LocalGet(j),
        I32Const(1),
        I32Add,
        LocalTee(j),
        LocalGet(count),
        I32LtU,
        BrIf(0),
        End,
        Br(0),
        End,
        End,
        End,
    ]);
    Ok(())
}
