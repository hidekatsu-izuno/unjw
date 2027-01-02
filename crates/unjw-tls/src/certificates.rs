//! Additional Java algorithm restrictions. Native verification remains mandatory.
use openssl::{
    error::ErrorStack,
    ex_data::Index,
    ssl::{Ssl, SslRef},
    x509::X509Ref,
};
use std::sync::{Arc, LazyLock};

static SCOPE: LazyLock<Result<Index<Ssl, Scope>, ErrorStack>> = LazyLock::new(Ssl::new_ex_index);

// A resumed connection skips verification. Bind the cache to the rules and
// the set of UTC denyAfter cutoffs already reached at handshake start.
#[derive(Clone, Eq, Hash, PartialEq)]
pub(super) struct Scope {
    checks: Arc<Checks>,
    platform: bool,
    cutoffs: usize,
}

pub(super) fn scope(ssl: &SslRef) -> Option<Scope> {
    ssl.ex_data(*SCOPE.as_ref().ok()?).cloned()
}

pub const PROPERTY: &str = "jdk.certpath.disabledAlgorithms";

#[derive(Clone, Default, PartialEq, Eq, Hash)]
pub struct Checks {
    invalid: bool,
    rules: Vec<Rule>,
    curves: u64,
    tls_curves: u64,
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct Rule {
    algorithm: String,
    size: Option<(Comparison, u32)>,
    after: Option<i64>,
    usage: u8,
    platform_only: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Comparison {
    Lt,
    Le,
    Eq,
    Ne,
    Ge,
    Gt,
}

impl Comparison {
    fn matches(self, actual: u32, expected: u32) -> bool {
        match self {
            Self::Lt => actual < expected,
            Self::Le => actual <= expected,
            Self::Eq => actual == expected,
            Self::Ne => actual != expected,
            Self::Ge => actual >= expected,
            Self::Gt => actual > expected,
        }
    }
}

#[derive(Clone, Copy)]
pub enum Usage {
    Generic = 1,
    Server = 2,
    Client = 4,
}

fn cutoff(date: &str) -> Option<i64> {
    let bytes = date.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' || !date.is_ascii() {
        return None;
    }
    let midnight = jiff::civil::DateTime::new(
        date[..4].parse().ok()?,
        date[5..7].parse().ok()?,
        date[8..].parse().ok()?,
        0,
        0,
        0,
        0,
    )
    .ok()?;
    Some(
        jiff::tz::TimeZone::UTC
            .to_timestamp(midnight)
            .ok()?
            .as_millisecond(),
    )
}

fn canonical(name: &str) -> String {
    name.replace('-', "").to_ascii_uppercase()
}

impl Rule {
    fn parse(entry: &str) -> Option<Self> {
        let (name, terms) = entry.split_once(char::is_whitespace).unwrap_or((entry, ""));
        let mut rule = Rule {
            algorithm: canonical(name),
            size: None,
            after: None,
            usage: 0,
            platform_only: false,
        };
        if !terms.is_empty() {
            for term in terms.split('&') {
                let mut words = term.split_ascii_whitespace();
                match words.next()? {
                    "jdkCA" if !rule.platform_only => rule.platform_only = true,
                    "keySize" if rule.size.is_none() => {
                        let test = match words.next()? {
                            "<" => Comparison::Lt,
                            "<=" => Comparison::Le,
                            "==" => Comparison::Eq,
                            "!=" => Comparison::Ne,
                            ">=" => Comparison::Ge,
                            ">" => Comparison::Gt,
                            _ => return None,
                        };
                        rule.size = Some((test, words.next()?.parse().ok()?));
                    }
                    "denyAfter" if rule.after.is_none() => {
                        rule.after = Some(cutoff(words.next()?)?)
                    }
                    "usage" if rule.usage == 0 => {
                        for use_case in words.by_ref() {
                            rule.usage |= match use_case.to_ascii_uppercase().as_str() {
                                "TLSSERVER" => Usage::Server as u8,
                                "TLSCLIENT" => Usage::Client as u8,
                                "SIGNEDJAR" => 8,
                                _ => return None,
                            };
                        }
                        if rule.usage == 0 {
                            return None;
                        }
                    }
                    _ => return None,
                }
                if words.next().is_some() {
                    return None;
                }
            }
        }
        if !matches!(
            rule.algorithm.as_str(),
            "RSA" | "RSASSAPSS" | "DSA" | "EC" | "ED25519" | "ED448" | "DH"
        ) {
            if rule.size.is_some() {
                return None;
            }
            let digest = rule
                .algorithm
                .split_once("WITH")
                .map_or(rule.algorithm.as_str(), |(hash, _)| hash);
            if !matches!(
                digest,
                "MD2"
                    | "MD5"
                    | "SHA1"
                    | "SHA224"
                    | "SHA256"
                    | "SHA384"
                    | "SHA512"
                    | "SHA3224"
                    | "SHA3256"
                    | "SHA3384"
                    | "SHA3512"
            ) {
                return None;
            }
            if let Some((_, suffix)) = rule.algorithm.split_once("WITH")
                && !matches!(suffix, "RSA" | "DSA" | "ECDSA")
            {
                return None;
            }
        }
        Some(rule)
    }
}

impl Checks {
    pub(super) fn add_curve(&mut self, name: &str) -> bool {
        let Some(id) = unjw::java::jar_signing::curve_id(name) else {
            return false;
        };
        self.curves |= 1u64 << id;
        true
    }

    pub(super) fn permits_curve(&self, id: Option<u8>) -> bool {
        id.is_none_or(|n| n < 64 && self.curves & (1u64 << n) == 0)
    }

    pub(super) fn tls_condition(&mut self, entry: &str) -> Option<()> {
        let mut rule = Rule::parse(entry)?;
        if rule.usage == 0 {
            rule.usage = Usage::Client as u8 | Usage::Server as u8;
        }
        self.rules.push(rule);
        Some(())
    }

    pub(super) fn permits_group(&self, kind: &str, size: u32) -> bool {
        !self.rules.iter().any(|rule| {
            rule.algorithm == kind
                && rule
                    .size
                    .is_some_and(|(test, limit)| test.matches(size, limit))
        })
    }

    pub(super) fn with_tls(&self, tls: &Self) -> Self {
        let mut checks = self.clone();
        checks.tls_curves = tls.curves;
        checks.rules.extend_from_slice(&tls.rules);
        checks
    }

    pub fn parse(value: &[u16]) -> Self {
        let mut checks = Self::default();
        let parsed = String::from_utf16(value).ok().and_then(|text| {
            let text = text.trim();
            let text = text
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
                .unwrap_or(text);
            text.split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .filter(|name| !checks.add_curve(name))
                .map(Rule::parse)
                .collect::<Option<Vec<_>>>()
        });
        checks.invalid = parsed.is_none();
        checks.rules = parsed.unwrap_or_default();
        checks
    }

    pub fn install(
        self: &Arc<Self>,
        ssl: &mut SslRef,
        client: bool,
        platform: bool,
    ) -> std::io::Result<()> {
        if self.invalid {
            return Err(std::io::Error::other(
                "unsupported jdk.certpath.disabledAlgorithms condition",
            ));
        }
        if !self.active() {
            return Ok(());
        }
        let now = jiff::Timestamp::now().as_millisecond();
        ssl.set_ex_data(
            *SCOPE.as_ref().map_err(Clone::clone)?,
            Scope {
                checks: self.clone(),
                platform,
                cutoffs: self
                    .rules
                    .iter()
                    .filter(|r| r.after.is_some_and(|time| now >= time))
                    .count(),
            },
        );
        let checks = self.clone();
        let usage = if client { Usage::Server } else { Usage::Client };
        // This callback may only reject. Preserve the native verifier's errors
        // and the caller's requirement (or lack thereof) for a peer certificate.
        ssl.set_verify_callback(ssl.verify_mode(), move |valid, context| {
            if !valid {
                return false;
            }
            let Some(chain) = context.chain() else {
                return false;
            };
            let depth = context.error_depth() as usize;
            if depth + 1 == chain.len() {
                return true;
            }
            chain
                .get(depth)
                .is_some_and(|cert| checks.permits(cert, now, usage, platform))
        });
        Ok(())
    }

    pub fn active(&self) -> bool {
        self.invalid || self.curves != 0 || self.tls_curves != 0 || !self.rules.is_empty()
    }

    pub fn permits(&self, cert: &X509Ref, millis: i64, usage: Usage, platform: bool) -> bool {
        if !self.active() {
            return true;
        }
        #[cfg(any(windows, target_os = "macos"))]
        {
            cert.to_der().is_ok_and(|der| self.permits_native(&der, millis, usage, platform))
        }
        #[cfg(not(any(windows, target_os = "macos")))]
        self.permits_openssl(cert, millis, usage, platform)
    }

    #[cfg(any(test, not(any(windows, target_os = "macos"))))]
    pub(super) fn permits_openssl(&self, cert: &X509Ref, millis: i64, usage: Usage, platform: bool) -> bool {
        use openssl::{nid::Nid, pkey::Id};
        if self.invalid {
            return false;
        }
        if !self.active() {
            return true;
        }
        let Ok(key) = cert.public_key() else {
            return false;
        };
        if key.id() == Id::EC && (self.curves | self.tls_curves) != 0 {
            let curve = key.ec_key().ok()
                .and_then(|ec| ec.group().curve_name())
                .and_then(|nid| nid.short_name().ok())
                .and_then(unjw::java::jar_signing::curve_id);
            if !self.permits_curve(curve)
                || (!matches!(usage, Usage::Generic)
                    && curve.is_some_and(|n| self.tls_curves & (1u64 << n) != 0))
            {
                return false;
            }
        }
        let kind = match key.id() {
            Id::RSA => "RSA",
            Id::RSA_PSS => "RSASSAPSS",
            Id::DSA => "DSA",
            Id::DH => "DH",
            Id::EC => "EC",
            Id::ED25519 => "ED25519",
            Id::ED448 => "ED448",
            _ => "",
        };
        let signature = cert.signature_algorithm().object().nid();
        let pss = if signature == Nid::RSASSAPSS {
            let Some((hash, mask)) = cert.to_der().ok().and_then(|der| unjw_crypto::pss_hashes(&der)) else {
                return false;
            };
            Some((canonical(hash), canonical(mask)))
        } else {
            None
        };
        let parts = signature.signature_algorithms();
        let digest = parts
            .as_ref()
            .and_then(|p| p.digest.short_name().ok())
            .map(canonical);
        let signer = parts.as_ref().map(|p| Id::from_raw(p.pkey.as_raw()));
        let family = match signer {
            Some(Id::RSA) => "RSA",
            Some(Id::DSA) => "DSA",
            Some(Id::EC) => "ECDSA",
            _ if signature == Nid::RSASSAPSS => "RSASSAPSS",
            _ => "",
        };
        self.permits_metadata(kind, key.bits(), family, digest.as_deref(),
            pss.as_ref().map(|(hash, mask)| (hash.as_str(), mask.as_str())), millis, usage, platform)
    }

    #[cfg(any(windows, target_os = "macos"))]
    pub fn permits_native(&self, der: &[u8], millis: i64, usage: Usage, platform: bool) -> bool {
        use unjw_crypto::certificate::{Certificate, PublicKey, Signature};
        if self.invalid {
            return false;
        }
        if !self.active() {
            return true;
        }
        let Some(cert) = Certificate::parse(der) else { return false };
        let (kind, bits) = match cert.key() {
            Some(PublicKey::Rsa(_, bits, pss)) => (if pss { "RSASSAPSS" } else { "RSA" }, bits),
            Some(PublicKey::Ec(_, bits)) => {
                let name = match bits {
                    256 => "P-256",
                    384 => "P-384",
                    521 => "P-521",
                    _ => return false,
                };
                let Some(curve) = unjw::java::jar_signing::curve_id(name) else { return false };
                if !self.permits_curve(Some(curve))
                    || (!matches!(usage, Usage::Generic) && self.tls_curves & (1u64 << curve) != 0)
                {
                    return false;
                }
                ("EC", bits)
            }
            Some(PublicKey::Dsa(bits)) => ("DSA", bits),
            Some(PublicKey::Ed25519(_)) => ("ED25519", 256),
            Some(PublicKey::Ed448) => ("ED448", 456),
            None => return false,
        };
        let (family, digest, pss) = match cert.signature_scheme() {
            #[cfg(target_os = "macos")]
            Some(Signature::Ed25519) => ("ED25519", None, None),
            Some(Signature::Rsa(name)) => ("RSA", Some(name), None),
            Some(Signature::Ecdsa(name)) => ("ECDSA", Some(name), None),
            Some(Signature::Pss(hash, mask, _)) => {
                return self.permits_metadata(kind, bits, "RSASSAPSS", None,
                    Some((&canonical(hash), &canonical(mask))), millis, usage, platform);
            }
            None => return false,
        };
        self.permits_metadata(kind, bits, family, digest, pss, millis, usage, platform)
    }

    fn permits_metadata(
        &self,
        kind: &str,
        key_bits: u32,
        family: &str,
        digest: Option<&str>,
        pss: Option<(&str, &str)>,
        millis: i64,
        usage: Usage,
        platform: bool,
    ) -> bool {
        for rule in &self.rules {
            if (rule.platform_only && !platform)
                || (rule.usage != 0 && rule.usage & usage as u8 == 0)
                || rule.after.is_some_and(|t| millis < t)
            {
                continue;
            }
            let name = rule.algorithm.as_str();
            if let Some((test, bits)) = rule.size {
                if (name == kind || (kind == "RSASSAPSS" && name == "RSA"))
                    && test.matches(key_bits, bits)
                {
                    return false;
                }
                continue;
            }
            if pss.is_some_and(|(hash, mask)| hash == name || mask == name) {
                return false;
            }
            if name == kind || name == family || digest == Some(name) {
                return false;
            }
            if let Some((hash, key)) = name.split_once("WITH")
                && key == family
                && digest == Some(hash)
            {
                return false;
            }
        }
        true
    }
}

pub const JAR_PROPERTY: &str = "jdk.jar.disabledAlgorithms";

#[derive(Default)]
pub struct JarLimits {
    checks: Checks,
}

// Snapshot the date once per verification, including for long-running
// applications which remain alive across a denyAfter boundary.
pub struct JarVerification<'a> {
    limits: &'a JarLimits,
    now: i64,
    denied_hashes: u8,
}

impl JarLimits {
    pub fn parse(value: &[u16]) -> Self {
        Self {
            checks: Checks::parse(value),
        }
    }

    pub fn verification(&self) -> JarVerification<'_> {
        self.at(jiff::Timestamp::now().as_millisecond())
    }

    fn at(&self, now: i64) -> JarVerification<'_> {
        let mut denied_hashes = 0;
        for rule in &self.checks.rules {
            if rule.applies_to_jar(now)
                && let Some(i) = unjw::java::jar_signing::HASHES
                    .iter()
                    .position(|name| *name == rule.algorithm)
            {
                denied_hashes |= 1 << i;
            }
        }
        JarVerification {
            limits: self,
            now,
            denied_hashes,
        }
    }

    pub fn invalid(&self) -> bool {
        self.checks.invalid
    }

    pub fn active(&self) -> bool {
        self.checks.active()
    }

    pub fn restrict(
        &self,
        plan: &mut unjw::java::jar_signing::Plan,
    ) -> Result<(), unjw::java::jar_signing::Error> {
        if self.invalid() {
            return Err(unjw::java::jar_signing::Error::Metadata);
        }
        if self.active() {
            let verification = self.verification();
            // An archive commonly has one token shared by thousands of entries.
            let mut cache = std::collections::HashMap::new();
            plan.restrict(|proof| {
                let Some(data) = &proof.1 else {
                    return verification.mask(proof.0);
                };
                let dated = cache
                    .entry(data.clone())
                    .or_insert_with(|| verification.dated(data));
                dated.as_ref().unwrap_or(&verification).mask(proof.0)
            });
        }
        Ok(())
    }
}

impl<'a> JarVerification<'a> {
    fn dated(&self, evidence: &[u8]) -> Option<JarVerification<'a>> {
        if !self
            .limits
            .checks
            .rules
            .iter()
            .any(|r| r.after.is_some() && r.applies_to_jar(self.now))
        {
            return None;
        }
        let time = super::timestamp::verified_time(evidence)?;
        (time <= self.now).then(|| self.limits.at(time))
    }

    pub fn permitted_hashes(&self, proof: [u8; 9], evidence: Option<&[u8]>) -> u8 {
        evidence
            .and_then(|e| self.dated(e))
            .as_ref()
            .unwrap_or(self)
            .mask(proof)
    }

    fn mask(&self, proof: [u8; 9]) -> u8 {
        if self.allows(proof) {
            proof[3] & !self.denied_hashes
        } else {
            0
        }
    }

    fn allows(&self, proof: [u8; 9]) -> bool {
        use unjw::java::jar_signing::{HASHES, KEY_NAMES};
        let [signature, manifest, section, entry, kind, a, b, c, d] = proof;
        if self.limits.checks.invalid
            || !signature.is_power_of_two()
            || entry == 0
            || (manifest | section) == 0
        {
            return false;
        }
        if [signature, manifest, section, entry]
            .iter()
            .any(|&bits| bits != 0 && bits & !self.denied_hashes == 0)
        {
            return false;
        }
        let key = if kind & 0x80 != 0 {
            if !self.limits.checks.permits_curve(Some(kind & 0x7f)) {
                return false;
            }
            "EC"
        } else if let Some(&key) = KEY_NAMES.get(kind as usize).filter(|s| !s.is_empty()) {
            key
        } else {
            return false;
        };
        let hash = HASHES[signature.trailing_zeros() as usize];
        let size = u32::from_le_bytes([a, b, c, d]);
        !self.limits.checks.rules.iter().any(|r| {
            if !r.applies_to_jar(self.now) {
                return false;
            }
            if r.algorithm == key || (key == "RSASSAPSS" && r.algorithm == "RSA") {
                return r.size.is_none_or(|(test, limit)| test.matches(size, limit));
            }
            let family = if key == "EC" { "ECDSA" } else { key };
            r.algorithm.split_once("WITH") == Some((hash, family))
        })
    }
}

impl Rule {
    fn applies_to_jar(&self, now: i64) -> bool {
        !self.platform_only
            && (self.usage == 0 || self.usage & 8 != 0)
            && self.after.is_none_or(|date| now >= date)
    }
}

#[cfg(test)]
mod jar_timestamp_tests {
    use super::*;
    const PROOF: [u8; 9] = [2, 2, 0, 2, 1, 0, 8, 0, 0];

    #[test]
    fn jar_timestamp_cutoff_and_fallback() {
        let limits = JarLimits::parse(
            &"SHA256 denyAfter 2030-01-01"
                .encode_utf16()
                .collect::<Vec<_>>(),
        );
        let cutoff = 1_893_456_000_000;
        assert_eq!(limits.at(cutoff - 1).permitted_hashes(PROOF, None), 2);
        assert_eq!(limits.at(cutoff).permitted_hashes(PROOF, None), 0);
        for invalid in [&[][..], &[1, 0, 0, 0, 1], &[255, 255, 255, 255]] {
            assert_eq!(limits.at(cutoff).permitted_hashes(PROOF, Some(invalid)), 0);
        }
    }

    #[test]
    #[ignore = "run via tests/check-jar-timestamp.sh with a private OpenSSL trust store"]
    fn jar_timestamp_fixture() {
        let dir = std::path::PathBuf::from(std::env::var_os("UNJW_TEST_TIMESTAMP").unwrap());
        let signature = std::fs::read(dir.join("signature")).unwrap();
        let mut data = (signature.len() as u32).to_le_bytes().to_vec();
        data.extend(signature);
        data.extend(std::fs::read(dir.join("token")).unwrap());
        let trusted = std::env::var("UNJW_TEST_TRUST").unwrap() == "yes";
        let limits = JarLimits::parse(
            &"SHA256 denyAfter 2100-01-01"
                .encode_utf16()
                .collect::<Vec<_>>(),
        );
        let at = limits.at(4_102_444_800_000);
        let file = std::fs::File::open(dir.join("fixture.jar")).unwrap();
        let mut archive = zip::ZipArchive::new(file).unwrap();
        let plan = unjw::java::jar_signing::Plan::load(&mut archive, 25).unwrap();
        let entry = plan.entry("payload").unwrap();
        let proofs = &entry.signers[0].proofs;
        assert_eq!(proofs.len(), 1);
        assert!(proofs[0].1.is_some());
        let encoded = unjw::java::jar_signing::Proof::encode(proofs).unwrap();
        let mut input = encoded.as_slice();
        let allowed = unjw::java::jar_signing::Proof::any_allowed(&mut input, |proof, token| {
            at.permitted_hashes(proof, token) != 0
        });
        assert_eq!(allowed, Some(trusted));
        assert!(input.is_empty());
        assert_eq!(
            at.permitted_hashes(PROOF, Some(&data)),
            if trusted { 2 } else { 0 }
        );
        data[4] ^= 1;
        assert_eq!(at.permitted_hashes(PROOF, Some(&data)), 0);
        data[4] ^= 1;
        *data.last_mut().unwrap() ^= 1;
        assert_eq!(at.permitted_hashes(PROOF, Some(&data)), 0);
    }
}
