//! Body frame ownership and byte transfers for the binary Servlet and HTTP runtime.

use std::{
    future::poll_fn,
    pin::Pin,
    task::{Context, Poll, ready},
};

use hyper::{
    HeaderMap,
    body::{Body, Bytes},
};
pub(super) use unjw_host_wasmtime::{GuestBytes, bytes_array};
use wasmtime_wasi_http::{Error, WasiBody};

#[derive(Default)]
pub(super) struct BodyFrames {
    stream: Option<WasiBody>,
    pending: Bytes,
    trailers: Option<HeaderMap>,
    aborted: bool,
}

impl BodyFrames {
    pub(super) fn new(stream: WasiBody) -> Self {
        Self {
            stream: Some(stream),
            ..Self::default()
        }
    }

    pub(super) fn available(&self) -> usize {
        self.pending.len()
    }

    pub(super) fn at_end(&self) -> bool {
        self.pending.is_empty() && self.stream.as_ref().is_none_or(Body::is_end_stream)
    }

    pub(super) fn completed(&self) -> bool {
        !self.aborted && self.at_end()
    }

    pub(super) fn trailers(&self) -> Option<&HeaderMap> {
        self.trailers.as_ref()
    }

    pub(super) fn discard(&mut self) {
        self.aborted = !self.completed();
        self.stream = None;
        self.pending = Bytes::new();
    }

    pub(super) async fn read(&mut self, limit: usize) -> std::result::Result<Bytes, Error> {
        if limit == 0 {
            return Ok(Bytes::new());
        }
        self.fill().await?;
        Ok(self.take(limit))
    }

    pub(super) async fn fill(&mut self) -> std::result::Result<(), Error> {
        poll_fn(|cx| self.poll_fill(cx)).await
    }

    pub(super) fn take(&mut self, limit: usize) -> Bytes {
        self.pending.split_to(limit.min(self.pending.len()))
    }

    pub(super) fn poll_fill(
        &mut self,
        cx: &mut Context<'_>,
    ) -> Poll<std::result::Result<(), Error>> {
        while self.pending.is_empty() {
            let Some(stream) = &mut self.stream else {
                break;
            };
            match ready!(Pin::new(stream).poll_frame(cx)) {
                Some(Ok(frame)) => match frame.into_data() {
                    Ok(data) => self.pending = data,
                    Err(frame) => {
                        if let Ok(trailers) = frame.into_trailers() {
                            self.trailers = Some(trailers);
                        }
                    }
                },
                Some(Err(error)) => {
                    self.aborted = true;
                    self.stream = None;
                    return Poll::Ready(Err(error));
                }
                None => self.stream = None,
            }
        }
        Poll::Ready(Ok(()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::collections::VecDeque;

    use http_body_util::{BodyExt, Full};
    use hyper::body::Frame;

    #[tokio::test]
    async fn splitting_a_frame_keeps_its_remaining_bytes_owned() {
        let payload = Bytes::from_static(b"abcdef");
        let mut body = BodyFrames::new(
            Full::new(payload.clone())
                .map_err(|never| match never {})
                .boxed_unsync(),
        );
        let first = body.read(2).await.unwrap();
        assert_eq!(first.as_ptr(), payload.as_ptr());
        assert_eq!(first, "ab");
        assert_eq!(body.available(), 4);
        assert!(!body.at_end());

        let rest = body.read(16).await.unwrap();
        assert_eq!(rest, "cdef");
        assert!(body.at_end());
        assert!(body.read(1).await.unwrap().is_empty());
        assert_eq!(first, "ab");
    }

    #[tokio::test]
    async fn trailers_follow_all_body_bytes_and_survive_close_after_eof() {
        struct Frames(VecDeque<Result<Frame<Bytes>, Error>>);

        impl Body for Frames {
            type Data = Bytes;
            type Error = Error;

            fn poll_frame(
                mut self: Pin<&mut Self>,
                _: &mut Context<'_>,
            ) -> Poll<Option<Result<Frame<Bytes>, Error>>> {
                Poll::Ready(self.0.pop_front())
            }
        }

        let mut trailers = HeaderMap::new();
        trailers.insert("x-digest", "done".parse().unwrap());
        let mut body = BodyFrames::new(
            Frames(VecDeque::from([
                Ok(Frame::data(Bytes::from_static(b"abc"))),
                Ok(Frame::trailers(trailers)),
            ]))
            .boxed_unsync(),
        );
        assert_eq!(body.read(16).await.unwrap(), "abc");
        assert!(!body.completed());
        assert!(body.trailers().is_none());
        assert!(body.read(16).await.unwrap().is_empty());
        assert!(body.completed());
        body.discard();
        assert!(body.completed());
        assert_eq!(body.trailers().unwrap()["x-digest"], "done");

        let mut aborted = BodyFrames::new(
            Frames(VecDeque::from([
                Ok(Frame::data(Bytes::from_static(b"abc"))),
                Err(Error::ConnectionTerminated),
            ]))
            .boxed_unsync(),
        );
        assert_eq!(aborted.read(16).await.unwrap(), "abc");
        assert!(aborted.read(16).await.is_err());
        assert!(!aborted.completed());
        aborted.discard();
        assert!(!aborted.completed());
    }
}
