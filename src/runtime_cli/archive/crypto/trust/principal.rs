use crate::runtime_cli::MutexExt;
mod dn;

type Aliases = std::collections::HashMap<String, String>;
type AliasTable = std::sync::Mutex<Aliases>;

use std::{
    fmt::Write,
    sync::{Arc, OnceLock},
};

use foreign_types::ForeignTypeRef;
use icu_normalizer::DecomposingNormalizerBorrowed;
use openssl::{
    asn1::Asn1ObjectRef,
    x509::{X509Crl, X509Name, X509NameRef},
};
use unjw::wasm::archive_runtime::{self as abi, Import};
use wasmtime::{Caller, ExternRef, Linker, Result, error::Context};

use super::{GuestArray, Handle, object, string, tls};
use crate::runtime_cli::{
    archive::http::char_array,
    http_io::{GuestBytes, bytes_array},
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Format {
    Rfc2253,
    Rfc1779,
    Canonical,
    Display,
}

struct Name {
    encoded: Vec<u8>,
    rdns: Vec<Vec<Attribute>>,
    canonical: OnceLock<String>,
}

pub(in crate::runtime_cli::archive::crypto) fn from_der<T>(
    caller: &mut Caller<'_, T>,
    encoded: &[u8],
) -> Result<Handle> {
    ExternRef::new(caller, Name::decode(encoded.to_vec())?)
}

pub(super) fn rfc2253_der(encoded: &[u8]) -> Result<String> {
    Ok(Name::decode(encoded.to_vec())?.text(Format::Rfc2253))
}

pub(super) fn from_handle<T>(caller: &Caller<'_, T>, handle: &Handle) -> Result<Option<X509Name>> {
    let name = crate::runtime_cli::archive::host_ref_opt::<Name, _>(caller, &handle)?;
    name.map(|name| X509Name::from_der(&name.encoded).map_err(Into::into))
        .transpose()
}

struct Attribute {
    oid: String,
    value: Vec<u8>,
    content: usize,
}

impl Name {
    fn new(name: &X509NameRef) -> Result<Self> {
        Self::decode(name.to_der()?)
    }

    // Only the Java byte-array constructor accepts a bare sequence of RDNs
    // or ignores bytes following the first complete name.
    fn from_java(mut encoded: Vec<u8>) -> Result<Self> {
        if matches!(encoded.first(), None | Some(0x31)) {
            encoded = unjw_crypto::der::der(0x30, &encoded);
        } else {
            let mut rest = encoded.as_slice();
            component(&mut rest, 0x30)?;
            encoded.truncate(encoded.len() - rest.len());
        }
        Self::decode(encoded)
    }

    fn decode(encoded: Vec<u8>) -> Result<Self> {
        let mut input = encoded.as_slice();
        let mut sequence = component(&mut input, 0x30)?;
        wasmtime::ensure!(input.is_empty(), "trailing X.500 name data");
        let mut rdns = Vec::new();
        while !sequence.is_empty() {
            let mut set = component(&mut sequence, 0x31)?;
            let mut attributes = Vec::new();
            while !set.is_empty() {
                let mut entry = component(&mut set, 0x30)?;
                let oid = oid_content(component(&mut entry, 0x06)?)
                    .context("invalid X.500 attribute OID")?;
                let value = entry;
                let (tag, body) = tlv(&mut entry).context("X.500 attribute value")?;
                if tag == 0x1e {
                    // OpenJDK rejects supplementary characters in BMPString.
                    let supplementary = body.windows(4).step_by(2).any(|pair| {
                        (0xd8..=0xdb).contains(&pair[0]) && (0xdc..=0xdf).contains(&pair[2])
                    });
                    wasmtime::ensure!(!supplementary, "supplementary character in BMPString");
                }
                wasmtime::ensure!(entry.is_empty(), "unexpected X.500 attribute data");
                let content = value.len() - body.len();
                attributes.push(Attribute {
                    oid,
                    value: value.to_vec(),
                    content,
                });
            }
            rdns.push(attributes);
        }
        Ok(Self {
            encoded,
            rdns,
            canonical: OnceLock::new(),
        })
    }

    fn canonical(&self) -> &str {
        self.canonical.get_or_init(|| self.text(Format::Canonical))
    }

    fn text(&self, format: Format) -> String {
        self.text_mapped(format, &Aliases::default())
    }
    fn text_mapped(&self, format: Format, aliases: &Aliases) -> String {
        let compact = matches!(format, Format::Rfc2253 | Format::Canonical);
        let mut text = String::new();
        for rdn in self.rdns.iter().rev() {
            if !text.is_empty() {
                text.push_str(if compact { "," } else { ", " });
            }
            let mut attributes = rdn
                .iter()
                .map(|attribute| attribute.text(format, aliases))
                .collect::<Vec<_>>();
            if format == Format::Canonical {
                // Java orders standard keywords before OIDs in a multi-valued RDN.
                attributes.sort_by(|left, right| {
                    let numeric =
                        |value: &String| value.as_bytes().first().is_some_and(u8::is_ascii_digit);
                    numeric(left)
                        .cmp(&numeric(right))
                        .then_with(|| left.encode_utf16().cmp(right.encode_utf16()))
                });
            }
            text.push_str(&attributes.join(if compact { "+" } else { " + " }));
        }
        text
    }
}

impl Attribute {
    fn text(&self, format: Format, aliases: &Aliases) -> String {
        let keyword = match self.oid.as_str() {
            "2.5.4.3" => "CN",
            "2.5.4.6" => "C",
            "2.5.4.7" => "L",
            "2.5.4.8" => "ST",
            "2.5.4.9" => "STREET",
            "2.5.4.10" => "O",
            "2.5.4.11" => "OU",
            "0.9.2342.19200300.100.1.1" if format != Format::Rfc1779 => "UID",
            "0.9.2342.19200300.100.1.25" if format != Format::Rfc1779 => "DC",
            "2.5.4.4" if format == Format::Display => "SURNAME",
            "2.5.4.5" if format == Format::Display => "SERIALNUMBER",
            "2.5.4.12" if format == Format::Display => "T",
            "2.5.4.42" if format == Format::Display => "GIVENNAME",
            "2.5.4.43" if format == Format::Display => "INITIALS",
            "2.5.4.44" if format == Format::Display => "GENERATION",
            "2.5.4.46" if format == Format::Display => "DNQ",
            "1.2.840.113549.1.9.1" if format == Format::Display => "EMAILADDRESS",
            _ => "",
        };
        let mut text = String::new();
        let keyword = aliases.get(&self.oid).map(|s| s.trim()).unwrap_or(keyword);
        if keyword.is_empty() {
            if !matches!(format, Format::Rfc2253 | Format::Canonical) {
                text.push_str("OID.");
            }
            text.push_str(&self.oid);
        } else {
            text.push_str(keyword);
        }
        text.push('=');

        let tag = self.value[0];
        let data = &self.value[self.content..];
        let compact = matches!(format, Format::Rfc2253 | Format::Canonical);
        let decoded = if (compact && keyword.is_empty())
            || (format == Format::Canonical && !matches!(tag, 0x0c | 0x13))
        {
            None
        } else {
            match tag {
                0x0c => Some(String::from_utf8_lossy(data).into_owned()),
                0x13 | 0x14 | 0x16 | 0x1b => Some(data.iter().copied().map(char::from).collect()),
                0x1e => Some(
                    data.chunks(2)
                        .map(|pair| match pair {
                            [a, b] => char::from_u32(u16::from_be_bytes([*a, *b]).into())
                                .unwrap_or(char::REPLACEMENT_CHARACTER),
                            _ => char::REPLACEMENT_CHARACTER,
                        })
                        .collect(),
                ),
                _ => None,
            }
        };
        if let Some(value) = decoded {
            match format {
                Format::Rfc2253 => rfc2253(&mut text, &value),
                Format::Canonical => canonical(&mut text, &value),
                _ => quoted(&mut text, &value),
            }
        } else {
            text.push('#');
            for byte in &self.value {
                write!(text, "{byte:02x}").expect("write to String");
            }
        }
        if format == Format::Canonical {
            let folded = text.to_uppercase().to_lowercase();
            return DecomposingNormalizerBorrowed::new_nfkd()
                .normalize(&folded)
                .into_owned();
        }
        text
    }
}

fn rfc2253(text: &mut String, value: &str) {
    let whitespace = [' ', '\r'];
    let leading = value.len() - value.trim_start_matches(whitespace).len();
    let trailing = value.trim_end_matches(whitespace).len();
    for (index, c) in value.char_indices() {
        if c == '\0' {
            text.push_str("\\00");
        } else {
            if index < leading || index >= trailing || ",=+<>#;\"\\".contains(c) {
                text.push('\\');
            }
            text.push(c);
        }
    }
}

fn canonical(text: &mut String, value: &str) {
    let mut result = String::new();
    let mut space = false;
    for (index, c) in value.char_indices() {
        if c == ' ' && space {
            continue;
        }
        if (index == 0 && c == '#') || ",+<>;\"\\".contains(c) {
            result.push('\\');
        }
        result.push(c);
        space = c == ' ';
    }
    text.push_str(result.trim_matches(|c: char| c <= ' '));
}

fn quoted(text: &mut String, value: &str) {
    let already_quoted = value.len() >= 2 && value.starts_with('"') && value.ends_with('"');
    let quote = !already_quoted
        && (value.starts_with(' ')
            || value.ends_with(' ')
            || value.contains("  ")
            || value.contains([',', '+', '=', '\n', '<', '>', '#', ';', '\\', '"']));
    if quote {
        text.push('"');
    }
    for (index, c) in value.char_indices() {
        if matches!(c, '"' | '\\') && !(already_quoted && (index == 0 || index == value.len() - 1))
        {
            text.push('\\');
        }
        text.push(c);
    }
    if quote {
        text.push('"');
    }
}

fn component<'a>(input: &mut &'a [u8], tag: u8) -> Result<&'a [u8]> {
    let (actual, data) = tlv(input).context("X.500 name encoding")?;
    wasmtime::ensure!(actual == tag, "unexpected X.500 name field");
    Ok(data)
}

fn tlv<'a>(input: &mut &'a [u8]) -> Option<(u8, &'a [u8])> {
    if input.first()? & 0x1f == 0x1f {
        return None;
    }
    unjw_crypto::der::next_element(input)
}

pub(super) fn oid_content(value: &[u8]) -> Option<String> {
    // Preserve the OBJ_obj2txt limit for certificate names and policies.
    super::cert_algorithm::checked_oid(value, 586)
}

// openssl provides as_slice only on owned Asn1Object, not Asn1ObjectRef.
pub(super) fn object_bytes(oid: &Asn1ObjectRef) -> Option<&[u8]> {
    // SAFETY: OBJ_get0_data and OBJ_length refer to the same immutable
    // object. The returned slice cannot outlive the borrowed identifier.
    unsafe {
        let len = openssl_sys::OBJ_length(oid.as_ptr());
        let data = openssl_sys::OBJ_get0_data(oid.as_ptr());
        if len == 0 || len > isize::MAX as usize || data.is_null() {
            return None;
        }
        Some(std::slice::from_raw_parts(data, len))
    }
}

pub(super) fn numeric_oid(oid: &Asn1ObjectRef) -> Result<String> {
    object_bytes(oid)
        .and_then(oid_content)
        .context("invalid X.500 attribute OID")
}

pub(in crate::runtime_cli::archive) fn validate_dn(text: &str) -> bool {
    dn::read(text).is_some()
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::TlsSessionPrincipal.name(),
        |mut caller: Caller<'_, T>, session: Option<Handle>, peer: i32| {
            let Some(session) = session.as_ref() else {
                return Ok(None);
            };
            let session = object::<Arc<tls::Session>, _>(&caller, session)?;
            #[cfg(any(windows, target_os = "macos"))]
            if let Some(chain) = session.native_chain(peer != 0) {
                let Some(leaf) = chain.first() else { return Ok(None) };
                let cert = unjw_crypto::certificate::Certificate::parse(leaf)
                    .context("invalid native TLS certificate")?;
                let name = Name::decode(unjw_crypto::der::der(0x30, cert.subject))?;
                return ExternRef::new(&mut caller, name).map(Some);
            }
            let name = session.try_chain(peer != 0)?
                .first()
                .map(|certificate| Name::new(certificate.subject_name()))
                .transpose()?;
            name.map(|name| ExternRef::new(&mut caller, name))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CertificatePrincipal.name(),
        |mut caller: Caller<'_, T>, certificate: Handle, issuer: i32| {
            #[cfg(any(windows, target_os = "macos"))]
            if let Some(cert) = super::certificate_fields(&caller, &certificate)? {
                let value = if issuer != 0 { cert.issuer } else { cert.subject };
                let name = Name::decode(unjw_crypto::der::der(0x30, value))?;
                return ExternRef::new(&mut caller, name);
            }
            let certificate = super::decoded_certificate(&caller, &certificate)?;
            let name = Name::new(if issuer != 0 {
                certificate.issuer_name()
            } else {
                certificate.subject_name()
            })?;
            ExternRef::new(&mut caller, name)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::X500Read.name(),
        |mut caller: Caller<'_, T>, array: GuestArray| {
            let length = array.len(&caller)?;
            let bytes = GuestBytes::new(&caller, &array, 0, length as i32)?;
            let mut der = vec![0; length as usize];
            bytes.copy_to(&mut caller, 0, &mut der)?;
            let name = Name::from_java(der).ok();
            name.map(|name| ExternRef::new(&mut caller, name))
                .transpose()
        },
    )?;
    // Copy only the keyword/OID pairs across the host boundary. The table
    // lives for the duration of one parse or one formatting operation.
    linker.func_wrap(
        abi::MODULE,
        Import::X500Aliases.name(),
        |mut caller: Caller<'_, T>, table: Option<Handle>, key: GuestArray, value: GuestArray| {
            let key = string(&mut caller, &key)?;
            let value = string(&mut caller, &value)?;
            let table = match table {
                Some(handle) => handle,
                None => ExternRef::new(&mut caller, AliasTable::default())?,
            };
            object::<AliasTable, _>(&caller, &table)?
                .lock_unpoisoned()
                .insert(key, value);
            Ok(table)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::X500ParseMapped.name(),
        |mut caller: Caller<'_, T>, input: GuestArray, map: Option<Handle>| {
            let input = string(&mut caller, &input)?;
            let aliases = map
                .as_ref()
                .map(|handle| object::<AliasTable, _>(&caller, handle))
                .transpose()?;
            let name = if let Some(aliases) = aliases {
                dn::read_mapped(&input, &aliases.lock_unpoisoned())
            } else {
                dn::read(&input)
            };
            name.map(|name| ExternRef::new(&mut caller, name))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::X500NameMapped.name(),
        |mut caller: Caller<'_, T>,
         principal: Handle,
         format: Option<GuestArray>,
         template: GuestArray,
         map: Option<Handle>| {
            let Some(format) = format else {
                return Ok(None);
            };
            let selected = match string(&mut caller, &format)?.to_ascii_uppercase().as_str() {
                "RFC2253" => Format::Rfc2253,
                "RFC1779" => Format::Rfc1779,
                _ => return Ok(None),
            };
            let name = object::<Name, _>(&caller, &principal)?;
            let result = if let Some(map) = map {
                let aliases = object::<AliasTable, _>(&caller, &map)?.lock_unpoisoned();
                for attr in name.rdns.iter().flatten() {
                    if let Some(keyword) = aliases.get(&attr.oid) {
                        let key = keyword.trim();
                        if !key.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
                            || !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                        {
                            return Ok(None);
                        }
                    }
                }
                name.text_mapped(selected, &aliases)
            } else {
                name.text(selected)
            };
            char_array(&mut caller, &template, result.encode_utf16()).map(Some)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::X500Parse.name(),
        |mut caller: Caller<'_, T>, text: GuestArray| {
            let input = string(&mut caller, &text)?;
            let name = dn::read(&input);
            name.map(|name| ExternRef::new(&mut caller, name))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CrlIssuer.name(),
        |mut caller: Caller<'_, T>, handle: Handle| {
            let crl = object::<Arc<X509Crl>, _>(&caller, &handle)?;
            let issuer = Name::new(crl.issuer_name())?;
            ExternRef::new(&mut caller, issuer)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::X500Name.name(),
        |mut caller: Caller<'_, T>,
         principal: Handle,
         mode: i32,
         format: Option<GuestArray>,
         template: GuestArray| {
            let selected = match mode {
                0 => Format::Rfc2253,
                2 => Format::Display,
                _ => match format
                    .as_ref()
                    .map(|chars| string(&mut caller, chars))
                    .transpose()?
                    .as_deref()
                {
                    Some(format) if format.eq_ignore_ascii_case("RFC2253") => Format::Rfc2253,
                    Some(format) if format.eq_ignore_ascii_case("RFC1779") => Format::Rfc1779,
                    Some(format) if format.eq_ignore_ascii_case("CANONICAL") => Format::Canonical,
                    _ => return Ok(None),
                },
            };
            let principal = object::<Name, _>(&caller, &principal)?;
            let name = if selected == Format::Canonical {
                principal.canonical().to_owned()
            } else {
                principal.text(selected)
            };
            char_array(&mut caller, &template, name.encode_utf16()).map(Some)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::X500Encode.name(),
        |mut caller: Caller<'_, T>, principal: Handle, template: GuestArray| {
            let der = object::<Name, _>(&caller, &principal)?.encoded.clone();
            bytes_array(&mut caller, &template, &der)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::X500Equal.name(),
        |caller: Caller<'_, T>, left: Handle, right: Handle| {
            let left = object::<Name, _>(&caller, &left)?;
            let right = object::<Name, _>(&caller, &right)?;
            Ok(i32::from(left.canonical() == right.canonical()))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::X500Hash.name(),
        |caller: Caller<'_, T>, principal: Handle| {
            let principal = object::<Name, _>(&caller, &principal)?;
            Ok(principal
                .canonical()
                .encode_utf16()
                .fold(0i32, |hash, unit| {
                    hash.wrapping_mul(31).wrapping_add(i32::from(unit))
                }))
        },
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use openssl::x509::X509NameBuilder;

    use super::*;

    #[test]
    fn der_oid_requires_one_complete_numeric_identifier() {
        fn der_oid(mut value: &[u8]) -> Option<String> {
            let (6, body) = super::super::cert_path::next_element(&mut value)? else {
                return None;
            };
            if !value.is_empty() {
                return None;
            }
            oid_content(body)
        }
        let cn = [6, 3, 0x55, 4, 3];
        assert_eq!(der_oid(&cn).as_deref(), Some("2.5.4.3"));
        assert_eq!(der_oid(&[6, 2, 0x81, 0x34]).as_deref(), Some("2.100"));
        for len in 0..cn.len() {
            assert!(der_oid(&cn[..len]).is_none());
        }
        assert!(der_oid(&[6, 0]).is_none());
        assert!(der_oid(&[6, 1, 0x81]).is_none());
        assert!(der_oid(&[6, 1, 42, 0]).is_none());
        assert!(der_oid(&[4, 1, 42]).is_none());
        assert!(oid_content(&[0x80, 0]).is_none());
        assert!(oid_content(&[42, 0x80, 0]).is_none());
        assert!(oid_content(&[42; 586]).is_some());
        assert!(oid_content(&[42; 587]).is_none());
        for (first, expected) in [
            (0, "0.0"),
            (39, "0.39"),
            (40, "1.0"),
            (79, "1.39"),
            (80, "2.0"),
        ] {
            assert_eq!(oid_content(&[first]).as_deref(), Some(expected));
        }
        let wide = [0x81, 128, 128, 128, 128, 128, 128, 128, 128, 0];
        assert_eq!(oid_content(&wide).as_deref(), Some("2.9223372036854775728"));
        // A failed decode must not poison later operations on this thread.
        assert!(openssl::error::ErrorStack::get().errors().is_empty());
    }

    #[test]
    fn tls_principal_formats_and_normalizes_distinguished_names() {
        let mut name = X509NameBuilder::new().unwrap();
        name.append_entry_by_text("C", "JP").unwrap();
        name.append_entry_by_text("O", "Héllo, Labs").unwrap();
        name.append_entry_by_text("CN", " Alice  Smith ").unwrap();
        let principal = Name::new(&name.build()).unwrap();
        assert_eq!(
            principal.text(Format::Rfc2253),
            r"CN=\ Alice  Smith\ ,O=Héllo\, Labs,C=JP"
        );
        assert_eq!(
            principal.text(Format::Rfc1779),
            "CN=\" Alice  Smith \", O=\"Héllo, Labs\", C=JP"
        );
        assert_eq!(
            principal.canonical(),
            "cn=alice smith,o=he\u{301}llo\\, labs,c=jp"
        );
        let decoded = X509Name::from_der(&principal.encoded).unwrap();
        assert_eq!(
            principal.canonical(),
            Name::new(&decoded).unwrap().canonical()
        );
    }
}
