#![cfg(windows)]
use schannel::{
    cert_store::Memory,
    schannel_cred::{Direction, Protocol, SchannelCred},
    tls_stream::Builder,
};
use std::io::{Read, Write};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use unjw_net::tls::Server;
#[path = "common/anchors.rs"]
mod anchors;

#[test]
#[ignore = "requires a disposable localhost test certificate"]
fn inbound_schannel() {
    let der = std::fs::read("../../server.cer").unwrap();
    assert!(Server::from_certificate(&[]).is_err());
    let other = std::fs::read("../../unregistered.cer").unwrap();
    assert_ne!(other, der);
    assert!(unjw_net::accepts_certificate_der(&der));
    assert!(unjw_net::accepts_certificate_der(&other));
    assert!(!unjw_net::accepts_certificate_der(&der[..der.len() / 2]));
    assert!(!unjw_net::accepts_certificate_der(&[]));
    assert!(Server::from_certificate(&other).is_err());
    let server = Server::from_certificate(&der).unwrap();
    let client_der = std::fs::read("../../client.cer").unwrap();
    for (request, present, trusted) in [
        (false, false, false),
        (true, false, true),
        (true, true, true),
        (true, true, false),
    ] {
        let server = if request {
            server
                .clone()
                .with_client_anchors(std::slice::from_ref(if trusted {
                    &client_der
                } else {
                    &der
                }))
                .unwrap()
        } else {
            server.clone()
        };
        for (protocol, version) in [(Protocol::Tls12, "TLSv1.2"), (Protocol::Tls13, "TLSv1.3")] {
            tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap()
                .block_on(async {
                    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
                    let address = listener.local_addr().unwrap();
                    let leaf = der.clone();
                    let client_id = client_der.clone();
                    let client = tokio::task::spawn_blocking(move || {
                        let mut roots = Memory::new().unwrap();
                        roots.add_encoded_certificate(&leaf).unwrap();
                        let mut credentials = SchannelCred::builder();
                        credentials.enabled_protocols(&[protocol]);
                        if present {
                            let store = schannel::cert_store::CertStoreBuilder::new()
                                .read_only()
                                .open_current_user("My")
                                .unwrap();
                            let identity = store
                                .certs()
                                .find(|c| c.to_der() == client_id.as_slice())
                                .unwrap();
                            credentials.cert(identity);
                        }
                        let creds = credentials.acquire(Direction::Outbound).unwrap();
                        let tcp = std::net::TcpStream::connect(address).unwrap();
                        tcp.set_read_timeout(Some(std::time::Duration::from_secs(10)))
                            .unwrap();
                        let mut builder = Builder::new();
                        builder
                            .domain("localhost")
                            .cert_store(roots.into_store())
                            .request_application_protocols(&[b"h2"]);
                        let result = builder.connect(creds, tcp);
                        if present && !trusted {
                            if let Ok(mut stream) = result {
                                let mut data = [0; 1];
                                assert!(!matches!(stream.read(&mut data), Ok(n) if n > 0));
                            }
                            return;
                        }
                        let mut stream = result.unwrap();
                        assert_eq!(stream.peer_certificate().unwrap().to_der(), leaf.as_slice());
                        stream.write_all(b"ping").unwrap();
                        stream.flush().unwrap();
                        let mut reply = [0; 4];
                        stream.read_exact(&mut reply).unwrap();
                        assert_eq!(&reply, b"pong");
                    });
                    tokio::time::timeout(std::time::Duration::from_secs(15), async {
                        let (socket, _) = listener.accept().await.unwrap();
                        let result = server.accept(socket).await;
                        if present && !trusted {
                            assert!(result.is_err());
                            client.await.unwrap();
                            return;
                        }
                        let mut stream = result.unwrap();
                        assert_eq!(stream.engine().protocol().unwrap(), version);
                        assert_eq!(
                            stream.engine().verified_client().and_then(|c| c.first()),
                            present.then_some(&client_der)
                        );
                        assert_eq!(stream.alpn().unwrap().as_deref(), Some(&b"h2"[..]));
                        assert!(stream.engine().suite().unwrap().starts_with("TLS_"));
                        let mut body = [0; 4];
                        stream.read_exact(&mut body).await.unwrap();
                        assert_eq!(&body, b"ping");
                        stream.write_all(b"pong").await.unwrap();
                        stream.flush().await.unwrap();
                        client.await.unwrap();
                    })
                    .await
                    .unwrap();
                });
        }
    }
}
