//! Per-launch authority. Only public certificates are supplied by the launcher.
#[derive(Default)]
pub(super) struct Keys {
    #[cfg(any(windows, target_os = "macos"))]
    pub(super) entries: std::collections::BTreeMap<String, Identity>,
}

#[cfg(any(windows, target_os = "macos"))]
#[derive(Clone)]
pub(super) struct Identity {
    pub(super) certificate: openssl::x509::X509,
    pub(super) signer: unjw_crypto::identity::SigningIdentity,
}

impl Keys {
    #[cfg(any(windows, target_os = "macos"))]
    pub(super) fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    pub(super) fn is_empty(&self) -> bool {
        true
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    pub(super) fn add(&mut self, _: Option<std::ffi::OsString>) -> Result<(), String> {
        Err("--signing-key requires Windows or macOS".into())
    }

    #[cfg(any(windows, target_os = "macos"))]
    pub(super) fn add(&mut self, value: Option<std::ffi::OsString>) -> Result<(), String> {
        use openssl::{pkey::Id, x509::X509};
        use std::io::Read;
        let (alias, path) = value
            .as_deref()
            .and_then(|v| v.to_str())
            .and_then(|s| s.split_once('='))
            .filter(|(a, p)| {
                !a.is_empty()
                    && !p.is_empty()
                    && a.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
            })
            .ok_or("--signing-key requires ALIAS=CERTIFICATE.der")?;
        let alias = alias.to_ascii_lowercase();
        if self.entries.contains_key(&alias) {
            return Err("duplicate signing key alias".into());
        }
        let mut bytes = Vec::new();
        std::fs::File::open(path)
            .and_then(|f| f.take(1048577).read_to_end(&mut bytes))
            .map_err(|e| format!("cannot read signing certificate: {e}"))?;
        let certificate = X509::from_der(&bytes).map_err(|_| "invalid DER signing certificate")?;
        if certificate.to_der().ok().as_deref() != Some(bytes.as_slice())
            || !matches!(
                certificate.public_key().map(|k| k.id()),
                Ok(Id::RSA | Id::EC)
            )
        {
            return Err("expected one RSA or EC signing certificate".into());
        }
        let signer = unjw_crypto::identity::SigningIdentity::open(&bytes)
            .ok_or("no accessible OS signing key for this certificate")?;
        self.entries.insert(
            alias,
            Identity {
                certificate,
                signer,
            },
        );
        Ok(())
    }
}
