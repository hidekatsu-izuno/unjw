//! Build-time HTTPS requests and precompilation. No guest instance is created.
use super::http_tls;
use anyhow::{Result, ensure};
use http_body_util::{BodyExt, Full};
use hyper::{Request, body::Bytes};
use std::time::Duration;
use wasmtime_wasi_http::{Error, RequestOptions};

pub(crate) fn fetch(url: &str) -> Result<Option<Vec<u8>>> {
    transfer(Request::get(url).body(Vec::new())?)
}

pub(crate) fn transfer(request: Request<Vec<u8>>) -> Result<Option<Vec<u8>>> {
    ensure!(
        request.uri().scheme_str() == Some("https"),
        "expected an HTTPS Maven repository"
    );
    let get = request.method() == hyper::Method::GET;
    let put = request.method() == hyper::Method::PUT;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    runtime.block_on(async {
        tokio::time::timeout(Duration::from_secs(120), async {
            let mut request = request.map(|bytes| {
                Full::new(Bytes::from(bytes))
                    .map_err(|never| -> Error { match never {} })
                    .boxed_unsync()
            });
            request.headers_mut().insert(
                "user-agent",
                hyper::header::HeaderValue::from_static("unjw"),
            );
            let (response, driver, _) = http_tls::send(
                request,
                RequestOptions::default(),
                &http_tls::ClientTls::default(),
                false,
                None,
                None,
            )
            .await
            .map_err(|e| anyhow::anyhow!("{e:?}"))?;
            if let Some(driver) = driver {
                tokio::spawn(driver);
            }
            if put {
                ensure!(response.status().is_success(), "HTTP {}", response.status());
                return Ok(None);
            }
            if get && response.status() == hyper::StatusCode::NOT_FOUND {
                return Ok(None);
            }
            ensure!(
                if get {
                    response.status() == hyper::StatusCode::OK
                } else {
                    response.status().is_success()
                },
                "HTTP {}",
                response.status()
            );
            let body = response
                .into_body()
                .collect()
                .await
                .map_err(|e| anyhow::anyhow!("{e:?}"))?;
            Ok(Some(body.to_bytes().to_vec()))
        })
        .await?
    })
}

pub(crate) use super::aot_cache::project::{precompile, precompile_to_stderr};

pub(crate) use super::archive::{ProcessorModel, compile_sources, document_sources, source_model};
