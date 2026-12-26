//! ICC data exported by tools/IccProfiles.java. Only the runtime carries
//! these tables, irrespective of how many applications need profiles.
mod rgb;
pub(super) use rgb::{Cmyk, Lut, Mab, Mpet, Parametric, Transform};
use super::*;

const PROFILES: [&[u8]; 5] = [
    include_bytes!("../../../runtime_data/icc/1000.icc"),
    include_bytes!("../../../runtime_data/icc/1001.icc"),
    include_bytes!("../../../runtime_data/icc/1002.icc"),
    include_bytes!("../../../runtime_data/icc/1003.icc"),
    include_bytes!("../../../runtime_data/icc/1004.icc"),
];

// The directory is big-endian. Validate all offsets before exposing slices to
// getters or rebuilding the profile. Bound the sum too, since tags can alias.
const MAX_SIZE: usize = 16 * 1024 * 1024;
type Entry<'a> = ([u8; 4], &'a [u8]);

fn word(data: &[u8], offset: usize) -> Option<usize> {
    Some(u32::from_be_bytes(data.get(offset..offset + 4)?.try_into().ok()?) as usize)
}

pub(super) fn directory(data: &[u8]) -> Option<Vec<Entry<'_>>> {
    let size = word(data, 0)?;
    if size > MAX_SIZE || data.get(36..40)? != b"acsp" {
        return None;
    }
    let data = data.get(..size)?;
    let count = word(data, 128)?;
    if count > 4096 {
        return None;
    }
    let start = 132 + count * 12;
    let mut total = start;
    let mut entries = Vec::with_capacity(count);
    for item in data.get(132..start)?.chunks_exact(12) {
        let offset = word(item, 4)?;
        let len = word(item, 8)?;
        total = total.checked_add(len)?;
        if total > MAX_SIZE || offset < start || len < 8 {
            return None;
        }
        let value = data.get(offset..offset.checked_add(len)?)?;
        entries.push((item[..4].try_into().ok()?, value));
    }
    Some(entries)
}

pub(super) fn linear_rgb(data: &[u8]) -> bool {
    data == PROFILES[4]
}

fn tag(data: &[u8], signature: i32) -> Option<&[u8]> {
    if signature.to_be_bytes() == *b"head" {
        return data.get(..128);
    }
    directory(data)?
        .into_iter()
        .find(|(sig, _)| *sig == signature.to_be_bytes())
        .map(|(_, v)| v)
}

pub(super) fn photo_tag(signature: [u8; 4]) -> &'static [u8] {
    tag(PROFILES[2], i32::from_be_bytes(signature)).expect("bundled PhotoYCC transform")
}

fn valid_value(sig: &[u8; 4], value: &[u8]) -> bool {
    match sig {
        b"wtpt" | b"rXYZ" | b"gXYZ" | b"bXYZ" | b"bkpt" => {
            value.starts_with(b"XYZ ") && value.len() >= 20
        }
        b"rTRC" | b"gTRC" | b"bTRC" | b"kTRC" => {
            (value.starts_with(b"curv")
                && word(value, 8).is_some_and(|n| n <= (value.len() - 12) / 2))
                || Parametric::parse(value).is_some()
        }
        b"cprt" => value.len() >= 8 && (value.starts_with(b"text") || value.starts_with(b"mluc")),
        _ => value.len() >= 8,
    }
}

// Recognize profiles derived from a bundled layout even after edits. Never
// interpret arbitrary device profiles as one of the built-in transforms.
// ICC_ColorSpace uses the perceptual intent for sRGB and relative
// colorimetry for XYZ, independently of the profile header preference.
pub(super) fn device_table<'a>(
    tags: &[Entry<'a>], reverse: bool, relative: bool,
) -> Option<(&'a [u8], bool)> {
    let get = |key: &[u8; 4]| tags.iter().find(|(k, _)| k == key).map(|(_, body)| *body);
    let (mut float, mut integer) = if reverse {
        (*b"B2D0", *b"B2A0")
    } else {
        (*b"D2B0", *b"A2B0")
    };
    let fallback = integer;
    if relative {
        float[3] = b'1';
        integer[3] = b'1';
    }
    if let Some(bytes) = get(&float) {
        return Some((bytes, true));
    }
    Some((get(&integer).or_else(|| get(&fallback))?, false))
}

fn identify(data: &[u8]) -> Option<i32> {
    if data.get(16..20)? == b"CMYK" {
        let body = data.get(..word(data, 0)?)?;
        return Cmyk::parse(body).map(|_| -1);
    }
    let entries = directory(data)?;
    if data[66] != 0 || data[67] > 3 {
        return None;
    }
    if &data[16..20] == b"RGB " && entries.iter().any(|(key, _)| matches!(key, b"D2B0" | b"A2B0")) {
        // A table profile without matrix/TRC tags is an ICC_Profile, not ICC_ProfileRGB.
        let body = data.get(..word(data, 0)?)?;
        if matches!(convert::profile::bmp_transform(body)?, convert::profile::Profile::Tables(_)) {
            return Some(-2);
        }
    }
    for (i, profile) in PROFILES.iter().enumerate() {
        if data[12..24] != profile[12..24] {
            continue;
        }
        let expected = directory(profile)?;
        if !expected
            .iter()
            .all(|(key, _)| entries.iter().any(|(k, _)| k == key))
        {
            continue;
        }
        if entries.iter().all(|(sig, value)| {
            valid_value(sig, value)
                && (matches!(
                    sig,
                    b"wtpt"
                        | b"rXYZ"
                        | b"gXYZ"
                        | b"bXYZ"
                        | b"bkpt"
                        | b"rTRC"
                        | b"gTRC"
                        | b"bTRC"
                        | b"kTRC"
                        | b"cprt"
                        | b"desc"
                ) || expected.contains(&(*sig, *value)))
        }) {
            return Some(1000 + i as i32);
        }
    }
    None
}

// A loaded v4 transform exposes each curve stage independently, even
// when several stages in the original tag shared the same offset.
pub(super) fn normalize_bmp_curves(data: &mut Vec<u8>) {
    let Some(mut entries) = directory(data) else { return };
    let normalized = entries.iter().map(|(key, body)| match key {
        b"A2B0" | b"B2A0" => rgb::normalize_curves(body),
        _ => None,
    }).collect::<Vec<_>>();
    if normalized.iter().all(Option::is_none) {
        return;
    }
    for ((_, body), replacement) in entries.iter_mut().zip(&normalized) {
        if let Some(value) = replacement {
            *body = value;
        }
    }
    if let Some(profile) = serialize(data, entries) {
        *data = profile;
    }
}

fn edit(data: &[u8], signature: i32, value: &[u8]) -> Option<Vec<u8>> {
    let mut entries = directory(data)?;
    let sig = signature.to_be_bytes();
    if sig == *b"head" {
        if value.len() < 128 || data[12..24] != value[12..24] || value[66] != 0 || value[67] > 3 {
            return None;
        }
        let mut result = data.to_vec();
        result[44..56].copy_from_slice(&value[44..56]);
        result[64..68].copy_from_slice(&value[64..68]);
        result[84..100].copy_from_slice(&value[84..100]);
        return Some(result);
    }
    if value.len() > MAX_SIZE || !valid_value(&sig, value) {
        return None;
    }
    if let Some((_, v)) = entries.iter_mut().find(|(key, _)| *key == sig) {
        *v = value;
    } else if matches!(
        &sig,
        b"cprt" | b"bkpt" | b"kTRC" | b"rTRC" | b"gTRC" | b"bTRC"
    ) {
        entries.push((sig, value));
    } else {
        return None;
    }
    let result = serialize(data, entries)?;
    identify(&result)?;
    Some(result)
}

// Embedded device profiles need the same bounded directory writer as
// edited built-in profiles, but do not have a built-in profile identity.
fn serialize(data: &[u8], entries: Vec<Entry<'_>>) -> Option<Vec<u8>> {
    let mut result = data[..128].to_vec();
    result.extend_from_slice(&(entries.len() as u32).to_be_bytes());
    result.resize(132 + entries.len() * 12, 0);
    for (i, (key, body)) in entries.into_iter().enumerate() {
        let offset = result.len();
        if offset + body.len() > MAX_SIZE {
            return None;
        }
        let pos = 132 + i * 12;
        result[pos..pos + 4].copy_from_slice(&key);
        result[pos + 4..pos + 8].copy_from_slice(&(offset as u32).to_be_bytes());
        result[pos + 8..pos + 12].copy_from_slice(&(body.len() as u32).to_be_bytes());
        result.extend_from_slice(body);
        result.resize(result.len().next_multiple_of(4), 0);
    }
    let size = result.len() as u32;
    result[..4].copy_from_slice(&size.to_be_bytes());
    Some(result)
}
pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::ImageIccData.name(),
        |mut caller: Caller<'_, T>,
         id: i32,
         release: i32,
         whole: i32,
         signature: i32,
         template: GuestArray|
         -> Result<Option<GuestArray>> {
            // An empty template requests the bundled resource. Loaded and
            // edited profiles instead supply their private WasmGC byte array.
            let len = template.len(&caller)? as usize;
            if len != 0 {
                if len > MAX_SIZE {
                    return Ok(None);
                }
                let bytes = template.with_i8_range(&mut caller, 0, len, |data| {
                    if whole != 0 {
                        Some(data.to_vec())
                    } else {
                        tag(data, signature).map(<[u8]>::to_vec)
                    }
                })?;
                return bytes
                    .map(|v| bytes_array(&mut caller, &template, &v))
                    .transpose();
            }
            let Some(&profile) = PROFILES.get(id.wrapping_sub(1000) as usize) else {
                return Ok(None);
            };
            let data = if whole != 0 {
                Some(profile)
            } else {
                tag(profile, signature)
            };
            // The OpenJDK 21 reference profiles differ from 25 only in
            // the preferred platform signature in these three headers.
            if release <= 21
                && matches!(id, 1000 | 1001 | 1003)
                && (whole != 0 || signature.to_be_bytes() == *b"head")
            {
                let mut legacy = data.unwrap().to_vec();
                legacy[40..44].copy_from_slice(b"APPL");
                return Ok(Some(bytes_array(&mut caller, &template, &legacy)?));
            }
            data.map(|bytes| bytes_array(&mut caller, &template, bytes))
                .transpose()
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ImageIccIdentify.name(),
        |mut caller: Caller<'_, T>, input: GuestArray| -> Result<i32> {
            let len = input.len(&caller)? as usize;
            input.with_i8_range(&mut caller, 0, len, |data| identify(data).unwrap_or(0))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ImageIccEdit.name(),
        |mut caller: Caller<'_, T>,
         input: GuestArray,
         signature: i32,
         value: GuestArray|
         -> Result<Option<GuestArray>> {
            let len = value.len(&caller)? as usize;
            let size = input.len(&caller)? as usize;
            if len > MAX_SIZE || size > MAX_SIZE {
                return Ok(None);
            }
            let replacement = value.with_i8_range(&mut caller, 0, len, <[u8]>::to_vec)?;
            let result = input.with_i8_range(&mut caller, 0, size, |data| {
                edit(data, signature, &replacement)
            })?;
            result
                .map(|v| bytes_array(&mut caller, &input, &v))
                .transpose()
        },
    )?;
    Ok(())
}
