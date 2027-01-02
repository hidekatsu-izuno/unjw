#![cfg(windows)]
use schannel::{
    cert_store::{CertStoreBuilder, Memory},
    schannel_cred::{Direction, Protocol, SchannelCred},
    tls_stream::Builder,
};
use std::io::{Read, Write};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use unjw_net::tls::Server;

#[test]
#[ignore = "requires a disposable localhost test certificate"]
fn inbound_schannel() {
    let der = std::fs::read("../../server.cer").unwrap();
    let store = CertStoreBuilder::new()
        .read_only()
        .open_current_user("My")
        .unwrap();
    let cert = store
        .certs()
        .find(|c| c.to_der() == der.as_slice())
        .unwrap();
    let server = Server::new(cert).unwrap();
    for (protocol, version) in [(Protocol::Tls12, "TLSv1.2"), (Protocol::Tls13, "TLSv1.3")] {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(async {
                let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
                let address = listener.local_addr().unwrap();
                let leaf = der.clone();
                let client = tokio::task::spawn_blocking(move || {
                    let mut roots = Memory::new().unwrap();
                    roots.add_encoded_certificate(&leaf).unwrap();
                    let creds = SchannelCred::builder()
                        .enabled_protocols(&[protocol])
                        .acquire(Direction::Outbound)
                        .unwrap();
                    let tcp = std::net::TcpStream::connect(address).unwrap();
                    tcp.set_read_timeout(Some(std::time::Duration::from_secs(10)))
                        .unwrap();
                    let mut builder = Builder::new();
                    builder
                        .domain("localhost")
                        .cert_store(roots.into_store())
                        .request_application_protocols(&[b"h2"]);
                    let mut stream = builder.connect(creds, tcp).unwrap();
                    assert_eq!(stream.peer_certificate().unwrap().to_der(), leaf.as_slice());
                    stream.write_all(b"ping").unwrap();
                    stream.flush().unwrap();
                    let mut reply = [0; 4];
                    stream.read_exact(&mut reply).unwrap();
                    assert_eq!(&reply, b"pong");
                });
                tokio::time::timeout(std::time::Duration::from_secs(15), async {
                    let (socket, _) = listener.accept().await.unwrap();
                    let mut stream = server.accept(socket).await.unwrap();
                    assert_eq!(stream.engine().protocol().unwrap(), version);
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
