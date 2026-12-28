//! Streaming multipart framing and storage. Only unfinished boundaries and headers are buffered.

use std::{
    fs::File,
    io::{self, Read, Seek, Write},
};

use hyper::body::Bytes;
use indexmap::IndexMap;
use memchr::memmem::Finder;

use super::Failure;
use unjw::wasm::archive_runtime::MultipartConfig;

const HEADER_LIMIT: usize = 512;
const PART_LIMIT: usize = 50;

pub(super) struct Field {
    pub name: String,
    pub filename: Option<String>,
    pub headers: IndexMap<String, Vec<String>>,
    pub content: Content,
}

pub(super) enum Content {
    Memory(Vec<u8>),
    File(File, u64),
    Deleted,
}

impl Content {
    pub fn len(&self) -> u64 {
        match self {
            Self::Memory(bytes) => bytes.len() as u64,
            Self::File(_, length) => *length,
            Self::Deleted => 0,
        }
    }

    fn append(
        &mut self,
        data: &[u8],
        config: &MultipartConfig,
        spill: &impl Fn() -> io::Result<File>,
    ) -> Result<(), Failure> {
        let size = self.len() + data.len() as u64;
        if config.max_file_size >= 0 && size > config.max_file_size as u64 {
            return Err(Failure::Limit);
        }
        if let Self::Memory(bytes) = self {
            if size <= config.file_size_threshold as u64 {
                bytes.extend_from_slice(data);
                return Ok(());
            }
            let mut file = spill()?;
            file.write_all(bytes)?;
            *self = Self::File(file, bytes.len() as u64);
        }
        if let Self::File(file, length) = self {
            file.write_all(data)?;
            *length = size;
        }
        Ok(())
    }

    pub fn read_at(&mut self, offset: u64, target: &mut [u8]) -> io::Result<usize> {
        match self {
            Self::Memory(bytes) => {
                let offset = usize::try_from(offset)
                    .unwrap_or(usize::MAX)
                    .min(bytes.len());
                (&bytes[offset..]).read(target)
            }
            Self::File(file, _) => {
                file.seek(io::SeekFrom::Start(offset))?;
                file.read(target)
            }
            Self::Deleted => Err(io::ErrorKind::NotFound.into()),
        }
    }
}

pub(super) fn read(
    boundary: &[u8],
    config: &MultipartConfig,
    spill: impl Fn() -> io::Result<File>,
    mut chunk: impl FnMut() -> Result<Bytes, Failure>,
) -> Result<Vec<Field>, Failure> {
    let mut framing = Framing::new(boundary, config.max_request_size);
    let mut fields = Vec::new();
    if !framing.boundary(&mut chunk, |_| Ok(()))? {
        loop {
            if fields.len() == PART_LIMIT {
                return Err(Failure::Limit);
            }
            let mut part = framing.headers(&mut chunk)?;
            let finished =
                framing.boundary(&mut chunk, |data| part.content.append(data, config, &spill))?;
            fields.push(part);
            if finished {
                break;
            }
        }
    }
    // The epilogue is part of the request size, and consuming it leaves the
    // original ServletInputStream at EOF.
    while !framing.eof {
        framing.bytes.clear();
        framing.start = 0;
        framing.fill(&mut chunk)?;
    }
    Ok(fields)
}

struct Framing {
    boundary: Finder<'static>,
    bytes: Vec<u8>,
    start: usize,
    size: u64,
    max: i64,
    eof: bool,
}

impl Framing {
    fn new(boundary: &[u8], max: i64) -> Self {
        let mut delimiter = b"\r\n--".to_vec();
        delimiter.extend_from_slice(boundary);
        Self {
            boundary: Finder::new(&delimiter).into_owned(),
            bytes: b"\r\n".to_vec(),
            start: 0,
            size: 0,
            max,
            eof: false,
        }
    }

    fn remaining(&self) -> &[u8] {
        &self.bytes[self.start..]
    }

    fn fill(&mut self, chunk: &mut impl FnMut() -> Result<Bytes, Failure>) -> Result<(), Failure> {
        if self.eof {
            return Ok(());
        }
        let data = chunk()?;
        self.eof = data.is_empty();
        self.size = self
            .size
            .checked_add(data.len() as u64)
            .ok_or(Failure::Limit)?;
        if self.max >= 0 && self.size > self.max as u64 {
            return Err(Failure::Limit);
        }
        if self.start != 0 {
            self.bytes.drain(..self.start);
            self.start = 0;
        }
        self.bytes.extend_from_slice(&data);
        Ok(())
    }

    fn boundary(
        &mut self,
        chunk: &mut impl FnMut() -> Result<Bytes, Failure>,
        mut data: impl FnMut(&[u8]) -> Result<(), Failure>,
    ) -> Result<bool, Failure> {
        let width = self.boundary.needle().len();
        loop {
            if let Some(at) = self.boundary.find(self.remaining()) {
                data(&self.remaining()[..at])?;
                self.start += at;
                if let Some((end, closing)) = self.suffix(width, chunk)? {
                    self.start += end;
                    return Ok(closing);
                }
                // A boundary prefix by itself is ordinary part data.
                data(&self.remaining()[..1])?;
                self.start += 1;
            } else {
                if self.eof {
                    return Err(Failure::Io);
                }
                let complete = self.remaining().len().saturating_sub(width - 1);
                data(&self.remaining()[..complete])?;
                self.start += complete;
                self.fill(chunk)?;
            }
        }
    }

    fn suffix(
        &mut self,
        width: usize,
        chunk: &mut impl FnMut() -> Result<Bytes, Failure>,
    ) -> Result<Option<(usize, bool)>, Failure> {
        while self.remaining().len() < width + 2 && !self.eof {
            self.fill(chunk)?;
        }
        let closing = self.remaining()[width..].starts_with(b"--");
        let mut end = width + usize::from(closing) * 2;
        loop {
            while matches!(self.remaining().get(end), Some(b' ' | b'\t')) {
                end += 1;
                if end - width > HEADER_LIMIT {
                    return Err(Failure::Limit);
                }
            }
            let rest = &self.remaining()[end..];
            if rest.starts_with(b"\r\n") {
                return Ok(Some((end + 2, closing)));
            }
            if self.eof {
                return Ok((closing && rest.is_empty()).then_some((end, true)));
            }
            if !rest.is_empty() && rest != b"\r" {
                return Ok(None);
            }
            self.fill(chunk)?;
        }
    }

    fn headers(
        &mut self,
        chunk: &mut impl FnMut() -> Result<Bytes, Failure>,
    ) -> Result<Field, Failure> {
        loop {
            if let Some(end) = memchr::memmem::find(self.remaining(), b"\r\n\r\n") {
                if end + 4 > HEADER_LIMIT {
                    return Err(Failure::Limit);
                }
                let part = parse_headers(&self.remaining()[..end + 4])?;
                self.start += end + 4;
                return Ok(part);
            }
            if self.remaining().len() >= HEADER_LIMIT {
                return Err(Failure::Limit);
            }
            if self.eof {
                return Err(Failure::Io);
            }
            self.fill(chunk)?;
        }
    }
}

fn parse_headers(bytes: &[u8]) -> Result<Field, Failure> {
    let mut headers = [httparse::EMPTY_HEADER; HEADER_LIMIT / 3];
    let httparse::Status::Complete((_, headers)) =
        httparse::parse_headers(bytes, &mut headers).map_err(|_| Failure::Invalid)?
    else {
        return Err(Failure::Invalid);
    };
    let mut result = IndexMap::<String, Vec<String>>::new();
    for header in headers {
        let value = match std::str::from_utf8(header.value) {
            Ok(value) => value.to_owned(),
            Err(_) => header.value.iter().copied().map(char::from).collect(),
        };
        result
            .entry(header.name.to_ascii_lowercase())
            .or_default()
            .push(value);
    }
    let disposition = result
        .get("content-disposition")
        .and_then(|values| values.first())
        .ok_or(Failure::Invalid)?;
    let (kind, params) = media_parameters(disposition)?;
    if !kind.eq_ignore_ascii_case("form-data") {
        return Err(Failure::Invalid);
    }
    let lookup = |key: &str| {
        params
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(key))
            .map(|(_, value)| value.clone())
    };
    Ok(Field {
        name: lookup("name").ok_or(Failure::Invalid)?,
        filename: lookup("filename"),
        headers: result,
        content: Content::Memory(Vec::new()),
    })
}

pub(super) fn media_parameters(value: &str) -> Result<(&str, Vec<(&str, String)>), Failure> {
    let (kind, mut remaining) = value.split_once(';').unwrap_or((value, ""));
    let mut params = Vec::new();
    while !remaining.trim().is_empty() {
        let eq = remaining.find('=').ok_or(Failure::Invalid)?;
        let name = remaining[..eq].trim();
        if name.is_empty()
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        {
            return Err(Failure::Invalid);
        }
        let value = remaining[eq + 1..].trim_start();
        let (decoded, rest) = if let Some(quoted) = value.strip_prefix('"') {
            let mut decoded = String::new();
            let mut chars = quoted.chars();
            loop {
                match chars.next().ok_or(Failure::Invalid)? {
                    '"' => break,
                    '\\' => decoded.push(chars.next().ok_or(Failure::Invalid)?),
                    ch => decoded.push(ch),
                }
            }
            (decoded, chars.as_str())
        } else {
            let end = value.find(';').unwrap_or(value.len());
            (value[..end].trim_end().to_owned(), &value[end..])
        };
        params.push((name, decoded));
        let rest = rest.trim_start();
        remaining = if rest.is_empty() {
            ""
        } else {
            rest.strip_prefix(';').ok_or(Failure::Invalid)?
        };
    }
    Ok((kind.trim(), params))
}

pub(super) fn valid_boundary(boundary: &str) -> bool {
    (1..=70).contains(&boundary.len())
        && !boundary.ends_with(' ')
        && boundary
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"'()+_,-./:=? ".contains(&byte))
}

// REST clients already own their response bytes. Reuse the framing and
// header checks without creating files in the Servlet upload directory.
pub(in crate::runtime_cli) fn form_boundary(media: &str) -> Option<Option<String>> {
    let (ty, params) = media_parameters(media).ok()?;
    if !ty.eq_ignore_ascii_case("multipart/form-data") {
        return None;
    }
    let mut found = None;
    for (_, value) in params
        .into_iter()
        .filter(|(key, _)| key.eq_ignore_ascii_case("boundary"))
    {
        if found.is_some() || !valid_boundary(&value) {
            return None;
        }
        found = Some(value);
    }
    Some(found)
}

pub(in crate::runtime_cli) struct MemoryPart {
    pub name: String,
    pub filename: Option<String>,
    pub headers: IndexMap<String, Vec<String>>,
    pub body: Vec<u8>,
}

pub(in crate::runtime_cli) fn read_memory(
    boundary: &str,
    mut input: &[u8],
) -> Option<Vec<MemoryPart>> {
    let config = MultipartConfig {
        file_size_threshold: i32::MAX,
        ..Default::default()
    };
    let fields = read(
        boundary.as_bytes(),
        &config,
        || Err(io::Error::other("REST multipart spill disabled")),
        || {
            let n = input.len().min(32768);
            let chunk = Bytes::copy_from_slice(&input[..n]);
            input = &input[n..];
            Ok(chunk)
        },
    )
    .ok()?;
    fields
        .into_iter()
        .map(|field| {
            let Content::Memory(body) = field.content else {
                return None;
            };
            Some(MemoryPart {
                name: field.name,
                filename: field.filename,
                headers: field.headers,
                body,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FORM: &[u8] = b"preamble\r\n--Boundary\r\nContent-Disposition: form-data; name=\"text\"\r\n\r\nok\r\n--Boundary\r\nContent-Disposition: FORM-DATA; name=\"file\"; filename=\"a;b.bin\"\r\nX-Test: first\r\nx-test: second\r\n\r\nbinary\0\r\n--BoundaryXYZ\r\nend\r\n--Boundary--\r\nepilogue";
    const CONTENT: &[u8] = b"binary\0\r\n--BoundaryXYZ\r\nend";

    fn parse(
        input: &[u8],
        config: &MultipartConfig,
        chunk_size: usize,
    ) -> Result<Vec<Field>, Failure> {
        let mut chunks = input.chunks(chunk_size);
        read(b"Boundary", config, tempfile::tempfile, || {
            Ok(chunks
                .next()
                .map(Bytes::copy_from_slice)
                .unwrap_or_default())
        })
    }

    #[test]
    fn split_frames_preserve_binary_payloads_and_only_spill_above_the_threshold() {
        let config = MultipartConfig {
            file_size_threshold: 2,
            ..MultipartConfig::default()
        };
        for width in 1..=FORM.len() {
            let mut parts = parse(FORM, &config, width).unwrap();
            assert_eq!(parts.len(), 2);
            let field = &parts[0];
            assert_eq!(field.name, "text");
            assert!(matches!(&field.content, Content::Memory(bytes) if bytes == b"ok"));
            let file = &mut parts[1];
            assert_eq!(file.filename.as_deref(), Some("a;b.bin"));
            assert_eq!(file.headers["x-test"], ["first", "second"]);
            assert!(
                matches!(file.content, Content::File(_, length) if length == CONTENT.len() as u64)
            );
            let mut actual = [0; CONTENT.len()];
            assert_eq!(file.content.read_at(0, &mut actual).unwrap(), CONTENT.len());
            assert_eq!(&actual, CONTENT);
        }
    }

    #[test]
    fn limits_and_truncated_requests_fail_with_no_parts() {
        let mut config = MultipartConfig {
            max_request_size: FORM.len() as i64,
            ..MultipartConfig::default()
        };
        assert!(parse(FORM, &config, 8).is_ok());
        config.max_request_size -= 1;
        assert!(matches!(parse(FORM, &config, 8), Err(Failure::Limit)));
        config.max_request_size = -1;
        config.max_file_size = CONTENT.len() as i64 - 1;
        assert!(matches!(parse(FORM, &config, 1), Err(Failure::Limit)));
        config.max_file_size = -1;
        assert!(matches!(
            parse(&FORM[..FORM.len() - 18], &config, 4),
            Err(Failure::Io)
        ));
    }
}
