//! The JKS file format and its local key protection.

mod private_key;

use std::collections::BTreeMap;

use openssl::x509::X509;
use zeroize::Zeroizing;

const MAGIC: u32 = 0xfeed_feed;
const PRIVATE: u32 = 1;
const TRUSTED: u32 = 2;
const DIGEST: usize = 20;

pub(super) enum Failure {
    Format,
    Password,
}

pub(super) struct Record {
    pub created: i64,
    pub contents: Contents,
}

pub(super) enum Contents {
    Trusted(X509),
    Private { encoded: Vec<u8>, chain: Vec<X509> },
}

pub(super) use private_key::{protect, recover, valid_key};
#[cfg(any(windows, target_os = "macos"))]
pub(super) use private_key::protect_pkcs8;

pub(super) fn matches(bytes: &[u8]) -> bool {
    bytes.starts_with(&MAGIC.to_be_bytes())
}

pub(super) fn entries(
    input: &[u8],
    password: Option<&[u16]>,
) -> Result<BTreeMap<String, Record>, Failure> {
    let mut bytes = Input(input);
    if bytes.integer()? != MAGIC {
        return Err(Failure::Format);
    }
    let version = bytes.integer()?;
    if !matches!(version, 1 | 2) {
        return Err(Failure::Format);
    }
    let count = bytes.count(14)?;
    let mut entries = BTreeMap::new();
    for _ in 0..count {
        let tag = bytes.integer()?;
        let name = bytes.string()?;
        let created = i64::from_be_bytes(bytes.take(8)?.try_into().unwrap());
        let contents = match tag {
            PRIVATE => {
                let encoded = bytes.sized()?.to_vec();
                let count = bytes.count(4)?;
                let mut chain = Vec::with_capacity(count);
                for _ in 0..count {
                    chain.push(bytes.certificate(version)?);
                }
                Contents::Private { encoded, chain }
            }
            TRUSTED => Contents::Trusted(bytes.certificate(version)?),
            _ => return Err(Failure::Format),
        };
        entries.insert(name, Record { created, contents });
    }
    if let Some(password) = password {
        let end = input.len() - bytes.0.len();
        let expected = bytes.take(DIGEST)?;
        let actual = checksum(&input[..end], password)?;
        if !unjw_crypto::equal_bytes(expected, &actual) {
            return Err(Failure::Password);
        }
    }
    Ok(entries)
}

pub(super) fn password_bytes(password: &[u16]) -> Zeroizing<Vec<u8>> {
    Zeroizing::new(
        password
            .iter()
            .flat_map(|value| value.to_be_bytes())
            .collect(),
    )
}

fn checksum(contents: &[u8], password: &[u16]) -> Result<[u8; DIGEST], Failure> {
    let password = password_bytes(password);
    unjw_crypto::sha1(&[&password, b"Mighty Aphrodite", contents]).map_err(|_| Failure::Format)
}

struct Input<'a>(&'a [u8]);

impl<'a> Input<'a> {
    fn take(&mut self, count: usize) -> Result<&'a [u8], Failure> {
        let (output, rest) = self.0.split_at_checked(count).ok_or(Failure::Format)?;
        self.0 = rest;
        Ok(output)
    }

    fn integer(&mut self) -> Result<u32, Failure> {
        Ok(u32::from_be_bytes(self.take(4)?.try_into().unwrap()))
    }

    fn sized(&mut self) -> Result<&'a [u8], Failure> {
        let len = self.integer()? as usize;
        self.take(len)
    }

    fn count(&mut self, minimum: usize) -> Result<usize, Failure> {
        let count = self.integer()? as usize;
        if count > self.0.len() / minimum {
            return Err(Failure::Format);
        }
        Ok(count)
    }

    fn string(&mut self) -> Result<String, Failure> {
        let length = u16::from_be_bytes(self.take(2)?.try_into().unwrap()) as usize;
        let units = unjw::java::modified_utf8(self.take(length)?).map_err(|_| Failure::Format)?;
        Ok(String::from_utf16_lossy(&units))
    }

    fn certificate(&mut self, version: u32) -> Result<X509, Failure> {
        if version == 2 {
            let format = self.string()?;
            if !format.eq_ignore_ascii_case("X.509") && !format.eq_ignore_ascii_case("X509") {
                return Err(Failure::Format);
            }
        }
        X509::from_der(self.sized()?).map_err(|_| Failure::Format)
    }
}

pub(super) fn encode(
    entries: &BTreeMap<String, Record>,
    password: &[u16],
) -> Result<Vec<u8>, Failure> {
    let mut output = Vec::new();
    output.extend(MAGIC.to_be_bytes());
    output.extend(2_u32.to_be_bytes());
    number(&mut output, entries.len())?;
    for (alias, entry) in entries {
        let tag = match entry.contents {
            Contents::Trusted(_) => TRUSTED,
            Contents::Private { .. } => PRIVATE,
        };
        output.extend(tag.to_be_bytes());
        string(&mut output, alias)?;
        output.extend(entry.created.to_be_bytes());
        match &entry.contents {
            Contents::Private { encoded, chain } => {
                number(&mut output, encoded.len())?;
                output.extend(encoded);
                number(&mut output, chain.len())?;
                for cert in chain {
                    certificate(&mut output, cert)?;
                }
            }
            Contents::Trusted(cert) => certificate(&mut output, cert)?,
        }
    }
    output.extend(checksum(&output, password)?);
    Ok(output)
}

fn number(output: &mut Vec<u8>, value: usize) -> Result<(), Failure> {
    let value = i32::try_from(value).map_err(|_| Failure::Format)?;
    output.extend(value.to_be_bytes());
    Ok(())
}

fn certificate(output: &mut Vec<u8>, cert: &X509) -> Result<(), Failure> {
    string(output, "X.509")?;
    let encoded = cert.to_der().map_err(|_| Failure::Format)?;
    number(output, encoded.len())?;
    output.extend(encoded);
    Ok(())
}

fn string(output: &mut Vec<u8>, value: &str) -> Result<(), Failure> {
    let mut encoded = Vec::new();
    for unit in value.encode_utf16() {
        match unit {
            1..=0x7f => encoded.push(unit as u8),
            0..=0x7ff => encoded.extend([0xc0 | (unit >> 6) as u8, 0x80 | (unit & 0x3f) as u8]),
            _ => encoded.extend([
                0xe0 | (unit >> 12) as u8,
                0x80 | ((unit >> 6) & 0x3f) as u8,
                0x80 | (unit & 0x3f) as u8,
            ]),
        }
    }
    let length = u16::try_from(encoded.len()).map_err(|_| Failure::Format)?;
    output.extend(length.to_be_bytes());
    output.extend(encoded);
    Ok(())
}

impl super::KeyStore {
    pub(super) fn initialize_jks(&mut self, records: BTreeMap<String, Record>) {
        use super::{Entry, EntryContents, ProtectedKey};

        let entries = records
            .into_iter()
            .map(|(alias, record)| {
                let contents = match record.contents {
                    Contents::Trusted(cert) => EntryContents::Trusted(cert),
                    Contents::Private { encoded, chain } => EntryContents::Private {
                        key: ProtectedKey::Jks(Zeroizing::new(encoded)),
                        chain,
                    },
                };
                (
                    alias,
                    Entry {
                        created: record.created,
                        contents,
                        bag: None,
                    },
                )
            })
            .collect();
        self.jks = true;
        self.initialize(entries);
    }

    pub(super) fn write_jks(&self, password: &[u16]) -> Result<Vec<u8>, Failure> {
        use super::{EntryContents, ProtectedKey};

        let entries = self.entries.as_ref().ok_or(Failure::Format)?;
        let mut records = BTreeMap::new();
        for (alias, entry) in entries {
            let contents = match &entry.contents {
                EntryContents::Trusted(cert) => Contents::Trusted(cert.clone()),
                EntryContents::Private {
                    key: ProtectedKey::Jks(key),
                    chain,
                } => Contents::Private {
                    encoded: key.to_vec(),
                    chain: chain.clone(),
                },
                EntryContents::Private { .. } => return Err(Failure::Format),
            };
            records.insert(
                alias.clone(),
                Record {
                    created: entry.created,
                    contents,
                },
            );
        }
        encode(&records, password)
    }
}
