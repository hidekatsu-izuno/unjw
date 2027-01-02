//! TLS settings shared by JSSE engines and the HTTPS transport.

use std::{ffi::CString, io, net::IpAddr, ptr};

use foreign_types::ForeignTypeRef;
use openssl::{
    error::ErrorStack,
    ssl::{
        SslContext, SslContextBuilder, SslMethod, SslOptions, SslRef, SslVerifyMode, SslVersion,
    },
    x509::{
        X509, X509Ref, X509VerifyResult,
        store::X509StoreBuilder,
        verify::{X509CheckFlags, X509VerifyFlags},
    },
};
use openssl_sys as ffi;
use unjw::wasm::archive_runtime::crypto as jca;

type OptionBits = <SslOptions as bitflags::Flags>::Bits;

unsafe extern "C" {
    fn SSL_set_options(ssl: *mut ffi::SSL, options: OptionBits) -> OptionBits;
    fn SSL_clear_options(ssl: *mut ffi::SSL, options: OptionBits) -> OptionBits;
}

mod algorithms;
pub mod alpn;
pub mod certificates;
mod exporter;
pub mod identity;
mod java_context;
pub use java_context::{JavaAnchors, JavaContext};
pub mod matcher;
mod metadata;
mod options;
#[cfg(any(windows, target_os = "macos", test))]
pub mod platform;
pub mod policy;
mod resumption;
mod session;
#[cfg_attr(any(windows, target_os = "macos"), path = "timestamp_native.rs")]
mod timestamp;
pub mod verification;
pub use algorithms::HandshakeAlgorithms;
pub use exporter::ExportError;
pub use identity::Identity;
pub use metadata::{ServerName, ascii_host, shares};
pub use metadata::{peer_key, prepare as prepare_metadata, track_exchange};
pub use options::{ApplicationProtocols, CipherSuites};
pub use resumption::{prepare_client, prepare_server, require_resumption};
pub use session::{Session, SessionContext, SessionContexts};

pub fn context(protocols: i32) -> io::Result<SslContext> {
    context_with_sessions(protocols, None, &[], None)
}

#[cfg(any(test, feature = "test-support"))]
pub fn context_with_managers(
    protocols: i32,
    anchors: Option<&[X509]>,
    identities: &[Identity],
) -> io::Result<SslContext> {
    context_with_sessions(
        protocols,
        anchors,
        identities,
        Some(&SessionContexts::default()),
    )
}

pub fn context_with_sessions(
    protocols: i32,
    anchors: Option<&[X509]>,
    identities: &[Identity],
    sessions: Option<&SessionContexts>,
) -> io::Result<SslContext> {
    build_context(
        protocols,
        anchors,
        identity::Source::Native(identities),
        sessions,
        None,
    )
}

pub fn context_with_java_keys(
    protocols: i32,
    anchors: Option<&[X509]>,
    sessions: &SessionContexts,
) -> io::Result<SslContext> {
    build_context(
        protocols,
        anchors,
        identity::Source::Java,
        Some(sessions),
        None,
    )
}

pub fn context_with_java_trust(
    protocols: i32,
    identities: Option<&[Identity]>,
    sessions: &SessionContexts,
    roles: verification::Roles,
) -> io::Result<SslContext> {
    let identities = identities.map_or(identity::Source::Java, identity::Source::Native);
    build_context(protocols, None, identities, Some(sessions), Some(roles))
}

fn build_context(
    protocols: i32,
    anchors: Option<&[X509]>,
    identities: identity::Source<'_>,
    sessions: Option<&SessionContexts>,
    java_trust: Option<verification::Roles>,
) -> io::Result<SslContext> {
    let mut context = SslContextBuilder::new(SslMethod::tls())?;
    context.set_options(SslOptions::NO_COMPRESSION | SslOptions::NO_RENEGOTIATION);
    let (min, max) = versions(protocols);
    context.set_min_proto_version(Some(min))?;
    context.set_max_proto_version(Some(max))?;
    context.set_verify(SslVerifyMode::PEER);
    if let Some(roles) = java_trust {
        verification::install(&mut context, roles)?;
    } else if let Some(anchors) = anchors {
        context.set_cert_store(trust_store(Some(anchors))?.build());
        let mut names = openssl::stack::Stack::new()?;
        for anchor in anchors {
            names.push(anchor.subject_name().to_owned()?)?;
        }
        context.set_client_ca_list(names);
    } else if native_trust() {
        #[cfg(any(windows, target_os = "macos"))]
        platform::install(&mut context);
    } else {
        context.set_default_verify_paths()?;
    }
    options::configure_server_alpn(&mut context)?;
    metadata::install(&mut context, sessions.is_some())?;
    matcher::install(&mut context)?;
    identity::configure(&mut context, identities)?;
    if let Some(sessions) = sessions {
        sessions.install(&mut context)?;
    }
    Ok(context.build())
}

// Host OpenSSL environment settings must not replace the OS trust store.
pub const fn native_trust() -> bool {
    cfg!(any(windows, target_os = "macos"))
}

pub fn trust_store(anchors: Option<&[X509]>) -> Result<X509StoreBuilder, ErrorStack> {
    let mut store = X509StoreBuilder::new()?;
    if let Some(anchors) = anchors {
        // An explicit trust anchor can itself be an intermediate or leaf.
        store.set_flags(X509VerifyFlags::PARTIAL_CHAIN)?;
        for certificate in anchors {
            store.add_cert(certificate.clone())?;
        }
    } else if !native_trust() {
        // Native verification supplies only the OS-approved anchor per check.
        store.set_default_paths()?;
    }
    Ok(store)
}

// SSLParameters.maximumPacketSize includes the TLS header and protection.
// Before negotiation reserve room for the largest supported CBC expansion
// (header, explicit IV, SHA384 MAC, one block of padding). OpenSSL accepts
// plaintext limits of 512..=16384. A smaller Java hint is best effort.
pub const RECORD_OVERHEAD: usize = 5 + 16 + 48 + 16;

pub fn fragment_limit(packet_size: usize) -> usize {
    if packet_size == 0 {
        return jca::APPLICATION_SIZE as usize;
    }
    packet_size
        .saturating_sub(RECORD_OVERHEAD)
        .clamp(512, jca::APPLICATION_SIZE as usize)
}

pub fn configure_packet_size(ssl: &mut SslRef, packet_size: usize) -> io::Result<()> {
    let limit = fragment_limit(packet_size);
    if limit == jca::APPLICATION_SIZE as usize {
        return Ok(());
    }
    // SAFETY: SSL_set_max_send_fragment is a macro over SSL_ctrl. The handle is
    // exclusive here, before any handshake or I/O on this connection.
    const SET_MAX_SEND_FRAGMENT: i32 = 52;
    if unsafe {
        ffi::SSL_ctrl(
            ssl.as_ptr(),
            SET_MAX_SEND_FRAGMENT,
            limit as _,
            ptr::null_mut(),
        )
    } != 1
    {
        return Err(io::Error::other("cannot set TLS send fragment length"));
    }
    Ok(())
}

pub fn protocols(ssl: &mut SslRef, protocols: i32) -> Result<(), ErrorStack> {
    let (min, max) = versions(protocols);
    ssl.set_max_proto_version(Some(max))?;
    ssl.set_min_proto_version(Some(min))
}

pub fn set_option(ssl: &mut SslRef, option: SslOptions, enabled: bool) {
    // SAFETY: The connection owns its option mask independently of its context.
    unsafe {
        if enabled {
            SSL_set_options(ssl.as_ptr(), option.bits());
        } else {
            SSL_clear_options(ssl.as_ptr(), option.bits());
        }
    }
}

fn versions(protocols: i32) -> (SslVersion, SslVersion) {
    match protocols {
        jca::TLS_1_2 => (SslVersion::TLS1_2, SslVersion::TLS1_2),
        jca::TLS_1_3 => (SslVersion::TLS1_3, SslVersion::TLS1_3),
        _ => (SslVersion::TLS1_2, SslVersion::TLS1_3),
    }
}

pub use unjw_net::host_name;

pub fn default_server_name(host: &str) -> Option<String> {
    let host = host_name(host);
    let host = host.strip_suffix('.').unwrap_or(host);
    if host.find('.').is_some_and(|dot| dot > 0) && host.parse::<IpAddr>().is_err() {
        ascii_host(host)
    } else {
        None
    }
}

/// The platform transports use the connection hostname for SNI. Keep the
/// configurable transport for disabled, non-host, or overridden names.
#[cfg(any(windows, target_os = "macos", test))]
pub fn native_server_name(host: &str, names: Option<&[ServerName]>) -> bool {
    match names {
        None => true,
        Some([name]) => name.kind == 0 && name.wire == host.as_bytes()
            && default_server_name(host).as_deref() == Some(host),
        _ => false,
    }
}

#[test]
fn native_suites_require_matching_sni() {
    let name = ServerName { kind: 0, wire: b"test.example".to_vec() };
    let configured = Some(std::slice::from_ref(&name));
    assert!(native_server_name("test.example", configured));
    assert!(!native_server_name("other.example", configured));
    assert!(!native_server_name("test.example", Some(&[])));
    assert!(!native_server_name("test.example", Some(&[ServerName { kind: 1, ..name }])));
    assert!(!native_server_name("127.0.0.1", Some(&[ServerName {
        kind: 0, wire: b"127.0.0.1".to_vec()
    }])));
}

/// The caller validates that the peer name has no NULs before entering OpenSSL.
pub fn client_name(
    ssl: &mut SslRef,
    host: Option<&str>,
    verify: bool,
    mode: SniMode,
    configured: Option<&[ServerName]>,
) -> io::Result<()> {
    let host = host.filter(|host| !host.is_empty()).map(host_name);
    let address = host.and_then(|host| host.parse::<IpAddr>().ok());
    match mode {
        SniMode::Jsse => {
            if let Some(names) = configured {
                set_server_names(ssl, names)?;
            } else if let Some(name) = host.and_then(default_server_name) {
                ssl.set_hostname(&name)?;
            }
        }
        SniMode::HttpClient => {
            if let Some(host) = host.filter(|_| address.is_none()) {
                let name =
                    ascii_host(host).ok_or_else(|| io::Error::other("invalid HTTP server name"))?;
                ssl.set_hostname(&name)?;
            } else if let Some(names) = configured {
                set_server_names(ssl, names)?;
            }
        }
        SniMode::Platform => {
            if let Some(host) = host.filter(|_| address.is_none()) {
                ssl.set_hostname(host)?;
            }
        }
    }
    if verify {
        verify_client_name(ssl, host, address)?;
    }
    Ok(())
}

fn set_server_names(ssl: &mut SslRef, names: &[ServerName]) -> io::Result<()> {
    let [name] = names else {
        return if names.is_empty() {
            Ok(())
        } else {
            Err(io::Error::other(
                "OpenSSL supports a single host_name in SNI",
            ))
        };
    };
    if name.kind != 0 || name.wire.is_empty() {
        return Err(io::Error::other("invalid or unsupported SNI server name"));
    }
    let name = CString::new(name.wire.as_slice())?;
    // SAFETY: OpenSSL copies the hostname. Use its byte-oriented API for SNIHostName(byte[]).
    let status = unsafe { ffi::SSL_set_tlsext_host_name(ssl.as_ptr(), name.as_ptr().cast_mut()) };
    if status == 1 {
        Ok(())
    } else {
        Err(ErrorStack::get().into())
    }
}

fn hostname_mismatch() -> X509VerifyResult {
    // SAFETY: This is a defined OpenSSL error without a typed constant in openssl.
    unsafe { X509VerifyResult::from_raw(ffi::X509_V_ERR_HOSTNAME_MISMATCH) }
}

fn verify_client_name(
    ssl: &mut SslRef,
    host: Option<&str>,
    address: Option<IpAddr>,
) -> io::Result<()> {
    let sni = ssl
        .servername_raw(openssl::ssl::NameType::HOST_NAME)
        .and_then(|name| std::str::from_utf8(name).ok())
        .and_then(ascii_host);
    let host = host
        .or(sni.as_deref())
        .ok_or_else(|| io::Error::other("no host for TLS endpoint identification"))?;
    if let Some(name) = sni.as_ref().filter(|name| !name.eq_ignore_ascii_case(host)) {
        // JSSE checks the requested DNS name first and falls back to the peer's name or IP.
        let peer = host.to_owned();
        let name = name.clone();
        ssl.set_verify_callback(SslVerifyMode::PEER, move |valid, context| {
            if !valid || context.error_depth() != 0 {
                return valid;
            }
            let matched = context.current_cert().is_some_and(|certificate| {
                certificate_name(certificate, &name, None)
                    || certificate_name(certificate, &peer, address)
            });
            if !matched {
                context.set_error(hostname_mismatch());
            }
            matched
        });
    } else if let Some(address) = address {
        ssl.param_mut().set_ip(address)?;
    } else {
        ssl.param_mut()
            .set_hostflags(X509CheckFlags::NO_PARTIAL_WILDCARDS);
        ssl.param_mut().set_host(host)?;
    }
    Ok(())
}

fn certificate_name(certificate: &X509Ref, name: &str, address: Option<IpAddr>) -> bool {
    let flags = X509CheckFlags::NO_PARTIAL_WILDCARDS.bits();
    if let Some(address) = address {
        let address = CString::new(address.to_string()).expect("IP address has no NUL");
        // SAFETY: The certificate and the NUL-terminated address live through the call.
        unsafe { ffi::X509_check_ip_asc(certificate.as_ptr(), address.as_ptr(), flags) == 1 }
    } else {
        // SAFETY: OpenSSL reads exactly the supplied hostname length and needs no output buffer.
        unsafe {
            ffi::X509_check_host(
                certificate.as_ptr(),
                name.as_ptr().cast(),
                name.len(),
                flags,
                ptr::null_mut(),
            ) == 1
        }
    }
}

pub enum SniMode {
    Jsse,
    HttpClient,
    Platform,
}

pub fn requires_peer_key(ssl: &SslRef) -> bool {
    let (version, cipher) = session_names(ssl);
    !ssl.session_reused()
        && (version == "TLSv1.3"
            || cipher.starts_with("TLS_DHE_")
            || cipher.starts_with("TLS_ECDHE_"))
}

pub fn session_names(ssl: &SslRef) -> (&'static str, &'static str) {
    if ssl.is_init_finished()
        && let Some(cipher) = ssl.current_cipher()
    {
        return (
            ssl.version_str(),
            cipher.standard_name().unwrap_or("SSL_NULL_WITH_NULL_NULL"),
        );
    }
    ("NONE", "SSL_NULL_WITH_NULL_NULL")
}

#[cfg(any(test, feature = "test-support"))]
pub fn test_contexts() -> (SslContext, SslContext) {
    test_contexts_with(|_| {})
}

#[cfg(any(test, feature = "test-support"))]
pub fn test_contexts_with(
    configure: impl FnOnce(&mut SslContextBuilder),
) -> (SslContext, SslContext) {
    use openssl::{
        asn1::Asn1Time,
        hash::MessageDigest,
        pkey::PKey,
        rsa::Rsa,
        x509::{X509, X509NameBuilder, extension::SubjectAlternativeName},
    };

    let key = PKey::from_rsa(Rsa::generate(2048).unwrap()).unwrap();
    let mut name = X509NameBuilder::new().unwrap();
    name.append_entry_by_text("CN", "test.unjw").unwrap();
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
    let san = SubjectAlternativeName::new()
        .dns("test.unjw")
        .ip("127.0.0.1")
        .build(&cert.x509v3_context(None, None))
        .unwrap();
    cert.append_extension(san).unwrap();
    cert.sign(&key, MessageDigest::sha256()).unwrap();
    let cert = cert.build();

    let mut server = SslContextBuilder::new(SslMethod::tls()).unwrap();
    server.set_certificate(&cert).unwrap();
    server.set_private_key(&key).unwrap();
    options::configure_server_alpn(&mut server).unwrap();
    metadata::install(&mut server, true).unwrap();
    matcher::install(&mut server).unwrap();
    configure(&mut server);
    let server = server.build();

    let mut client = SslContextBuilder::new(SslMethod::tls()).unwrap();
    metadata::install(&mut client, true).unwrap();
    client.set_verify(SslVerifyMode::PEER);
    client.cert_store_mut().add_cert(cert).unwrap();
    let client = client.build();

    (client, server)
}
