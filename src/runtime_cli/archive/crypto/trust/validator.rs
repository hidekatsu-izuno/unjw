//! Validate a supplied, ordered Java PKIX certificate path.

mod named;
mod policy;
mod revocation;

use std::{ffi::c_void, ptr::null_mut};

use foreign_types::ForeignTypeRef;
use openssl::{
    asn1::{Asn1Time, Asn1TimeRef},
    error::ErrorStack,
    nid::Nid,
    pkey::{Id, PKey, PKeyRef, Public},
    stack::Stack,
    x509::{
        X509, X509Name, X509NameRef, X509Ref, X509StoreContext,
        store::X509StoreBuilder,
        verify::{X509VerifyFlags, X509VerifyParam},
    },
};
use openssl_sys as ffi;
use wasmtime::{Caller, ExternRef, Linker, Result};

use super::{GuestArray, Handle, Import, abi, cert_path, certificate};
use unjw::wasm::archive_runtime::crypto::path_validation as status;

type Failure = (i32, i32);
type Validation = std::result::Result<(i32, PKey<Public>), Failure>;
type GuestValidation = (i32, i32, i32, Option<Handle>);

enum Anchor {
    Certificate(X509),
    NameKey(X509Name, PKey<Public>),
}

// OpenSSL reserves ex-data slot zero for application data.
const APP_DATA: i32 = 0;

struct ExternalAnchor {
    depth: i32,
    sole_name_constraints: bool,
}

unsafe extern "C" {
    fn X509_STORE_CTX_set_ex_data(
        context: *mut ffi::X509_STORE_CTX,
        index: i32,
        data: *mut c_void,
    ) -> i32;
    fn X509_STORE_CTX_set_verify_cb(
        context: *mut ffi::X509_STORE_CTX,
        callback: unsafe extern "C" fn(i32, *mut ffi::X509_STORE_CTX) -> i32,
    );
    fn X509_policy_check(
        tree: *mut *mut c_void,
        explicit_policy: *mut i32,
        certificates: *mut ffi::stack_st_X509,
        policies: *mut ffi::stack_st_ASN1_OBJECT,
        flags: u32,
    ) -> i32;
    fn X509_policy_tree_free(tree: *mut c_void);
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut crate::runtime_cli::archive::Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::CertificatePathValidateAnchors.name(),
        move |mut caller: Caller<'_, T>,
              path: GuestArray,
              anchors: GuestArray,
              named: GuestArray,
              millis: i64,
              revocation: i32| {
            let rules = super::restrictions(runtime(caller.data_mut()));
            validate_guest(
                &mut caller,
                rules.as_deref(),
                &path,
                &anchors,
                Some(&named),
                millis,
                revocation != 0,
            )
        },
    )?;
    revocation::link(linker)?;
    policy::link(linker)
}

fn validate_guest<T>(
    caller: &mut Caller<'_, T>,
    rules: Option<&super::tls::policy::Rules>,
    path: &GuestArray,
    anchors: &GuestArray,
    named: Option<&GuestArray>,
    millis: i64,
    revocation: bool,
) -> Result<GuestValidation> {
    let count = path.len(&*caller)?;
    let mut certificates = Vec::with_capacity(count as usize);
    for index in 0..count {
        let Some(cert) = certificate(caller, path, index)? else {
            return Ok((status::UNSPECIFIED, index as i32, -1, None));
        };
        certificates.push(cert);
    }
    let count = anchors.len(&*caller)?;
    if let Some(named) = named {
        wasmtime::ensure!(
            named.len(&*caller)? == count,
            "PKIX trust anchor array lengths differ"
        );
    }
    let mut trusted = Vec::new();
    for index in 0..count {
        let anchor = if let Some(cert) = certificate(caller, anchors, index)? {
            Some(Anchor::Certificate(cert))
        } else if let Some(named) = named {
            named::read(caller, named, index)?
        } else {
            None
        };
        if let Some(anchor) = anchor {
            trusted.push((index as i32, anchor));
        }
    }
    if let Some(rules) = rules {
        for (index, cert) in certificates.iter().enumerate().rev() {
            if !rules.certificates.permits(
                cert,
                millis,
                super::tls::certificates::Usage::Generic,
                false,
            ) {
                return Ok((status::ALGORITHM_CONSTRAINED, index as i32, -1, None));
            }
        }
    }
    match validate(&certificates, &trusted, millis, revocation) {
        Ok((anchor, key)) => Ok((status::OK, -1, anchor, Some(ExternRef::new(caller, key)?))),
        Err((reason, index)) => Ok((reason, index, -1, None)),
    }
}

fn validate(path: &[X509], trusted: &[(i32, Anchor)], millis: i64, revocation: bool) -> Validation {
    let mut failure = (status::NO_TRUST_ANCHOR, -1);
    for (index, anchor) in trusted {
        if let (Some(last), Anchor::Certificate(anchor)) = (path.last(), anchor) {
            match anchor_matches(last, anchor) {
                Ok(true) => {}
                Ok(false) => continue,
                Err(_) => {
                    failure = (status::UNSPECIFIED, -1);
                    continue;
                }
            }
        }
        match verify(path, anchor, millis) {
            Ok(Ok(key)) => {
                if revocation && !path.is_empty() {
                    // No CertStore, CRL source, or responder is exposed through this import.
                    return Err((status::REVOCATION_UNKNOWN, path.len() as i32 - 1));
                }
                return Ok((*index, key));
            }
            Ok(Err(error)) => failure = error,
            Err(_) => failure = (status::UNSPECIFIED, -1),
        }
    }
    Err(failure)
}

fn anchor_matches(last: &X509Ref, anchor: &X509Ref) -> std::result::Result<bool, ErrorStack> {
    if !last.issuer_name().try_cmp(anchor.subject_name())?.is_eq() {
        return Ok(false);
    }
    if let (Some(authority), Some(subject)) = (last.authority_key_id(), anchor.subject_key_id()) {
        if authority.as_slice() != subject.as_slice() {
            return Ok(false);
        }
    }
    if let Some(serial) = last.authority_serial() {
        if anchor.version() >= 2 && serial != anchor.serial_number() {
            return Ok(false);
        }
    }
    Ok(true)
}

fn verify(
    path: &[X509],
    anchor: &Anchor,
    millis: i64,
) -> std::result::Result<std::result::Result<PKey<Public>, Failure>, ErrorStack> {
    let (issuer, key) = match anchor {
        Anchor::Certificate(cert) => (cert.subject_name(), cert.public_key()?),
        Anchor::NameKey(name, key) => (name.as_ref(), key.clone()),
    };
    let Some(last) = path.last() else {
        return Ok(Ok(key));
    };
    if let Some(error) = check_ordered_path(path, issuer, key, millis)? {
        return Ok(Err(error));
    }

    let anchor = match anchor {
        Anchor::Certificate(cert) => cert,
        // OpenSSL's store accepts certificate endpoints. We have already checked
        // every signature, including the last one against the trusted bare key.
        // Use that verified last certificate as the endpoint for the remaining
        // OpenSSL checks over the exact supplied chain.
        Anchor::NameKey(_, _) => last,
    };
    // check_ordered_path already checked the Java date, usage, issuer and
    // signature constraints. Only accept an exact OS-verified path. Keep the
    // detailed checks for Java-specific anchor semantics and error indices.
    #[cfg(any(windows, target_os = "macos"))]
    if path.last() != Some(anchor) {
        let input = path.iter().map(|cert| cert.to_der())
            .collect::<std::result::Result<Vec<_>, _>>()?;
        if input.iter().all(|der| unjw_crypto::usage::ordinary_path_certificate(der))
            && super::tls::platform::exact_path(&input, &anchor.to_der()?, millis)
        {
            return path[0].public_key().map(Ok);
        }
    }
    let mut store = X509StoreBuilder::new()?;
    let mut settings = X509VerifyParam::new()?;
    let distinct_anchor = usize::from(path.last() != Some(anchor));
    // Java checks the supplied certificate dates in milliseconds and does not apply
    // certificate validity to the external trust anchor.
    let mut flags = X509VerifyFlags::PARTIAL_CHAIN | X509VerifyFlags::NO_CHECK_TIME;
    if distinct_anchor != 0 {
        flags |= X509VerifyFlags::POLICY_CHECK;
    }
    settings.set_flags(flags)?;
    settings.set_depth(path.len() as i32);
    store.set_param(&settings)?;
    store.add_cert(anchor.clone())?;
    let mut untrusted = Stack::new()?;
    for certificate in &path[1..] {
        untrusted.push(certificate.clone())?;
    }
    let mut external = ExternalAnchor {
        depth: path.len() as i32,
        sole_name_constraints: has_name_constraints(anchor)?
            && path.iter().try_fold(true, |sole, cert| {
                Ok::<_, ErrorStack>(sole && !has_name_constraints(cert)?)
            })?,
    };
    let mut context = X509StoreContext::new()?;
    context.init(&store.build(), &path[0], &untrusted, |context| {
        if distinct_anchor != 0 {
            // SAFETY: the initialized context is private to this validation.
            // external stays live and stationary through verify_cert.
            unsafe {
                if X509_STORE_CTX_set_ex_data(
                    context.as_ptr(),
                    APP_DATA,
                    (&raw mut external).cast(),
                ) != 1
                {
                    return Err(ErrorStack::get());
                }
                X509_STORE_CTX_set_verify_cb(context.as_ptr(), check_external_anchor);
            }
        }
        if !context.verify_cert()? {
            let reason = native_reason(context.error().as_raw());
            let depth = context.error_depth() as usize;
            let index = path
                .get(depth)
                .filter(|cert| {
                    context
                        .current_cert()
                        .is_some_and(|current| *cert == current)
                })
                .map_or(-1, |_| depth as i32);
            return Ok(Err((reason, index)));
        }
        // OpenSSL is also a path builder. A shorter or rearranged chain is not
        // evidence that all supplied certificates were validated in their order.
        let exact_path = context.chain().is_some_and(|chain| {
            chain.len() == path.len() + distinct_anchor
                && chain
                    .iter()
                    .zip(path)
                    .all(|(actual, expected)| actual == expected)
                && chain.get(chain.len() - 1) == Some(anchor)
        });
        if !exact_path {
            return Ok(Err((status::NAME_CHAINING, -1)));
        }
        if distinct_anchor == 0 {
            if let Some(error) = check_collapsed_policy(path, anchor)? {
                return Ok(Err(error));
            }
        }
        path[0].public_key().map(Ok)
    })
}

/// # Safety
/// OpenSSL must pass a live verification context whose APP_DATA points to the
/// borrowed ExternalAnchor installed for this verification.
unsafe extern "C" fn check_external_anchor(ok: i32, context: *mut ffi::X509_STORE_CTX) -> i32 {
    if ok != 0 {
        return ok;
    }
    // SAFETY: The private verification context is live and APP_DATA
    // was set to its ExternalAnchor before the callback was installed.
    let (context, index) = unsafe {
        (
            openssl::x509::X509StoreContextRef::from_ptr(context),
            openssl::ex_data::Index::<X509StoreContext, ExternalAnchor>::from_raw(APP_DATA),
        )
    };
    let Some(external) = context.ex_data(index) else {
        return 0;
    };
    let depth = context.error_depth() as i32;
    let error = context.error().as_raw();
    // Java obtains the external anchor's name and verification key out of band.
    // Apply certificate constraints from the supplied path itself.
    let anchor_constraints = depth == external.depth
        && matches!(
            error,
            ffi::X509_V_ERR_INVALID_CA
                | ffi::X509_V_ERR_INVALID_NON_CA
                | ffi::X509_V_ERR_PATH_LENGTH_EXCEEDED
                | ffi::X509_V_ERR_KEYUSAGE_NO_CERTSIGN
        );
    let anchor_name = external.sole_name_constraints
        && (0..external.depth).contains(&depth)
        && matches!(
            error,
            ffi::X509_V_ERR_PERMITTED_VIOLATION | ffi::X509_V_ERR_EXCLUDED_VIOLATION
        );
    i32::from(anchor_constraints || anchor_name)
}

fn has_name_constraints(certificate: &X509Ref) -> std::result::Result<bool, ErrorStack> {
    Ok(super::cert_details::extension(&certificate.to_der()?, 30).is_some())
}

fn check_collapsed_policy(
    path: &[X509],
    anchor: &X509,
) -> std::result::Result<Option<Failure>, ErrorStack> {
    // OpenSSL's policy checker skips the top-most item as the external anchor.
    // Append it separately so a matching certificate in the input is checked.
    let mut certificates = Stack::new()?;
    for cert in path.iter().chain(std::iter::once(anchor)) {
        certificates.push(cert.clone())?;
    }
    let mut tree = null_mut();
    let mut explicit_policy = 0;
    // SAFETY: OpenSSL borrows the certificates for this call. The tree output,
    // which can be null, is owned here and released exactly once.
    let result = unsafe {
        let result = X509_policy_check(
            &mut tree,
            &mut explicit_policy,
            certificates.as_ptr(),
            null_mut(),
            0,
        );
        X509_policy_tree_free(tree);
        result
    };
    Ok(match result {
        1 => None,
        -2 => Some((status::INVALID_POLICY, 0)),
        -1 => {
            let index = path.iter().rposition(|cert| {
                // SAFETY: every path element owns a live OpenSSL certificate.
                unsafe {
                    ffi::X509_get_extension_flags(cert.as_ptr()) & ffi::EXFLAG_INVALID_POLICY != 0
                }
            });
            Some((
                status::INVALID_POLICY,
                index.map_or(-1, |index| index as i32),
            ))
        }
        _ => Some((status::UNSPECIFIED, -1)),
    })
}

fn check_ordered_path<'a>(
    path: &'a [X509],
    mut issuer: &'a X509NameRef,
    mut issuer_key: PKey<Public>,
    millis: i64,
) -> std::result::Result<Option<Failure>, ErrorStack> {
    let epoch = Asn1Time::from_unix(0)?;
    let mut remaining = path.len() as i32;
    for (index, cert) in path.iter().enumerate().rev() {
        let key = cert.public_key()?;
        let algorithm = cert.signature_algorithm().object().nid();
        let weak_signature = algorithm
            .signature_algorithms()
            .is_some_and(|algorithm| matches!(algorithm.digest, Nid::MD2 | Nid::MD5));
        if weak_signature || small_key(&key) || small_key(&issuer_key) {
            return Ok(Some((status::ALGORITHM_CONSTRAINED, index as i32)));
        }
        // An absent extension permits all uses. Invalid extensions remain empty.
        let mask = if index == 0 { 0xfe } else { unjw_crypto::usage::CERT_SIGN };
        if !unjw_crypto::usage::allows_key(&cert.to_der()?, mask, true) {
            return Ok(Some((status::INVALID_KEY_USAGE, index as i32)));
        }
        if index != 0 {
            let self_issued = cert.subject_name().try_cmp(cert.issuer_name())?.is_eq();
            let constraint = if cert.version() < 2 && index + 1 == path.len() && self_issued {
                i32::MAX
            } else {
                cert_path::basic_constraints(cert)
            };
            if constraint < 0 {
                return Ok(Some((status::NOT_CA, index as i32)));
            }
            if !self_issued {
                if remaining == 0 {
                    return Ok(Some((status::PATH_TOO_LONG, index as i32)));
                }
                remaining -= 1;
            }
            remaining = remaining.min(constraint);
        }
        if millis < time_millis(&epoch, cert.not_before())? {
            return Ok(Some((status::NOT_YET_VALID, index as i32)));
        }
        if millis > time_millis(&epoch, cert.not_after())? {
            return Ok(Some((status::EXPIRED, index as i32)));
        }
        if !cert.issuer_name().try_cmp(issuer)?.is_eq() {
            return Ok(Some((status::NAME_CHAINING, index as i32)));
        }
        if !super::cert_verify::verify(cert, &issuer_key).unwrap_or(false) {
            return Ok(Some((status::INVALID_SIGNATURE, index as i32)));
        }
        issuer = cert.subject_name();
        issuer_key = key;
    }
    Ok(None)
}

fn time_millis(epoch: &Asn1TimeRef, time: &Asn1TimeRef) -> std::result::Result<i64, ErrorStack> {
    let span = epoch.diff(time)?;
    Ok((i64::from(span.days) * 86_400 + i64::from(span.secs)) * 1_000)
}

fn small_key(key: &PKeyRef<Public>) -> bool {
    match key.id() {
        Id::RSA | Id::RSA_PSS | Id::DSA => key.bits() < 1_024,
        Id::EC => key.bits() < 224,
        _ => false,
    }
}

fn native_reason(reason: i32) -> i32 {
    match reason {
        ffi::X509_V_ERR_CERT_NOT_YET_VALID => status::NOT_YET_VALID,
        ffi::X509_V_ERR_CERT_HAS_EXPIRED => status::EXPIRED,
        ffi::X509_V_ERR_CERT_SIGNATURE_FAILURE
        | ffi::X509_V_ERR_UNABLE_TO_DECRYPT_CERT_SIGNATURE => status::INVALID_SIGNATURE,
        ffi::X509_V_ERR_EE_KEY_TOO_SMALL
        | ffi::X509_V_ERR_CA_KEY_TOO_SMALL
        | ffi::X509_V_ERR_CA_MD_TOO_WEAK => status::ALGORITHM_CONSTRAINED,
        ffi::X509_V_ERR_UNABLE_TO_GET_ISSUER_CERT
        | ffi::X509_V_ERR_UNABLE_TO_GET_ISSUER_CERT_LOCALLY
        | ffi::X509_V_ERR_SELF_SIGNED_CERT_IN_CHAIN
        | ffi::X509_V_ERR_SUBJECT_ISSUER_MISMATCH
        | ffi::X509_V_ERR_AKID_SKID_MISMATCH
        | ffi::X509_V_ERR_AKID_ISSUER_SERIAL_MISMATCH => status::NAME_CHAINING,
        ffi::X509_V_ERR_CERT_UNTRUSTED | ffi::X509_V_ERR_CERT_REJECTED => status::NO_TRUST_ANCHOR,
        ffi::X509_V_ERR_INVALID_CA | ffi::X509_V_ERR_INVALID_NON_CA => status::NOT_CA,
        ffi::X509_V_ERR_PATH_LENGTH_EXCEEDED | ffi::X509_V_ERR_CERT_CHAIN_TOO_LONG => {
            status::PATH_TOO_LONG
        }
        ffi::X509_V_ERR_KEYUSAGE_NO_CERTSIGN | ffi::X509_V_ERR_KEYUSAGE_NO_DIGITAL_SIGNATURE => {
            status::INVALID_KEY_USAGE
        }
        ffi::X509_V_ERR_UNHANDLED_CRITICAL_EXTENSION => status::UNRECOGNIZED_CRITICAL,
        ffi::X509_V_ERR_PERMITTED_VIOLATION
        | ffi::X509_V_ERR_EXCLUDED_VIOLATION
        | ffi::X509_V_ERR_SUBTREE_MINMAX
        | ffi::X509_V_ERR_UNSUPPORTED_CONSTRAINT_TYPE
        | ffi::X509_V_ERR_UNSUPPORTED_CONSTRAINT_SYNTAX
        | ffi::X509_V_ERR_UNSUPPORTED_NAME_SYNTAX => status::INVALID_NAME,
        ffi::X509_V_ERR_CERT_REVOKED => status::REVOKED,
        ffi::X509_V_ERR_UNABLE_TO_GET_CRL | ffi::X509_V_ERR_UNABLE_TO_GET_CRL_ISSUER => {
            status::REVOCATION_UNKNOWN
        }
        ffi::X509_V_ERR_INVALID_POLICY_EXTENSION | ffi::X509_V_ERR_NO_EXPLICIT_POLICY => {
            status::INVALID_POLICY
        }
        _ => status::UNSPECIFIED,
    }
}
