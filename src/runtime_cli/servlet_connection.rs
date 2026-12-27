use std::{
    cell::OnceCell,
    net::SocketAddr,
    sync::{
        Arc,
        atomic::{AtomicI64, AtomicU8, Ordering},
    },
};

use hyper::{Version, http::uri::PathAndQuery};
use tokio::sync::watch;
use wasmtime::component::Linker;

use super::{http_host::HostState, servlet_path::RoutePath};

#[derive(Clone, Copy)]
pub(super) struct SocketConnection {
    id: i64,
    remote: SocketAddr,
    local: Option<SocketAddr>,
    secure: bool,
}

impl SocketConnection {
    pub(super) fn new(remote: SocketAddr, local: Option<SocketAddr>, secure: bool) -> Self {
        static NEXT_ID: AtomicI64 = AtomicI64::new(1);
        Self {
            id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
            remote,
            local,
            secure,
        }
    }

    pub(super) fn remote(self) -> SocketAddr {
        self.remote
    }

    pub(super) fn id(self) -> i64 {
        self.id
    }

    pub(super) fn local(self) -> Option<SocketAddr> {
        self.local
    }

    pub(super) fn is_secure(self) -> bool {
        self.secure
    }
}

const REQUESTED: u8 = 1;
const AWAITING_HEADERS: u8 = 2;

struct CloseState {
    flags: AtomicU8,
    notify: watch::Sender<()>,
}

#[derive(Clone)]
pub(super) struct CloseConnection(Arc<CloseState>);

impl CloseConnection {
    pub(super) fn channel() -> (Self, watch::Receiver<()>) {
        let (notify, receiver) = watch::channel(());
        (
            Self(Arc::new(CloseState {
                flags: AtomicU8::new(0),
                notify,
            })),
            receiver,
        )
    }

    // Only wake Hyper for a close. Atomic read-modify-write orders a late
    // error with header delivery, so either request or headers_ready sends
    // the notification without locking a watch channel on normal responses.
    pub(super) fn begin_response(&self) {
        self.0.flags.fetch_or(AWAITING_HEADERS, Ordering::AcqRel);
    }

    pub(super) fn headers_ready(&self) {
        if self.0.flags.fetch_and(!AWAITING_HEADERS, Ordering::AcqRel) & REQUESTED != 0 {
            let _ = self.0.notify.send(());
        }
    }

    pub(super) fn request(&self) {
        if self.0.flags.fetch_or(REQUESTED, Ordering::AcqRel) == 0 {
            let _ = self.0.notify.send(());
        }
    }

    pub(super) fn requested(&self) -> bool {
        self.0.flags.load(Ordering::Acquire) & REQUESTED != 0
    }
}

pub(super) fn http_protocol(version: Version) -> &'static str {
    match version {
        Version::HTTP_09 => "HTTP/0.9",
        Version::HTTP_10 => "HTTP/1.0",
        Version::HTTP_11 => "HTTP/1.1",
        Version::HTTP_2 => "HTTP/2.0",
        Version::HTTP_3 => "HTTP/3.0",
        _ => "",
    }
}

#[derive(Default)]
pub(super) struct RequestConnection {
    generation: i64,
    request: Option<Connection>,
}

struct Connection {
    version: Version,
    id: i64,
    remote: Option<Endpoint>,
    local: Option<Endpoint>,
    target: Option<PathAndQuery>,
    route_path: OnceCell<RoutePath>,
}

struct Endpoint {
    socket: SocketAddr,
    address: OnceCell<String>,
}

impl Endpoint {
    fn new(socket: SocketAddr) -> Self {
        Self {
            socket,
            address: OnceCell::new(),
        }
    }

    fn address(&self) -> &str {
        self.address.get_or_init(|| self.socket.ip().to_string())
    }
}

impl RequestConnection {
    pub(super) fn begin(
        &mut self,
        version: Version,
        sockets: Option<SocketConnection>,
        target: Option<PathAndQuery>,
    ) {
        self.generation = self.generation.wrapping_add(1);
        if self.generation == 0 {
            self.generation = 1;
        }
        self.request = Some(Connection {
            version,
            id: sockets.map_or(0, |sockets| sockets.id),
            remote: sockets.map(|sockets| Endpoint::new(sockets.remote)),
            local: sockets.and_then(|sockets| sockets.local.map(Endpoint::new)),
            target,
            route_path: OnceCell::new(),
        });
    }

    pub(super) fn end(&mut self) {
        self.request = None;
    }

    fn current(&self) -> i64 {
        if self.request.is_some() {
            self.generation
        } else {
            0
        }
    }

    fn route_path(&self) -> &RoutePath {
        self.request
            .as_ref()
            .map_or(&RoutePath::Invalid, |request| {
                request
                    .route_path
                    .get_or_init(|| RoutePath::from_target(request.target.as_ref()))
            })
    }

    pub(super) fn canonical_path(&self) -> Option<&str> {
        let request = self.request.as_ref()?;
        match self.route_path() {
            RoutePath::Invalid => None,
            RoutePath::RequestPath => Some(request.target.as_ref().map_or("/", PathAndQuery::path)),
            RoutePath::Normalized(path) => Some(path),
        }
    }

    fn word(&self, generation: i64, field: i32, offset: i32) -> i64 {
        let Some(request) = self
            .request
            .as_ref()
            .filter(|_| generation == self.generation)
        else {
            return 0;
        };
        let text = match field {
            0 => http_protocol(request.version),
            1 => request.remote.as_ref().map_or("", Endpoint::address),
            2 => request.local.as_ref().map_or("", Endpoint::address),
            3 => {
                return request
                    .remote
                    .as_ref()
                    .map_or(0, |end| i64::from(end.socket.port()));
            }
            4 => {
                return request
                    .local
                    .as_ref()
                    .map_or(0, |end| i64::from(end.socket.port()));
            }
            5 => match request.version {
                Version::HTTP_09 => "http/0.9",
                Version::HTTP_10 => "http/1.0",
                Version::HTTP_11 => "http/1.1",
                Version::HTTP_2 => "h2c",
                Version::HTTP_3 => "h3",
                _ => "unknown",
            },
            6 => return request.id,
            _ => return 0,
        };
        text_word(text, offset)
    }
}

fn text_word(text: &str, offset: i32) -> i64 {
    let mut word = [0; 8];
    if let Some(tail) = text.as_bytes().get(offset as usize..) {
        let count = tail.len().min(word.len());
        word[..count].copy_from_slice(&tail[..count]);
    }
    i64::from_le_bytes(word)
}

pub(super) fn link(linker: &mut Linker<HostState>) -> anyhow::Result<()> {
    let mut root = linker.root();
    root.func_wrap("unjw-servlet-connection-current", |store, ()| {
        Ok((store.data().servlet_connection.current(),))
    })?;
    root.func_wrap(
        "unjw-servlet-connection-word",
        |store, (generation, field, offset): (i64, i32, i32)| {
            Ok((store
                .data()
                .servlet_connection
                .word(generation, field, offset),))
        },
    )?;
    root.func_wrap("unjw-servlet-path-length", |store, ()| {
        let length = match store.data().servlet_connection.route_path() {
            RoutePath::Invalid => -1,
            RoutePath::RequestPath => -2,
            RoutePath::Normalized(path) => i32::try_from(path.len())?,
        };
        Ok((length,))
    })?;
    root.func_wrap("unjw-servlet-path-word", |store, (offset,): (i32,)| {
        let word = match store.data().servlet_connection.route_path() {
            RoutePath::Normalized(path) => text_word(path, offset),
            RoutePath::Invalid | RoutePath::RequestPath => 0,
        };
        Ok((word,))
    })?;
    Ok(())
}

#[cfg(test)]
mod close_tests {
    use super::*;

    #[test]
    fn late_close_waits_for_headers_and_remains_visible() {
        let (close, receiver) = CloseConnection::channel();
        close.begin_response();
        close.request();
        assert!(close.requested());
        assert!(!receiver.has_changed().unwrap());
        close.headers_ready();
        assert!(receiver.has_changed().unwrap());
        assert!(close.requested());
    }

    #[test]
    fn normal_response_does_not_wake_the_driver() {
        let (close, receiver) = CloseConnection::channel();
        close.begin_response();
        close.headers_ready();
        assert!(!receiver.has_changed().unwrap());
        close.request();
        assert!(receiver.has_changed().unwrap());
    }
}
