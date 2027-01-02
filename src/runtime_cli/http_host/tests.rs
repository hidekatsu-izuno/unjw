use super::*;
use crate::runtime_cli::tls;
use hyper::Version;
use unjw::wasm::archive_runtime::crypto as jca;
use std::pin::Pin;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};
use wasmtime_wasi_http::p2::{
    bindings::http::{outgoing_handler::Host, types},
    types::{HostFutureIncomingResponse, HostOutgoingRequest},
};

#[test]
fn preopen_resolution_preserves_priority() {
    use crate::runtime_cli::unix_filesystem::open::resolve_mount_entry;
    let mut builder = WasiCtx::builder();
    for guest in ["/", "/data", "./data/nested/", "/data/nested"] {
        builder
            .preopened_dir(".", guest, wasmtime_wasi::FsPerms::ReadWrite)
            .unwrap();
    }
    let mut host = HostState::new(builder.build());
    let mounts = host.mounts().unwrap();
    for (path, index, expected) in [
        ("/database/x", 0, "database/x"),
        ("./data/nested2/x", 1, "nested2/x"),
        ("/data/nested/x", 2, "x"),
        ("data/nested", 2, "."),
    ] {
        let (_, dir, suffix) = resolve_mount_entry(mounts, path.as_bytes()).unwrap();
        assert!(std::ptr::eq(dir, &mounts[index].1));
        assert_eq!(suffix, expected.as_bytes());
    }
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "measure preopen enumeration and small file opens"]
fn measure_preopen_reuse() {
    use crate::runtime_cli::unix_filesystem::{
        mounts,
        open::{open_at, resolve_mount},
    };
    let dir = tempfile::tempdir().unwrap();
    for n in 0..32 {
        std::fs::write(dir.path().join(n.to_string()), [0]).unwrap();
    }
    for count in [1, 8, 64] {
        let mut builder = WasiCtx::builder();
        for n in 0..count {
            builder
                .preopened_dir(
                    dir.path(),
                    format!("/m{n}"),
                    wasmtime_wasi::FsPerms::ReadOnly,
                )
                .unwrap();
        }
        let mut host = HostState::new(builder.build());
        let paths: Vec<_> = (0..32).map(|n| format!("/m{}/{n}", count - 1)).collect();
        let mut samples = [Vec::new(), Vec::new()];
        for round in 0..6 {
            for mode in [round % 2, 1 - round % 2] {
                let start = std::time::Instant::now();
                for path in paths.iter().cycle().take(1024) {
                    let fresh;
                    let entries: &[_] = if mode == 0 {
                        fresh = mounts(&mut host).unwrap();
                        &fresh
                    } else {
                        host.mounts().unwrap()
                    };
                    let (base, suffix) = resolve_mount(entries, path.as_bytes()).unwrap();
                    drop(open_at(base, &suffix, 0, 0).unwrap());
                }
                if round > 0 {
                    samples[mode].push(start.elapsed().as_micros());
                }
            }
        }
        let [fresh, reused] = samples.map(|mut times| {
            times.sort_unstable();
            times[2]
        });
        println!("{count} mounts, 1024 opens (us): enumerate {fresh}, reuse {reused}");
    }
}

#[test]
fn preopens_are_reused_only_within_one_context() {
    use crate::runtime_cli::unix_filesystem::open::resolve_mount_entry;
    use wasmtime_wasi::FsPerms;

    let mut empty = HostState::new(WasiCtx::builder().build());
    for count in [1, 8, 64] {
        let mut builder = WasiCtx::builder();
        for n in 0..count {
            builder
                .preopened_dir(".", format!("/data/{n}"), FsPerms::ReadWrite)
                .unwrap();
        }
        let mut host = HostState::new(builder.build());
        let mounts = host.mounts().unwrap().clone();
        assert_eq!(mounts.len(), count);
        let path = format!("/data/{}/file", count - 1);
        for _ in 0..100 {
            let reused = host.mounts().unwrap();
            assert!(Arc::ptr_eq(reused, &mounts));
            let (_, dir, suffix) = resolve_mount_entry(reused, path.as_bytes()).unwrap();
            assert!(std::ptr::eq(dir, &mounts[count - 1].1));
            assert_eq!(suffix, b"file");
        }
        assert!(resolve_mount_entry(empty.mounts().unwrap(), path.as_bytes()).is_err());
    }
}

async fn get(state: &mut HostState, scheme: types::Scheme, authority: &str) -> Response<Bytes> {
    let request = state
        .table
        .push(HostOutgoingRequest {
            method: types::Method::Get,
            scheme: Some(scheme),
            authority: Some(authority.into()),
            path_with_query: Some("/resource?q=1".into()),
            headers: Default::default(),
            body: None,
        })
        .unwrap();
    let future = state.http().handle(request, None).unwrap();
    let HostFutureIncomingResponse::Pending(future) = state.table.delete(future).unwrap() else {
        panic!("expected pending response");
    };
    let (response, _worker) = future.await.unwrap();
    let (head, body) = response.into_parts();
    Response::from_parts(head, body.collect().await.unwrap().to_bytes())
}

async fn read_head(stream: &mut TcpStream) -> String {
    let mut head = Vec::new();
    while !head.ends_with(b"\r\n\r\n") {
        assert!(head.len() < 8192);
        head.push(stream.read_u8().await.unwrap());
    }
    String::from_utf8(head).unwrap().to_ascii_lowercase()
}

#[tokio::test]
async fn component_reuses_upgraded_http2_connection() {
    time::timeout(Duration::from_secs(5), async {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap().to_string();
        let peer = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let head = read_head(&mut stream).await;
            assert!(head.starts_with("get /resource?q=1 http/1.1\r\n"));
            assert!(head.contains("upgrade: h2c\r\n"));
            assert!(head.contains("http2-settings: aaiaaaaa\r\n"));
            stream.write_all(b"HTTP/1.1 101 Switching Protocols\r\nConnection: Upgrade\r\nUpgrade: h2c\r\n\r\n").await.unwrap();
            let mut preface = [0; 24];
            stream.read_exact(&mut preface).await.unwrap();
            assert_eq!(&preface, b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n");
            // Empty SETTINGS, then ACK the client's initial SETTINGS.
            stream.write_all(&[0,0,0,4,0,0,0,0,0, 0,0,0,4,1,0,0,0,0]).await.unwrap();
            for id in [1, 3] {
                if id == 3 {
                    loop {
                        let mut frame = [0; 9];
                        stream.read_exact(&mut frame).await.unwrap();
                        let len = u32::from_be_bytes([0,frame[0],frame[1],frame[2]]);
                        stream.read_exact(&mut vec![0; len as usize]).await.unwrap();
                        if frame[3] == 1 {
                            assert_eq!(&frame[5..], &[0,0,0,id]);
                            break;
                        }
                    }
                }
                // HEADERS with indexed :status 200, followed by DATA with END_STREAM.
                stream.write_all(&[0,0,1,1,4,0,0,0,id,0x88, 0,0,1,0,1,0,0,0,id,id]).await.unwrap();
            }
            let _ = tokio::io::copy(&mut stream, &mut tokio::io::sink()).await;
        });
        let mut state = HostState::new(WasiCtx::builder().build());
        for id in [1,3] {
            let response = get(&mut state, types::Scheme::Http, &address).await;
            assert_eq!(response.version(), Version::HTTP_2);
            assert_eq!(response.body().as_ref(), &[id]);
        }
        drop(state);
        peer.await.unwrap();
    }).await.unwrap();
}

fn tls_pair() -> (HostState, openssl::ssl::SslContext) {
    let (client, server) = tls::test_contexts_with(|ctx| {
        ctx.set_alpn_select_callback(|_, offered| {
            openssl::ssl::select_next_proto(b"\x02h2", offered)
                .ok_or(openssl::ssl::AlpnError::NOACK)
        });
    });
    let mut state = HostState::new(WasiCtx::builder().build());
    state.routing.tls.context =
        http_tls::ClientContext::Java(Some((client.into(), jca::TLS_1_2 | jca::TLS_1_3)));
    (state, server)
}

#[tokio::test]
async fn component_reuses_direct_tls_connection() {
    time::timeout(Duration::from_secs(5), async {
        let (mut state, server) = tls_pair();
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap().to_string();
        let peer = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            drop(listener);
            let mut stream =
                tokio_openssl::SslStream::new(openssl::ssl::Ssl::new(&server).unwrap(), stream)
                    .unwrap();
            Pin::new(&mut stream).accept().await.unwrap();
            assert_eq!(stream.ssl().selected_alpn_protocol(), Some(&b"h2"[..]));
            let mut connection = h2::server::handshake(stream).await.unwrap();
            for id in [1, 3] {
                let (request, mut reply) = connection.accept().await.unwrap().unwrap();
                assert_eq!(request.body().stream_id().as_u32(), id);
                let mut body = reply.send_response(Response::new(()), false).unwrap();
                body.send_data(Bytes::from(vec![id as u8]), true).unwrap();
            }
            while connection.accept().await.is_some() {}
        });
        for id in [1, 3] {
            let response = get(&mut state, types::Scheme::Https, &address).await;
            assert_eq!(response.version(), Version::HTTP_2);
            assert_eq!(response.body().as_ref(), &[id]);
        }
        drop(state);
        peer.await.unwrap();
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn component_tunnel_negotiates_h2_without_forwarding_credentials() {
    time::timeout(Duration::from_secs(5), async {
        let (mut state, server) = tls_pair();
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap().to_string();
        let peer = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let head = read_head(&mut stream).await;
            assert!(head.starts_with("connect test.unjw:443 http/1.1\r\n"));
            assert!(head.contains("proxy-authorization: basic abc\r\n"));
            stream.write_all(b"HTTP/1.1 200 OK\r\n\r\n").await.unwrap();
            let mut stream =
                tokio_openssl::SslStream::new(openssl::ssl::Ssl::new(&server).unwrap(), stream)
                    .unwrap();
            Pin::new(&mut stream).accept().await.unwrap();
            assert_eq!(stream.ssl().selected_alpn_protocol(), Some(&b"h2"[..]));
            let mut connection = h2::server::handshake(stream).await.unwrap();
            let (request, mut reply) = connection.accept().await.unwrap().unwrap();
            assert_eq!(request.uri(), "https://test.unjw/resource?q=1");
            assert!(!request.headers().contains_key(header::PROXY_AUTHORIZATION));
            let response = Response::builder()
                .header(header::PROXY_AUTHENTICATE, "Basic")
                .body(())
                .unwrap();
            reply.send_response(response, true).unwrap();
            while connection.accept().await.is_some() {}
        });
        assert!(state.routing.select(&address, "Basic abc"));
        let response = get(&mut state, types::Scheme::Https, "test.unjw").await;
        assert_eq!(response.version(), Version::HTTP_2);
        assert!(!response.headers().contains_key(header::PROXY_AUTHENTICATE));
        peer.await.unwrap();
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn component_preserves_proxy_challenge_then_falls_back_to_http1() {
    time::timeout(Duration::from_secs(5), async {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap().to_string();
        let peer = tokio::spawn(async move {
            let (mut proxy, _) = listener.accept().await.unwrap();
            assert!(read_head(&mut proxy).await.starts_with("connect test.unjw:443 "));
            proxy.write_all(b"HTTP/1.1 407 Proxy Authentication Required\r\nProxy-Authenticate: Basic\r\nContent-Length: 4\r\n\r\nauth").await.unwrap();
            let (mut direct, _) = listener.accept().await.unwrap();
            let head = read_head(&mut direct).await;
            assert!(head.starts_with("get /resource?q=1 "));
            assert!(head.contains("upgrade: h2c"));
            direct.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok").await.unwrap();
        });
        let mut state = HostState::new(WasiCtx::builder().build());
        assert!(state.routing.select(&address, ""));
        let challenge = get(&mut state, types::Scheme::Https, "test.unjw").await;
        assert_eq!(challenge.status(), StatusCode::PROXY_AUTHENTICATION_REQUIRED);
        assert_eq!(challenge.headers()[header::PROXY_AUTHENTICATE],"Basic");
        assert_eq!(challenge.body().as_ref(), b"auth");
        let response = get(&mut state, types::Scheme::Http, &address).await;
        assert_eq!(response.version(), Version::HTTP_11);
        assert_eq!(response.body().as_ref(), b"ok");
        peer.await.unwrap();
    }).await.unwrap();
}
