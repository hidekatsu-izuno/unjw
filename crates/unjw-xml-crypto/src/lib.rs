//! XML Signature host operations on the same DOM used by JAXP.
mod signature;
pub use signature::link;
use std::sync::Arc;
use unjw_host_wasmtime::{Handle, take_bytes};
use wasmtime::{Caller, Result};

pub type Sign = fn(&str, &[u8], &[u8]) -> Option<Vec<u8>>;
pub type Verify = fn(&str, &[u8], &[u8], &[u8]) -> Option<bool>;
#[derive(Clone)]
pub enum XmlKey {
    Rsa(Vec<u8>, Vec<u8>),
    Ec(&'static str, Vec<u8>),
    Dsa([Vec<u8>; 4]),
}
#[derive(Clone)]
pub enum XmlCertificate {
    Certificate(Arc<[u8]>),
    Crl(Arc<[u8]>),
}
pub struct KeyCodec<T: 'static> {
    pub decode: fn(&[u8]) -> Option<XmlKey>,
    pub validate: fn(&XmlKey) -> bool,
    pub validate_certificate: fn(&XmlCertificate) -> bool,
    pub public_key: fn(&mut Caller<'_, T>, &XmlKey) -> Result<Handle>,
    pub certificate: fn(&mut Caller<'_, T>, &XmlCertificate) -> Result<Handle>,
    pub from_handle: fn(&Caller<'_, T>, &Handle) -> Result<Option<XmlCertificate>>,
}

use unjw::wasm::archive_runtime::xml_signature::xml_hash_name;
