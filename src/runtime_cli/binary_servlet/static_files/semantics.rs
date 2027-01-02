//! HTTP preconditions and byte-range selection for embedded representations.

use std::{
    fmt::Write,
    ops::Range,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use hyper::{
    Method, StatusCode,
    header::{self, HeaderMap},
};
use unjw::wasm::archive_runtime::web::File;
use crate::runtime_cli::entropy::rand_bytes;

const MAX_RANGES: usize = 16;

#[derive(Clone)]
pub(in crate::runtime_cli::binary_servlet) struct Validators {
    etag: String,
    modified: Option<u64>,
}

impl Validators {
    pub fn new(file: &File) -> std::io::Result<Self> {
        let hash = file.digest()?;
        let mut etag = String::from("\"");
        for byte in hash {
            write!(etag, "{byte:02x}").unwrap();
        }
        etag.push('"');
        Ok(Self {
            etag,
            modified: file
                .modified
                .and_then(|seconds| u64::try_from(seconds).ok()),
        })
    }

    pub(super) fn etag(&self) -> &str {
        &self.etag
    }

    pub(super) fn modified_seconds(&self) -> Option<u64> {
        self.modified
    }

    pub(super) fn modified(&self) -> Option<SystemTime> {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
        // Last-Modified must not be later than the date of the response.
        UNIX_EPOCH.checked_add(Duration::from_secs(self.modified?.min(now)))
    }
}

pub(super) enum Part {
    File(Range<usize>),
    Framing(Vec<u8>),
}

impl Part {
    pub(super) fn len(&self) -> usize {
        match self {
            Self::File(range) => range.len(),
            Self::Framing(bytes) => bytes.len(),
        }
    }
}

pub(super) struct Plan {
    /// A status override. Full responses preserve the current dispatch status.
    pub status: Option<StatusCode>,
    pub headers: Vec<(&'static str, String)>,
    pub multipart_type: Option<String>,
    pub parts: Vec<Part>,
}

impl Plan {
    pub fn full(length: usize) -> Self {
        Self {
            status: None,
            headers: Vec::new(),
            multipart_type: None,
            parts: vec![Part::File(0..length)],
        }
    }

    pub fn select(
        file: &File,
        validators: &Validators,
        method: &Method,
        request: &HeaderMap,
        byte_output: bool,
    ) -> wasmtime::Result<Self> {
        Self::select_metadata(
            file.len(),
            &file.content_type,
            validators,
            method,
            request,
            byte_output,
        )
    }

    pub fn select_metadata(
        length: usize,
        content_type: &str,
        validators: &Validators,
        method: &Method,
        request: &HeaderMap,
        byte_output: bool,
    ) -> wasmtime::Result<Self> {
        let mut plan = Self::full(length);
        let modified = validators.modified();
        if byte_output {
            plan.headers.push(("Accept-Ranges", "bytes".to_owned()));
        }
        plan.headers.push(("ETag", validators.etag.clone()));
        if let Some(date) = modified {
            plan.headers
                .push(("Last-Modified", httpdate::fmt_http_date(date)));
        }
        if let Some(status) = precondition(request, method, &validators.etag, modified) {
            plan.status = Some(status);
            plan.parts.clear();
            return Ok(plan);
        }
        if method != Method::GET || !byte_output || length == 0 {
            return Ok(plan);
        }
        let if_range = request.get_all(header::IF_RANGE);
        let mut values = if_range.iter();
        // ZIP timestamps may be preserved across redeployments. Only an
        // entity tag can establish that the archive representation is unchanged.
        if let Some(value) = values.next()
            && (value.as_bytes().trim_ascii() != validators.etag.as_bytes()
                || values.next().is_some())
        {
            return Ok(plan);
        }
        let Some(ranges) = requested_ranges(request, length) else {
            return Ok(plan);
        };
        if ranges.is_empty() {
            plan.status = Some(StatusCode::RANGE_NOT_SATISFIABLE);
            plan.headers
                .push(("Content-Range", format!("bytes */{length}")));
            plan.parts.clear();
        } else {
            plan.status = Some(StatusCode::PARTIAL_CONTENT);
            plan.parts.clear();
            if ranges.len() == 1 {
                let range = ranges.into_iter().next().unwrap();
                plan.headers
                    .push(("Content-Range", content_range(&range, length)));
                plan.parts.push(Part::File(range));
            } else {
                plan.multipart(ranges, content_type, length)?;
            }
        }
        Ok(plan)
    }

    fn multipart(
        &mut self,
        ranges: Vec<Range<usize>>,
        content_type: &str,
        length: usize,
    ) -> wasmtime::Result<()> {
        let mut random = [0; 16];
        rand_bytes(&mut random).map_err(|error| {
            wasmtime::Error::new(error).context("could not generate a MIME boundary")
        })?;
        let mut boundary = String::new();
        for byte in random {
            write!(boundary, "{byte:02x}").unwrap();
        }
        self.multipart_type = Some(format!("multipart/byteranges; boundary={boundary}"));
        for range in ranges {
            let mut prefix = format!("--{boundary}\r\n");
            if !content_type.is_empty() && header::HeaderValue::from_str(content_type).is_ok() {
                write!(prefix, "Content-Type: {content_type}\r\n").unwrap();
            }
            write!(
                prefix,
                "Content-Range: {}\r\n\r\n",
                content_range(&range, length)
            )
            .unwrap();
            self.parts.push(Part::Framing(prefix.into_bytes()));
            self.parts.push(Part::File(range));
            self.parts.push(Part::Framing(b"\r\n".to_vec()));
        }
        self.parts
            .push(Part::Framing(format!("--{boundary}--\r\n").into_bytes()));
        Ok(())
    }

    pub fn len(&self) -> usize {
        self.parts.iter().map(Part::len).sum()
    }

    pub fn has_representation(&self) -> bool {
        !self.parts.is_empty()
    }
}

fn content_range(range: &Range<usize>, length: usize) -> String {
    format!("bytes {}-{}/{length}", range.start, range.end - 1)
}

fn precondition(
    headers: &HeaderMap,
    method: &Method,
    etag: &str,
    modified: Option<SystemTime>,
) -> Option<StatusCode> {
    if headers.contains_key(header::IF_MATCH) {
        if !tags_match(headers, header::IF_MATCH, etag, false) {
            return Some(StatusCode::PRECONDITION_FAILED);
        }
    } else if modified
        .zip(date(headers, header::IF_UNMODIFIED_SINCE))
        .is_some_and(|(modified, limit)| modified > limit)
    {
        return Some(StatusCode::PRECONDITION_FAILED);
    }

    let retrieval = matches!(*method, Method::GET | Method::HEAD);
    if headers.contains_key(header::IF_NONE_MATCH) {
        return tags_match(headers, header::IF_NONE_MATCH, etag, true).then_some(if retrieval {
            StatusCode::NOT_MODIFIED
        } else {
            StatusCode::PRECONDITION_FAILED
        });
    }
    (retrieval
        && modified
            .zip(date(headers, header::IF_MODIFIED_SINCE))
            .is_some_and(|(modified, limit)| modified <= limit))
    .then_some(StatusCode::NOT_MODIFIED)
}

fn date(headers: &HeaderMap, name: header::HeaderName) -> Option<SystemTime> {
    let get_all = headers.get_all(name);
    let mut values = get_all.iter();
    let value = values.next()?.to_str().ok()?;
    if values.next().is_some() {
        return None;
    }
    httpdate::parse_http_date(value).ok()
}

fn tags_match(headers: &HeaderMap, name: header::HeaderName, etag: &str, weak: bool) -> bool {
    let get_all = headers.get_all(name);
    let mut values = get_all.iter();
    if values
        .next()
        .is_some_and(|value| value.as_bytes().trim_ascii() == b"*")
    {
        return values.next().is_none();
    }
    let mut matched = false;
    for value in get_all.iter() {
        let mut input = value.as_bytes().trim_ascii();
        while !input.is_empty() {
            if let Some(rest) = input.strip_prefix(b",") {
                input = rest.trim_ascii_start();
                continue;
            }
            let weak_tag = input.starts_with(b"W/");
            let tag = input.strip_prefix(b"W/").unwrap_or(input);
            let Some(quoted) = tag.strip_prefix(b"\"") else {
                return false;
            };
            let Some(end) = quoted.iter().position(|&byte| byte == b'"') else {
                return false;
            };
            if quoted[..end]
                .iter()
                .any(|&byte| byte <= b' ' || byte == 0x7f)
            {
                return false;
            }
            matched |= (!weak_tag || weak) && &tag[..end + 2] == etag.as_bytes();
            let rest = tag[end + 2..].trim_ascii_start();
            if rest.is_empty() {
                break;
            }
            let Some(rest) = rest.strip_prefix(b",") else {
                return false;
            };
            input = rest.trim_ascii_start();
        }
    }
    matched
}

fn requested_ranges(headers: &HeaderMap, length: usize) -> Option<Vec<Range<usize>>> {
    let ranges = headers.get_all(header::RANGE);
    let mut values = ranges.iter();
    let (unit, list) = values.next()?.to_str().ok()?.split_once('=')?;
    if values.next().is_some() || !unit.eq_ignore_ascii_case("bytes") {
        return None;
    }
    let mut ranges = Vec::new();
    let mut count = 0;
    for item in list
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
    {
        count += 1;
        if count > MAX_RANGES {
            return None;
        }
        let (first, last) = item.split_once('-')?;
        let (start, end) = if first.is_empty() {
            (length.saturating_sub(decimal(last)?), length)
        } else {
            let start = decimal(first)?;
            let end = if last.is_empty() {
                usize::MAX
            } else {
                decimal(last)?
            };
            if end < start {
                return None;
            }
            (start, length.min(end.saturating_add(1)))
        };
        if start < end {
            ranges.push((count, start..end));
        }
    }
    if count == 0 {
        return None;
    }
    // Combine overlaps to avoid retransmitting bytes. Emit the remaining
    // parts in the order of their first appearance in the request.
    ranges.sort_unstable_by_key(|(_, range)| range.start);
    let mut merged: Vec<(usize, Range<usize>)> = Vec::with_capacity(ranges.len());
    for (position, range) in ranges {
        if let Some((index, previous)) = merged.last_mut()
            && range.start <= previous.end
        {
            *index = (*index).min(position);
            previous.end = previous.end.max(range.end);
        } else {
            merged.push((position, range));
        }
    }
    merged.sort_unstable_by_key(|(position, _)| *position);
    Some(merged.into_iter().map(|(_, range)| range).collect())
}

fn decimal(value: &str) -> Option<usize> {
    if value.is_empty() {
        return None;
    }
    value.bytes().try_fold(0_usize, |result, digit| {
        digit.is_ascii_digit().then(|| {
            result
                .saturating_mul(10)
                .saturating_add(usize::from(digit - b'0'))
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file() -> File {
        File {
            packed: None,
            content_type: "text/plain".into(),
            bytes: b"0123456789".to_vec(),
            static_file: true,
            modified: Some(784_111_777),
        }
    }

    #[test]
    fn evaluates_preconditions_before_ranges() {
        let file = file();
        let validators = Validators::new(&file).unwrap();
        let mut request = HeaderMap::new();
        request.insert(header::RANGE, "bytes=0-1".parse().unwrap());
        request.insert(header::IF_MATCH, "\"other\"".parse().unwrap());
        request.insert(header::IF_NONE_MATCH, "*".parse().unwrap());
        let plan = Plan::select(&file, &validators, &Method::GET, &request, true).unwrap();
        assert_eq!(plan.status, Some(StatusCode::PRECONDITION_FAILED));
        assert!(!plan.has_representation());

        request.insert(header::IF_MATCH, validators.etag.parse().unwrap());
        request.insert(
            header::IF_UNMODIFIED_SINCE,
            "Sat, 29 Oct 1994 00:00:00 GMT".parse().unwrap(),
        );
        request.insert(
            header::IF_NONE_MATCH,
            format!("W/{}", validators.etag).parse().unwrap(),
        );
        let plan = Plan::select(&file, &validators, &Method::GET, &request, true).unwrap();
        assert_eq!(plan.status, Some(StatusCode::NOT_MODIFIED));
        let plan = Plan::select(&file, &validators, &Method::POST, &request, true).unwrap();
        assert_eq!(plan.status, Some(StatusCode::PRECONDITION_FAILED));
    }

    #[test]
    fn selects_bounded_ranges_and_preserves_multipart_order() {
        let file = file();
        let validators = Validators::new(&file).unwrap();
        let mut request = HeaderMap::new();
        for (value, status, length) in [
            ("bytes=-3", Some(StatusCode::PARTIAL_CONTENT), 3),
            (
                "bytes=4-9999999999999999999999999999999",
                Some(StatusCode::PARTIAL_CONTENT),
                6,
            ),
            (
                "bytes=9999999999999999999999999999999-",
                Some(StatusCode::RANGE_NOT_SATISFIABLE),
                0,
            ),
            ("items=0-1", None, 10),
            ("bytes=3-2", None, 10),
            ("bytes=5-9,7-8", Some(StatusCode::PARTIAL_CONTENT), 5),
        ] {
            request.insert(header::RANGE, value.parse().unwrap());
            let plan = Plan::select(&file, &validators, &Method::GET, &request, true).unwrap();
            assert_eq!((plan.status, plan.len()), (status, length), "{value}");
        }
        request.insert(header::RANGE, "bytes=7-8,0-1,20-30".parse().unwrap());
        let plan = Plan::select(&file, &validators, &Method::GET, &request, true).unwrap();
        let parts = plan
            .parts
            .iter()
            .filter_map(|part| match part {
                Part::File(range) => Some(range.clone()),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(parts, [7..9, 0..2]);
        assert!(
            plan.multipart_type
                .unwrap()
                .starts_with("multipart/byteranges; boundary=")
        );
    }

    #[test]
    fn requires_a_strong_validator_to_resume_a_download() {
        let file = file();
        let validators = Validators::new(&file).unwrap();
        let mut request = HeaderMap::new();
        request.insert(header::RANGE, "bytes=2-4".parse().unwrap());
        for (value, status) in [
            (validators.etag.clone(), Some(StatusCode::PARTIAL_CONTENT)),
            (format!("W/{}", validators.etag), None),
            ("Sun, 06 Nov 1994 08:49:37 GMT".to_owned(), None),
        ] {
            request.insert(header::IF_RANGE, value.parse().unwrap());
            let plan = Plan::select(&file, &validators, &Method::GET, &request, true).unwrap();
            assert_eq!(plan.status, status);
        }
        let plan = Plan::select(&file, &validators, &Method::HEAD, &request, true).unwrap();
        assert_eq!(plan.len(), 10);
    }
}
