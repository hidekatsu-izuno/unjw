//! Standalone applications share the Servlet HTTP connection driver. Only
//! the Java dispatch target differs. Keep the live instance in its own Store.
use super::*;
use hyper::{HeaderMap, Method, Uri};
use std::net::SocketAddr;
use tokio::sync::oneshot;
pub(in crate::runtime_cli) mod events;
enum ReplyBody {
    Full(Vec<u8>),
    Events(WasiBody),
}
type Reply = (u16, HeaderMap, ReplyBody);

#[derive(Clone)]
pub(super) struct Endpoint(mpsc::Sender<Call>, usize);
struct Call {
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
    reply: oneshot::Sender<Reply>,
}

impl Endpoint {
    pub(super) async fn handle(
        self,
        req: Request<hyper::body::Incoming>,
    ) -> std::io::Result<Response<WasiBody>> {
        let (parts, body) = req.into_parts();
        let body = match http_body_util::Limited::new(body, self.1).collect().await {
            // Keep Hyper's single chunk or the coalesced allocation through
            // dispatch. A second full copy per queued request is unnecessary.
            Ok(data) => data.to_bytes(),
            Err(error) => {
                let status = if error.is::<http_body_util::LengthLimitError>() {
                    StatusCode::PAYLOAD_TOO_LARGE
                } else {
                    StatusCode::BAD_REQUEST
                };
                let mut response = empty_response(status);
                response.headers_mut().insert(
                    hyper::header::CONNECTION,
                    hyper::header::HeaderValue::from_static("close"),
                );
                return Ok(response);
            }
        };
        let (tx, rx) = oneshot::channel();
        let call = Call {
            method: parts.method,
            uri: parts.uri,
            headers: parts.headers,
            body,
            reply: tx,
        };
        let (status, headers, body) = if self.0.try_send(call).is_err() {
            (503, HeaderMap::new(), ReplyBody::Full(vec![]))
        } else {
            rx.await.unwrap_or((500, HeaderMap::new(), ReplyBody::Full(vec![])))
        };
        let mut response = empty_response(
            StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
        );
        *response.headers_mut() = headers;
        response.headers_mut().insert(
            hyper::header::CONNECTION,
            hyper::header::HeaderValue::from_static("close"),
        );
        let body = match body {
            ReplyBody::Full(bytes) => bytes,
            ReplyBody::Events(stream) => {
                *response.body_mut() = stream;
                return Ok(response);
            }
        };
        if !body.is_empty() && !matches!(status, 204 | 205 | 304) {
            response
                .headers_mut()
                .entry(hyper::header::CONTENT_TYPE)
                .or_insert(hyper::header::HeaderValue::from_static(
                    "text/plain;charset=UTF-8",
                ));
            *response.body_mut() = http_body_util::Full::new(Bytes::from(body))
                .map_err(|never| match never {})
                .boxed_unsync();
        }
        Ok(response)
    }
}

type Driver = Pin<Box<dyn Future<Output = ()> + Send>>;
pub(in crate::runtime_cli) enum BoundValue {
    Scalar(Option<String>),
    Multiple(std::vec::IntoIter<String>),
}

impl BoundValue {
    pub(in crate::runtime_cli) fn take(&mut self) -> Option<String> {
        match self {
            Self::Scalar(single) => single.take(),
            Self::Multiple(values) => values.next(),
        }
    }
}

pub(in crate::runtime_cli) struct Exchange {
    pub(in crate::runtime_cli) method: Method,
    pub(in crate::runtime_cli) uri: Uri,
    pub(in crate::runtime_cli) headers: HeaderMap,
    pub(in crate::runtime_cli) body: Bytes,
    pub(in crate::runtime_cli) matched_template: Option<(std::sync::Arc<[String]>, usize, usize)>,
    pub(in crate::runtime_cli) path_variables: Vec<(String,String,Option<String>)>,
    pub(in crate::runtime_cli) arguments: Vec<(i32, BoundValue)>,
    pub(in crate::runtime_cli) response_headers: HeaderMap,
    pub(in crate::runtime_cli) selected_media: std::result::Result<Option<String>, i32>,
    pub(in crate::runtime_cli) listener_closed: Option<watch::Receiver<bool>>,
    driver: Driver,
    reply: oneshot::Sender<Reply>,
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
        limit: usize,
    ) -> Option<Self> {
        let (shutdown, stop) = watch::channel(false);
        let (tx, mut rx) = mpsc::channel(1);
        let sockets = SocketConnection::new(peer, Some(local), secure);
        let mut driver: Driver = Box::pin(serve_client(
            stream,
            None,
            sockets,
            Serving::Standalone(Endpoint(tx, limit)),
            stop,
            None,
        ));
        let call = tokio::select! {
            _ = &mut driver => return None,
            call = rx.recv() => call?,
        };
        Some(Self {
            method: call.method,
            uri: call.uri,
            headers: call.headers,
            body: call.body,
            matched_template: None,
            path_variables: vec![],
            arguments: vec![],
            response_headers: HeaderMap::new(),
            selected_media: Ok(None),
            listener_closed: None,
            driver,
            reply: call.reply,
            _shutdown: shutdown,
        })
    }
    pub(in crate::runtime_cli) async fn finish(self, status: u16, body: Vec<u8>) {
        let _ = self.reply.send((
            status,
            if status == 500 && body.is_empty() {
                HeaderMap::new()
            } else {
                self.response_headers
            },
            ReplyBody::Full(body),
        ));
        let _ = self._shutdown.send(true);
        self.driver.await;
    }
}
