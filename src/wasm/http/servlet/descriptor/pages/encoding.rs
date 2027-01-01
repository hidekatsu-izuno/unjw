//! Source encoding belongs to one physical file, even inside a static include.
use super::{Page, attributes, groups};
use anyhow::{Context, Result, ensure};
use encoding_rs::java;
use std::borrow::Cow;

pub(super) struct Source<'a> {
    pub text: Cow<'a, str>,
    pub xml: bool,
    pub encoding: &'static str,
}

// Check the four-byte signatures before FF FE. The JDK UTF-32 decoder
// consumes its matching BOM itself, even with explicit endianness.
fn signature(bytes: &[u8]) -> (Option<&'static str>, &[u8]) {
    match bytes {
        [0, 0, 0xfe, 0xff, ..] => (Some("UTF-32BE"), bytes),
        [0xff, 0xfe, 0, 0, ..] => (Some("UTF-32LE"), bytes),
        [0xfe, 0xff, tail @ ..] => (Some("UTF-16BE"), tail),
        [0xff, 0xfe, tail @ ..] => (Some("UTF-16LE"), tail),
        [0xef, 0xbb, 0xbf, tail @ ..] => (Some("UTF-8"), tail),
        _ => (None, bytes),
    }
}

fn jsp_root(text: &str) -> bool {
    let Some(root) =
        crate::wasm::deployment_xml::after_prolog(text).and_then(|s| s.strip_prefix("<jsp:root"))
    else {
        return false;
    };
    root.starts_with(char::is_whitespace)
        && super::split_tag(root)
            .and_then(|(tag, _)| attributes(tag.trim_end_matches('/')).ok())
            .and_then(|attrs| attrs.get("xmlns:jsp").copied())
            .is_some_and(super::xml::jsp_namespace)
}

fn xml_encoding(bytes: &[u8]) -> Option<&str> {
    match bytes {
        [0, 0, 0, b'<', ..] => Some("UTF-32BE"),
        [b'<', 0, 0, 0, ..] => Some("UTF-32LE"),
        [0, b'<', 0, b'?', ..] => Some("UTF-16BE"),
        [b'<', 0, b'?', 0, ..] => Some("UTF-16LE"),
        [0x4c, 0x6f, 0xa7, 0x94, ..] => Some("IBM037"),
        _ => {
            let rest = bytes.strip_prefix(b"<?xml")?;
            let end = rest.iter().position(|&b| b == b'?')?;
            declaration(std::str::from_utf8(&bytes[..5 + end + 1]).ok()?)
        }
    }
}

fn declaration(text: &str) -> Option<&str> {
    let body = text.strip_prefix("<?xml")?;
    if !body.starts_with(char::is_whitespace) {
        return None;
    }
    attributes(body.split_once('?')?.0)
        .ok()?
        .get("encoding")
        .copied()
}

// An earlier contentType is only a fallback. Ignore directives inside
// JSP comments and scripts, and avoid decoding a non-UTF-8 body just to
// inspect the ASCII directive names.
fn standard(mut bytes: &[u8], tag: bool) -> Option<&str> {
    let mut fallback = None;
    while let Some(i) = bytes.iter().position(|&b| b == b'<') {
        bytes = &bytes[i + 1..];
        let Some(body) = bytes.strip_prefix(b"%") else {
            continue;
        };
        let end: &[u8] = if body.starts_with(b"--") {
            b"--%>"
        } else {
            b"%>"
        };
        let Some(n) = body.windows(end.len()).position(|w| w == end) else {
            break;
        };
        bytes = &body[n + end.len()..];
        let Some(directive) = body[..n].strip_prefix(b"@") else {
            continue;
        };
        let Ok(text) = std::str::from_utf8(directive) else {
            continue;
        };
        let Some((kind, rest)) = text.trim().split_once(char::is_whitespace) else {
            continue;
        };
        if kind != if tag { "tag" } else { "page" } {
            continue;
        }
        let Ok(attrs) = attributes(rest) else {
            continue;
        };
        if let Some(&name) = attrs.get("pageEncoding") {
            return Some(name);
        }
        if !tag && let Some(content) = attrs.get("contentType") {
            for part in content.split(';').skip(1) {
                if let Some((key, value)) = part.split_once('=')
                    && key.trim().eq_ignore_ascii_case("charset")
                {
                    fallback.get_or_insert(value.trim().trim_matches(['"', '\'']));
                }
            }
        }
    }
    fallback
}

impl Page<'_> {
    pub(super) fn check_encoding(&self, actual: &str, declared: &str) -> Result<()> {
        let canonical = java::charsets::registry(self.release).canonical(declared);
        ensure!(
            canonical == Some(actual)
                || matches!(
                    (actual, canonical),
                    ("UTF-16LE" | "UTF-16BE", Some("UTF-16"))
                        | ("UTF-32LE" | "UTF-32BE", Some("UTF-32"))
                ),
            "conflicting JSP encodings {actual} and {declared}"
        );
        Ok(())
    }

    pub(super) fn decode_source<'a>(&self, path: &str, bytes: &'a [u8]) -> Result<Source<'a>> {
        let tag = self.tag_file.is_some();
        let syntax = groups(self.config, path)
            .find_map(|g| g.properties[4].as_deref())
            .map(|flag| flag == "true");
        let (bom, bytes) = signature(bytes);
        let mut xml = syntax.unwrap_or_else(|| {
            path.ends_with(".jspx")
                || path.ends_with(".tagx")
                || (bom.is_none()
                    && memchr::memmem::find(bytes, b"<jsp:root").is_some()
                    && jsp_root(&String::from_utf8_lossy(bytes)))
        });
        let configured = if tag {
            None
        } else {
            groups(self.config, path).find_map(|g| g.properties[2].as_deref())
        };
        let name = if let Some(label) = bom {
            label
        } else if xml {
            xml_encoding(bytes).unwrap_or("UTF-8")
        } else {
            configured
                .or_else(|| standard(bytes, tag))
                .unwrap_or("ISO-8859-1")
        };
        let codec = java::for_label(name.as_bytes(), self.release)
            .with_context(|| format!("{path}: unknown page encoding {name}"))?;
        let encoding = codec.name();
        if let Some(label) = configured {
            self.check_encoding(encoding, label)
                .with_context(|| path.to_owned())?;
        }
        let text = codec
            .decode_without_bom_handling_and_without_replacement(bytes)
            .with_context(|| format!("{path}: invalid {name} input"))?;
        if syntax.is_none() && !xml && bom.is_some() {
            xml = jsp_root(&text);
        }
        if xml && let Some(label) = declaration(&text) {
            self.check_encoding(encoding, label)
                .with_context(|| path.to_owned())?;
        }
        Ok(Source {
            text,
            xml,
            encoding,
        })
    }
}
