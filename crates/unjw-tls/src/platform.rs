//! Native trust is scoped to one verification. Never promote peer-supplied
//! certificates or cached platform decisions into the shared SSL context.
use super::{verification::*, *};
use foreign_types::ForeignType;
use openssl::{stack::Stack, x509::X509StoreContextRef};
use std::ffi::c_ulong;
#[cfg(any(windows, target_os = "macos"))]
use std::ffi::{c_int, c_void};

#[cfg(windows)]
use unjw_net::windows_trust as os;
#[cfg(target_os = "macos")]
#[path = "platform/macos.rs"]
mod os;

unsafe extern "C" {
    fn X509_STORE_CTX_set0_trusted_stack(
        ctx: *mut ffi::X509_STORE_CTX,
        stack: *mut ffi::stack_st_X509,
    );
    fn X509_STORE_CTX_set0_untrusted(ctx: *mut ffi::X509_STORE_CTX, stack: *mut ffi::stack_st_X509);
    fn X509_STORE_CTX_set_flags(ctx: *mut ffi::X509_STORE_CTX, flags: c_ulong);
}

#[cfg(any(windows, target_os = "macos"))]
pub fn issuers() -> Vec<X509> {
    // For JSSE enumeration only. Membership here never authorizes a peer.
    os::issuers()
        .unwrap_or_default()
        .iter()
        .filter_map(|der| X509::from_der(der).ok())
        .collect()
}

#[cfg(any(windows, target_os = "macos"))]
pub(super) fn install(builder: &mut SslContextBuilder) {
    // SAFETY: The builder is live and this static callback needs no user data.
    unsafe { SSL_CTX_set_cert_verify_callback(builder.as_ptr(), Some(verify), ptr::null_mut()) }
}

#[cfg(any(windows, target_os = "macos"))]
/// # Safety
/// The callback requires exclusive access to the live OpenSSL store context
/// and its SSL association until verification returns.
unsafe extern "C" fn verify(raw: *mut ffi::X509_STORE_CTX, _: *mut c_void) -> c_int {
    if raw.is_null() {
        return 0;
    }
    // SAFETY: libssl lends the non-null context exclusively to this callback.
    let ctx = unsafe { X509StoreContextRef::from_ptr_mut(raw) };
    if let Some(client) = handshake(ctx).map(|ssl| ssl.is_server()) {
        return c_int::from(check(ctx, client));
    }
    ctx.set_error(X509VerifyResult::APPLICATION_VERIFICATION);
    0
}

#[cfg(any(windows, target_os = "macos"))]
pub fn check(ctx: &mut X509StoreContextRef, client: bool) -> bool {
    check_with(ctx, |input| os::evaluate(input, client))
}

fn check_with(
    ctx: &mut X509StoreContextRef,
    evaluate: impl FnOnce(&[Vec<u8>]) -> Option<Vec<Vec<u8>>>,
) -> bool {
    let result = verify_path(ctx, evaluate);
    if result.is_none() {
        ctx.set_error(X509VerifyResult::APPLICATION_VERIFICATION);
    }
    result == Some(true)
}

fn verify_path(
    ctx: &mut X509StoreContextRef,
    evaluate: impl FnOnce(&[Vec<u8>]) -> Option<Vec<Vec<u8>>>,
) -> Option<bool> {
    let raw = ctx.as_ptr();
    let peer = certificate_chain(ctx, peer_leaf(ctx)?);
    let input = peer
        .iter()
        .map(|cert| cert.to_der())
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    let path = evaluate(&input)?;
    if path.first()? != input.first()? {
        return None;
    }
    let (root, rest) = path.split_last()?;
    let mut trusted = Stack::new().ok()?;
    trusted.push(X509::from_der(root).ok()?).ok()?;
    let mut intermediates = Stack::new().ok()?;
    for der in rest.iter().skip(1) {
        intermediates.push(X509::from_der(der).ok()?).ok()?;
    }
    // Preserve OpenSSL's endpoint, purpose, algorithm and session checks.
    // SAFETY: set0 borrows the two temporary stacks. Restore the peer input and
    // detach the trusted stack before either is freed. The verified chain
    // holds its own certificate references.
    unsafe {
        let original = X509_STORE_CTX_get0_untrusted(raw);
        X509_STORE_CTX_set0_untrusted(raw, intermediates.as_ptr());
        X509_STORE_CTX_set0_trusted_stack(raw, trusted.as_ptr());
        X509_STORE_CTX_set_flags(raw, ffi::X509_V_FLAG_PARTIAL_CHAIN);
        let valid = ffi::X509_verify_cert(raw);
        X509_STORE_CTX_set0_untrusted(raw, original);
        X509_STORE_CTX_set0_trusted_stack(raw, ptr::null_mut());
        Some(valid == 1)
    }
}

/// A stand-alone X509TrustManager has no SSL context. Validate the chain
/// directly for its intended role, leaving hostname checks to JSSE.
#[cfg(any(windows, target_os = "macos"))]
pub fn trusted_peer(
    input: &[Vec<u8>],
    anchors: Option<&[Vec<u8>]>,
    client: bool,
) -> Option<Vec<Vec<u8>>> {
    let path = match anchors {
        None => os::evaluate(input, client)?,
        Some(roots) => {
            let path = os::evaluate_peer(input, roots, client)?;
            if !roots.contains(path.last()?) {
                return None;
            }
            path
        }
    };
    (path.first()? == input.first()?).then_some(path)
}

/// Verify the exact CertPath supplied by the caller. A platform-selected
/// shorter chain or an intermediate from its cache cannot stand in for it.
#[cfg(any(windows, target_os = "macos"))]
pub fn exact_path(input: &[Vec<u8>], anchor: &[u8], millis: i64) -> bool {
    if input.is_empty() || input.iter().any(|cert| cert == anchor) {
        return false;
    }
    let roots = [anchor.to_vec()];
    let Some(chain) = os::build_path(input, &roots, Some(millis.div_euclid(1000))) else {
        return false;
    };
    chain
        .split_last()
        .is_some_and(|(root, path)| root == anchor && path == input)
}

/// PKIX path discovery for an explicit Java CertStore. Disallow network
/// fetching and any OS-cached intermediates absent from the Java inputs.
#[cfg(any(windows, target_os = "macos"))]
pub fn build_path(
    input: &[Vec<u8>],
    anchors: &[Vec<u8>],
    depth: i32,
    when: Option<i64>,
) -> Option<Vec<i32>> {
    let (target, candidates) = input.split_first()?;
    if anchors.is_empty() {
        return None;
    }
    let chain = os::build_path(input, anchors, when)?;
    let (root, path) = chain.split_last()?;
    if chain.first()? != target || (depth >= 0 && path.len().saturating_sub(1) > depth as usize) {
        return None;
    }
    let position = |list: &[Vec<u8>], cert: &[u8]| {
        i32::try_from(list.iter().position(|item| item == cert)?).ok()
    };
    let mut indices = vec![position(anchors, root)?];
    if !path.is_empty() {
        indices.push(-1);
        for cert in &path[1..] {
            indices.push(position(candidates, cert)?);
        }
    }
    Some(indices)
}

#[cfg(test)]
mod tests {
    use super::*;
    use openssl::{
        asn1::Asn1Time,
        ec::{EcGroup, EcKey},
        hash::MessageDigest,
        nid::Nid,
        pkey::PKey,
        x509::{X509Name, X509StoreContext, verify::X509VerifyParam},
    };

    fn leaf() -> X509 {
        let group = EcGroup::from_curve_name(Nid::X9_62_PRIME256V1).unwrap();
        let key = PKey::from_ec_key(EcKey::generate(&group).unwrap()).unwrap();
        let mut name = X509Name::builder().unwrap();
        name.append_entry_by_text("CN", "peer.test").unwrap();
        let name = name.build();
        let mut cert = X509::builder().unwrap();
        cert.set_version(2).unwrap();
        cert.set_subject_name(&name).unwrap();
        cert.set_issuer_name(&name).unwrap();
        cert.set_pubkey(&key).unwrap();
        cert.set_not_before(&Asn1Time::days_from_now(0).unwrap())
            .unwrap();
        cert.set_not_after(&Asn1Time::days_from_now(1).unwrap())
            .unwrap();
        cert.sign(&key, MessageDigest::sha256()).unwrap();
        cert.build()
    }

    #[cfg(any(windows, target_os = "macos"))]
    #[test]
    fn ordered_validation_requires_every_supplied_certificate() {
        use openssl::{bn::BigNum, x509::extension::BasicConstraints};
        let group = EcGroup::from_curve_name(Nid::X9_62_PRIME256V1).unwrap();
        let key = || PKey::from_ec_key(EcKey::generate(&group).unwrap()).unwrap();
        let root_key = key();
        let intermediate_key = key();
        let leaf_key = key();
        let issue =
            |id: u32, issuer: Option<&X509>, subject_key: &PKey<_>, signer: &PKey<_>, ca: bool| {
                let mut name = X509Name::builder().unwrap();
                name.append_entry_by_text("CN", &format!("test-{id}"))
                    .unwrap();
                let name = name.build();
                let mut cert = X509::builder().unwrap();
                cert.set_version(2).unwrap();
                cert.set_serial_number(&BigNum::from_u32(id).unwrap().to_asn1_integer().unwrap())
                    .unwrap();
                cert.set_subject_name(&name).unwrap();
                cert.set_issuer_name(issuer.map_or(name.as_ref(), |cert| cert.subject_name()))
                    .unwrap();
                cert.set_pubkey(subject_key).unwrap();
                cert.set_not_before(&Asn1Time::days_from_now(0).unwrap())
                    .unwrap();
                cert.set_not_after(&Asn1Time::days_from_now(2).unwrap())
                    .unwrap();
                if ca {
                    cert.append_extension(BasicConstraints::new().critical().ca().build().unwrap())
                        .unwrap();
                }
                cert.sign(signer, MessageDigest::sha256()).unwrap();
                cert.build()
            };
        let root = issue(1, None, &root_key, &root_key, true);
        let mid = issue(2, Some(&root), &intermediate_key, &root_key, true);
        let end = issue(3, Some(&mid), &leaf_key, &intermediate_key, false);
        let root = root.to_der().unwrap();
        let input = [end.to_der().unwrap(), mid.to_der().unwrap()];
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64;
        assert!(exact_path(&input, &root, now));
        assert!(!exact_path(&input, &root, 0));
        assert!(!exact_path(&input[..1], &root, now));
        assert!(!exact_path(&input, &input[1], now));
        let mut extra = input.to_vec();
        extra.insert(1, leaf().to_der().unwrap());
        assert!(!exact_path(&extra, &root, now));
    }

    #[cfg(any(windows, target_os = "macos"))]
    #[test]
    fn explicit_path_uses_only_supplied_anchors() {
        let target = leaf().to_der().unwrap();
        let input = [target.clone()];
        assert!(trusted_peer(&input, Some(&[]), false).is_none());
        assert!(trusted_peer(&input, Some(&[leaf().to_der().unwrap()]), true).is_none());
        assert_eq!(build_path(&input, &[], 0, None), None);
        assert_eq!(
            build_path(&input, &[leaf().to_der().unwrap()], 0, None),
            None
        );
        assert_eq!(build_path(&input, &[target], 0, None), Some(vec![0]));
    }

    #[cfg(any(windows, target_os = "macos"))]
    #[test]
    fn platform_certificate_policy_matches_java_constraints() {
        let cert = leaf();
        let der = cert.to_der().unwrap();
        let mut tls_only = certificates::Checks::default();
        assert!(tls_only.add_curve("P-256"));
        let checks = certificates::Checks::default().with_tls(&tls_only);
        assert!(checks.permits(&cert, 0, certificates::Usage::Generic, false));
        assert!(!checks.permits(&cert, 0, certificates::Usage::Server, false));
        for (rule, expected) in [
            ("EC keySize < 256", true),
            ("EC keySize < 384", false),
            ("SHA256withECDSA", false),
            ("SHA256 jdkCA & usage TLSServer", false),
            ("SHA256 usage TLSClient", true),
        ] {
            let checks = certificates::Checks::parse(&rule.encode_utf16().collect::<Vec<_>>());
            for usage in [certificates::Usage::Client, certificates::Usage::Server] {
                for platform in [true, false] {
                    assert_eq!(
                        checks.permits_native(&der, 0, usage, platform),
                        checks.permits_openssl(&cert, 0, usage, platform),
                        "{rule}"
                    );
                }
            }
            assert_eq!(
                checks.permits(&cert, 0, certificates::Usage::Server, true),
                expected,
                "{rule}"
            );
        }
    }

    #[test]
    fn platform_decision_is_scoped_to_the_peer_and_does_not_bypass_hostname_checks() {
        let peer = leaf();
        let other = leaf();
        let input = Stack::new().unwrap();
        let mut store = X509StoreBuilder::new().unwrap();
        let mut params = X509VerifyParam::new().unwrap();
        params.set_host("peer.test").unwrap();
        store.set_param(&params).unwrap();
        let store = store.build();
        let mut ctx = X509StoreContext::new().unwrap();
        for (cert, path, expected) in [
            (&peer, Some(vec![peer.to_der().unwrap()]), true),
            (&peer, None, false),
            (&peer, Some(vec![other.to_der().unwrap()]), false),
            (&peer, Some(vec![]), false),
        ] {
            let actual = ctx
                .init(&store, cert, &input, |ctx| {
                    let ok = check_with(ctx, |_| path);
                    if ok {
                        assert_eq!(
                            ctx.chain().unwrap()[0].to_der().unwrap(),
                            peer.to_der().unwrap()
                        );
                    }
                    Ok(ok)
                })
                .unwrap();
            assert_eq!(actual, expected);
        }
        let mut store = X509StoreBuilder::new().unwrap();
        params.set_host("different.test").unwrap();
        store.set_param(&params).unwrap();
        assert!(
            !ctx.init(&store.build(), &peer, &input, |ctx| Ok(check_with(
                ctx,
                |chain| Some(chain.to_vec())
            )))
            .unwrap()
        );
    }

    #[cfg(any(windows, target_os = "macos"))]
    #[test]
    fn unregistered_peer_is_not_a_system_anchor() {
        let cert = leaf().to_der().unwrap();
        for client in [true, false] {
            assert!(os::evaluate(std::slice::from_ref(&cert), client).is_none());
        }
        // The same untrusted leaf must also fail at a specified signing time.
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;
        assert!(os::evaluate_at(&[cert], false, Some(now)).is_none());
    }

    #[cfg(any(windows, target_os = "macos"))]
    #[test]
    fn native_platform_roots_are_readable() {
        assert!(crate::native_trust());
        // A clean hosted runner has system anchors. Never install a test CA.
        assert!(!issuers().is_empty(), "no readable system trust anchors");
    }
}

#[cfg(any(windows, target_os = "macos"))]
pub(super) fn timestamp_path(input: &[Vec<u8>], seconds: i64) -> Option<Vec<Vec<u8>>> {
    let path = os::evaluate_at(input, false, Some(seconds))?;
    if path.first()? != input.first()? {
        return None;
    }
    Some(path)
}
