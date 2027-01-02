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
    tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(async {
        tokio::time::timeout(std::time::Duration::from_secs(45),async {
            let host="repo.maven.apache.org";
            let socket=tokio::net::TcpStream::connect((host,443)).await.unwrap();
            let (tunnel,mut bridge)=tokio::io::duplex(512);
            let worker=tokio::spawn(async move {
                let mut socket=socket;
                tokio::io::copy_bidirectional(&mut bridge,&mut socket).await
            });
            let mut client=tls::upgrade(tunnel,host,&[b"http/1.1"]).await.unwrap();
            assert_eq!(client.alpn().unwrap().as_deref(),Some(b"http/1.1".as_slice()));
            assert!(!client.peer_certificate().unwrap().is_empty());
            client.write_all(b"HEAD / HTTP/1.1\r\nHost: repo.maven.apache.org\r\nConnection: close\r\n\r\n").await.unwrap();
            client.flush().await.unwrap();
            let mut prefix=[0;5];
            client.read_exact(&mut prefix).await.unwrap();
            assert_eq!(&prefix,b"HTTP/");
            worker.abort();
        }).await.unwrap();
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
