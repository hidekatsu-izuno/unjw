#![cfg(any(windows, target_os = "macos"))]
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use unjw_net::tls;
#[test]
fn reject_invalid_endpoint_before_connect() {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            for (host, port) in [("", 443), ("a\0b", 443), ("localhost", 0)] {
                assert!(tls::connect(host, port).await.is_err());
            }
        });
}
#[test]
#[ignore = "manual platform workflow, requires HTTPS access to Maven Central"]
fn https_maven() {
    tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(async{
        tokio::time::timeout(std::time::Duration::from_secs(45),async{
            let mut client=tls::connect("repo.maven.apache.org",443).await.unwrap();
            #[cfg(target_os="macos")]
            assert_eq!(client.peer_chain().unwrap()[0],client.peer_certificate().unwrap());
            {
                let (version,suite)=client.negotiated_cipher().unwrap();
                match version {
                    "TLSv1.3"=>assert!((0x1301..=0x1305).contains(&suite)),
                    "TLSv1.2"=>assert!(suite!=0 && !(0x1301..=0x1305).contains(&suite)),
                    _=>panic!("unexpected protocol {version}"),
                }
            }
            assert_eq!(client.alpn().unwrap().as_deref(),Some(b"http/1.1".as_slice()));
            assert_eq!(client.peer_certificate().unwrap().first(),Some(&0x30));
            client.write_all(b"HEAD /maven2/junit/junit/4.13.2/junit-4.13.2.pom HTTP/1.1\r\nHost: repo.maven.apache.org\r\nConnection: close\r\n\r\n").await.unwrap();
            client.flush().await.unwrap();
            let mut version=[0;9];
            client.read_exact(&mut version).await.unwrap();
            assert_eq!(&version,b"HTTP/1.1 ");
        }).await.unwrap();
    });
}

#[test]
#[ignore = "manual platform workflow, requires HTTPS access to Maven Central"]
fn existing_transport() {
    transport(false);
    #[cfg(windows)]
    transport(true);
}
async fn check_http(mut client: impl tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin) {
    client
        .write_all(b"HEAD / HTTP/1.1\r\nHost: repo.maven.apache.org\r\nConnection: close\r\n\r\n")
        .await
        .unwrap();
    client.flush().await.unwrap();
    let mut prefix = [0; 5];
    client.read_exact(&mut prefix).await.unwrap();
    assert_eq!(&prefix, b"HTTP/");
}
fn transport(records: bool) {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            tokio::time::timeout(std::time::Duration::from_secs(45), async {
                let host = "repo.maven.apache.org";
                let socket = tokio::net::TcpStream::connect((host, 443)).await.unwrap();
                let (tunnel, mut bridge) = tokio::io::duplex(512);
                let worker = tokio::spawn(async move {
                    let mut socket = socket;
                    tokio::io::copy_bidirectional(&mut bridge, &mut socket).await
                });
                #[cfg(windows)]
                if records {
                    let engine =
                        unjw_net::records::Engine::windows_client(host, &[b"http/1.1"], true, true)
                            .unwrap();
                    let client = unjw_net::records::handshake(tunnel, engine).await.unwrap();
                    assert_eq!(
                        client.alpn().unwrap().as_deref(),
                        Some(b"http/1.1".as_slice())
                    );
                    assert!(!client.peer_certificate().unwrap().is_empty());
                    check_http(client).await;
                    worker.abort();
                    return;
                }
                assert!(!records);
                let client = tls::upgrade(tunnel, host, &[b"http/1.1"]).await.unwrap();
                assert_eq!(
                    client.alpn().unwrap().as_deref(),
                    Some(b"http/1.1".as_slice())
                );
                assert!(!client.peer_certificate().unwrap().is_empty());
                check_http(client).await;
                worker.abort();
            })
            .await
            .unwrap();
        });
}

#[cfg(target_os = "macos")]
#[test]
fn tls13_only_rejected_before_creating_records() {
    use unjw_net::secure_transport::Engine;
    assert!(
        matches!(Engine::new("localhost",&[],false), Err(e) if e.kind()==std::io::ErrorKind::Unsupported)
    );
    let mut engine = Engine::new("localhost", &[], true).unwrap();
    assert!(!engine.ready());
    let mut first = [0; 5];
    assert_eq!(engine.take_output(&mut first).unwrap(), 5);
    assert_eq!(first[0], 22);
}

#[test]
#[ignore = "manual platform workflow, requires HTTPS access to Maven Central"]
fn native_record_exchange() {
    exchange(true, false);
    #[cfg(windows)]
    exchange(false, true);
}
fn exchange(tls12: bool, tls13: bool) {
    use std::io::{Read, Write};
    use std::net::TcpStream;
    use unjw_net::records::Engine;
    let host = "repo.maven.apache.org";
    let mut conn = TcpStream::connect((host, 443)).unwrap();
    conn.set_read_timeout(Some(std::time::Duration::from_secs(15)))
        .unwrap();
    conn.set_write_timeout(Some(std::time::Duration::from_secs(15)))
        .unwrap();
    #[cfg(target_os = "macos")]
    let names = [
        "TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256",
        "TLS_ECDHE_ECDSA_WITH_AES_128_GCM_SHA256",
    ];
    #[cfg(windows)]
    let mut engine = Engine::windows_client(host, &[b"http/1.1"], tls12, tls13).unwrap();
    #[cfg(target_os = "macos")]
    let mut engine = Engine::with_ciphers(host, &[b"http/1.1"], tls12, Some(&names)).unwrap();
    let mut sent = false;
    for _ in 0..128 {
        if engine.ready() && !engine.has_output() && !sent {
            assert_eq!(
                engine.protocol().unwrap(),
                if tls13 { "TLSv1.3" } else { "TLSv1.2" }
            );
            assert_eq!(engine.alpn().unwrap().as_deref(), Some(&b"http/1.1"[..]));
            assert!(engine.suite().unwrap().starts_with("TLS_"));
            if tls12 {
                let (group, scheme) = engine.key_exchange().unwrap();
                assert!(matches!(group, 23..=25 | 29 | 30));
                assert!(scheme >= 0x0401);
            }
            #[cfg(target_os = "macos")]
            assert!(names.contains(&engine.suite().unwrap()));
            assert_eq!(
                engine.chain().unwrap()[0],
                engine.peer_certificate().unwrap()
            );
            let req =
                b"HEAD / HTTP/1.1\r\nHost: repo.maven.apache.org\r\nConnection: close\r\n\r\n";
            assert_eq!(engine.encrypt(req).unwrap(), req.len());
            sent = true;
        }
        while engine.has_output() {
            let size = engine.next_record_size().unwrap();
            let mut buf = vec![0; size];
            assert_eq!(engine.take_output(&mut buf).unwrap(), size);
            conn.write_all(&buf).unwrap();
        }
        if engine.ready() && !sent {
            continue;
        }
        let mut header = [0; 5];
        conn.read_exact(&mut header).unwrap();
        let size = u16::from_be_bytes([header[3], header[4]]) as usize;
        let mut record = header.to_vec();
        record.resize(5 + size, 0);
        conn.read_exact(&mut record[5..]).unwrap();
        engine.feed(&record).unwrap();
        if sent {
            let mut response = [0; 16384];
            match engine.decrypt(&mut response) {
                Ok(n) => {
                    assert!(response[..n].starts_with(b"HTTP/"));
                    return;
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(e) => panic!("{e}"),
            }
        }
    }
    panic!("TLS record exchange did not finish");
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "manual workflow, connects to Maven Central at a resolved IP"]
fn pinned_address_keeps_hostname_verification() {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            tokio::time::timeout(std::time::Duration::from_secs(45), async {
                let name = "repo.maven.apache.org";
                let addr = tokio::net::lookup_host((name, 443))
                    .await
                    .unwrap()
                    .find(|a| a.is_ipv4())
                    .unwrap();
                let stage = std::time::Duration::from_secs(12);
                let route = std::net::UdpSocket::bind("0.0.0.0:0").unwrap();
                route.connect(addr).unwrap();
                let source = std::net::SocketAddr::new(route.local_addr().unwrap().ip(), 0);
                let suites = ["TLS_AES_128_GCM_SHA256", "TLS_AES_256_GCM_SHA384", "TLS_CHACHA20_POLY1305_SHA256"];
                let tls = tokio::time::timeout(stage, tls::connect_bound(
                    name, Some(addr), addr.port(), false, true, Some(source), Some(&suites)))
                    .await
                    .expect("pinned TLS handshake timed out")
                    .unwrap();
                let negotiated = tls.negotiated_cipher().unwrap();
                assert_eq!(negotiated.0, "TLSv1.3");
                assert!(suites.contains(&unjw_net::records::suite_name(negotiated.1).unwrap()));
                assert!(!tls.peer_chain().unwrap().is_empty());
                tokio::time::timeout(stage, check_http(tls))
                    .await
                    .expect("pinned HTTP response timed out");
                let restricted = if negotiated.1 == 0x1301 { 0x1302 } else { 0x1301 };
                let only = unjw_net::records::suite_name(restricted).unwrap();
                match tokio::time::timeout(stage, tls::connect_bound(
                    name, Some(addr), addr.port(), false, true, Some(source), Some(&[only])))
                    .await.expect("restricted TLS handshake timed out") {
                    Ok(stream) => assert_eq!(stream.negotiated_cipher().unwrap().1, restricted),
                    Err(error) => {
                        assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
                        assert!(error.to_string().contains("outside the requested list"));
                    }
                }
                assert!(
                    tokio::time::timeout(
                        stage,
                        tls::connect_address("invalid.invalid", addr, false)
                    )
                    .await
                    .expect("mismatched hostname handshake timed out")
                    .is_err()
                );
            })
            .await
            .unwrap();
        });
}
