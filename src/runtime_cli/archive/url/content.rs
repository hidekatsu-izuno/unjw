//! URLConnection's default MIME guesses, independent of web.xml mappings.
use super::super::{Runtime, filesystem};
use std::collections::HashMap;

// URLConnection loads its own Properties file when the default FileNameMap
// is requested. An empty table replaces the defaults too.
pub(super) fn initialize(runtime: &Runtime, release: i32) {
    runtime.url_mime_types.get_or_init(|| {
        let path = runtime.properties.get("content.types.user.table")?;
        let units: Vec<_> = path.encode_utf16().collect();
        let bytes = filesystem::read_bytes(runtime, &units, release).ok()?;
        let text: Vec<_> = bytes.into_iter().map(u16::from).collect();
        let (entries, _) = unjw::java::properties::Lines::new(release >= 11).feed(&text, true);
        let mut types = HashMap::new();
        for (key, value) in entries
            .into_iter()
            .collect::<std::collections::BTreeMap<_, _>>()
        {
            let mime = String::from_utf16_lossy(&key);
            if mime == "temp.file.template" {
                continue;
            }
            let attrs = String::from_utf16_lossy(&value);
            for pair in attrs.split(';') {
                let Some((name, extensions)) = pair.split_once('=') else {
                    continue;
                };
                if name.trim().eq_ignore_ascii_case("file_extensions") {
                    for ext in extensions.trim().split(',') {
                        if let Some(suffix) = ext.strip_prefix('.') {
                            types.insert(suffix.to_owned(), mime.clone());
                        }
                    }
                }
            }
        }
        Some(Box::new(types))
    });
}

pub(super) fn name<'a>(runtime: &'a Runtime, path: &str, release: i32) -> Option<&'a str> {
    let path = path.split(['?', '#']).next()?;
    let ext = path
        .rsplit('/')
        .next()?
        .rsplit_once('.')?
        .1
        .to_ascii_lowercase();
    if let Some(Some(table)) = runtime.url_mime_types.get() {
        return table.get(&ext).map(String::as_str);
    }
    unjw::java::mime_types::lookup(&ext, release)
}

pub(super) fn prefix(units: &[u16], release: i32) -> Option<&'static str> {
    let mut bytes = [0u8; 16];
    let mut count = 0;
    for (&unit, byte) in units.iter().zip(&mut bytes) {
        let Ok(value) = u8::try_from(unit) else { break };
        *byte = value;
        count += 1;
    }
    let data = &bytes[..count];
    Some(match data {
        [0xca, 0xfe, 0xba, 0xbe, ..] => "application/java-vm",
        [0xac, 0xed, ..] => "application/x-java-serialized-object",
        [0xff, 0xd8, 0xff, 0xe0 | 0xee, ..]
        | [0xff, 0xd8, 0xff, 0xe1, _, _, b'E', b'x', b'i', b'f', 0, ..] => "image/jpeg",
        [0x89, b'P', b'N', b'G', 13, 10, 26, 10, ..] => "image/png",
        [b'M', b'M', 0, 42, ..] | [b'I', b'I', 42, 0, ..] if release >= 11 => "image/tiff",
        [b'G', b'I', b'F', b'8', ..] => "image/gif",
        [b'#', b'd', b'e', b'f', ..] => "image/x-bitmap",
        _ if data.starts_with(b"! XPM2") => "image/x-pixmap",
        _ if data.starts_with(b"RIFF") && data.get(8..12) == Some(b"WAVE") => "audio/x-wav",
        _ if data.starts_with(b".snd") || data.starts_with(b"dns.") => "audio/basic",
        _ if [
            b"<!".as_slice(),
            b"<html",
            b"<HTML",
            b"<head",
            b"<HEAD",
            b"<body",
            b"<BODY",
        ]
        .iter()
        .any(|s| data.starts_with(s)) =>
        {
            "text/html"
        }
        _ if [
            b"<?xml ".as_slice(),
            b"\xef\xbb\xbf<?xml ",
            b"\xff\xfe<\0?\0x\0",
            b"\xfe\xff\0<\0?\0x",
            b"\0\0\xfe\xff\0\0\0<\0\0\0?\0\0\0x",
            b"\xff\xfe\0\0<\0\0\0?\0\0\0x\0\0\0",
        ]
        .iter()
        .any(|s| data.starts_with(s)) =>
        {
            "application/xml"
        }
        _ => return None,
    })
}
