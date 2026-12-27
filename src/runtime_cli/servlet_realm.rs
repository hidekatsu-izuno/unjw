//! Servlet password verification and explicit client certificate identities.

use std::{collections::HashMap, num::NonZeroU32, path::Path};

use anyhow::{Context, Result, ensure};
use openssl::{hash::MessageDigest, memcmp, pkcs5};
use serde_json::Value;
use wasmtime::component::Linker;
use zeroize::Zeroizing;

use super::http_host::HostState;

#[derive(Default)]
pub(super) struct Realm {
    users: HashMap<String, User>,
    pub(super) client_tls: bool,
    certificates: HashMap<[u8; 32], String>,
    input: Vec<u8>,
    result: Vec<u8>,
}

struct User {
    salt: Vec<u8>,
    iterations: NonZeroU32,
    hash: [u8; 32],
    identity: Vec<u8>,
}

impl Realm {
    pub(super) fn read(path: &Path) -> Result<Self> {
        let content = std::fs::read(path)
            .with_context(|| format!("reading Servlet realm {}", path.display()))?;
        Self::parse(&content).with_context(|| format!("loading Servlet realm {}", path.display()))
    }

    pub(super) fn parse(content: &[u8]) -> Result<Self> {
        let value: Value = serde_json::from_slice(content).context("invalid realm JSON")?;
        let mut realm = Self::default();
        if let Some(entries) = value.get("certificates") {
            for entry in entries
                .as_array()
                .context("certificates must be an array")?
            {
                let key: [u8; 32] = hex(entry, "sha256")?
                    .try_into()
                    .ok()
                    .context("sha256 must be 32 bytes")?;
                let (_, fields) = identity_fields(entry)?;
                ensure!(
                    realm
                        .certificates
                        .insert(key, String::from_utf8(fields)?)
                        .is_none(),
                    "duplicate client certificate fingerprint"
                );
            }
        }
        if !realm.certificates.is_empty() && value.get("users").is_none() {
            return Ok(realm);
        }
        let users = value["users"]
            .as_array()
            .context("users must be an array")?;
        for (index, entry) in users.iter().enumerate() {
            let (name, user) = User::read(entry).with_context(|| format!("users[{index}]"))?;
            ensure!(
                realm.users.insert(name, user).is_none(),
                "duplicate realm user"
            );
        }
        Ok(realm)
    }

    pub(super) fn has_certificates(&self) -> bool {
        !self.certificates.is_empty()
    }

    pub(super) fn client_identity(&self, fingerprint: &[u8; 32]) -> Option<&str> {
        self.certificates.get(fingerprint).map(String::as_str)
    }

    pub(super) fn link(linker: &mut Linker<HostState>) -> Result<()> {
        let mut root = linker.root();
        root.func_wrap("unjw-servlet-realm-begin", |mut store, (len,): (i32,)| {
            Ok((store.data_mut().realm.begin(len),))
        })?;
        root.func_wrap(
            "unjw-servlet-realm-write-byte",
            |mut store, (index, byte): (i32, i32)| {
                if let Some(slot) = store.data_mut().realm.input.get_mut(index as usize) {
                    *slot = byte as u8;
                }
                Ok(())
            },
        )?;
        root.func_wrap(
            "unjw-servlet-realm-verify",
            |mut store, (separator,): (i32,)| Ok((store.data_mut().realm.verify(separator),)),
        )?;
        root.func_wrap("unjw-servlet-realm-read-byte", |store, (index,): (i32,)| {
            Ok((store
                .data()
                .realm
                .result
                .get(index as usize)
                .copied()
                .map_or(-1, i32::from),))
        })?;
        Ok(())
    }

    pub(super) fn authenticate_basic(&self, header: &[u8]) -> Option<&str> {
        if !(1..=65_536).contains(&header.len()) {
            return None;
        }
        let credentials = Zeroizing::new(decode_basic(header)?);
        let split = credentials.iter().position(|&byte| byte == b':')?;
        self.verified_fields(&credentials[..split], &credentials[split + 1..])
    }

    pub(super) fn verify_credentials(&self, name: &str, password: &str) -> Option<&str> {
        self.verified_fields(name.as_bytes(), password.as_bytes())
    }

    fn verified_fields(&self, name: &[u8], password: &[u8]) -> Option<&str> {
        let fields = verified_identity(&self.users, name, password);
        if fields.is_empty() {
            return None;
        }
        std::str::from_utf8(fields).ok()
    }

    fn begin(&mut self, len: i32) -> bool {
        self.input.fill(0);
        self.input.clear();
        self.result.clear();
        if !(1..=65_536).contains(&len) {
            return false;
        }
        self.input.resize(len as usize, 0);
        true
    }

    fn verify(&mut self, separator: i32) -> i32 {
        self.result.clear();
        if separator == -1 {
            if let Some(mut credentials) = decode_basic(&self.input) {
                if let Some(split) = credentials.iter().position(|&byte| byte == b':') {
                    self.result.extend_from_slice(verified_identity(
                        &self.users,
                        &credentials[..split],
                        &credentials[split + 1..],
                    ));
                }
                credentials.fill(0);
            }
        } else if let Ok(split) = usize::try_from(separator)
            && let Some((name, password)) = self.input.split_at_checked(split)
        {
            self.result
                .extend_from_slice(verified_identity(&self.users, name, password));
        }
        self.input.fill(0);
        self.input.clear();
        self.result.len() as i32
    }
}

fn identity_fields(entry: &Value) -> Result<(&str, Vec<u8>)> {
    let name = entry["name"].as_str().context("name must be a string")?;
    ensure!(
        !name.is_empty()
            && !name
                .bytes()
                .any(|byte| byte == b':' || byte.is_ascii_control()),
        "invalid realm user name"
    );
    let roles = entry["roles"]
        .as_array()
        .context("roles must be an array")?;
    let mut identity = name.as_bytes().to_vec();
    for role in roles {
        let role = role.as_str().context("each role must be a string")?;
        ensure!(
            !role.is_empty() && !role.contains('\0'),
            "invalid role name"
        );
        identity.push(0);
        identity.extend_from_slice(role.as_bytes());
    }
    ensure!(
        identity.len() <= 65_536,
        "user and role names exceed 64 KiB"
    );
    Ok((name, identity))
}

impl User {
    fn read(entry: &Value) -> Result<(String, Self)> {
        let (name, identity) = identity_fields(entry)?;
        let salt = hex(entry, "salt")?;
        ensure!(salt.len() >= 16, "salt must be at least 16 bytes");
        let iterations = entry["iterations"]
            .as_u64()
            .filter(|&value| value <= i32::MAX as u64)
            .and_then(|value| NonZeroU32::new(value as u32))
            .context("iterations must be a positive signed 32-bit integer")?;
        let hash = hex(entry, "hash")?
            .try_into()
            .ok()
            .context("hash must be 32 bytes")?;
        Ok((
            name.to_owned(),
            Self {
                salt,
                iterations,
                hash,
                identity,
            },
        ))
    }
}

fn hex(entry: &Value, field: &str) -> Result<Vec<u8>> {
    let value = entry[field]
        .as_str()
        .with_context(|| format!("{field} must be a hex string"))?;
    let (pairs, remainder) = value.as_bytes().as_chunks::<2>();
    ensure!(remainder.is_empty(), "invalid hex in {field}");
    pairs
        .iter()
        .map(|&[high, low]| {
            let digit = |byte| char::from(byte).to_digit(16).map(|digit| digit as u8);
            let pair = digit(high).zip(digit(low));
            pair.map(|(high, low)| (high << 4) | low)
                .with_context(|| format!("invalid hex in {field}"))
        })
        .collect()
}

fn verified_identity<'a>(
    users: &'a HashMap<String, User>,
    name: &[u8],
    password: &[u8],
) -> &'a [u8] {
    let Ok(name) = std::str::from_utf8(name) else {
        return &[];
    };
    if std::str::from_utf8(password).is_err() || password.iter().any(u8::is_ascii_control) {
        return &[];
    }
    let candidate = users.get(name);
    let Some(user) = candidate.or_else(|| users.values().next()) else {
        return &[];
    };
    let mut derived = Zeroizing::new([0; 32]);
    let verified = pkcs5::pbkdf2_hmac(
        password,
        &user.salt,
        user.iterations.get() as usize,
        MessageDigest::sha256(),
        &mut *derived,
    )
    .is_ok()
        && memcmp::eq(&*derived, &user.hash);
    if verified && candidate.is_some() {
        &user.identity
    } else {
        &[]
    }
}

fn decode_basic(header: &[u8]) -> Option<Vec<u8>> {
    let header = std::str::from_utf8(header).ok()?.trim_matches([' ', '\t']);
    let (scheme, token) = header.split_once(' ')?;
    if !scheme.eq_ignore_ascii_case("basic") {
        return None;
    }
    let token = token.trim_start_matches(' ').as_bytes();
    let (chunks, remainder) = token.as_chunks::<4>();
    if token.is_empty() || remainder.len() == 1 || remainder.contains(&b'=') {
        return None;
    }
    let mut decoded = Zeroizing::new(Vec::with_capacity(token.len() / 4 * 3 + 2));
    for (index, chunk) in chunks.iter().enumerate() {
        let last = remainder.is_empty() && index + 1 == chunks.len();
        let (bytes, len) = decode_block(*chunk, last)?;
        decoded.extend_from_slice(&bytes[..len]);
    }
    if !remainder.is_empty() {
        let mut chunk = [b'='; 4];
        chunk[..remainder.len()].copy_from_slice(remainder);
        let (bytes, len) = decode_block(chunk, true)?;
        decoded.extend_from_slice(&bytes[..len]);
    }
    Some(std::mem::take(&mut *decoded))
}

fn decode_block([a, b, c, d]: [u8; 4], last: bool) -> Option<([u8; 3], usize)> {
    let digit = |byte| match byte {
        b'A'..=b'Z' => Some(byte - b'A'),
        b'a'..=b'z' => Some(byte - b'a' + 26),
        b'0'..=b'9' => Some(byte - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    };
    let first = digit(a)?;
    let second = digit(b)?;
    let first_byte = (first << 2) | (second >> 4);
    if last && c == b'=' && d == b'=' && second & 15 == 0 {
        return Some(([first_byte, 0, 0], 1));
    }
    let third = digit(c)?;
    let second_byte = (second << 4) | (third >> 2);
    if last && d == b'=' && third & 3 == 0 {
        return Some(([first_byte, second_byte, 0], 2));
    }
    let fourth = digit(d)?;
    Some(([first_byte, second_byte, (third << 6) | fourth], 3))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verifies_an_existing_pbkdf2_sha256_realm() {
        let realm = Realm::parse(
            br#"{"users":[{
            "name":"demo",
            "salt":"000102030405060708090a0b0c0d0e0f",
            "iterations":1000,
            "hash":"eb09b87b3246d7cb423005b4f8beeb0d5fa3698c09352fd91a2b241015ea2187",
            "roles":["reader","writer"]
        }]}"#,
        )
        .unwrap();
        assert_eq!(
            verified_identity(&realm.users, b"demo", b"demo:password"),
            b"demo\0reader\0writer",
        );
        assert!(verified_identity(&realm.users, b"demo", b"wrong").is_empty());
        assert!(verified_identity(&realm.users, b"other", b"demo:password").is_empty());
    }
}
