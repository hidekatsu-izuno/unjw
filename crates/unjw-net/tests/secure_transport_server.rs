#![cfg(target_os = "macos")]
use security_framework::{
    item::{ItemClass, ItemSearchOptions, Limit, Reference, SearchResult},
    secure_transport::{ClientBuilder, SslProtocol},
};
use std::io::{Read, Write};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use unjw_net::records::{Engine, handshake};

#[test]
#[ignore = "requires a disposable localhost Keychain identity"]
fn inbound_secure_transport() {
    let der = std::fs::read("../../identity.cer").unwrap();
    let identity = ItemSearchOptions::new()
        .class(ItemClass::identity())
        .load_refs(true)
        .limit(Limit::All)
        .search()
        .unwrap()
        .into_iter()
        .find_map(|item| match item {
            SearchResult::Ref(Reference::Identity(id))
                if id.certificate().ok()?.to_der() == der =>
            {
                Some(id)
            }
            _ => None,
        })
        .unwrap();
    let cert = identity.certificate().unwrap();
    let engine = Engine::apple_server(&identity, &[]).unwrap();
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let address = listener.local_addr().unwrap();
            let client = tokio::task::spawn_blocking(move || {
                let tcp = std::net::TcpStream::connect(address).unwrap();
                tcp.set_read_timeout(Some(std::time::Duration::from_secs(10)))
                    .unwrap();
                let mut builder = ClientBuilder::new();
                builder
                    .add_anchor_certificate(&cert)
                    .trust_anchor_certificates_only(true)
                    .protocol_min(SslProtocol::TLS12)
                    .protocol_max(SslProtocol::TLS12);
                let mut stream = builder.handshake("localhost", tcp).unwrap();
                stream.write_all(b"ping").unwrap();
                stream.flush().unwrap();
                let mut reply = [0; 4];
                stream.read_exact(&mut reply).unwrap();
                assert_eq!(&reply, b"pong");
            });
            tokio::time::timeout(std::time::Duration::from_secs(15), async {
                let (socket, _) = listener.accept().await.unwrap();
                let mut stream = handshake(socket, engine).await.unwrap();
                assert_eq!(stream.engine().protocol().unwrap(), "TLSv1.2");
                assert!(
                    stream
                        .engine()
                        .suite()
                        .unwrap()
                        .starts_with("TLS_ECDHE_RSA_")
                );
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
