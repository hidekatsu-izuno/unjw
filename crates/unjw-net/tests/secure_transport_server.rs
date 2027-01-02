#![cfg(target_os = "macos")]
use security_framework::{
    certificate::SecCertificate,
    secure_transport::{ClientBuilder, SslProtocol},
};
use std::io::{Read, Write};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use unjw_net::tls::Server;
#[path = "common/anchors.rs"]
mod anchors;

#[test]
#[ignore = "requires a disposable localhost Keychain identity"]
fn inbound_secure_transport() {
    for (request, present, trusted) in [
        (false, false, false),
        (true, false, true),
        (true, true, true),
        (true, true, false),
    ] {
        run(request, present, trusted);
    }
}

fn run(request: bool, present: bool, trusted: bool) {
    eprintln!("request={request}, present={present}, trusted={trusted}");
    let der = std::fs::read("../../identity.cer").unwrap();
    let cert = SecCertificate::from_der(&der).unwrap();
    assert!(Server::from_certificate(&[]).is_err());
    let other = std::fs::read("../../unregistered.cer").unwrap();
    assert_ne!(other, der);
    assert!(unjw_net::accepts_certificate_der(&der));
    assert!(unjw_net::accepts_certificate_der(&other));
    assert!(!unjw_net::accepts_certificate_der(&der[..der.len() / 2]));
    assert!(!unjw_net::accepts_certificate_der(&[]));
    assert!(Server::from_certificate(&other).is_err());
    let mut server = Server::from_certificate(&der).unwrap();
    let client_der = std::fs::read("../../identity-ec.cer").unwrap();
    if request {
        let root = if trusted { &client_der } else { &der };
        server = server
            .with_client_anchors(std::slice::from_ref(root))
            .unwrap();
    }
    let identity = present.then(|| {
        use security_framework::item::{
            ItemClass, ItemSearchOptions, Limit, Reference, SearchResult,
        };
        ItemSearchOptions::new()
            .class(ItemClass::identity())
            .load_refs(true)
            .limit(Limit::All)
            .search()
            .unwrap()
            .into_iter()
            .find_map(|item| match item {
                SearchResult::Ref(Reference::Identity(id))
                    if id.certificate().ok()?.to_der() == client_der =>
                {
                    Some(id)
                }
                _ => None,
            })
            .unwrap()
    });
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
                if let Some(identity) = identity {
                    builder.identity(&identity, &[]);
                }
                builder
                    .add_anchor_certificate(&cert)
                    .trust_anchor_certificates_only(true)
                    .protocol_min(SslProtocol::TLS12)
                    .protocol_max(SslProtocol::TLS12);
                let handshake = builder.handshake("localhost", tcp);
                if present && !trusted {
                    assert!(handshake.is_err());
                    return;
                }
                let mut stream = handshake.unwrap();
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
                assert_eq!(
                    stream.engine().verified_client().and_then(|c| c.first()),
                    present.then_some(&client_der)
                );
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

#[test]
#[ignore = "requires the workflow's disposable localhost Keychain identity"]
fn network_uses_only_supplied_anchors_and_original_hostname() {
    let leaf = std::fs::read("../../identity.cer").unwrap();
    let unrelated = std::fs::read("../../identity-ec.cer").unwrap();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    tokio::task::LocalSet::new().block_on(&runtime, async {
        for (host, anchors, accept) in [
            ("localhost", vec![leaf.clone()], true),
            ("localhost", vec![unrelated], false),
            ("wrong.invalid", vec![leaf.clone()], false),
            ("localhost", vec![], false),
        ] {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let address = listener.local_addr().unwrap();
            let server = Server::from_certificate(&leaf).unwrap();
            let task = tokio::task::spawn_local(async move {
                let stream = listener.accept().await.unwrap().0;
                server.accept(stream).await
            });
            let connecting = unjw_net::tls::connect_with_anchors(
                host,
                Some(address),
                address.port(),
                false,
                false,
                None,
                None,
                Some(&anchors),
            );
            let result = tokio::time::timeout(std::time::Duration::from_secs(15), connecting)
                .await
                .unwrap();
            if accept {
                let stream = result.unwrap();
                assert!(!stream.platform_trust());
                assert_eq!(stream.peer_chain().unwrap()[0], leaf);
                assert!(task.await.unwrap().is_ok());
            } else {
                assert!(result.is_err());
                task.abort();
            }
        }
    });
}
