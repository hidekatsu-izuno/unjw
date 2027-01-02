//! Lock-free host fast path for embedded static Servlet resources.

use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use bytes::BytesMut;
use http_body_util::{BodyExt, Full};
use hyper::{
    Method, Request, Response, StatusCode,
    body::Bytes,
    header::{self, HeaderMap, HeaderName, HeaderValue},
};
use unjw::wasm::archive_runtime::{self as abi, web};
use wasmtime_wasi_http::WasiBody;

use super::semantics::{Part, Plan, Validators};
use crate::runtime_cli::binary_servlet::{Host, cookies, session_urls::UrlTracking};

const MAX_FAST_FILE_BYTES: usize = 1024 * 1024;
const MAX_FAST_TOTAL_BYTES: usize = 32 * 1024 * 1024;

pub(in crate::runtime_cli) struct StaticFastPath {
    assets: HashMap<String, Arc<StaticAsset>>,
    session_cookie: Option<String>,
    session_url: Option<UrlTracking>,
    active_sessions: Arc<AtomicUsize>,
}

struct StaticAsset {
    bytes: Bytes,
    headers: HeaderMap,
    content_type_str: String,
    validators: Validators,
    future_modified: bool,
}

impl StaticFastPath {
    pub(in crate::runtime_cli::binary_servlet) fn from_host(host: &mut Host) -> Option<Self> {
        if host.routing.has_request_listeners() {
            return None;
        }
        let startup_now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()
            .map(|d| d.as_secs())
            .unwrap_or(0);

        struct Candidate {
            path: String,
            len: usize,
            content_type: String,
            validators: Validators,
        }

        let mut candidates = Vec::new();
        let mut total_bytes = 0usize;
        {
            let web = host.routing.web.as_ref()?;
            for (path, file) in &web.files {
                if !file.static_file {
                    continue;
                }
                let len = file.len();
                if len > MAX_FAST_FILE_BYTES || total_bytes.saturating_add(len) > MAX_FAST_TOTAL_BYTES
                {
                    continue;
                }
                let Some((servlet, _, mapped)) = host.routing.select(path, abi::DISPATCH_REQUEST)
                else {
                    continue;
                };
                if servlet != web::DEFAULT_SERVLET || mapped.as_ref() != path.as_str() {
                    continue;
                }
                if !host
                    .routing
                    .filters(web::DEFAULT_SERVLET, Some(path), abi::DISPATCH_REQUEST)
                    .is_empty()
                {
                    continue;
                }
                if !host.routing.security.is_open_for(path, path) {
                    continue;
                }
                let validators = host
                    .resources
                    .id(path)
                    .and_then(|id| host.resources.static_metadata(id))
                    .map(|(_, v)| Ok(v.clone()))
                    .unwrap_or_else(|| Validators::new(file)).ok()?;
                total_bytes += len;
                candidates.push(Candidate {
                    path: path.clone(),
                    len,
                    content_type: file.content_type.clone(),
                    validators,
                });
            }
        }

        if candidates.is_empty() {
            return None;
        }

        let mut assets = HashMap::with_capacity(candidates.len());
        for candidate in candidates {
            let bytes = {
                let Host {
                    archive, routing, ..
                } = host;
                let file = routing.web.as_ref()?.static_file(&candidate.path)?;
                file.range(archive.resources(), 0..candidate.len).ok()?
            };
            let etag = HeaderValue::from_str(candidate.validators.etag()).ok()?;
            let content_type = (!candidate.content_type.is_empty())
                .then(|| HeaderValue::from_str(&candidate.content_type).ok())
                .flatten();
            let modified_secs = candidate.validators.modified_seconds();
            let future_modified = modified_secs.is_some_and(|secs| secs > startup_now);
            let last_modified = if !future_modified {
                modified_secs
                    .and_then(|secs| UNIX_EPOCH.checked_add(Duration::from_secs(secs)))
                    .and_then(|date| HeaderValue::from_str(&httpdate::fmt_http_date(date)).ok())
            } else {
                None
            };
            // Immutable representation metadata is shared by GET and HEAD.
            // A future timestamp still needs a fresh check at request time.
            let mut headers = HeaderMap::with_capacity(5);
            headers.insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
            headers.insert(header::ETAG, etag);
            if let Some(value) = last_modified {
                headers.insert(header::LAST_MODIFIED, value);
            }
            if let Some(value) = content_type {
                headers.insert(header::CONTENT_TYPE, value);
            }
            headers.insert(header::CONTENT_LENGTH, HeaderValue::from(bytes.len()));
            assets.insert(
                candidate.path,
                Arc::new(StaticAsset {
                    bytes,
                    headers,
                    content_type_str: candidate.content_type,
                    validators: candidate.validators,
                    future_modified,
                }),
            );
        }

        // Also map eligible welcome-file directory paths (e.g. "/" -> "/index.html").
        if let Some(web) = host.routing.web.as_ref() {
            let mut dir_aliases = Vec::new();
            let dirs = std::iter::once("/".to_owned()).chain(
                web.directories
                    .iter()
                    .map(|dir| format!("{}/", dir.trim_end_matches('/'))),
            );
            for dir_slash in dirs {
                let Some((servlet, _, mapped)) =
                    host.routing.select(&dir_slash, abi::DISPATCH_REQUEST)
                else {
                    continue;
                };
                if servlet != web::DEFAULT_SERVLET || mapped.as_ref() == dir_slash.as_str() {
                    continue;
                }
                let Some(asset) = assets.get(mapped.as_ref()).cloned() else {
                    continue;
                };
                if !host
                    .routing
                    .filters(
                        web::DEFAULT_SERVLET,
                        Some(mapped.as_ref()),
                        abi::DISPATCH_REQUEST,
                    )
                    .is_empty()
                {
                    continue;
                }
                if !host.routing.security.is_open_for(&dir_slash, mapped.as_ref()) {
                    continue;
                }
                dir_aliases.push((dir_slash, asset));
            }
            for (dir_slash, asset) in dir_aliases {
                assets.insert(dir_slash, asset);
            }
        }

        if assets.is_empty() {
            return None;
        }

        Some(Self {
            assets,
            session_cookie: host.sessions.cookie_name().map(str::to_owned),
            session_url: host.sessions.url_tracking_clone(),
            active_sessions: host.sessions.active_count(),
        })
    }

    pub(in crate::runtime_cli) fn try_serve<B>(
        &self,
        request: &Request<B>,
        rel_path: &str,
    ) -> Option<std::io::Result<Response<WasiBody>>> {
        let method = request.method();
        if !matches!(*method, Method::GET | Method::HEAD) {
            return None;
        }
        let headers = request.headers();
        if headers.contains_key(header::UPGRADE) {
            return None;
        }
        let raw = request.uri().path();
        let asset = self.assets.get(rel_path)?;
        if self.active_sessions.load(Ordering::Relaxed) > 0 && self.has_session_id(headers, raw) {
            return None;
        }
        self.build_response(asset, method, headers).map(Ok)
    }

    fn has_session_id(&self, headers: &HeaderMap, raw_path: &str) -> bool {
        if let Some(cookie_name) = self.session_cookie.as_deref()
            && headers.contains_key(header::COOKIE)
            && cookies::request_pairs(headers).any(|(name, _)| name == cookie_name)
        {
            return true;
        }
        self.session_url
            .as_ref()
            .is_some_and(|urls| urls.requested_id(raw_path).is_some())
    }

    fn build_response(
        &self,
        asset: &StaticAsset,
        method: &Method,
        request_headers: &HeaderMap,
    ) -> Option<Response<WasiBody>> {
        let head = *method == Method::HEAD;
        let conditional_or_range = request_headers.contains_key(header::IF_MATCH)
            || request_headers.contains_key(header::IF_UNMODIFIED_SINCE)
            || request_headers.contains_key(header::IF_NONE_MATCH)
            || request_headers.contains_key(header::IF_MODIFIED_SINCE)
            || request_headers.contains_key(header::RANGE);

        if !conditional_or_range {
            let body_bytes = if head || asset.bytes.is_empty() {
                Bytes::new()
            } else {
                asset.bytes.clone()
            };
            let body = Full::new(body_bytes)
                .map_err(|never| match never {})
                .boxed_unsync();
            let mut response = Response::new(body);
            let out = response.headers_mut();
            *out = asset.headers.clone();
            if asset.future_modified
                && let Some(date) = asset.validators.modified()
                && let Ok(val) = HeaderValue::from_str(&httpdate::fmt_http_date(date))
            {
                out.insert(header::LAST_MODIFIED, val);
            }
            return Some(response);
        }

        let plan = Plan::select_metadata(
            asset.bytes.len(),
            &asset.content_type_str,
            &asset.validators,
            method,
            request_headers,
            true,
        )
        .ok()?;

        // Fall back to the Java Servlet thread on 4xx (e.g. 412/416) so
        // sendError and configured error-pages run identically.
        if plan.status.is_some_and(|status| status.is_client_error()) {
            return None;
        }

        let status = plan.status.unwrap_or(StatusCode::OK);
        let has_rep = plan.has_representation();
        let total_len = plan.len();
        let body_bytes = if head || !has_rep || total_len == 0 {
            Bytes::new()
        } else if plan.parts.len() == 1 {
            match &plan.parts[0] {
                Part::File(range) => asset.bytes.slice(range.clone()),
                Part::Framing(buf) => Bytes::copy_from_slice(buf),
            }
        } else {
            let mut buf = BytesMut::with_capacity(total_len);
            for part in &plan.parts {
                match part {
                    Part::File(range) => buf.extend_from_slice(&asset.bytes[range.clone()]),
                    Part::Framing(framing) => buf.extend_from_slice(framing),
                }
            }
            buf.freeze()
        };

        let body = Full::new(body_bytes)
            .map_err(|never| match never {})
            .boxed_unsync();
        let mut response = Response::new(body);
        *response.status_mut() = status;
        let out = response.headers_mut();
        for (name, value) in &plan.headers {
            let header_name = HeaderName::from_bytes(name.as_bytes()).ok()?;
            let header_val = HeaderValue::from_str(value).ok()?;
            out.insert(header_name, header_val);
        }
        if has_rep {
            if let Some(mime) = &plan.multipart_type {
                let val = HeaderValue::from_str(mime).ok()?;
                out.insert(header::CONTENT_TYPE, val);
            } else if let Some(ct) = asset.headers.get(header::CONTENT_TYPE) {
                out.insert(header::CONTENT_TYPE, ct.clone());
            }
            out.insert(header::CONTENT_LENGTH, HeaderValue::from(total_len));
        }
        Some(response)
    }
}
