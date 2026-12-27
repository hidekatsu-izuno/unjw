//! BASIC request admission and identity visibility around Servlet dispatch.

use anyhow::Result;
use hyper::{
    HeaderMap,
    header::{AUTHORIZATION, HeaderValue},
};
use unjw::wasm::archive_runtime::{Import, MODULE, ServletAccess, servlet_authentication as abi};
use wasmtime::{Caller, Linker};

use crate::runtime_cli::servlet_realm::Realm;

use super::super::{GuestArray, Host, string};

pub(in crate::runtime_cli::binary_servlet) struct Basic {
    pub challenge: HeaderValue,
    pub session_authentication: bool,
}

impl Basic {
    pub fn new(realm_name: &str, session_authentication: bool) -> Result<Self> {
        let name = realm_name.replace('\\', "\\\\").replace('"', "\\\"");
        let challenge = HeaderValue::from_str(&format!("Basic realm=\"{name}\", charset=UTF-8"))?;
        Ok(Self {
            challenge,
            session_authentication,
        })
    }

    pub fn authenticate(&self, realm: &Realm, headers: &HeaderMap) -> Option<Identity> {
        let all = headers.get_all(AUTHORIZATION);
        let mut values = all.iter();
        let value = values.next()?;
        if values.next().is_some() {
            return None;
        }
        let fields = realm.authenticate_basic(value.as_bytes())?;
        Some(Identity::new(fields, Some(self)))
    }
}

#[derive(Clone)]
pub(in crate::runtime_cli::binary_servlet) struct Identity {
    fields: String,
    scheme: &'static str,
}

impl Identity {
    pub fn new(fields: &str, basic: Option<&Basic>) -> Self {
        Self {
            fields: fields.to_owned(),
            scheme: if basic.is_some() { "BASIC" } else { "NONE" },
        }
    }

    pub fn certificate(fields: &str) -> Self {
        Self {
            fields: fields.to_owned(),
            scheme: "CLIENT_CERT",
        }
    }

    pub fn scheme(&self) -> &'static str {
        self.scheme
    }

    pub fn name(&self) -> &str {
        self.fields
            .split_once('\0')
            .map_or(self.fields.as_str(), |(name, _)| name)
    }

    pub fn permits_constraint(&self, access: &ServletAccess) -> bool {
        match access {
            ServletAccess::Denied(denied) => !denied,
            ServletAccess::Roles(roles) => {
                roles.iter().any(|role| role == "**" || self.has_role(role))
            }
            ServletAccess::RoleConstraint(rule) => {
                rule.any_authenticated || rule.roles.iter().any(|role| self.has_role(role))
            }
        }
    }

    pub(super) fn has_role(&self, requested: &str) -> bool {
        self.fields
            .split('\0')
            .skip(1)
            .any(|role| role == requested)
    }
}

#[derive(Default)]
pub(in crate::runtime_cli::binary_servlet) struct RequestAuthentication {
    identity: Option<Identity>,
    active: bool,
    pending_challenge: bool,
}

impl RequestAuthentication {
    pub fn new(identity: Option<Identity>, active: bool) -> Self {
        Self {
            identity,
            active,
            pending_challenge: false,
        }
    }

    pub fn activate(&mut self) {
        self.active = true;
    }

    pub fn replace(&mut self, identity: Option<Identity>) {
        self.identity = identity;
        self.pending_challenge = false;
        self.activate();
    }

    pub fn challenge(&mut self) {
        self.pending_challenge = true;
    }

    pub fn take_challenge(&mut self) -> bool {
        std::mem::take(&mut self.pending_challenge)
    }

    pub fn identity(&self) -> Option<&Identity> {
        self.active.then_some(self.identity.as_ref()).flatten()
    }
}

pub(in crate::runtime_cli::binary_servlet) fn link(
    linker: &mut Linker<Host>,
) -> wasmtime::Result<()> {
    linker.func_wrap(
        MODULE,
        Import::ServletAuthentication.name(),
        |mut caller: Caller<'_, Host>,
         token: i64,
         selector: i32,
         role: Option<GuestArray>|
         -> wasmtime::Result<i32> {
            if selector == abi::CHECK {
                wasmtime::ensure!(
                    caller.data().routing.security.basic.is_some()
                        || caller.data().routing.security.client_cert,
                    "missing Servlet authentication configuration"
                );
                return Ok(0);
            }
            if selector == abi::BEGIN {
                return Ok(super::credentials::begin(caller.data_mut(), token));
            }
            let Some(role) = role.filter(|_| selector == abi::IS_USER_IN_ROLE) else {
                return Ok(0);
            };
            let role = string(&mut caller, &role)?;
            let host = caller.data();
            let Some(exchange) = host
                .exchange
                .as_ref()
                .filter(|exchange| exchange.token == token)
            else {
                return Ok(0);
            };
            let Some(identity) = exchange.authentication.identity() else {
                return Ok(0);
            };
            Ok(i32::from(host.routing.security.role_references.permits(
                exchange.role_servlet(),
                &role,
                identity,
            )))
        },
    )?;
    Ok(())
}
