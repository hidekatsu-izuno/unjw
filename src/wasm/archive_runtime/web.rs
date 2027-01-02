//! Binary metadata for the embedded web document root.

mod mime_types;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::str;
use std::sync::Arc;

use anyhow::{Context, Result, ensure};

use crate::java::JavaVersion;

pub const LEGACY_SECTION: &str = "unjw-archive-web";
pub const SECTION: &str = "unjw-archive-web-data";
pub const WEB_RESOURCES: &str = "META-INF/resources/";
pub const DEFAULT_SERVLET: i32 = i32::MAX;
pub const INVALID_PATH: i32 = -1;
pub const NO_RESOURCE: i32 = 0;
// ServletResource returns negative catalogue IDs. A rejected traversal
// must throw for both URL and stream lookups, unlike a null argument.
pub const REJECTED_PATH: i32 = 1;
pub const ADDRESS: i32 = 0;
pub const MIME_TYPE: i32 = 1;
pub const ENTRY_PATH: i32 = 2;

pub fn resource_address(archive: Option<&str>, member: &str) -> String {
    let mut address = String::from("jar:");
    address.push_str(&deployment_address(archive));
    address.push_str("!/");
    if archive.is_some_and(|path| path.ends_with('/')) {
        encode_member(&mut address, member);
    } else {
        encode_jar_entry(&mut address, member);
    }
    address
}

// Ordinary external file URLs use the JDK URLClassLoader. Entries within
// the deployment or an external container use Boot's nested JAR handler.
pub fn boot_nested_archive(path: &str) -> bool {
    !path.starts_with("@external/") || path.starts_with("@external/nested/")
}

pub fn nested_address(archive: &str) -> String {
    let mut address = String::from("nested:/deployment/!");
    // Boot preserves spaces in the embedded archive component. The
    // individual entry after !/ still follows the JAR escaping rules.
    for (i, part) in archive.split(' ').enumerate() {
        if i != 0 {
            address.push(' ');
        }
        encode_path(&mut address, part);
    }
    address
}

pub fn nested_resource_address(archive: &str, member: &str) -> String {
    let mut address = format!("jar:{}!/", nested_address(archive));
    encode_member(&mut address, member);
    address
}

pub fn deployment_address(archive: Option<&str>) -> String {
    let mut address = String::from("unjw:/deployment");
    if let Some(archive) = archive.filter(|archive| !matches!(*archive, "" | ".")) {
        address.push('/');
        encode_path(&mut address, archive);
    }
    address
}

pub fn context_path(path: &str) -> String {
    let mut encoded = String::with_capacity(path.len());
    encode_path(&mut encoded, path);
    encoded
}

// Escape UTF-8 bytes so a supplementary character stays one scalar value.
pub fn encode_jar_entry(output: &mut String, member: &str) {
    for byte in member.bytes() {
        if (0x21..=0x7e).contains(&byte) && !br#"=;?#<>%"{}|\^[]`"#.contains(&byte) {
            output.push(char::from(byte));
        } else {
            write!(output, "%{byte:02x}").unwrap();
        }
    }
}

// JAR handlers receive a literal '$' in nested class names.
fn encode_member(output: &mut String, member: &str) {
    for (i, part) in member.split('$').enumerate() {
        if i != 0 {
            output.push('$');
        }
        encode_path(output, part);
    }
}

fn encode_path(output: &mut String, path: &str) {
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~/".contains(&byte) {
            output.push(char::from(byte));
        } else {
            write!(output, "%{byte:02X}").unwrap();
        }
    }
}

/// A logical file range in the host resource store.
pub struct PackedFile {
    key: i64,
    offset: usize,
    length: usize,
    digest: Option<[u8; 32]>,
}

pub struct File {
    pub packed: Option<PackedFile>,
    pub content_type: String,
    pub bytes: Vec<u8>,
    pub static_file: bool,
    /// The archive entry's modification time in seconds since the Unix epoch.
    pub modified: Option<i64>,
}

impl File {
    pub fn len(&self) -> usize {
        self.packed.as_ref().map_or(self.bytes.len(), |f| f.length)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn digest(&self) -> std::io::Result<[u8; 32]> {
        match self.packed.as_ref().and_then(|f| f.digest) {
            Some(hash) => Ok(hash),
            None => unjw_crypto::sha256(&self.bytes),
        }
    }

    pub fn range(
        &self,
        store: &mut super::resources::Store,
        range: std::ops::Range<usize>,
    ) -> Result<bytes::Bytes> {
        ensure!(
            range.start <= range.end && range.end <= self.len(),
            "web file range out of bounds"
        );
        if let Some(packed) = &self.packed {
            store.read(packed.key, packed.offset + range.start, range.len())
        } else {
            Ok(bytes::Bytes::copy_from_slice(&self.bytes[range]))
        }
    }
}

#[derive(Default)]
pub struct Resources {
    pub target: JavaVersion,
    pub files: BTreeMap<String, File>,
    pub directories: BTreeSet<String>,
    /// A file and directory from distinct web resource roots share this path.
    /// The normal tables hold the first match for a lookup without a slash.
    pub collisions: BTreeSet<String>,
    /// Winning library for a context path. Directory keys end with a slash.
    /// All paths absent from this map belong to the outer WAR.
    pub origins: BTreeMap<String, Arc<str>>,
    pub welcome: Vec<String>,
    pub mime_types: Vec<(String, String)>,
}

impl Resources {
    pub(crate) fn encode_packed(
        self,
        pack: &mut super::resources::Builder,
    ) -> Result<(Vec<u8>, i64)> {
        let mut payload = super::resources::Payload::default();
        // Consume files in index order so deferred small blocks can reuse
        // their buffers and large sources drop as soon as they are packed.
        let mut metadata = self.encode_index(u32::MAX, true, |path, bytes| {
            payload.resource_data(pack, path, bytes.into())
        })?;
        let key = payload.finish(pack)?;
        metadata[4..12].copy_from_slice(&key.to_le_bytes());
        Ok((metadata, key))
    }

    pub fn encode(self, segment: u32) -> Result<(Vec<u8>, Vec<u8>)> {
        let mut payload = Vec::new();
        let output = self.encode_index(segment, false, |_, bytes| {
            if segment != u32::MAX {
                payload.extend(bytes);
            }
            Ok(())
        })?;
        i32::try_from(payload.len()).context("web resources exceed Java array limits")?;
        Ok((output, payload))
    }

    fn encode_index(
        self,
        segment: u32,
        reserve_key: bool,
        mut store: impl FnMut(&str, Vec<u8>) -> Result<()>,
    ) -> Result<Vec<u8>> {
        let mut output = Vec::new();
        output.extend(segment.to_le_bytes());
        if reserve_key {
            output.extend(0i64.to_le_bytes());
        }
        // Context lookups at runtime must use the same defaults as static files.
        output.extend(self.target.release().to_le_bytes());
        write_length(&mut output, self.mime_types.len())?;
        for (extension, mime) in self.mime_types {
            write_field(&mut output, extension.as_bytes())?;
            write_field(&mut output, mime.as_bytes())?;
        }
        write_length(&mut output, self.welcome.len())?;
        for name in &self.welcome {
            write_field(&mut output, name.as_bytes())?;
        }
        write_length(&mut output, self.directories.len())?;
        for path in &self.directories {
            write_field(&mut output, path.as_bytes())?;
        }
        write_length(&mut output, self.files.len())?;
        for (path, file) in self.files {
            write_field(&mut output, path.as_bytes())?;
            write_field(&mut output, file.content_type.as_bytes())?;
            write_length(&mut output, file.bytes.len())?;
            output.push(u8::from(file.static_file) | (u8::from(file.modified.is_some()) << 1));
            if let Some(modified) = file.modified {
                output.extend(modified.to_le_bytes());
            }
            if segment == u32::MAX && file.static_file {
                output.extend(unjw_crypto::sha256(&file.bytes)?);
            }
            store(&path, file.bytes)?;
        }
        // Older deployments end immediately after the file table.
        if !self.collisions.is_empty() || !self.origins.is_empty() {
            write_length(&mut output, self.collisions.len())?;
            for path in self.collisions {
                write_field(&mut output, path.as_bytes())?;
            }
        }
        if !self.origins.is_empty() {
            // Store each archive name once, even for large asset libraries.
            let mut groups = BTreeMap::<Arc<str>, Vec<String>>::new();
            for (path, archive) in self.origins {
                groups.entry(archive).or_default().push(path);
            }
            write_length(&mut output, groups.len())?;
            for (archive, paths) in groups {
                write_field(&mut output, archive.as_bytes())?;
                write_length(&mut output, paths.len())?;
                for path in paths {
                    write_field(&mut output, path.as_bytes())?;
                }
            }
        }
        Ok(output)
    }

    pub fn decode(input: &[u8], wasm: &[u8]) -> Result<Self> {
        let mut resources = Self::decode_index(input, wasm)?;
        if resources.files.values().any(|file| file.packed.is_some()) {
            let mut store = super::resources::Store::default();
            for section in wasmparser::Parser::new(0).parse_all(wasm) {
                if let wasmparser::Payload::CustomSection(section) = section?
                    && section.name() == super::resources::SECTION
                {
                    store.register(section.data())?;
                }
            }
            for file in resources.files.values_mut() {
                file.bytes = file.range(&mut store, 0..file.len())?.into();
                file.packed = None;
            }
        }
        Ok(resources)
    }

    /// The servlet host only needs metadata to handle conditional requests.
    pub fn decode_index(input: &[u8], wasm: &[u8]) -> Result<Self> {
        use wasmparser::{DataKind, Parser, Payload};

        let mut input = input;
        let index = read_length(&mut input)?;
        if index == u32::MAX as usize {
            let key = i64::from_le_bytes(read_bytes(&mut input, 8)?.try_into().unwrap());
            return Self::decode_payload(input, &[], Some(key));
        }
        let mut bytes = None;
        for section in Parser::new(0).parse_all(wasm) {
            if let Payload::DataSection(data) = section? {
                let segment = data
                    .into_iter()
                    .nth(index)
                    .context("missing web resource data")??;
                ensure!(
                    matches!(segment.kind, DataKind::Passive),
                    "expected passive web resource data"
                );
                bytes = Some(segment.data);
                break;
            }
        }
        Self::decode_payload(
            input,
            bytes.context("missing web resource data section")?,
            None,
        )
    }

    fn decode_payload(mut input: &[u8], mut bytes: &[u8], key: Option<i64>) -> Result<Self> {
        let release = u16::from_le_bytes(read_bytes(&mut input, 2)?.try_into().unwrap());
        let target = JavaVersion::from_release(release).context("invalid web Java release")?;
        let mut mime_types = Vec::new();
        for _ in 0..read_length(&mut input)? {
            mime_types.push((
                read_text(&mut input)?.to_owned(),
                read_text(&mut input)?.to_owned(),
            ));
        }
        let mut resources = Self::decode_table(input, Some(&mut bytes), key)?;
        ensure!(bytes.is_empty(), "unreferenced web resource data");
        resources.target = target;
        resources.mime_types = mime_types;
        Ok(resources)
    }

    pub fn decode_legacy(input: &[u8]) -> Result<Self> {
        Self::decode_table(input, None, None)
    }

    fn decode_table(
        mut input: &[u8],
        mut data: Option<&mut &[u8]>,
        key: Option<i64>,
    ) -> Result<Self> {
        let mut offset = 0usize;
        let mut resources = Self::default();
        for _ in 0..read_length(&mut input)? {
            resources.welcome.push(read_text(&mut input)?.to_owned());
        }
        for _ in 0..read_length(&mut input)? {
            let path = read_text(&mut input)?.to_owned();
            resources.directories.insert(path);
        }
        for _ in 0..read_length(&mut input)? {
            let path = read_text(&mut input)?.to_owned();
            let content_type = read_text(&mut input)?.to_owned();
            let mut packed = None;
            let (bytes, static_file, modified) = if let Some(data) = data.as_deref_mut() {
                let length = read_length(&mut input)?;
                let (flag, rest) = input.split_first().context("missing web resource flags")?;
                input = rest;
                ensure!(*flag <= 3, "unknown web resource flags");
                ensure!(
                    resources
                        .files
                        .last_key_value()
                        .is_none_or(|(previous, _)| previous < &path),
                    "web resources must be ordered by path"
                );
                let modified = if *flag & 2 != 0 {
                    let (seconds, rest) = input
                        .split_first_chunk()
                        .context("truncated web resource timestamp")?;
                    input = rest;
                    Some(i64::from_le_bytes(*seconds))
                } else {
                    None
                };
                let static_file = *flag & 1 != 0;
                let bytes = if let Some(key) = key {
                    ensure!(
                        length <= i32::MAX as usize - offset,
                        "oversized web resources"
                    );
                    let digest = if static_file {
                        Some(read_bytes(&mut input, 32)?.try_into().unwrap())
                    } else {
                        None
                    };
                    packed = Some(PackedFile {
                        key,
                        offset,
                        length,
                        digest,
                    });
                    offset += length;
                    &[][..]
                } else {
                    read_bytes(data, length)?
                };
                (bytes, static_file, modified)
            } else {
                (read_field(&mut input)?, true, None)
            };
            let previous = resources.files.insert(
                path,
                File {
                    packed,
                    content_type,
                    bytes: bytes.to_vec(),
                    static_file,
                    modified,
                },
            );
            ensure!(previous.is_none(), "duplicate web resource");
        }
        if data.is_some() && !input.is_empty() {
            for _ in 0..read_length(&mut input)? {
                let path = read_text(&mut input)?;
                ensure!(
                    path != "/"
                        && (resources.files.contains_key(path)
                            || resources.directories.contains(path))
                        && resources.collisions.insert(path.to_owned()),
                    "invalid web resource collision"
                );
            }
        }
        if data.is_some() && !input.is_empty() {
            for _ in 0..read_length(&mut input)? {
                let archive = Arc::<str>::from(read_text(&mut input)?);
                ensure!(
                    crate::java::binary_archive::war_library_name(&archive).is_some(),
                    "invalid web resource archive"
                );
                for _ in 0..read_length(&mut input)? {
                    let path = read_text(&mut input)?;
                    let known = match path.strip_suffix('/') {
                        Some(dir) => {
                            resources.directories.contains(dir)
                                || resources.collisions.contains(dir)
                        }
                        None => resources.files.contains_key(path),
                    };
                    ensure!(
                        known
                            && resources
                                .origins
                                .insert(path.to_owned(), archive.clone())
                                .is_none(),
                        "invalid web resource origin"
                    );
                }
            }
        }
        ensure!(
            input.is_empty(),
            "trailing data in the web resource section"
        );
        Ok(resources)
    }

    pub fn static_file(&self, path: &str) -> Option<&File> {
        self.files.get(path).filter(|file| file.static_file)
    }

    pub fn mime_type(&self, path: &str) -> &str {
        let suffix = extension(path);
        if suffix.is_empty() {
            return "";
        }
        let lowercase;
        let suffix = if suffix.bytes().any(|byte| byte.is_ascii_uppercase()) {
            lowercase = suffix.to_ascii_lowercase();
            lowercase.as_str()
        } else {
            suffix
        };
        if let Some((_, mime)) = self.mime_types.iter().find(|(key, _)| key == suffix) {
            return mime;
        }
        crate::java::mime_types::lookup(suffix, i32::from(self.target.release()))
            .or_else(|| mime_types::web_fallback(suffix))
            .unwrap_or_default()
    }
}

pub fn extension(path: &str) -> &str {
    path.rsplit('/')
        .next()
        .unwrap()
        .rsplit_once('.')
        .map_or("", |(_, suffix)| suffix)
}

fn write_length(output: &mut Vec<u8>, length: usize) -> Result<()> {
    output.extend(u32::try_from(length)?.to_le_bytes());
    Ok(())
}

fn write_field(output: &mut Vec<u8>, bytes: &[u8]) -> Result<()> {
    write_length(output, bytes.len())?;
    output.extend(bytes);
    Ok(())
}

fn read_length(input: &mut &[u8]) -> Result<usize> {
    let (length, rest) = input
        .split_first_chunk()
        .context("truncated web resources")?;
    *input = rest;
    Ok(usize::try_from(u32::from_le_bytes(*length))?)
}

fn read_field<'a>(input: &mut &'a [u8]) -> Result<&'a [u8]> {
    let length = read_length(input)?;
    read_bytes(input, length)
}

fn read_bytes<'a>(input: &mut &'a [u8], length: usize) -> Result<&'a [u8]> {
    let (field, rest) = input
        .split_at_checked(length)
        .context("truncated web resource field")?;
    *input = rest;
    Ok(field)
}

fn read_text<'a>(input: &mut &'a [u8]) -> Result<&'a str> {
    Ok(str::from_utf8(read_field(input)?)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mime_lookup_preserves_target_and_overrides() -> Result<()> {
        let mut web = Resources {
            target: JavaVersion::Java8,
            ..Resources::default()
        };
        web.mime_types
            .push(("css".into(), "application/custom".into()));
        let (index, _) = web.encode_packed(&mut super::super::resources::Builder::default())?;
        let decoded = Resources::decode_index(&index, &[])?;
        assert_eq!(decoded.mime_type("/archive.GZ"), "application/octet-stream");
        assert_eq!(decoded.mime_type("/src/Test.java"), "text/plain");
        assert_eq!(decoded.mime_type("/theme.css"), "application/custom");
        assert_eq!(decoded.mime_type("/main.MJS"), "text/javascript");
        for name in ["readme.md", "notes.MARKDOWN", "doc.mdown"] {
            assert_eq!(decoded.mime_type(name), "text/markdown");
        }
        assert_eq!(decoded.mime_type("site.yaml"), "application/yaml");
        assert_eq!(decoded.mime_type("/dir.js/unknown"), "");
        assert_eq!(
            Resources::default().mime_type("archive.gz"),
            "application/gzip"
        );
        Ok(())
    }

    #[test]
    fn packed_index_and_blocks_match_borrowed_encoding() -> Result<()> {
        use super::super::resources::{Builder, Payload};
        let mut resources = Resources::default();
        let mut expected = Builder::default();
        let mut payload = Payload::default();
        for (i, size) in [0, 37, 4096, 4097, 37].into_iter().enumerate() {
            let path = format!("/file{i}.txt");
            let bytes = vec![42; size];
            payload.resource(&mut expected, &path, &bytes)?;
            resources.files.insert(
                path,
                File {
                    packed: None,
                    bytes,
                    content_type: "text/plain".into(),
                    static_file: i != 2,
                    modified: Some(1234),
                },
            );
        }
        let expected_key = payload.finish(&mut expected)?;
        let mut actual = Builder::default();
        let (index, key) = resources.encode_packed(&mut actual)?;
        assert_eq!(key, expected_key);
        assert_eq!(actual.finish()?, expected.finish()?);
        let decoded = Resources::decode_index(&index, &[])?;
        assert_eq!(decoded.files["/file2.txt"].len(), 4096);
        assert!(!decoded.files["/file2.txt"].static_file);
        assert_eq!(
            decoded.files["/file3.txt"].digest()?,
            unjw_crypto::sha256(&[42; 4097])?
        );
        Ok(())
    }

    #[test]
    fn mixes_entries_with_and_without_timestamps_in_the_same_payload() {
        let files = [
            ("/legacy.txt", b"old", None),
            ("/updated.txt", b"new", Some(1_704_067_200)),
            ("/wrapped.txt", b"war", None),
        ];
        let mut resources = Resources::default();
        for (path, bytes, modified) in files {
            resources.files.insert(
                path.into(),
                File {
                    packed: None,
                    content_type: "text/plain".into(),
                    bytes: bytes.to_vec(),
                    static_file: true,
                    modified,
                },
            );
        }
        let (table, bytes) = resources.encode(0).unwrap();
        let mut data = wasm_encoder::DataSection::new();
        data.passive(bytes);
        let mut module = wasm_encoder::Module::new();
        module.section(&data);
        let resources = Resources::decode(&table, &module.finish()).unwrap();
        for (path, bytes, modified) in files {
            let file = resources.static_file(path).unwrap();
            assert_eq!(&file.bytes, bytes);
            assert_eq!(file.modified, modified);
        }
    }
}
