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
            client.write_all(b"HEAD /maven2/junit/junit/4.13.2/junit-4.13.2.pom HTTP/1.1\r\nHost: repo.maven.apache.org\r\nConnection: close\r\n\r\n").await.unwrap();
            client.flush().await.unwrap();
            let mut version=[0;9];
            client.read_exact(&mut version).await.unwrap();
            assert_eq!(&version,b"HTTP/1.1 ");
        }).await.unwrap();
    });
}
