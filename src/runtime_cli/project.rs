//! Build-time HTTPS requests and precompilation. No guest instance is created.
use super::http_tls;
use anyhow::{Result, ensure};
use http_body_util::{BodyExt, Full};
use hyper::{Request, body::Bytes};
use std::time::Duration;
use wasmtime_wasi_http::{Error, RequestOptions};

pub fn fetch(url: &str) -> Result<Option<Vec<u8>>> {
    transfer(Request::get(url).body(Vec::new())?)
}

pub fn transfer(request: Request<Vec<u8>>) -> Result<Option<Vec<u8>>> {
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
            #[cfg(any(windows, target_os = "macos"))]
            let response = native_request(request, RequestOptions::default()).await?;
            #[cfg(not(any(windows, target_os = "macos")))]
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
            #[cfg(not(any(windows, target_os = "macos")))]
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

// Repository traffic always uses platform trust and a fresh HTTP/1.1 connection.
// Keep the original authority for TLS and render only the path in the request line.
#[cfg(any(windows, target_os = "macos"))]
async fn native_request(
    mut request: Request<wasmtime_wasi_http::WasiBody>,
    options: RequestOptions,
) -> Result<hyper::Response<wasmtime_wasi_http::WasiBody>> {
    let authority = request
        .uri()
        .authority()
        .ok_or_else(|| anyhow::anyhow!("missing repository host"))?;
    let host = unjw_net::host_name(authority.host());
    let port = authority.port_u16().unwrap_or(443);
    let stream = http_tls::until(
        http_tls::deadline_after(options.connect_timeout),
        unjw_net::tls::connect(host, port),
    )
    .await??;
    http_tls::prepare_http1(&mut request, false).map_err(|e| anyhow::anyhow!("{e:?}"))?;
    let (mut sender, connection) =
        hyper::client::conn::http1::handshake(hyper_util::rt::TokioIo::new(stream)).await?;
    tokio::spawn(connection);
    let response = http_tls::until(
        http_tls::deadline_after(options.first_byte_timeout),
        sender.send_request(request),
    )
    .await??;
    Ok(http_tls::response_body(response, options))
}

pub use super::aot_cache::project::{precompile, precompile_to_stderr};

pub use unjw_tools::ProjectOutput;
pub use super::archive::{ProcessorModel, compile_sources, document_sources, source_model};
