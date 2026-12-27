//! Match client requests against the deployment's ServletSecurity policies.

pub(super) mod basic;
mod credentials;
mod index;
mod role_references;

use hyper::{HeaderMap, Method, StatusCode, header::HeaderValue, http::uri::PathAndQuery};
use unjw::wasm::archive_runtime::{
    self as abi, Import, ServletAccess, ServletBasicConfig, ServletDescriptorSecurity,
    ServletRoleReferences, ServletSecurityPolicy, ServletTransportPolicy,
};
use wasmtime::{Caller, Linker};

use super::Host;
use crate::runtime_cli::{servlet_realm::Realm, servlet_transport::HttpsRedirect};

pub(super) struct Incoming<'a> {
    pub path: &'a str,
    pub mapped: &'a str,
    pub method: &'a Method,
    pub headers: &'a HeaderMap,
    pub target: Option<&'a PathAndQuery>,
    pub secure: bool,
}

pub(super) struct Pending {
    pub path: String,
    pub mapped: String,
    pub missing_resource: bool,
}

#[derive(Default)]
pub(super) struct Admission {
    pub status: Option<StatusCode>,
    pub identity: Option<basic::Identity>,
    pub challenge: Option<HeaderValue>,
    pub fresh_identity: bool,
    pub private: bool,
    pub protected_transport: bool,
    pub redirect: Option<String>,
}

#[derive(Default)]
pub(super) struct Policies {
    index: index::Index,
    role_references: role_references::RoleReferences,
    https_redirect: Option<HttpsRedirect>,
    pub(super) basic: Option<basic::Basic>,
    pub(super) client_cert: bool,
}

impl Policies {
    pub(super) fn new(
        policies: Vec<(i32, ServletSecurityPolicy)>,
        descriptor: Vec<(String, ServletDescriptorSecurity)>,
        deny_uncovered: bool,
        role_references: ServletRoleReferences,
        basic: Option<ServletBasicConfig>,
        protected_transport: Vec<(String, ServletTransportPolicy)>,
        https_redirect: Option<HttpsRedirect>,
    ) -> anyhow::Result<Self> {
        let role_references = role_references::RoleReferences::new(
            role_references,
            basic
                .as_ref()
                .is_some_and(|config| config.declared_double_star),
        );
        let client_cert = basic.as_ref().is_some_and(|config| config.client_cert);
        let basic = basic
            .filter(|config| !config.client_cert)
            .map(|config| basic::Basic::new(&config.realm_name, config.session_authentication))
            .transpose()?;
        Ok(Self {
            index: index::Index::new(policies, descriptor, deny_uncovered, protected_transport)?,
            role_references,
            https_redirect,
            client_cert,
            basic,
        })
    }

    pub(super) fn admit(
        &self,
        request: Incoming<'_>,
        realm: &Realm,
        established: Option<&basic::Identity>,
    ) -> Admission {
        if !self.index.configured() {
            return Admission {
                identity: established.cloned(),
                ..Admission::default()
            };
        }
        let rules = [
            self.index.access(request.path, request.method.as_str()),
            (request.mapped != request.path)
                .then(|| self.index.access(request.mapped, request.method.as_str()))
                .flatten(),
        ];
        let mut admission = Admission {
            identity: established.cloned(),
            private: (self.index.has_descriptor() || self.index.deny_uncovered())
                && *request.method != Method::POST
                && rules.iter().any(Option::is_some),
            ..Admission::default()
        };
        if !request.secure && rules.iter().flatten().any(|rule| rule.protected_transport) {
            admission.status = Some(StatusCode::FORBIDDEN);
            admission.protected_transport = true;
            admission.redirect = self
                .https_redirect
                .as_ref()
                .and_then(|origin| origin.location(request.target));
            admission.identity = None;
            return admission;
        }
        if rules
            .iter()
            .flatten()
            .any(|rule| matches!(rule.access, ServletAccess::Denied(true)))
        {
            admission.status = Some(StatusCode::FORBIDDEN);
            return admission;
        }
        if !rules
            .iter()
            .flatten()
            .any(|rule| rule.access.requires_authentication())
        {
            return admission;
        }
        if self.client_cert {
            if !established.is_some_and(|identity| {
                rules.iter().flatten().all(|rule| identity.permits_constraint(rule.access))
            }) {
                admission.status = Some(StatusCode::FORBIDDEN);
            }
            return admission;
        }
        let Some(basic) = &self.basic else {
            admission.status = Some(StatusCode::FORBIDDEN);
            return admission;
        };
        let Some(identity) = established
            .cloned()
            .or_else(|| basic.authenticate(realm, request.headers))
        else {
            admission.status = Some(StatusCode::UNAUTHORIZED);
            admission.challenge = Some(basic.challenge.clone());
            return admission;
        };
        let allowed = rules
            .iter()
            .flatten()
            .all(|rule| identity.permits_constraint(rule.access));
        admission.status = (!allowed).then_some(StatusCode::FORBIDDEN);
        admission.identity = Some(identity);
        admission.fresh_identity = established.is_none();
        admission
    }

    pub(super) fn configured(&self) -> bool {
        self.index.configured()
    }

    pub(super) fn install(
        &mut self,
        slot: i32,
        policy: ServletSecurityPolicy,
        transport: ServletTransportPolicy,
        routes: &[(i32, String)],
    ) -> anyhow::Result<Vec<String>> {
        self.index.install(slot, policy, transport, routes)
    }

    pub(super) fn add_mapping(&mut self, slot: i32, pattern: &[u16]) {
        self.index.add_mapping(slot, pattern)
    }

    pub(super) fn matches_descriptor(&self, path: &str) -> bool {
        self.index.matches_descriptor(path)
    }

    /// True when GET and HEAD requests to this path trigger no security rule
    /// (neither access control, transport protection, nor `Cache-Control: private`).
    pub(super) fn is_open_for(&self, path: &str, mapped: &str) -> bool {
        let open = |candidate: &str| {
            self.index.access(candidate, "GET").is_none()
                && self.index.access(candidate, "HEAD").is_none()
        };
        open(path) && (mapped == path || open(mapped))
    }
}

pub(super) fn link(linker: &mut Linker<Host>) -> wasmtime::Result<()> {
    basic::link(linker)?;
    credentials::link(linker)?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletDeclareRole.name(),
        |mut caller: Caller<'_, Host>, role: super::GuestArray| -> wasmtime::Result<()> {
            wasmtime::ensure!(caller.data().starting, "role declaration after startup");
            let units = super::archive::http::units(&mut caller, &role)?;
            // Unpaired surrogates cannot match a UTF-8 realm entry. Never
            // substitute the replacement character into a role name.
            if let Ok(role) = String::from_utf16(&units)
                && !role.is_empty()
                && role != "*"
            {
                let policies = &mut caller.data_mut().routing.security;
                policies.role_references.declare_role(&role);
                policies.index.declare_role(&role);
            }
            Ok(())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletRequireSecurity.name(),
        |caller: Caller<'_, Host>| -> wasmtime::Result<()> {
            wasmtime::ensure!(
                caller.data().routing.security.configured(),
                "missing Servlet security policies"
            );
            Ok(())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletRequireRoleReferences.name(),
        |caller: Caller<'_, Host>| -> wasmtime::Result<()> {
            wasmtime::ensure!(
                caller.data().routing.security.role_references.configured(),
                "missing Servlet security role references"
            );
            Ok(())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletRequireDescriptorSecurity.name(),
        |caller: Caller<'_, Host>| -> wasmtime::Result<()> {
            wasmtime::ensure!(
                caller.data().routing.security.index.has_descriptor(),
                "missing Servlet descriptor security policies"
            );
            Ok(())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletRequireDenyUncovered.name(),
        |caller: Caller<'_, Host>| -> wasmtime::Result<()> {
            wasmtime::ensure!(
                caller.data().routing.security.index.deny_uncovered(),
                "missing Servlet deny-uncovered-methods configuration"
            );
            Ok(())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletRequireProtectedTransport.name(),
        |caller: Caller<'_, Host>| -> wasmtime::Result<()> {
            wasmtime::ensure!(
                caller
                    .data()
                    .routing
                    .security
                    .index
                    .has_protected_transport(),
                "missing Servlet protected transport policies"
            );
            Ok(())
        },
    )?;
    Ok(())
}
