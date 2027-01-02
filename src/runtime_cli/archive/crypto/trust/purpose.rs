//! Enforce the TLS end-entity certificate usage after PKIX path validation.

use unjw::wasm::archive_runtime::{self as abi, Import};
use wasmtime::{Caller, Linker, Result};

use super::{GuestArray, certificate, string};

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::TlsTrustPurpose.name(),
        |mut caller: Caller<'_, T>, chain: GuestArray, auth: GuestArray, client: i32| {
            let Some(leaf) = certificate(&mut caller, &chain, 0)? else {
                return Ok(1);
            };
            let client = client != 0;
            let auth = string(&mut caller, &auth)?;
            let allowed = unjw_crypto::usage::tls_peer(&leaf.to_der()?, &auth, client);
            Ok(i32::from(!allowed))
        },
    )?;
    Ok(())
}
