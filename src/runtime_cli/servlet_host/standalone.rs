//! Standalone applications share the Servlet HTTP connection driver. Only
//! the Java dispatch target differs. Keep the live instance in its own Store.
use super::*;
use std::net::SocketAddr;
use tokio::sync::oneshot;

#[derive(Clone)]
pub(super) struct Endpoint(mpsc::Sender<Call>);
struct Call {
    key: String,
    reply: oneshot::Sender<(u16, Vec<u8>)>,
}

impl Endpoint {
    pub(super) async fn handle(
        self,
        req: Request<hyper::body::Incoming>,
    ) -> std::io::Result<Response<WasiBody>> {
        let (tx, rx) = oneshot::channel();
        let call = Call {
            key: format!("{} {}", req.method(), req.uri().path()),
            reply: tx,
        };
        let (status, body) = if self.0.try_send(call).is_err() {
            (503, vec![])
        } else {
            rx.await.unwrap_or((500, vec![]))
        };
        let mut response = empty_response(
            StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
        );
        response.headers_mut().insert(
            hyper::header::CONNECTION,
            hyper::header::HeaderValue::from_static("close"),
        );
        if !body.is_empty() {
            response.headers_mut().insert(
                hyper::header::CONTENT_TYPE,
                hyper::header::HeaderValue::from_static("text/plain;charset=UTF-8"),
            );
            *response.body_mut() = http_body_util::Full::new(Bytes::from(body))
                .map_err(|never| match never {})
                .boxed_unsync();
        }
        Ok(response)
    }
}

type Driver = Pin<Box<dyn Future<Output = ()> + Send>>;
pub(in crate::runtime_cli) struct Exchange {
    driver: Driver,
    reply: oneshot::Sender<(u16, Vec<u8>)>,
    _shutdown: watch::Sender<bool>,
}
impl Exchange {
    pub(in crate::runtime_cli) async fn begin<
        S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
    >(
        stream: S,
        peer: SocketAddr,
        local: SocketAddr,
        secure: bool,
    ) -> Option<(String, Self)> {
        let (shutdown, stop) = watch::channel(false);
        let (tx, mut rx) = mpsc::channel(1);
        let sockets = SocketConnection::new(peer, Some(local), secure);
        let mut driver: Driver = Box::pin(serve_client(
            stream,
            None,
            sockets,
            Serving::Standalone(Endpoint(tx)),
            stop,
            None,
        ));
        let call = tokio::select! {
            _ = &mut driver => return None,
            call = rx.recv() => call?,
        };
        Some((
            call.key,
            Self {
                driver,
                reply: call.reply,
                _shutdown: shutdown,
            },
        ))
    }
    pub(in crate::runtime_cli) async fn finish(self, status: u16, body: Vec<u8>) {
        let _ = self.reply.send((status, body));
        let _ = self._shutdown.send(true);
        self.driver.await;
    }
}
