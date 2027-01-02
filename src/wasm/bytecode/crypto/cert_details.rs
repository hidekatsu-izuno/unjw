//! Java X.509 validity checks and defensive certificate details.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::java::classfile::{ABSTRACT, PUBLIC};
use crate::wasm::bytecode::{
    concat::word,
    documents::{nonnull, virtual_call},
    exceptions,
    instant::static_call,
};

use super::{Builtin, Class, Import, Linker, PAYLOAD, STRING, native};

const DATE: &str = "()Ljava/util/Date;";
const VERIFY_NAMED: &str = "(Ljava/security/PublicKey;Ljava/lang/String;)V";
const VERIFY_PROVIDER: &str = "(Ljava/security/PublicKey;Ljava/security/Provider;)V";
const VERIFY: &str = "(Ljava/security/PublicKey;)V";

#[derive(Clone, Copy)]
pub(super) enum Method {
    Abstract,
    Version,
    Date(bool),
    Binary(bool),
    Validity(bool),
    Verify,
    VerifyProvider(bool),
    VerifySubclass,
    Unsupported,
    UniqueId(bool),
    Description,
    Algorithm(bool),
    Parameters,
    KeyUsage,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Class::X509Certificate, "getVersion", "()I") => Self::Abstract,
        (Class::X509Certificate, "getNotBefore" | "getNotAfter", DATE) => Self::Abstract,
        (Class::X509Certificate, "getSignature" | "getTBSCertificate", "()[B") => Self::Abstract,
        (Class::X509Certificate, "getSigAlgName" | "getSigAlgOID", STRING) => Self::Abstract,
        (Class::X509Certificate, "getSigAlgParams", "()[B") => Self::Abstract,
        (Class::X509Certificate, "getKeyUsage", "()[Z") => Self::Abstract,
        (Class::CertificateImpl, "getKeyUsage", "()[Z") => Self::KeyUsage,
        (Class::X509Certificate, "checkValidity", "()V" | "(Ljava/util/Date;)V") => Self::Abstract,
        (Class::Certificate, "verify", VERIFY | VERIFY_NAMED) => Self::Abstract,
        (Class::Certificate, "verify", VERIFY_PROVIDER) => Self::Unsupported,
        (Class::Certificate, "toString", STRING) => Self::Abstract,
        (Class::X509Certificate, "verify", VERIFY_PROVIDER) => Self::VerifySubclass,
        (Class::X509Certificate, "getIssuerUniqueID" | "getSubjectUniqueID", "()[Z") => Self::Abstract,
        (Class::CertificateImpl, "verify", VERIFY_NAMED | VERIFY_PROVIDER) => Self::VerifyProvider(descriptor == VERIFY_NAMED),
        (Class::CertificateImpl, "toString", STRING) => Self::Description,
        (Class::CertificateImpl, "getIssuerUniqueID" | "getSubjectUniqueID", "()[Z") => Self::UniqueId(name == "getSubjectUniqueID"),
        (Class::CertificateImpl, "getVersion", "()I") => Self::Version,
        (Class::CertificateImpl, "getNotBefore" | "getNotAfter", DATE) => Self::Date(name == "getNotAfter"),
        (Class::CertificateImpl, "getSignature" | "getTBSCertificate", "()[B") => Self::Binary(name == "getTBSCertificate"),
        (Class::CertificateImpl, "checkValidity", "()V" | "(Ljava/util/Date;)V") => Self::Validity(descriptor != "()V"),
        (Class::CertificateImpl, "verify", VERIFY) => Self::Verify,
        (Class::CertificateImpl, "getSigAlgName" | "getSigAlgOID", STRING) => Self::Algorithm(name == "getSigAlgOID"),
        (Class::CertificateImpl, "getSigAlgParams", "()[B") => Self::Parameters,
    }

    pub(super) fn access(self) -> u16 {
        PUBLIC
            | if matches!(self, Self::Abstract) {
                ABSTRACT
            } else {
                0
            }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Abstract => code.push(W::Unreachable),
            Self::Unsupported => crate::wasm::bytecode::documents::throw(
                Builtin::UnsupportedOperationException,
                linker,
                code,
            ),
            Self::VerifyProvider(named) => {
                return super::cert_verify::with_provider(class, Some(named), linker, code);
            }
            Self::VerifySubclass => {
                return super::cert_verify::with_provider(class, None, linker, code);
            }
            Self::UniqueId(subject) => {
                native(class, code);
                code.extend([
                    W::I32Const(i32::from(subject)),
                    W::I32Const(0),
                    W::ArrayNewDefault(linker.classes.load("[Z")?),
                    W::Call(linker.import(Import::CertificateUniqueId)),
                ]);
            }
            Self::Description => {
                native(class, code);
                code.extend([
                    W::I32Const(0),
                    W::ArrayNewDefault(linker.classes.load("[C")?),
                    W::Call(linker.import(Import::CertificateDescription)),
                    W::StructNew(linker.runtime_string()),
                    // OpenSSL and Java use different names for the same OID.
                    W::Call(word("Signature Algorithm: ", linker)),
                    W::LocalGet(0),
                    W::Call(virtual_call(Builtin::Crypto(Class::X509Certificate), "getSigAlgName", STRING, linker)?),
                    W::Call(linker.concatenate_strings(3)),
                ]);
            }
            Self::Version => {
                native(class, code);
                code.push(W::Call(linker.import(Import::CertificateVersion)));
            }
            Self::KeyUsage => {
                native(class, code);
                code.extend([
                    W::I32Const(0),
                    W::ArrayNewDefault(linker.classes.load("[Z")?),
                    W::Call(linker.import(Import::CertificateKeyUsage)),
                ]);
            }
            Self::Date(after) => {
                certificate_date(class, after, linker, code);
                code.extend([
                    crate::wasm::bytecode::date::EMPTY_PENDING,
                    W::StructNew(linker.builtin_instance(Builtin::Date)),
                ]);
            }
            Self::Binary(tbs) => {
                native(class, code);
                code.extend([
                    W::I32Const(i32::from(tbs)),
                    W::I32Const(0),
                    W::ArrayNewDefault(linker.classes.load("[B")?),
                    W::Call(linker.import(Import::CertificateBinary)),
                ]);
            }
            Self::Validity(dated) => return validity(class, dated, linker, code),
            Self::Verify => return super::cert_verify::emit(class, linker, code),
            Self::Algorithm(oid) => {
                native(class, code);
                let mode = if oid {
                    1
                } else if linker.classes.target_release() == 8 {
                    2
                } else {
                    0
                };
                code.extend([
                    W::I32Const(mode),
                    W::I32Const(0),
                    W::ArrayNewDefault(linker.classes.load("[C")?),
                    W::Call(linker.import(Import::CertificateAlgorithm)),
                    W::StructNew(linker.runtime_string()),
                ]);
            }
            Self::Parameters => {
                native(class, code);
                code.extend([
                    W::I32Const(0),
                    W::ArrayNewDefault(linker.classes.load("[B")?),
                    W::Call(linker.import(Import::CertificateParameters)),
                ]);
            }
        }
        Ok(Vec::new())
    }
}

fn certificate_date<R: Read + Seek>(
    class: u32,
    after: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    native(class, code);
    code.extend([
        W::I32Const(i32::from(after)),
        W::Call(linker.import(Import::CertificateDate)),
    ]);
}

fn validity<R: Read + Seek>(
    class: u32,
    dated: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let now = if dated { 2 } else { 1 };
    let (bound, message) = (now + 1, now + 2);
    if dated {
        nonnull(1, linker, code);
        code.extend([
            W::LocalGet(1),
            W::Call(virtual_call(Builtin::Date, "getTime", "()J", linker)?),
        ]);
    } else {
        code.push(W::Call(static_call(
            class,
            Builtin::System,
            "currentTimeMillis",
            "()J",
            linker,
        )?));
    }
    code.push(W::LocalSet(now));
    let date = linker.builtin_instance(Builtin::Date);
    let format = virtual_call(Builtin::Date, "toString", STRING, linker)?;
    let concat = virtual_call(
        Builtin::String,
        "concat",
        "(Ljava/lang/String;)Ljava/lang/String;",
        linker,
    )?;
    for (after, error, label, comparison) in [
        (
            false,
            Class::CertificateNotYetValid,
            "NotBefore: ",
            W::I64GtS,
        ),
        (true, Class::CertificateExpired, "NotAfter: ", W::I64LtS),
    ] {
        certificate_date(class, after, linker, code);
        code.extend([
            W::LocalTee(bound),
            W::LocalGet(now),
            comparison,
            W::If(BlockType::Empty),
            W::Call(word(label, linker)),
            W::LocalGet(bound),
            crate::wasm::bytecode::date::EMPTY_PENDING,
            W::StructNew(date),
            W::Call(format),
            W::Call(concat),
            W::LocalSet(message),
        ]);
        exceptions::throw_new_with_message(
            linker.exception(Builtin::Crypto(error)),
            W::LocalGet(message),
            code,
        );
        code.push(W::End);
    }
    Ok(vec![ValType::I64, ValType::I64, PAYLOAD])
}
