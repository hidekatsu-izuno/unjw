//! Authenticate signed JAR metadata and track entry verification at EOF.

use std::{collections::BTreeMap, sync::Arc};

use crate::wasm::archive_runtime::crypto as jca;
use crate::wasm::archive_runtime::jar_manifest::{Parser, Record};
use unjw_crypto::{Digest as Hasher, base64::decode_block};
#[cfg(any(windows, target_os = "macos"))]
mod native;
#[cfg(any(windows, target_os = "macos"))]
use native::verify_block;
#[cfg(not(any(windows, target_os = "macos")))]
mod openssl_backend;
#[cfg(not(any(windows, target_os = "macos")))]
use openssl_backend::verify_block;

mod source;

// Stable curve identifiers in signed-class metadata. Append only. Java 8
// and 11 share this default named-curves property (Temurin 8u514/11.0.33).
pub const DISABLED_CURVES: &str = concat!(
    "secp112r1, secp112r2, secp128r1, secp128r2, secp160k1, secp160r1, secp160r2, ",
    "secp192k1, secp192r1, secp224k1, secp224r1, secp256k1, sect113r1, sect113r2, ",
    "sect131r1, sect131r2, sect163k1, sect163r1, sect163r2, sect193r1, sect193r2, ",
    "sect233k1, sect233r1, sect239k1, sect283k1, sect283r1, sect409k1, sect409r1, ",
    "sect571k1, sect571r1, X9.62 c2tnb191v1, X9.62 c2tnb191v2, X9.62 c2tnb191v3, ",
    "X9.62 c2tnb239v1, X9.62 c2tnb239v2, X9.62 c2tnb239v3, X9.62 c2tnb359v1, ",
    "X9.62 c2tnb431r1, X9.62 prime192v2, X9.62 prime192v3, X9.62 prime239v1, ",
    "X9.62 prime239v2, X9.62 prime239v3, brainpoolP256r1, brainpoolP320r1, ",
    "brainpoolP384r1, brainpoolP512r1"
);

pub fn curve_id(name: &str) -> Option<u8> {
    let name = match name {
        "prime192v1" => "secp192r1",
        "prime256v1" | "P-256" => "secp256r1",
        "P-384" => "secp384r1",
        "P-521" => "secp521r1",
        n => n.strip_prefix("X9.62 ").unwrap_or(n),
    };
    DISABLED_CURVES
        .split(", ")
        .chain(["secp256r1", "secp384r1", "secp521r1"])
        .position(|n| {
            n.strip_prefix("X9.62 ")
                .unwrap_or(n)
                .eq_ignore_ascii_case(name)
        })
        .map(|id| id as u8)
}

// The eight bits are a stable wire format independent of OpenSSL NIDs.
// A stage with several verified hashes needs at least one permitted hash.
pub const HASHES: [&str; 8] = [
    "SHA224", "SHA256", "SHA384", "SHA512", "SHA3224", "SHA3256", "SHA3384", "SHA3512",
];

fn mask(digests: &[Digest]) -> u8 {
    digests.iter().fold(0, |bits, digest| bits | digest.bit)
}

// One proof per independent authentication by a given signer. Preserve
// multiple proofs when the same key signed with different hashes.
#[derive(Clone, PartialEq, Eq)]
pub struct Proof(pub [u8; 9], pub Option<Arc<[u8]>>);

// Keep the original representation for untimed signers. The high count
// bit signals length-prefixed timestamp evidence after each algorithm set.
impl Proof {
    pub fn encode(proofs: &[Self]) -> Option<Vec<u8>> {
        let count = u32::try_from(proofs.len()).ok()?;
        if count >= 1 << 31 {
            return None;
        }
        let timed = proofs.iter().any(|p| p.1.is_some());
        let mut bytes = (count | (u32::from(timed) << 31)).to_le_bytes().to_vec();
        for proof in proofs {
            bytes.extend_from_slice(&proof.0);
            if timed {
                let evidence = proof.1.as_deref().unwrap_or_default();
                bytes.extend_from_slice(&u32::try_from(evidence.len()).ok()?.to_le_bytes());
                bytes.extend_from_slice(evidence);
            }
        }
        Some(bytes)
    }

    pub fn any_allowed(
        input: &mut &[u8],
        mut allows: impl FnMut([u8; 9], Option<&[u8]>) -> bool,
    ) -> Option<bool> {
        let (header, mut rest) = input.split_first_chunk::<4>()?;
        let count = u32::from_le_bytes(*header);
        let timed = count >> 31 != 0;
        let mut keep = false;
        for _ in 0..(count & 0x7fff_ffff) {
            let (proof, tail) = rest.split_first_chunk::<9>()?;
            rest = tail;
            let evidence = if timed {
                let (length, tail) = rest.split_first_chunk::<4>()?;
                let (data, tail) = tail.split_at_checked(u32::from_le_bytes(*length) as usize)?;
                rest = tail;
                (!data.is_empty()).then_some(data)
            } else {
                None
            };
            keep = keep || allows(*proof, evidence);
        }
        *input = rest;
        Some(keep)
    }
}

pub struct Signer {
    pub chain: Vec<Arc<[u8]>>,
    pub proofs: Vec<Proof>,
}

struct VerifiedSigner {
    timestamp: Option<Arc<[u8]>>,
    chain: Vec<Arc<[u8]>>,
    hash: u8,
    key: u8,
    bits: u32,
}

pub const KEY_NAMES: [&str; 7] = ["", "RSA", "DSA", "EC", "RSASSAPSS", "ED25519", "ED448"];

#[derive(Debug)]
pub enum Error {
    Metadata,
    Manifest,
    EntryDigest,
}

type Attributes = BTreeMap<String, String>;

struct Manifest {
    main: Attributes,
    entries: BTreeMap<String, Attributes>,
}

#[derive(Clone)]
struct Digest {
    algorithm: &'static str,
    bit: u8,
    bytes: Vec<u8>,
}

#[derive(Default)]
struct Digests {
    present: bool,
    supported: Vec<Digest>,
}

impl Digests {
    fn unavailable(&self) -> bool {
        self.present && self.supported.is_empty()
    }
}

pub struct SignedEntry {
    digests: Vec<Digest>,
    pub signers: Vec<Signer>,
}

pub struct Plan {
    entries: BTreeMap<String, SignedEntry>,
}

pub struct Reader {
    digests: Vec<(Hasher, Vec<u8>)>,
}

#[derive(Default)]
struct SignatureFiles<'a> {
    metadata: Option<&'a [u8]>,
    pending_blocks: Vec<&'a [u8]>,
}

impl Reader {
    pub fn update(&mut self, bytes: &[u8]) -> Result<(), Error> {
        for (hasher, _) in &mut self.digests {
            if hasher.update(bytes) != jca::OK {
                return Err(Error::EntryDigest);
            }
        }
        Ok(())
    }

    pub fn finish(&mut self) -> Result<(), Error> {
        for (hasher, expected) in &mut self.digests {
            let (jca::OK, Some(actual)) = hasher.finish() else {
                return Err(Error::EntryDigest);
            };
            if !unjw_crypto::equal_bytes(&actual, expected) {
                return Err(Error::EntryDigest);
            }
        }
        Ok(())
    }
}

impl Manifest {
    fn parse(bytes: &[u8], release: u16) -> Result<Self, Error> {
        let mut parser = Parser::new(release);
        parser.push(bytes, true);
        let mut main = Attributes::new();
        let mut entries = BTreeMap::<String, Attributes>::new();
        let mut section: Option<String> = None;
        loop {
            match parser.record() {
                Record::Attribute(name, value) => {
                    let attributes = match &section {
                        Some(section) => entries.entry(section.clone()).or_default(),
                        None => &mut main,
                    };
                    attributes.insert(name.to_ascii_lowercase(), value);
                }
                Record::Section(name) => section = Some(entry_name(&name).to_owned()),
                Record::End => return Ok(Self { main, entries }),
                Record::Invalid(_) | Record::NeedInput => return Err(Error::Metadata),
            }
        }
    }
}

fn entry_name(name: &str) -> &str {
    let name = name.strip_prefix("./").unwrap_or(name);
    name.strip_prefix('/').unwrap_or(name)
}

fn digests_for(attributes: &Attributes, suffix: &str, release: u16) -> Result<Digests, Error> {
    let mut digests = Digests::default();
    for (key, base64) in attributes {
        let Some(name) = key.strip_suffix(suffix) else {
            continue;
        };
        digests.present = true;
        let (algorithm, bit, length) = match name {
            "sha-224" | "sha224" => ("SHA224", 1, 28),
            "sha-256" | "sha256" => ("SHA256", 2, 32),
            "sha-384" | "sha384" => ("SHA384", 4, 48),
            "sha-512" | "sha512" => ("SHA512", 8, 64),
            "sha3-224" if release >= 9 => ("SHA3-224", 16, 28),
            "sha3-256" if release >= 9 => ("SHA3-256", 32, 32),
            "sha3-384" if release >= 9 => ("SHA3-384", 64, 48),
            "sha3-512" if release >= 9 => ("SHA3-512", 128, 64),
            _ => continue,
        };
        let bytes = decode_block(base64).map_err(|_| Error::Metadata)?;
        if bytes.len() != length {
            return Err(Error::Metadata);
        }
        digests.supported.push(Digest {
            algorithm,
            bit,
            bytes,
        });
    }
    Ok(digests)
}

impl SignedEntry {
    pub fn chains(&self) -> Vec<Vec<Arc<[u8]>>> {
        self.signers.iter().map(|s| s.chain.clone()).collect()
    }

    pub fn reader(&self) -> Result<Reader, Error> {
        let digests = self
            .digests
            .iter()
            .map(|digest| {
                Ok((
                    Hasher::open(jca::HASH, digest.algorithm, |_| None)
                        .ok_or(Error::Metadata)?
                        .1,
                    digest.bytes.clone(),
                ))
            })
            .collect::<Result<_, Error>>()?;
        Ok(Reader { digests })
    }
}

impl Plan {
    pub fn load<R: std::io::Read + std::io::Seek>(
        archive: &mut zip::ZipArchive<R>,
        release: u16,
    ) -> Result<Self, Error> {
        source::load(archive, release)
    }

    pub fn from_metadata_files(
        manifest: Option<&[u8]>,
        files: &[(String, Vec<u8>)],
        release: u16,
    ) -> Result<Self, Error> {
        let mut signatures = BTreeMap::<&str, SignatureFiles<'_>>::new();
        let mut pairs = Vec::new();
        // A signer becomes available when both its file and block arrive.
        // Preserve that order for the Java certificate and signer arrays.
        for (file, bytes) in files {
            let Some((stem, suffix)) = file.rsplit_once('.') else {
                continue;
            };
            let files = signatures.entry(stem).or_default();
            if suffix == "SF" {
                if files.metadata.replace(bytes).is_some() {
                    return Err(Error::Metadata);
                }
                pairs.extend(
                    files
                        .pending_blocks
                        .drain(..)
                        .map(|block| (bytes.as_slice(), block)),
                );
            } else if let Some(metadata) = files.metadata {
                pairs.push((metadata, bytes.as_slice()));
            } else {
                files.pending_blocks.push(bytes);
            }
        }
        if pairs.is_empty() {
            return Ok(Self {
                entries: BTreeMap::new(),
            });
        }
        Self::build(manifest.ok_or(Error::Manifest)?, pairs, release)
    }

    fn build<'a>(
        manifest: &[u8],
        blocks: impl IntoIterator<Item = (&'a [u8], &'a [u8])>,
        release: u16,
    ) -> Result<Self, Error> {
        let entries = Manifest::parse(manifest, release)?.entries;
        let mut authenticated = BTreeMap::<String, SignedEntry>::new();
        for (metadata, block) in blocks {
            let Some(signers) = verify_block(metadata, block, release)? else {
                continue;
            };
            let signature = Manifest::parse(metadata, release)?;
            if signature.main.get("signature-version").map(String::as_str) != Some("1.0") {
                return Err(Error::Metadata);
            }
            let Some((full, main)) = verify_manifest(manifest, &signature, release)? else {
                continue;
            };
            for name in signature.entries.keys() {
                let entry = entries.get(name).ok_or(Error::Manifest)?;
                let digests = digests_for(entry, "-digest", release)?.supported;
                if digests.is_empty() {
                    continue;
                }
                let content = mask(&digests);
                let section = if full == 0 {
                    mask(&digests_for(&signature.entries[name], "-digest", release)?.supported)
                } else {
                    0
                };
                let authenticated =
                    authenticated
                        .entry(name.clone())
                        .or_insert_with(|| SignedEntry {
                            digests,
                            signers: Vec::new(),
                        });
                for signer in &signers {
                    let [a, b, c, d] = signer.bits.to_le_bytes();
                    let proof = Proof(
                        [
                            signer.hash,
                            full | main,
                            section,
                            content,
                            signer.key,
                            a,
                            b,
                            c,
                            d,
                        ],
                        signer.timestamp.clone(),
                    );
                    if let Some(current) = authenticated
                        .signers
                        .iter_mut()
                        .find(|s| s.chain == signer.chain)
                    {
                        if !current.proofs.contains(&proof) {
                            current.proofs.push(proof);
                        }
                    } else {
                        authenticated.signers.push(Signer {
                            chain: signer.chain.clone(),
                            proofs: vec![proof],
                        });
                    }
                }
            }
        }
        Ok(Self {
            entries: authenticated,
        })
    }

    pub fn restrict(&mut self, mut permitted_hashes: impl FnMut(&Proof) -> u8) {
        self.entries.retain(|_, entry| {
            let mut allowed = 0;
            entry.signers.retain_mut(|signer| {
                signer.proofs.retain(|proof| {
                    let bits = permitted_hashes(proof) & proof.0[3];
                    allowed |= bits;
                    bits != 0
                });
                !signer.proofs.is_empty()
            });
            entry.digests.retain(|digest| allowed & digest.bit != 0);
            !entry.signers.is_empty() && !entry.digests.is_empty()
        });
    }

    pub fn entry(&self, name: &str) -> Option<&SignedEntry> {
        self.entries.get(entry_name(name))
    }

    pub(crate) fn verify(&self, name: &str, bytes: &[u8]) -> Result<(), Error> {
        if let Some(entry) = self.entry(name) {
            let mut verifier = entry.reader()?;
            verifier.update(bytes)?;
            verifier.finish()?;
        }
        Ok(())
    }
}

fn verify_manifest(
    bytes: &[u8],
    signature: &Manifest,
    release: u16,
) -> Result<Option<(u8, u8)>, Error> {
    let full = digests_for(&signature.main, "-digest-manifest", release)?;
    if full.unavailable() {
        return Ok(None);
    }
    let verified = full
        .supported
        .iter()
        .filter(|digest| digest_matches(digest, std::iter::once(bytes)))
        .fold(0, |bits, digest| bits | digest.bit);
    if verified != 0 {
        return Ok(Some((verified, 0)));
    }
    let raw = manifest_sections(bytes, release)?;
    let main = digests_for(&signature.main, "-digest-manifest-main-attributes", release)?;
    if main.unavailable() {
        return Ok(None);
    }
    if main
        .supported
        .iter()
        .any(|digest| !digest_matches(digest, std::iter::once(raw.main)))
    {
        return Err(Error::Manifest);
    }
    for (name, metadata) in &signature.entries {
        let digests = digests_for(metadata, "-digest", release)?;
        if digests.unavailable() {
            return Ok(None);
        }
        let sections = raw.entries.get(name).ok_or(Error::Manifest)?;
        if digests.supported.is_empty()
            || digests.supported.iter().any(|digest| {
                !digest_matches(digest, sections.iter().map(|section| section.0))
                    && !digest_matches(digest, sections.iter().map(|section| section.1))
            })
        {
            return Err(Error::Manifest);
        }
    }
    Ok(Some((0, mask(&main.supported))))
}

fn digest_matches<'a>(digest: &Digest, chunks: impl IntoIterator<Item = &'a [u8]>) -> bool {
    let Some((_, mut hasher)) = Hasher::open(jca::HASH, digest.algorithm, |_| None) else {
        return false;
    };
    for bytes in chunks {
        if hasher.update(bytes) != jca::OK {
            return false;
        }
    }
    matches!(hasher.finish(), (jca::OK, Some(actual)) if unjw_crypto::equal_bytes(&actual, &digest.bytes))
}

struct RawSections<'a> {
    main: &'a [u8],
    entries: BTreeMap<String, Vec<(&'a [u8], &'a [u8])>>,
}

fn manifest_sections(bytes: &[u8], release: u16) -> Result<RawSections<'_>, Error> {
    let mut sections = Vec::new();
    let mut start = 0;
    let mut line = 0;
    while line < bytes.len() {
        let length = bytes[line..]
            .iter()
            .position(|value| matches!(value, b'\r' | b'\n'));
        let Some(length) = length else { break };
        let end = line + length;
        let newline = if bytes[end..].starts_with(b"\r\n") {
            2
        } else {
            1
        };
        if end == line && (start < line || sections.is_empty()) {
            sections.push((&bytes[start..end + newline], &bytes[start..line]));
            start = end + newline;
        } else if end == line {
            start = end + newline;
        }
        line = end + newline;
    }
    if start < bytes.len() {
        sections.push((&bytes[start..], &bytes[start..]));
    }
    let Some(((main, _), sections)) = sections.split_first() else {
        return Err(Error::Manifest);
    };
    let mut entries = BTreeMap::<_, Vec<_>>::new();
    for &(full, short) in sections {
        let section = Manifest::parse(short, release)?;
        let name = section.main.get("name").ok_or(Error::Manifest)?;
        entries
            .entry(entry_name(name).to_owned())
            .or_default()
            .push((full, short));
    }
    Ok(RawSections { main, entries })
}

#[cfg(test)]
mod proof_tests {
    use super::Proof;

    #[test]
    fn native_entry_digest_preserves_mask_and_checks_eof() {
        let attrs = super::Attributes::from([(
            "sha-256-digest".to_string(),
            "ungWv48Bz+pBQUDeXa4iI7ADYaOWF3qctBD/YfIAFa0=".to_string(),
        )]);
        let entry = super::SignedEntry {
            digests: super::digests_for(&attrs, "-digest", 25).unwrap().supported,
            signers: vec![],
        };
        assert_eq!(super::mask(&entry.digests), 2);
        for end in [b"c", b"d"] {
            let mut reader = entry.reader().unwrap();
            reader.update(b"ab").unwrap();
            reader.update(end).unwrap();
            assert_eq!(reader.finish().is_ok(), end == b"c");
        }
    }

    #[test]
    fn old_and_timed_signers_share_one_buffer() {
        let old = Proof([1; 9], None);
        let timed = Proof([2; 9], Some(vec![3, 4, 5].into()));
        let mut bytes = Proof::encode(std::slice::from_ref(&old)).unwrap();
        assert_eq!(bytes.len(), 13);
        bytes.extend(Proof::encode(&[old, timed]).unwrap());
        let mut input = bytes.as_slice();
        assert_eq!(
            Proof::any_allowed(&mut input, |p, t| p == [1; 9] && t.is_none()),
            Some(true)
        );
        for len in 0..input.len() {
            // Even if the first proof passes, every record must be framed.
            assert_eq!(Proof::any_allowed(&mut &input[..len], |_, _| true), None);
        }
        assert_eq!(
            Proof::any_allowed(&mut input, |p, t| p == [2; 9] && t == Some(&[3, 4, 5])),
            Some(true)
        );
        assert!(input.is_empty());
    }
}
