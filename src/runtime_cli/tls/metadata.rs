//! The signature schemes and server names exchanged in an OpenSSL handshake.

use crate::runtime_cli::MutexExt;
pub(in crate::runtime_cli) mod shares;

use std::{
    ffi::{c_int, c_uchar, c_void},
    ptr, slice,
    sync::{LazyLock, Mutex},
};

use foreign_types::ForeignTypeRef;
use openssl::{
    error::ErrorStack,
    ex_data::Index,
    ssl::{Ssl, SslCipher, SslCipherRef, SslContextBuilder, SslRef, StatusType},
    stack::StackRef,
};
use openssl_sys as ffi;
use zeroize::Zeroizing;

use super::exporter::{self, ExportError, Exporter};

static METADATA: LazyLock<Result<Index<Ssl, Mutex<Handshake>>, ErrorStack>> =
    LazyLock::new(Ssl::new_ex_index);

type MessageCallback =
    unsafe extern "C" fn(c_int, c_int, c_int, *const c_void, usize, *mut ffi::SSL, *mut c_void);

unsafe extern "C" {
    fn SSL_CTX_set_msg_callback(context: *mut ffi::SSL_CTX, callback: Option<MessageCallback>);
    fn SSL_get_shared_sigalgs(
        ssl: *const ffi::SSL,
        index: c_int,
        sign: *mut c_int,
        hash: *mut c_int,
        combined: *mut c_int,
        signature_byte: *mut c_uchar,
        hash_byte: *mut c_uchar,
    ) -> c_int;
    fn SSL_get_pending_cipher(ssl: *const ffi::SSL) -> *const ffi::SSL_CIPHER;
    fn SSL_get_ciphers(ssl: *const ffi::SSL) -> *mut ffi::stack_st_SSL_CIPHER;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::runtime_cli) struct ServerName {
    pub kind: u8,
    pub wire: Vec<u8>,
}

#[derive(Clone, Default, PartialEq, Eq)]
pub(super) struct SessionMetadata {
    pub local_signatures: Vec<&'static str>,
    pub peer_signatures: Vec<&'static str>,
    pub names: Vec<ServerName>,
    pub statuses: Vec<Vec<u8>>,
}

#[derive(Default)]
struct Handshake {
    local: Option<Vec<u16>>,
    peer: Option<Vec<u16>>,
    names: Vec<ServerName>,
    offer: Option<ClientOffer>,
    track_offer: bool,
    exchange: Option<Exchange>,
    server_hello: bool,
    exporter: Option<Zeroizing<Vec<u8>>>,
}

struct ClientOffer {
    protocols: i32,
    ciphers: Vec<[u8; 2]>,
}

pub(super) struct Pending {
    pub protocol: &'static str,
    pub cipher: &'static str,
    pub metadata: SessionMetadata,
}

const UNSET_CIPHER: &str = "SSL_NULL_WITH_NULL_NULL";

pub(super) fn install(
    context: &mut SslContextBuilder,
    export_keys: bool,
) -> Result<(), ErrorStack> {
    let index = *METADATA.as_ref().map_err(Clone::clone)?;
    // SAFETY: OpenSSL calls this after reassembling each handshake message.
    unsafe { SSL_CTX_set_msg_callback(context.as_ptr(), Some(message)) };
    if export_keys {
        context.set_keylog_callback(move |ssl, line| {
            // OpenSSL exposes the TLS 1.3 exporter secret through this callback.
            // Keep only that secret in memory for the corresponding connection.
            if let Some(secret) = exporter::decode_exporter_secret(line)
                && let Some(state) = ssl.ex_data(index)
                && let Ok(mut state) = state.lock()
            {
                state.exporter = Some(secret);
            }
        });
    }
    Ok(())
}

pub(in crate::runtime_cli) fn prepare(ssl: &mut SslRef, client: bool) -> Result<(), ErrorStack> {
    let index = *METADATA.as_ref().map_err(Clone::clone)?;
    ssl.set_ex_data(index, Mutex::new(Handshake::default()));
    if client {
        ssl.set_status_type(StatusType::OCSP)?;
    }
    Ok(())
}

pub(super) fn track_offer(ssl: &SslRef) {
    if let Some(state) = METADATA.as_ref().ok().and_then(|index| ssl.ex_data(*index)) {
        state.lock_unpoisoned().track_offer = true;
    }
}

pub(in crate::runtime_cli) fn ascii_host(host: &str) -> Option<String> {
    if host.is_empty() {
        return None;
    }
    // Transitional mapping retains the Nameprep treatment of sharp S and final sigma.
    #[allow(deprecated)]
    let ascii = idna::Config::default()
        .transitional_processing(true)
        .use_std3_ascii_rules(true)
        .to_ascii(host)
        .ok()?;
    if ascii.is_empty()
        || ascii.split('.').any(|part| {
            part.is_empty() || part.len() > 63 || part.starts_with('-') || part.ends_with('-')
        })
    {
        return None;
    }
    if host.is_ascii() {
        return Some(host.to_owned());
    }
    Some(ascii)
}

impl SessionMetadata {
    pub(super) fn capture(ssl: &SslRef) -> (Self, Result<Exporter, ExportError>) {
        let state = METADATA.as_ref().ok().and_then(|index| ssl.ex_data(*index));
        let mut handshake = state
            .and_then(|state| state.lock().ok())
            .map(|mut state| std::mem::take(&mut *state))
            .unwrap_or_default();
        // A server without client authentication does not send a CertificateRequest.
        // OpenSSL supplies the locally enabled schemes shared with the client.
        let local = handshake.local.take().unwrap_or_else(|| {
            if ssl.is_server() {
                shared_schemes(ssl)
            } else {
                Vec::new()
            }
        });
        let exporter = if state.is_some() {
            Exporter::capture(ssl, handshake.exporter)
        } else {
            Err(ExportError::Unsupported)
        };
        (
            Self {
                local_signatures: signature_names(&local),
                peer_signatures: signature_names(&handshake.peer.unwrap_or_default()),
                names: handshake.names,
                statuses: ssl.ocsp_status().map(<[u8]>::to_vec).into_iter().collect(),
            },
            exporter,
        )
    }
}

pub(super) fn pending(ssl: &SslRef) -> Option<Pending> {
    let state = ssl.ex_data(*METADATA.as_ref().ok()?)?.lock().ok()?;
    let pending = pending_cipher(ssl);
    let native = pending.is_some()
        || state.server_hello
        || super::identity::waiting(ssl)
        || super::identity::ready(ssl)
        || super::verification::waiting(ssl);
    let (protocol, cipher) = if native {
        let cipher = pending.or_else(|| state.server_hello.then(|| ssl.current_cipher()).flatten());
        (
            ssl.version_str(),
            cipher
                .and_then(SslCipherRef::standard_name)
                .unwrap_or(UNSET_CIPHER),
        )
    } else if super::alpn::waiting(ssl) {
        early_negotiation(ssl, state.offer.as_ref()?)?
    } else {
        return None;
    };
    let local = state
        .local
        .as_ref()
        .map_or_else(|| shared_schemes(ssl), Vec::clone);
    Some(Pending {
        protocol,
        cipher,
        metadata: SessionMetadata {
            local_signatures: signature_names(&local),
            peer_signatures: signature_names(state.peer.as_deref().unwrap_or_default()),
            names: state.names.clone(),
            statuses: ssl.ocsp_status().map(<[u8]>::to_vec).into_iter().collect(),
        },
    })
}

pub(super) fn pending_cipher(ssl: &SslRef) -> Option<&SslCipherRef> {
    // SAFETY: The pending cipher belongs to this SSL.
    let cipher = unsafe { SSL_get_pending_cipher(ssl.as_ptr()) };
    // SAFETY: The borrowed cipher is non-null and tied to the SSL lifetime.
    (!cipher.is_null()).then(|| unsafe { SslCipherRef::from_ptr(cipher.cast_mut()) })
}

fn early_negotiation(ssl: &SslRef, offer: &ClientOffer) -> Option<(&'static str, &'static str)> {
    use unjw::wasm::archive_runtime::crypto as jca;

    const MIN_PROTOCOL: c_int = 130;
    const MAX_PROTOCOL: c_int = 131;
    // SAFETY: OpenSSL's min/max protocol accessors are SSL_ctrl macros.
    let min = unsafe { ffi::SSL_ctrl(ssl.as_ptr(), MIN_PROTOCOL, 0, ptr::null_mut()) };
    let max = unsafe { ffi::SSL_ctrl(ssl.as_ptr(), MAX_PROTOCOL, 0, ptr::null_mut()) };
    let enabled = |version: c_int| {
        let version = std::ffi::c_long::from(version);
        (min == 0 || min <= version) && (max == 0 || version <= max)
    };
    let mut common = offer.protocols;
    if !enabled(ffi::TLS1_3_VERSION) {
        common &= !jca::TLS_1_3;
    }
    if !enabled(ffi::TLS1_2_VERSION) {
        common &= !jca::TLS_1_2;
    }
    let version13 = common & jca::TLS_1_3 != 0;
    let protocol = if version13 {
        "TLSv1.3"
    } else if common & jca::TLS_1_2 != 0 {
        "TLSv1.2"
    } else {
        return None;
    };
    // SAFETY: This query borrows the live SSL.
    let ciphers = unsafe { SSL_get_ciphers(ssl.as_ptr()) };
    let mut cipher = UNSET_CIPHER;
    if !ciphers.is_null() {
        // Before OpenSSL selects a cipher, a single shared suite is the only possible choice.
        // SAFETY: The non-null stack remains owned by the borrowed SSL.
        let ciphers = unsafe { StackRef::<SslCipher>::from_ptr(ciphers) };
        let mut common = ciphers.iter().filter(|candidate| {
            (candidate.version() == "TLSv1.3") == version13
                && offer.ciphers.contains(&candidate.protocol_id())
        });
        if let Some(candidate) = common.next()
            && common.next().is_none()
        {
            cipher = candidate.standard_name().unwrap_or(UNSET_CIPHER);
        }
    }
    Some((protocol, cipher))
}

pub(super) fn shared_schemes(ssl: &SslRef) -> Vec<u16> {
    let mut schemes = Vec::new();
    // The pointers receive the original two TLS signature-scheme bytes.
    let mut index = 0;
    loop {
        let mut sign = 0;
        let mut hash = 0;
        // SAFETY: SSL_get_shared_sigalgs only reads the negotiated OpenSSL state.
        let count = unsafe {
            SSL_get_shared_sigalgs(
                ssl.as_ptr(),
                index,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                &mut sign,
                &mut hash,
            )
        };
        if count <= index {
            break;
        }
        schemes.push(u16::from_be_bytes([hash, sign]));
        index += 1;
    }
    schemes
}

/// # Safety
/// OpenSSL must keep the SSL and the complete message buffer live and readable
/// for the duration of the callback.
unsafe extern "C" fn message(
    write: c_int,
    version: c_int,
    content_type: c_int,
    message: *const c_void,
    length: usize,
    ssl: *mut ffi::SSL,
    _argument: *mut c_void,
) {
    const HANDSHAKE: c_int = 22;
    if content_type != HANDSHAKE || !(4..=isize::MAX as usize).contains(&length) || message.is_null() || ssl.is_null() {
        return;
    }
    // SAFETY: OpenSSL owns both inputs for the duration of the callback.
    let bytes = unsafe { slice::from_raw_parts(message.cast::<u8>(), length) };
    // SAFETY: The callback supplies a live, non-null SSL.
    let ssl = unsafe { SslRef::from_ptr(ssl) };
    let Some(mut state) = METADATA
        .as_ref()
        .ok()
        .and_then(|index| ssl.ex_data(*index))
        .and_then(|state| state.lock().ok())
    else {
        return;
    };
    state.record(write != 0, version == ffi::TLS1_3_VERSION, bytes);
}

impl Handshake {
    fn record(&mut self, outgoing: bool, tls13: bool, bytes: &[u8]) {
        let Some((&kind, message)) = bytes.split_first() else {
            return;
        };
        let Some((length, body)) = message.split_at_checked(3) else {
            return;
        };
        let expected =
            (usize::from(length[0]) << 16) | (usize::from(length[1]) << 8) | usize::from(length[2]);
        if body.len() != expected {
            return;
        }
        if let Some(exchange) = &mut self.exchange {
            match (kind, outgoing) {
                (12, true) => exchange.server = body.to_vec(),
                (16, false) => exchange.client = body.to_vec(),
                _ => {}
            }
        }
        let schemes = match kind {
            2 => {
                self.server_hello = true;
                return;
            }
            1 => {
                let Some((ciphers, mut extensions)) = client_hello(body) else {
                    return;
                };
                let mut schemes = None;
                let mut requested = Vec::new();
                let mut protocols = unjw::wasm::archive_runtime::crypto::TLS_1_2;
                while !extensions.0.is_empty() {
                    let Some((id, extension)) = extensions.extension() else {
                        return;
                    };
                    match id {
                        0 => requested = server_names(extension).unwrap_or_default(),
                        13 => schemes = signatures(extension),
                        43 => protocols = offered_protocols(extension),
                        _ => {}
                    }
                }
                self.names = requested;
                if self.track_offer {
                    self.offer = Some(ClientOffer {
                        protocols,
                        ciphers: ciphers.to_vec(),
                    });
                }
                schemes
            }
            13 => certificate_request(body, tls13),
            _ => return,
        };
        if outgoing {
            self.local = schemes;
        } else {
            self.peer = schemes;
        }
    }
}

fn client_hello(bytes: &[u8]) -> Option<(&[[u8; 2]], Wire<'_>)> {
    let mut wire = Wire(bytes);
    wire.take(34)?; // legacy_version and random
    wire.vector8()?; // legacy_session_id
    let (ciphers, trailing) = wire.vector16()?.as_chunks::<2>();
    if !trailing.is_empty() {
        return None;
    }
    wire.vector8()?; // legacy_compression_methods
    if wire.0.is_empty() {
        return Some((ciphers, wire));
    }
    let extensions = wire.vector16()?;
    wire.0.is_empty().then_some((ciphers, Wire(extensions)))
}

fn offered_protocols(bytes: &[u8]) -> i32 {
    use unjw::wasm::archive_runtime::crypto as jca;
    let Some(versions) = Wire(bytes).vector8() else {
        return 0;
    };
    let (versions, trailing) = versions.as_chunks::<2>();
    if !trailing.is_empty() {
        return 0;
    }
    let mut protocols = 0;
    for version in versions {
        protocols |= match *version {
            [3, 3] => jca::TLS_1_2,
            [3, 4] => jca::TLS_1_3,
            _ => 0,
        };
    }
    protocols
}

fn certificate_request(bytes: &[u8], tls13: bool) -> Option<Vec<u16>> {
    let mut wire = Wire(bytes);
    wire.vector8()?; // certificate_request_context (1.3) or certificate_types (1.2)
    if tls13 {
        let mut extensions = Wire(wire.vector16()?);
        while !extensions.0.is_empty() {
            let (id, extension) = extensions.extension()?;
            if id == 13 {
                return signatures(extension);
            }
        }
        None
    } else {
        decode_schemes(wire.vector16()?)
    }
}

fn signatures(bytes: &[u8]) -> Option<Vec<u16>> {
    let mut wire = Wire(bytes);
    let schemes = wire.vector16()?;
    if !wire.0.is_empty() {
        return None;
    }
    decode_schemes(schemes)
}

fn decode_schemes(bytes: &[u8]) -> Option<Vec<u16>> {
    let (schemes, trailing) = bytes.as_chunks::<2>();
    trailing
        .is_empty()
        .then(|| schemes.iter().copied().map(u16::from_be_bytes).collect())
}

pub(super) fn server_names(bytes: &[u8]) -> Option<Vec<ServerName>> {
    let mut wire = Wire(bytes);
    let mut names = Wire(wire.vector16()?);
    if !wire.0.is_empty() {
        return None;
    }
    let mut result = Vec::new();
    while !names.0.is_empty() {
        let kind = names.byte()?;
        let wire = names.vector16()?.to_vec();
        result.push(ServerName { kind, wire });
    }
    Some(result)
}

struct Wire<'a>(&'a [u8]);

impl<'a> Wire<'a> {
    fn take(&mut self, size: usize) -> Option<&'a [u8]> {
        let (field, rest) = self.0.split_at_checked(size)?;
        self.0 = rest;
        Some(field)
    }

    fn byte(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }

    fn number(&mut self) -> Option<u16> {
        Some(u16::from_be_bytes(self.take(2)?.try_into().ok()?))
    }

    fn vector8(&mut self) -> Option<&'a [u8]> {
        let len = self.byte()?;
        self.take(usize::from(len))
    }

    fn vector16(&mut self) -> Option<&'a [u8]> {
        let len = self.number()?;
        self.take(usize::from(len))
    }

    fn extension(&mut self) -> Option<(u16, &'a [u8])> {
        Some((self.number()?, self.vector16()?))
    }
}

fn signature_names(schemes: &[u16]) -> Vec<&'static str> {
    schemes
        .iter()
        .filter_map(|scheme| {
            Some(match scheme {
                0x0403 | 0x081a => "SHA256withECDSA",
                0x0503 | 0x081b => "SHA384withECDSA",
                0x0603 | 0x081c => "SHA512withECDSA",
                0x0807 => "Ed25519",
                0x0808 => "Ed448",
                0x0804..=0x0806 | 0x0809..=0x080b => "RSASSA-PSS",
                0x0401 => "SHA256withRSA",
                0x0501 => "SHA384withRSA",
                0x0601 => "SHA512withRSA",
                0x0301 => "SHA224withRSA",
                0x0201 => "SHA1withRSA",
                0x0101 => "MD5withRSA",
                0x0402 => "SHA256withDSA",
                0x0502 => "SHA384withDSA",
                0x0602 => "SHA512withDSA",
                0x0302 => "SHA224withDSA",
                0x0202 => "SHA1withDSA",
                0x0303 => "SHA224withECDSA",
                0x0203 => "SHA1withECDSA",
                0x0904 => "ML-DSA-44",
                0x0905 => "ML-DSA-65",
                0x0906 => "ML-DSA-87",
                _ => return None,
            })
        })
        .collect()
}

// On TLS 1.2 servers SSL_get_peer_tmp_key does not expose the client key.
// Retain only the public key exchange messages for a constrained handshake.
#[derive(Default)]
struct Exchange {
    server: Vec<u8>,
    client: Vec<u8>,
}

pub(in crate::runtime_cli) fn track_exchange(ssl: &SslRef) {
    if let Some(state) = METADATA.as_ref().ok().and_then(|index| ssl.ex_data(*index)) {
        state.lock_unpoisoned().exchange = Some(Exchange::default());
    }
}

pub(in crate::runtime_cli) fn peer_key(
    ssl: &SslRef,
) -> Option<openssl::pkey::PKey<openssl::pkey::Public>> {
    if let Ok(key) = ssl.peer_tmp_key() {
        return Some(key);
    }
    if !ssl.is_server() {
        return None;
    }
    let state = ssl.ex_data(*METADATA.as_ref().ok()?)?;
    let state = state.lock().ok()?;
    let exchange = state.exchange.as_ref()?;
    if exchange.client.is_empty() || exchange.server.is_empty() {
        return None;
    }
    let cipher = pending_cipher(ssl)
        .or_else(|| ssl.current_cipher())?
        .standard_name()?;
    exchange.public_key(cipher)
}

impl Exchange {
    fn public_key(&self, cipher: &str) -> Option<openssl::pkey::PKey<openssl::pkey::Public>> {
        use openssl::{bn::BigNum, dh::Dh, pkey::PKey};
        let mut params = Wire(&self.server);
        let mut peer = Wire(&self.client);
        if cipher.starts_with("TLS_DHE_") {
            let p = BigNum::from_slice(params.vector16()?).ok()?;
            let g = BigNum::from_slice(params.vector16()?).ok()?;
            let y = BigNum::from_slice(peer.vector16()?).ok()?;
            let dh = Dh::from_pqg(p, None, g).ok()?.set_public_key(y).ok()?;
            return PKey::from_dh(dh).ok();
        }
        if !cipher.starts_with("TLS_ECDHE_") || params.byte()? != 3 {
            return None;
        }
        Self::ec_key(params.number()?, peer.vector8()?)
    }

    fn ec_key(group: u16, point: &[u8]) -> Option<openssl::pkey::PKey<openssl::pkey::Public>> {
        use openssl::{
            bn::BigNumContext,
            ec::{EcGroup, EcKey, EcPoint},
            nid::Nid,
            pkey::{Id, PKey},
        };
        let curve = match group {
            29 => return PKey::public_key_from_raw_bytes(point, Id::X25519).ok(),
            30 => return PKey::public_key_from_raw_bytes(point, Id::X448).ok(),
            23 => Nid::X9_62_PRIME256V1,
            24 => Nid::SECP384R1,
            25 => Nid::SECP521R1,
            _ => return None,
        };
        let group = EcGroup::from_curve_name(curve).ok()?;
        let mut ctx = BigNumContext::new().ok()?;
        let point = EcPoint::from_bytes(&group, point, &mut ctx).ok()?;
        PKey::from_ec_key(EcKey::from_public_key(&group, &point).ok()?).ok()
    }
}
