//! Direct TLS connections with Apple Network.framework and default trust.
use std::{
    ffi::{CString, c_char, c_void},
    io,
    pin::Pin,
    task::{Context, Poll, ready},
};
use tokio::{
    io::{AsyncRead, AsyncWrite, ReadBuf},
    sync::oneshot,
};

pub use crate::secure_transport::upgrade;

type Callback = extern "C" fn(*mut c_void, i32, *const u8, usize);
type Completion = oneshot::Receiver<io::Result<Vec<u8>>>;
type Sender = oneshot::Sender<io::Result<Vec<u8>>>;
unsafe extern "C" {
    fn unjw_nw_connect(
        host: *const c_char,
        address: *const c_char,
        local: *const c_char,
        port: u16,
        prefer_h2: i32,
        tls13_only: i32,
        suites: *const u16,
        count: usize,
        roots: *const *const u8,
        lengths: *const usize,
        root_count: usize,
        context: *mut c_void,
        callback: Callback,
    ) -> *mut c_void;
    fn unjw_nw_receive(handle: *mut c_void, context: *mut c_void, callback: Callback);
    fn unjw_nw_send(
        handle: *mut c_void,
        data: *const u8,
        len: usize,
        context: *mut c_void,
        callback: Callback,
    );
    fn unjw_nw_metadata(handle: *mut c_void, leaf: i32, context: *mut c_void, callback: Callback);
    fn unjw_nw_close(handle: *mut c_void);
}
fn channel() -> (*mut c_void, Completion) {
    let (tx, rx) = oneshot::channel();
    (Box::into_raw(Box::new(tx)).cast(), rx)
}
extern "C" fn complete(context: *mut c_void, status: i32, bytes: *const u8, len: usize) {
    // SAFETY: Swift invokes this exactly once per channel. It lends a Data
    // slice for this callback only. A dropped receiver also releases its data.
    let sender = unsafe { Box::from_raw(context.cast::<Sender>()) };
    let result = if status != 0 {
        Err(io::Error::other("Network.framework TLS operation failed"))
    } else if len == 0 {
        Ok(Vec::new())
    } else if bytes.is_null() || len > 16384 {
        Err(io::ErrorKind::InvalidData.into())
    } else {
        // SAFETY: the Swift bytes.withUnsafeBytes callback owns len bytes.
        Ok(unsafe { std::slice::from_raw_parts(bytes, len) }.to_vec())
    };
    let _ = sender.send(result);
}
struct Connection(*mut c_void);
// SAFETY: NWConnection operations may run on any thread. Its callbacks run on
// a private serial queue. The handle has one owner and is released on drop.
unsafe impl Send for Connection {}
impl Drop for Connection {
    fn drop(&mut self) {
        // SAFETY: balance the passRetained in unjw_nw_connect.
        unsafe { unjw_nw_close(self.0) }
    }
}
pub struct Client {
    platform_trust: bool,
    connection: Connection,
    read: Option<Completion>,
    write: Option<Completion>,
    bytes: Vec<u8>,
    offset: usize,
    eof: bool,
    closed: bool,
}
pub async fn connect(host: &str, port: u16) -> io::Result<Client> {
    connect_http(host, port, false).await
}
pub async fn connect_http(host: &str, port: u16, prefer_h2: bool) -> io::Result<Client> {
    connect_to(host, None, port, prefer_h2, false).await
}
pub async fn connect_address(
    host: &str,
    address: std::net::SocketAddr,
    prefer_h2: bool,
) -> io::Result<Client> {
    connect_to(host, Some(address), address.port(), prefer_h2, false).await
}
/// Keep the original DNS name for SNI and trust when connecting to a pinned address.
pub async fn connect_to(
    host: &str,
    endpoint: Option<std::net::SocketAddr>,
    port: u16,
    prefer_h2: bool,
    tls13_only: bool,
) -> io::Result<Client> {
    connect_bound(host, endpoint, port, prefer_h2, tls13_only, None, None).await
}

/// Bind to the requested source address or fail without retrying unbound.
pub async fn connect_bound(
    host: &str,
    endpoint: Option<std::net::SocketAddr>,
    port: u16,
    prefer_h2: bool,
    tls13_only: bool,
    local: Option<std::net::SocketAddr>,
    ciphers: Option<&[&str]>,
) -> io::Result<Client> {
    connect_with_anchors(
        host, endpoint, port, prefer_h2, tls13_only, local, ciphers, None,
    )
    .await
}

pub async fn connect_with_anchors(
    host: &str,
    endpoint: Option<std::net::SocketAddr>,
    port: u16,
    prefer_h2: bool,
    tls13_only: bool,
    local: Option<std::net::SocketAddr>,
    ciphers: Option<&[&str]>,
    anchors: Option<&[Vec<u8>]>,
) -> io::Result<Client> {
    if anchors.is_some_and(|roots| roots.is_empty()) {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    if local.is_some_and(|a| a.port() != 0)
        || [local, endpoint]
            .into_iter()
            .flatten()
            .any(|a| matches!(a, std::net::SocketAddr::V6(ip) if ip.scope_id()!=0))
    {
        return Err(io::ErrorKind::Unsupported.into());
    }
    if endpoint.is_some_and(|a| a.port() != port) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let source = local
        .map(|a| CString::new(a.ip().to_string()))
        .transpose()?;
    let ip = endpoint.map(|a| a.ip());
    let address = ip.map(|ip| CString::new(ip.to_string())).transpose()?;
    if host.is_empty() || port == 0 {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let ids: Vec<_> = ciphers
        .unwrap_or_default()
        .iter()
        .filter_map(|name| crate::records::suite_id(name))
        .filter(|id| !tls13_only || (0x1301..=0x1303).contains(id))
        .collect();
    if ciphers.is_some() && ids.is_empty() {
        return Err(io::ErrorKind::Unsupported.into());
    }
    let name = CString::new(host)?;
    let (ctx, rx) = channel();
    let handle = {
        let roots = anchors.unwrap_or_default();
        let pointers: Vec<_> = roots.iter().map(Vec::as_ptr).collect();
        let lengths: Vec<_> = roots.iter().map(Vec::len).collect();
        // SAFETY: Swift copies the borrowed DER, IDs and C strings synchronously.
        // On failure it takes no context. No pointer array survives this scope.
        unsafe {
            unjw_nw_connect(
                name.as_ptr(),
                address.as_ref().map_or(std::ptr::null(), |a| a.as_ptr()),
                source.as_ref().map_or(std::ptr::null(), |a| a.as_ptr()),
                port,
                i32::from(prefer_h2),
                i32::from(tls13_only),
                ids.as_ptr(),
                ids.len(),
                pointers.as_ptr(),
                lengths.as_ptr(),
                roots.len(),
                ctx,
                complete,
            )
        }
    };
    if handle.is_null() {
        complete(ctx, -1, std::ptr::null(), 0);
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let connection = Connection(handle);
    rx.await.map_err(io::Error::other)??;
    let client = Client {
        platform_trust: anchors.is_none(),
        connection,
        read: None,
        write: None,
        bytes: Vec::new(),
        offset: 0,
        eof: false,
        closed: false,
    };
    if !ids.is_empty() {
        // A TLS 1.3 handshake can select a different suite despite the
        // protocol options. Never return that connection to the HTTP caller.
        let chosen = client.negotiated_cipher()?.1;
        if !ids.contains(&chosen) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("negotiated TLS cipher suite {chosen:#06x} outside the requested list"),
            ));
        }
    }
    Ok(client)
}
impl Client {
    pub fn platform_trust(&self) -> bool {
        self.platform_trust
    }
    fn metadata(&self, field: i32) -> io::Result<Vec<u8>> {
        extern "C" fn save(ctx: *mut c_void, code: i32, bytes: *const u8, len: usize) {
            if code != 0 || len > 1024 * 1024 || (len > 0 && bytes.is_null()) {
                return;
            }
            // SAFETY: the Swift function calls back synchronously, and the
            // borrowed metadata is valid only for the duration of this call.
            let out = unsafe { &mut *ctx.cast::<Option<Vec<u8>>>() };
            *out = Some(if len == 0 {
                Vec::new()
            } else {
                // SAFETY: bytes points at len initialized bytes in Swift.
                unsafe { std::slice::from_raw_parts(bytes, len) }.to_vec()
            });
        }
        let mut out: Option<Vec<u8>> = None;
        // SAFETY: the handle stays owned by self and Swift does not retain out.
        unsafe {
            unjw_nw_metadata(
                self.connection.0,
                field,
                std::ptr::from_mut(&mut out).cast(),
                save,
            )
        };
        out.ok_or_else(|| io::Error::other("Network.framework TLS metadata unavailable"))
    }
    pub fn alpn(&self) -> io::Result<Option<Vec<u8>>> {
        let name = self.metadata(0)?;
        Ok((!name.is_empty()).then_some(name))
    }
    pub fn peer_certificate(&self) -> io::Result<Vec<u8>> {
        self.metadata(1)
    }
    pub fn negotiated_cipher(&self) -> io::Result<(&'static str, u16)> {
        let bytes = self.metadata(2)?;
        let [major, minor, high, low] = bytes.as_slice() else {
            return Err(io::ErrorKind::InvalidData.into());
        };
        let version = match (*major, *minor) {
            (3, 3) => "TLSv1.2",
            (3, 4) => "TLSv1.3",
            _ => return Err(io::ErrorKind::Unsupported.into()),
        };
        Ok((version, u16::from_be_bytes([*high, *low])))
    }
    pub fn peer_chain(&self) -> io::Result<Vec<Vec<u8>>> {
        let bytes = self.metadata(3)?;
        let mut input = bytes.as_slice();
        let mut chain = Vec::new();
        while !input.is_empty() {
            let (len, rest) = input
                .split_first_chunk::<4>()
                .ok_or(io::ErrorKind::InvalidData)?;
            let (cert, tail) = rest
                .split_at_checked(u32::from_be_bytes(*len) as usize)
                .ok_or(io::ErrorKind::InvalidData)?;
            if cert.is_empty() {
                return Err(io::ErrorKind::InvalidData.into());
            }
            chain.push(cert.to_vec());
            input = tail;
        }
        if chain.is_empty() {
            return Err(io::ErrorKind::InvalidData.into());
        }
        Ok(chain)
    }
}
impl AsyncRead for Client {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        if this.eof || buf.remaining() == 0 {
            return Poll::Ready(Ok(()));
        }
        if this.offset == this.bytes.len() {
            let rx = this.read.get_or_insert_with(|| {
                let (ctx, rx) = channel();
                // SAFETY: the retained connection accepts one receive and owns ctx until completion.
                unsafe {
                    unjw_nw_receive(this.connection.0, ctx, complete);
                }
                rx
            });
            let result = ready!(Pin::new(rx).poll(cx));
            this.read = None;
            this.bytes = result.map_err(io::Error::other)??;
            this.offset = 0;
            this.eof = this.bytes.is_empty();
        }
        let n = buf.remaining().min(this.bytes.len() - this.offset);
        buf.put_slice(&this.bytes[this.offset..this.offset + n]);
        this.offset += n;
        Poll::Ready(Ok(()))
    }
}
impl AsyncWrite for Client {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        if self.closed {
            return Poll::Ready(Err(io::ErrorKind::BrokenPipe.into()));
        }
        ready!(self.as_mut().poll_flush(cx))?;
        if buf.is_empty() {
            return Poll::Ready(Ok(0));
        }
        let n = buf.len().min(16384);
        let (ctx, rx) = channel();
        // SAFETY: Swift copies n bytes synchronously, then owns the callback context.
        unsafe {
            unjw_nw_send(self.connection.0, buf.as_ptr(), n, ctx, complete);
        }
        self.write = Some(rx);
        Poll::Ready(Ok(n))
    }
    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        if let Some(rx) = &mut self.write {
            let result = ready!(Pin::new(rx).poll(cx));
            self.write = None;
            result.map_err(io::Error::other)??;
        }
        Poll::Ready(Ok(()))
    }
    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        ready!(self.as_mut().poll_flush(cx))?;
        if !self.closed {
            self.closed = true;
            let (ctx, rx) = channel();
            // SAFETY: null and zero denote a final message without content.
            unsafe {
                unjw_nw_send(self.connection.0, std::ptr::null(), 0, ctx, complete);
            }
            self.write = Some(rx);
        }
        self.poll_flush(cx)
    }
}

/// Inbound TLS on a TCP stream already accepted by the Servlet listener.
#[derive(Clone)]
pub struct Server(
    security_framework::identity::SecIdentity,
    Option<std::sync::Arc<[security_framework::certificate::SecCertificate]>>,
);

impl Server {
    pub fn from_certificate(der: &[u8]) -> io::Result<Self> {
        use security_framework::item::{
            ItemClass, ItemSearchOptions, Limit, Reference, SearchResult,
        };
        let items = ItemSearchOptions::new()
            .class(ItemClass::identity())
            .load_refs(true)
            .limit(Limit::All)
            .search()
            .map_err(io::Error::other)?;
        let identity = items
            .into_iter()
            .find_map(|item| match item {
                SearchResult::Ref(Reference::Identity(id))
                    if id.certificate().ok()?.to_der().as_slice() == der =>
                {
                    Some(id)
                }
                _ => None,
            })
            .ok_or(io::ErrorKind::NotFound)?;
        // Fail startup immediately when the selected identity cannot be used.
        crate::records::Engine::apple_server(&identity, &[])?;
        Ok(Self(identity, None))
    }

    pub fn with_client_anchors(mut self, roots: &[Vec<u8>]) -> io::Result<Self> {
        use security_framework::certificate::SecCertificate;
        if roots.is_empty() {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let anchors = roots
            .iter()
            .map(|der| {
                let cert = SecCertificate::from_der(der).map_err(io::Error::other)?;
                if cert.to_der() != *der {
                    return Err(io::ErrorKind::InvalidData.into());
                }
                Ok(cert)
            })
            .collect::<io::Result<Vec<_>>>()?;
        self.1 = Some(anchors.into());
        Ok(self)
    }

    pub async fn accept<S: AsyncRead + AsyncWrite + Unpin>(
        &self,
        stream: S,
    ) -> io::Result<crate::records::Tunnel<S>> {
        let engine = crate::records::Engine::server_with_anchors(&self.0, &[], self.1.clone())?;
        crate::records::handshake(stream, engine).await
    }
}
