use crate::runtime_cli::archive::object::Payload as _;
use crate::runtime_cli::archive::object::RootedGcExt as _;

use std::{io, sync::Arc};

use openssl::{
    error::ErrorStack,
    ssl::{Ssl, SslContext, SslOptions, SslVerifyMode},
};
use unjw::wasm::archive_runtime::crypto as jca;
use wasmtime::{ArrayRef, Caller, Result, Rooted, StructRef, error::Context};

use super::{GuestArray, session::sni, string, strings};
use crate::runtime_cli::tls::{
    self, ApplicationProtocols, CipherSuites, HandshakeAlgorithms, ServerName,
};

#[derive(Clone)]
pub(super) struct Settings {
    pub(super) platform_trust: bool,
    pub(super) policy: tls::policy::Policy,
    context: SslContext,
    algorithms: HandshakeAlgorithms,
    pub(super) constrained: Option<(i32, CipherSuites, HandshakeAlgorithms)>,
    default_protocols: i32,
    // Network.framework owns ordinary connections. Caller-supplied records
    // have a separate protocol ceiling on macOS.
    pub(super) caller_records: bool,
    #[cfg(any(windows, target_os = "macos"))]
    pub(super) default_client: bool,
    #[cfg(any(windows, target_os = "macos"))]
    pub(super) record_anchors: Option<Arc<[Vec<u8>]>>,
    pub(super) protocols: i32,
    pub(super) ciphers: Option<CipherSuites>,
    pub(super) application_protocols: ApplicationProtocols,
    pub(super) alpn_selector: bool,
    verify_endpoint: bool,
    pub(super) client_auth: i32,
    pub(super) enable_session_creation: bool,
    pub(super) prefer_local_cipher_order: bool,
    server_names: Option<Arc<[ServerName]>>,
    sni_matchers: bool,
    pub(super) packet_size: usize,
}

impl Settings {
    pub(super) fn new(context: SslContext, protocols: i32) -> Self {
        Self {
            platform_trust: false,
            policy: Default::default(),
            context,
            algorithms: HandshakeAlgorithms::default(),
            constrained: None,
            default_protocols: protocols,
            caller_records: false,
            #[cfg(any(windows, target_os = "macos"))]
            default_client: false,
            #[cfg(any(windows, target_os = "macos"))]
            record_anchors: None,
            protocols,
            ciphers: None,
            application_protocols: ApplicationProtocols::default(),
            alpn_selector: false,
            verify_endpoint: false,
            client_auth: jca::CLIENT_AUTH_NONE,
            enable_session_creation: true,
            prefer_local_cipher_order: false,
            server_names: None,
            sni_matchers: false,
            packet_size: 0,
        }
    }

    #[cfg(any(windows, target_os = "macos"))]
    pub(super) fn native_client(
        &self,
        host: &str,
    ) -> io::Result<
        Option<(
            unjw_net::records::Engine,
            Arc<tls::policy::Rules>,
            Vec<&'static str>,
        )>,
    > {
        if (!self.platform_trust && self.record_anchors.is_none())
            || !self.enable_session_creation
            || self.constrained.is_some()
            || self.server_names.is_some()
            || self.packet_size != 0
            || self.alpn_selector
            || self.algorithms != HandshakeAlgorithms::default()
            || !self.verify_endpoint
        {
            return Ok(None);
        }
        let rules = self.policy.snapshot();
        if !rules.supports_native_handshake() {
            return Ok(None);
        }
        let mut enabled = self.protocols
            & if cfg!(windows) {
                jca::TLS_1_2 | jca::TLS_1_3
            } else {
                jca::TLS_1_2
            };
        let selected = rules.restrict(&self.context, &mut enabled, self.ciphers.as_ref())?;
        if enabled == 0 {
            return Err(io::ErrorKind::Unsupported.into());
        }
        let suites = match selected {
            Some(suites) => suites,
            None => self.suites(false)?,
        };
        let names: Vec<_> = suites.names().collect();
        let wire = self
            .application_protocols
            .encode()
            .ok_or(io::ErrorKind::InvalidInput)?;
        if !wire.is_ascii() {
            return Ok(None);
        }
        let mut protocols = Vec::new();
        let mut input = wire.as_slice();
        while let Some((&count, rest)) = input.split_first() {
            let (name, next) = rest
                .split_at_checked(count as usize)
                .ok_or(io::ErrorKind::InvalidInput)?;
            protocols.push(name);
            input = next;
        }
        #[cfg(target_os = "macos")]
        let engine = unjw_net::records::Engine::client_with_anchors(
            host, &protocols, true, Some(&names), self.record_anchors.as_deref(),
        )?;
        #[cfg(windows)]
        let engine = {
            // Schannel cannot express an arbitrary per-connection suite list.
            // Preserve explicit JSSE lists on the configurable path.
            if let Some(requested) = &self.ciphers
                && !requested.names().eq(CipherSuites::available(
                    &self.context,
                    self.default_protocols,
                    false,
                )?
                .names())
            {
                return Ok(None);
            }
            unjw_net::records::Engine::windows_client_with_anchors(
                host,
                &protocols,
                enabled & jca::TLS_1_2 != 0,
                enabled & jca::TLS_1_3 != 0,
                self.record_anchors.clone(),
            )?
        };
        Ok(Some((engine, rules, names)))
    }

    pub(super) fn ssl(
        &self,
        peer: Option<&str>,
        port: i32,
        client: bool,
        check_peer_key: bool,
    ) -> io::Result<Ssl> {
        let invalid_peer = peer.is_some_and(|host| host.contains('\0'));
        // A handshake snapshot must not change the public enabled lists.
        let (mut enabled, ciphers, algorithms) = match &self.constrained {
            Some((mask, suites, algorithms)) => (self.protocols & mask, Some(suites), algorithms),
            None => (self.protocols, self.ciphers.as_ref(), &self.algorithms),
        };
        if cfg!(target_os = "macos") && self.caller_records {
            enabled &= jca::TLS_1_2;
            if enabled == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::Unsupported,
                    "Secure Transport requires TLS 1.2",
                ));
            }
        }
        let rules = self.policy.snapshot();
        let restricted = rules.restrict(&self.context, &mut enabled, ciphers)?;
        let filtered = rules.algorithms(algorithms);
        let algorithms = filtered.as_ref().unwrap_or(algorithms);
        let ciphers = restricted.as_ref().or(ciphers);
        let protocols = ciphers.map_or(enabled, |suites| enabled & suites.protocols());
        if protocols == 0 || client && invalid_peer {
            return Err(io::Error::other("invalid TLS configuration"));
        }
        let selector = !client && self.alpn_selector;
        let alpn = if selector {
            Vec::new()
        } else {
            self.application_protocols
                .encode()
                .ok_or_else(|| io::Error::other("invalid TLS application protocols"))?
        };
        let mut ssl = Ssl::new(&self.context)?;
        tls::prepare_metadata(&mut ssl, client)?;
        tls::identity::prepare(&mut ssl)?;
        tls::protocols(&mut ssl, protocols)?;
        tls::configure_packet_size(&mut ssl, self.packet_size)?;
        if let Some(ciphers) = ciphers {
            ciphers.apply(&mut ssl, protocols)?;
        }
        algorithms.apply(&mut ssl)?;
        if check_peer_key && !client {
            tls::track_exchange(&ssl);
            if protocols & jca::TLS_1_3 != 0
                && let Some(groups) = &algorithms.groups
            {
                tls::shares::prepare(&mut ssl, groups)?;
            }
        }
        ApplicationProtocols::configure(&mut ssl, client, alpn.clone())?;
        if client {
            ssl.set_connect_state();
            tls::client_name(
                &mut ssl,
                peer,
                self.verify_endpoint,
                tls::SniMode::Jsse,
                self.server_names.as_deref(),
            )?;
            tls::verification::prepare(&mut ssl, peer, self.verify_endpoint)?;
            rules
                .certificates
                .install(&mut ssl, client, self.platform_trust)?;
            if let Some(peer) = peer.filter(|host| !host.is_empty()) {
                tls::prepare_client(
                    &mut ssl,
                    peer,
                    port,
                    self.verify_endpoint,
                    protocols,
                    ciphers,
                    algorithms,
                    &alpn,
                );
            }
        } else {
            ssl.set_accept_state();
            if protocols & jca::TLS_1_2 != 0
                && ciphers.is_none_or(|list| list.names().any(|s| s.starts_with("TLS_DHE_")))
                && let Some(pem) = algorithms.finite_field()
            {
                let params = openssl::dh::Dh::params_from_pem(pem)?;
                ssl.set_tmp_dh(&params)?;
            }
            tls::identity::prepare_server(&mut ssl)?;
            tls::set_option(
                &mut ssl,
                SslOptions::CIPHER_SERVER_PREFERENCE,
                self.prefer_local_cipher_order,
            );
            if self.sni_matchers {
                tls::matcher::prepare(&mut ssl)?;
            }
            if selector {
                tls::alpn::prepare(&mut ssl)?;
            }
            ssl.set_verify(match self.client_auth {
                jca::CLIENT_AUTH_WANT => SslVerifyMode::PEER,
                jca::CLIENT_AUTH_NEED => SslVerifyMode::PEER | SslVerifyMode::FAIL_IF_NO_PEER_CERT,
                _ => SslVerifyMode::NONE,
            });
            if self.client_auth != jca::CLIENT_AUTH_NONE {
                tls::verification::prepare_server(&mut ssl, peer, port)?;
            }
            rules
                .certificates
                .install(&mut ssl, client, self.platform_trust)?;
            tls::prepare_server(
                &mut ssl,
                self.client_auth,
                protocols,
                ciphers,
                algorithms,
                &alpn,
            );
        }
        if !self.enable_session_creation {
            tls::require_resumption(&mut ssl)?;
        }
        Ok(ssl)
    }

    pub(super) fn update(&mut self, protocols: i32, endpoint: Option<&str>) -> i32 {
        let verify = match endpoint {
            None => self.verify_endpoint,
            Some("") => false,
            Some(name) if name.eq_ignore_ascii_case("HTTPS") => true,
            Some(_) => return jca::TLS_STATE_ERROR,
        };
        if protocols >= 0 {
            self.protocols = protocols;
        }
        self.verify_endpoint = verify;
        jca::ENGINE_OK
    }

    pub(super) fn set_options(
        &mut self,
        protocols: i32,
        endpoint: Option<&str>,
        ciphers: Option<Vec<Option<String>>>,
        alpn: Option<Vec<String>>,
    ) -> i32 {
        let selection = if let Some(names) = ciphers {
            let selected = self
                .suites(true)
                .ok()
                .and_then(|available| available.select(&names));
            let Some(selected) = selected else {
                return jca::TLS_STATE_ERROR;
            };
            Some(selected)
        } else {
            None
        };
        let status = self.update(protocols, endpoint);
        if status == jca::ENGINE_OK {
            if let Some(suites) = selection {
                self.ciphers = Some(suites);
            }
            if let Some(alpn) = alpn {
                self.application_protocols = ApplicationProtocols::new(alpn);
            }
        }
        status
    }

    pub(super) fn suites(&self, supported: bool) -> Result<CipherSuites, ErrorStack> {
        if supported {
            return CipherSuites::available(&self.context, jca::TLS_1_2 | jca::TLS_1_3, true);
        }
        match &self.ciphers {
            Some(ciphers) => Ok(ciphers.clone()),
            None => CipherSuites::available(&self.context, self.default_protocols, false),
        }
    }
}

pub(super) struct Update {
    algorithms: Option<HandshakeAlgorithms>,
    endpoint: Option<String>,
    ciphers: Option<Vec<Option<String>>>,
    alpn: Option<Vec<String>>,
    server_names: Option<Arc<[ServerName]>>,
    client_auth: Option<i32>,
    sni_matchers: Option<bool>,
    packet_size: Option<usize>,
    prefer_local_cipher_order: Option<bool>,
}

impl Update {
    pub(super) fn decode<T>(
        caller: &mut Caller<'_, T>,
        mode: i32,
        endpoint: Option<GuestArray>,
        ciphers: Option<GuestArray>,
        alpn: Option<GuestArray>,
    ) -> Result<Option<Self>> {
        // Constraint snapshots use the same three array slots for groups, ciphers and schemes.
        let algorithms = if mode == jca::OPTIONS_CONSTRAINED {
            Some(HandshakeAlgorithms {
                groups: endpoint
                    .as_ref()
                    .map(|array| strings(caller, array))
                    .transpose()?
                    .map(HandshakeAlgorithms::groups),
                schemes: alpn
                    .as_ref()
                    .map(|array| strings(caller, array))
                    .transpose()?
                    .map(HandshakeAlgorithms::schemes),
            })
        } else {
            None
        };
        let parameters = mode == 1;
        let endpoint = endpoint
            .filter(|_| parameters)
            .map(|units| string(caller, &units))
            .transpose()?;
        let ciphers = ciphers
            .as_ref()
            .map(|array| strings(caller, array))
            .transpose()?;
        let alpn = if parameters {
            let names = alpn
                .as_ref()
                .map(|array| strings(caller, array))
                .transpose()?
                .unwrap_or_default();
            let Some(names) = names.into_iter().collect() else {
                return Ok(None);
            };
            Some(names)
        } else {
            None
        };
        Ok(Some(Self {
            algorithms,
            endpoint,
            ciphers,
            alpn,
            server_names: None,
            client_auth: None,
            sni_matchers: None,
            packet_size: None,
            prefer_local_cipher_order: None,
        }))
    }

    pub(super) fn from_parameters<T>(
        caller: &mut Caller<'_, T>,
        parameters: &Rooted<StructRef>,
    ) -> Result<Option<Self>> {
        let endpoint = parameters
            .payload_field(&mut *caller, jca::PARAMETERS_ENDPOINT)?
            .anyref()
            .flatten()
            .map(|value| {
                value
                    .rooted_struct(&mut *caller)?
                    .context("invalid TLS endpoint setting")
            })
            .transpose()?;
        let endpoint = endpoint
            .as_ref()
            .map(|text| array_field(caller, text, 0))
            .transpose()?
            .flatten();
        let ciphers = array_field(caller, parameters, jca::PARAMETERS_CIPHERS)?;
        let alpn = array_field(caller, parameters, jca::PARAMETERS_APPLICATION_PROTOCOLS)?;
        let Some(mut update) = Self::decode(caller, 1, endpoint, ciphers, alpn)? else {
            return Ok(None);
        };
        {
            let mut names = |field| -> Result<_> {
                array_field(caller, parameters, field)?
                    .map(|array| strings(caller, &array))
                    .transpose()
            };
            update.algorithms = Some(HandshakeAlgorithms {
                groups: names(jca::PARAMETERS_GROUPS)?.map(HandshakeAlgorithms::groups),
                schemes: names(jca::PARAMETERS_SCHEMES)?.map(HandshakeAlgorithms::schemes),
            });
        }
        update.server_names = server_names(caller, parameters)?;
        update.packet_size = packet_size(caller, parameters)?;
        {
            let value = parameters.payload_field(&mut *caller, jca::PARAMETERS_SNI_MATCHERS)?;
            if let Some(value) = value.anyref().flatten() {
                let list = value
                    .rooted_struct(&mut *caller)?
                    .context("invalid SNI matchers collection")?;
                let elements =
                    array_field(caller, &list, 1)?.context("missing SNI matchers snapshot")?;
                update.sni_matchers = Some(elements.len(&*caller)? != 0);
            }
        }
        update.client_auth = parameters
            .payload_field(&mut *caller, jca::PARAMETERS_CLIENT_AUTH)?
            .i32();
        update.prefer_local_cipher_order = parameters
            .payload_field(&mut *caller, jca::PARAMETERS_CIPHER_ORDER)?
            .i32()
            .map(|value| value != 0);
        Ok(Some(update))
    }

    pub(super) fn constrain(self, settings: &mut Settings, mask: i32) -> i32 {
        let Some(mut suites) = self
            .ciphers
            .and_then(|names| settings.suites(false).ok()?.select(&names))
        else {
            return jca::TLS_STATE_ERROR;
        };
        let algorithms = self.algorithms.unwrap_or_default();
        // TLS 1.2 clients cannot rely on supported_groups to prevent a
        // server from choosing DHE. Remove those suites before advertising.
        if algorithms.finite_field().is_none() {
            suites.disable_dhe();
        }
        settings.constrained = Some((mask, suites, algorithms));
        jca::ENGINE_OK
    }

    pub(super) fn apply(self, settings: &mut Settings, protocols: i32) -> i32 {
        let status =
            settings.set_options(protocols, self.endpoint.as_deref(), self.ciphers, self.alpn);
        if status == jca::ENGINE_OK {
            if let Some(algorithms) = self.algorithms {
                // JSSE resets null groups but leaves prior schemes in place.
                settings.algorithms.groups = algorithms.groups;
                if algorithms.schemes.is_some() {
                    settings.algorithms.schemes = algorithms.schemes;
                }
            }
            if let Some(size) = self.packet_size {
                settings.packet_size = size;
            }
            if let Some(names) = self.server_names {
                settings.server_names = Some(names);
            }
            if let Some(auth) = self.client_auth {
                settings.client_auth = auth;
            }
            if let Some(enabled) = self.sni_matchers {
                settings.sni_matchers = enabled;
            }
            if let Some(enabled) = self.prefer_local_cipher_order {
                settings.prefer_local_cipher_order = enabled;
            }
        }
        status
    }
}

pub(in crate::runtime_cli::archive) fn packet_size<T>(
    caller: &mut Caller<'_, T>,
    parameters: &Rooted<StructRef>,
) -> Result<Option<usize>> {
    Ok(parameters
        .payload_field(&mut *caller, jca::PARAMETERS_PACKET_SIZE)?
        .i32()
        .and_then(|value| usize::try_from(value).ok()))
}

pub(in crate::runtime_cli::archive) fn server_names<T>(
    caller: &mut Caller<'_, T>,
    parameters: &Rooted<StructRef>,
) -> Result<Option<Arc<[ServerName]>>> {
    let value = parameters.payload_field(&mut *caller, jca::PARAMETERS_SERVER_NAMES)?;
    let Some(list) = value.anyref().flatten() else {
        return Ok(None);
    };
    let list = list
        .rooted_struct(&mut *caller)?
        .context("invalid server names list")?;
    let elements = array_field(caller, &list, 1)?.context("missing server names snapshot")?;
    let count = elements.len(&*caller)?;
    let mut names = Vec::with_capacity(count as usize);
    for index in 0..count {
        let entry = elements.get(&mut *caller, index)?;
        let name = entry
            .anyref()
            .flatten()
            .context("missing SNI name")?
            .rooted_struct(&mut *caller)?
            .context("invalid SNI name")?;
        let kind = name
            .payload_field(&mut *caller, 0)?
            .i32()
            .context("invalid SNI name type")?;
        let encoded = array_field(caller, &name, 1)?.context("missing SNI name bytes")?;
        names.push(ServerName {
            kind: u8::try_from(kind)?,
            wire: sni::byte_values(caller, &encoded)?,
        });
    }
    Ok(Some(names.into()))
}

fn array_field<T>(
    caller: &mut Caller<'_, T>,
    value: &Rooted<StructRef>,
    index: usize,
) -> Result<Option<Rooted<ArrayRef>>> {
    value
        .payload_field(&mut *caller, index)?
        .anyref()
        .flatten()
        .map(|value| {
            value
                .rooted_array(&mut *caller)?
                .context("invalid TLS parameter array")
        })
        .transpose()
}
