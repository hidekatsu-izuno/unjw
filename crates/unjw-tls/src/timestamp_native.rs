//! Use the timestamp only after checking both the CMS and the OS path.
//! A missing or unsupported proof leaves the current date in effect.
use unjw_crypto::{certificate::Certificate, cms::timestamp::authenticate};

fn generation_time(value: &str) -> Option<i64> {
    let value = value.strip_suffix('Z')?;
    let (date, fraction) = match value.split_once('.') {
        Some((date, part))
            if !part.is_empty()
                && part.bytes().all(|c| c.is_ascii_digit())
                && !part.ends_with('0') =>
        {
            (date, part)
        }
        Some(_) => return None,
        None => (value, ""),
    };
    if date.len() != 14 || !date.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let when = jiff::civil::DateTime::new(
        date[..4].parse().ok()?,
        date[4..6].parse().ok()?,
        date[6..8].parse().ok()?,
        date[8..10].parse().ok()?,
        date[10..12].parse().ok()?,
        date[12..14].parse().ok()?,
        0,
    )
    .ok()?;
    let millis = fraction
        .bytes()
        .chain(std::iter::repeat(b'0'))
        .take(3)
        .fold(0i64, |v, c| v * 10 + i64::from(c - b'0'));
    jiff::tz::TimeZone::UTC
        .to_timestamp(when)
        .ok()?
        .as_millisecond()
        .checked_add(millis)
}

pub(super) fn verified_time(data: &[u8]) -> Option<i64> {
    let (len, tail) = data.split_first_chunk::<4>()?;
    let (signature, token) = tail.split_at_checked(u32::from_le_bytes(*len) as usize)?;
    let proof = authenticate(token, signature)?;
    let time = generation_time(proof.time)?;
    let path = super::platform::timestamp_path(&proof.certificates, time.div_euclid(1000))?;
    for (i, cert) in path.iter().enumerate() {
        let cert = Certificate::parse(cert)?;
        if !cert.acceptable_tsa_path(i + 1 == path.len()) {
            return None;
        }
    }
    Some(time)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn untrusted_timestamp_does_not_relax_policy() {
        let signature = b"test signature bytes";
        let token = include_bytes!("../../unjw-crypto/tests/timestamp.der");
        let mut evidence = (signature.len() as u32).to_le_bytes().to_vec();
        evidence.extend_from_slice(signature);
        evidence.extend_from_slice(token);
        assert!(authenticate(token, signature).is_some());
        assert!(verified_time(&evidence).is_none());
    }
    #[test]
    fn strict_utc_time() {
        assert_eq!(generation_time("19700101000001.5Z"), Some(1500));
        for bad in [
            "20270229000000Z",
            "20270101000000",
            "20270101000000.Z",
            "20270101000000+0200",
            "20270101000000.50Z",
        ] {
            assert_eq!(generation_time(bad), None);
        }
    }
}
