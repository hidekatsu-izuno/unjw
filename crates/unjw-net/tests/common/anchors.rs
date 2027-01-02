use tokio::net::{TcpListener, TcpStream};
use unjw_net::{
    records::{self, Engine},
    tls::Server,
};

#[test]
#[ignore = "uses the workflow's disposable localhost identity"]
fn explicit_server_anchors() {
    #[cfg(windows)]
    let (leaf, other) = ("../../server.cer", "../../client.cer");
    #[cfg(target_os = "macos")]
    let (leaf, other) = ("../../identity.cer", "../../identity-ec.cer");
    let leaf = std::fs::read(leaf).unwrap();
    let other = std::fs::read(other).unwrap();
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    tokio::task::LocalSet::new().block_on(&rt, async {
        for (host, roots, success) in [
            ("localhost", vec![leaf.clone()], true),
            ("localhost", vec![other], false),
            ("wrong.invalid", vec![leaf.clone()], false),
            ("localhost", vec![], false),
        ] {
            #[cfg(windows)]
            let engine =
                Engine::windows_client_with_anchors(host, &[], true, false, Some(roots.into()));
            #[cfg(target_os = "macos")]
            let engine = Engine::client_with_anchors(host, &[], true, None, Some(&roots));
            let Ok(engine) = engine else {
                assert!(!success);
                continue;
            };
            assert!(!engine.platform_trust());
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let address = listener.local_addr().unwrap();
            let server = Server::from_certificate(&leaf).unwrap();
            let task = tokio::task::spawn_local(async move {
                let socket = listener.accept().await.unwrap().0;
                server.accept(socket).await
            });
            let socket = TcpStream::connect(address).await.unwrap();
            let result = tokio::time::timeout(
                std::time::Duration::from_secs(10),
                records::handshake(socket, engine),
            )
            .await
            .unwrap();
            if success {
                assert_eq!(result.unwrap().engine().chain().unwrap()[0], leaf);
                assert!(task.await.unwrap().is_ok());
            } else {
                assert!(result.is_err());
                task.abort();
            }
        }
    });
}
