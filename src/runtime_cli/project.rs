//! Build-time downloads and precompilation. No guest instance is created.
use super::http_tls;
use anyhow::{Result, ensure};
use http_body_util::{BodyExt, Empty};
use hyper::{Request, body::Bytes};
use std::time::Duration;
use wasmtime_wasi_http::{Error, RequestOptions};

pub(crate) fn fetch(url: &str) -> Result<Option<Vec<u8>>> {
    ensure!(
        url.starts_with("https://"),
        "expected an HTTPS Maven repository"
    );
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    runtime.block_on(async {
        tokio::time::timeout(Duration::from_secs(120), async {
            let body = Empty::<Bytes>::new()
                .map_err(|never| -> Error { match never {} })
                .boxed_unsync();
            let request = Request::get(url)
                .header("user-agent", "unjw")
                .body(body)?;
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
            if response.status() == hyper::StatusCode::NOT_FOUND {
                return Ok(None);
            }
            ensure!(
                response.status() == hyper::StatusCode::OK,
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
