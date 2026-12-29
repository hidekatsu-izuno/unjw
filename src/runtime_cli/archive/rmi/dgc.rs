//! JRMP distributed leases for TCP and standard TLS endpoints. WasmGC holds one
//! external reference per NetworkRef. Duplicate lookups share its lifetime.
use super::{Socket, exchange, reply, token_parts};
use std::{
    collections::HashMap,
    sync::{Arc, Weak},
    time::Duration,
};
use tokio::sync::oneshot;
use wasmtime_wasi::runtime::in_tokio;

const INTERFACE_HASH: i64 = -669196253586618813;
const REQUEST_MS: i64 = 600_000;
const DGC_ID: [u8; 22] = {
    let mut id = [0; 22];
    id[7] = 2;
    id
};

pub(super) type Owner = Arc<oneshot::Sender<()>>;

#[derive(Default)]
pub(crate) struct Leases {
    vmid: Option<[u8; 22]>,
    sequence: i64,
    live: HashMap<(Vec<u8>, bool), Weak<oneshot::Sender<()>>>,
}

impl Leases {
    pub(super) fn acquire(
        &mut self,
        token: Vec<u8>,
        secure: bool,
        initial: Option<Arc<Socket>>,
    ) -> Option<Owner> {
        let (_, _, id) = token_parts(&token)?;
        if id[8..].iter().all(|b| *b == 0) {
            // Well-known IDs have no allocated UID or distributed lifetime.
            return None;
        }
        let key = (token.clone(), secure);
        if let Some(existing) = self
            .live
            .get(&key)
            .and_then(Weak::upgrade)
            .filter(|owner| !owner.is_closed())
        {
            return Some(existing);
        }
        // Check for an existing TLS lease before the guest opens a socket.
        // A missing TLS socket must never result in a plain TCP connection.
        if secure && initial.is_none() {
            return None;
        }
        self.live.retain(|_, lease| lease.strong_count() != 0);
        let vmid = match self.vmid {
            Some(id) => id,
            None => {
                let mut id = [0; 22];
                crate::runtime_cli::entropy::rand_bytes(&mut id).ok()?;
                self.vmid = Some(id);
                id
            }
        };
        self.sequence = self.sequence.checked_add(1)?;
        let sequence = self.sequence;
        // Background renewal cannot enter the Wasm store to run JSSE
        // callbacks. Reuse the connection authenticated by the guest.
        let owner = Lease {
            stream: initial,
            token,
            vmid,
            sequence,
        }
        .start()?;
        self.live.insert(key, Arc::downgrade(&owner));
        Some(owner)
    }
}

struct Lease {
    stream: Option<Arc<Socket>>,
    token: Vec<u8>,
    vmid: [u8; 22],
    sequence: i64,
}

impl Lease {
    fn start(self) -> Option<Owner> {
        in_tokio(async move {
            if let Some(socket) = &self.stream {
                tokio::time::timeout(Duration::from_secs(10), handshake(socket))
                    .await
                    .ok()??;
            }
            let duration = self.dirty().await;
            // A failed stream cannot be retried in place. The caller closes
            // it and can reconnect through the Java factory on the next call.
            if self.stream.is_some() && duration.is_none() {
                return None;
            }
            let (sender, released) = oneshot::channel();
            tokio::spawn(self.renew(duration, released));
            Some(Arc::new(sender))
        })
    }

    async fn call(&self, dirty: bool) -> Option<Vec<u8>> {
        let (host, port, id) = token_parts(&self.token)?;
        let args = arguments(id, self.sequence, &self.vmid, dirty);
        if let Some(socket) = &self.stream {
            return tokio::time::timeout(
                Duration::from_secs(10),
                stream_call(socket, dirty, &args, &self.vmid),
            )
            .await
            .ok()?;
        }
        let result = exchange(
            host,
            port,
            None,
            &DGC_ID,
            i32::from(dirty),
            INTERFACE_HASH,
            &args,
        )
        .await;
        result.ok()
    }

    async fn dirty(&self) -> Option<Duration> {
        let bytes = self.call(true).await?;
        let mut body = reply(&bytes).ok()?.strip_prefix(LEASE)?;
        let ms = i64::from_be_bytes(body.split_off(..8)?.try_into().ok()?);
        // A lease response contains only the duration and our original
        // VMID. Verify its fixed serialization without loading Java classes.
        let mut expected = Vec::new();
        write_vmid(&mut expected, &self.vmid, false);
        if body != expected || ms <= 0 {
            return None;
        }
        Some(Duration::from_millis(ms.min(REQUEST_MS) as u64))
    }

    async fn renew(self, mut duration: Option<Duration>, mut released: oneshot::Receiver<()>) {
        let mut backoff = Duration::from_secs(1);
        loop {
            let delay = match duration {
                Some(lease) => {
                    backoff = Duration::from_secs(1);
                    (lease / 2).max(Duration::from_millis(50))
                }
                None => {
                    let retry = backoff;
                    backoff = (backoff * 2).min(Duration::from_secs(60));
                    retry
                }
            };
            // Keep the JRMP stream below the transport idle timeout.
            let delay = if self.stream.is_some() {
                delay.min(Duration::from_secs(30))
            } else {
                delay
            };
            tokio::select! {
                _ = &mut released => break,
                _ = tokio::time::sleep(delay) => {
                    duration = self.dirty().await;
                    if self.stream.is_some() && duration.is_none() {
                        break;
                    }
                },
            }
        }
        // Mark the handle stale before closing the transport. The next
        // guest call can re-enter createSocket even if shutdown takes time.
        released.close();
        // Keep the generation number on renewal and clean. An earlier
        // generation's delayed clean must not remove a new registration.
        if duration.is_some() || self.stream.is_none() {
            let _ = self.call(false).await;
        }
        if let Some(socket) = self.stream {
            let _ = socket.close().await;
        }
    }
}

// ObjectOutputStream descriptors with null JRMP codebase annotations.
// The ObjID array introduces UID's field type at handle 3 and its class
// descriptor at handle 5. A standalone return stream defines both inline.
const IDS: &[u8] = b"ur\x00\x18[Ljava.rmi.server.ObjID;\x87\x13\x00\xb8\xd0\x2c\x64\x7e\x02\x00\x00pxp\x00\x00\x00\x01\
    sr\x00\x15java.rmi.server.ObjID\xa7\x5e\xfa\x12\x8d\xdc\xe5\x5c\x02\x00\x02J\x00\x06objNumL\x00\x05space";
const UID_TYPE: &[u8] = b"t\x00\x15Ljava/rmi/server/UID;";
const UID: &[u8] = b"sr\x00\x13java.rmi.server.UID\x0f\x12\x70\x0d\xbf\x36\x4f\x12\x02\x00\x03S\x00\x05countJ\x00\x04timeI\x00\x06uniquepxp";
const LEASE: &[u8] = b"sr\x00\x12java.rmi.dgc.Lease\xb0\xb5\xe2\x66\x0c\x4a\xdc\x34\x02\x00\x02J\x00\x05valueL\x00\x04vmidt\x00\x13Ljava/rmi/dgc/VMID;pxp";
const VMID: &[u8] = b"sr\x00\x11java.rmi.dgc.VMID\xf8\x86\x5b\xaf\xa4\xa5\x6d\xb6\x02\x00\x02[\x00\x04addrt\x00\x02[BL\x00\x03uid";
const ADDRESS: &[u8] =
    b"pxpur\x00\x02[B\xac\xf3\x17\xf8\x06\x08\x54\xe0\x02\x00\x00pxp\x00\x00\x00\x08";

fn write_vmid(out: &mut Vec<u8>, vmid: &[u8; 22], shared: bool) {
    out.extend(VMID);
    out.extend(if shared { b"q\x00~\x00\x03" } else { UID_TYPE });
    out.extend(ADDRESS);
    out.extend(&vmid[..8]);
    out.extend(if shared { b"sq\x00~\x00\x05" } else { UID });
    out.extend(&vmid[8..]);
}

fn arguments(id: &[u8; 22], sequence: i64, vmid: &[u8; 22], dirty: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(410);
    out.extend(IDS);
    out.extend(UID_TYPE);
    out.extend(b"pxp");
    out.extend(&id[..8]);
    out.extend(UID);
    // UID.write uses unique/time/count, default serialization sorts fields.
    out.extend(&id[20..]);
    out.extend(&id[12..20]);
    out.extend(&id[8..12]);
    out.extend([0x77, 8]);
    out.extend(sequence.to_be_bytes());
    if dirty {
        out.extend(LEASE);
        out.extend(REQUEST_MS.to_be_bytes());
    }
    write_vmid(&mut out, vmid, true);
    if !dirty {
        out.extend([0x77, 1, 0]);
    }
    out
}

// Each factory connection has an independent VMID. Two factories may map
// identical advertised endpoints to different servers, or vice versa.
pub(super) fn acquire_stream(token: Vec<u8>, socket: Arc<Socket>) -> Option<Owner> {
    let (_, _, id) = token_parts(&token)?;
    if id[8..].iter().all(|b| *b == 0) {
        return None;
    }
    let mut vmid = [0; 22];
    crate::runtime_cli::entropy::rand_bytes(&mut vmid).ok()?;
    Lease {
        token,
        vmid,
        sequence: 1,
        stream: Some(socket),
    }
    .start()
}

async fn read_exact(socket: &Socket, mut bytes: &mut [u8]) -> Option<()> {
    while !bytes.is_empty() {
        let n = socket.read(bytes).await.ok()?;
        if n == 0 {
            return None;
        }
        bytes = &mut bytes[n..];
    }
    Some(())
}

async fn handshake(socket: &Socket) -> Option<()> {
    socket.write(b"JRMI\x00\x02\x4b").await.ok()?;
    let mut ack = [0; 3];
    read_exact(socket, &mut ack).await?;
    if ack[0] != 0x4e {
        return None;
    }
    // Consume the peer's writeUTF address and port. No callback listener.
    let n = u16::from_be_bytes([ack[1], ack[2]]) as usize;
    read_exact(socket, &mut vec![0; n + 4]).await?;
    socket.write(&[0; 6]).await.ok()
}

async fn stream_call(
    socket: &Socket,
    dirty: bool,
    args: &[u8],
    vmid: &[u8; 22],
) -> Option<Vec<u8>> {
    let mut request = b"\x50\xac\xed\x00\x05\x77\x22".to_vec();
    request.extend(DGC_ID);
    request.extend(i32::from(dirty).to_be_bytes());
    request.extend(INTERFACE_HASH.to_be_bytes());
    request.extend(args);
    socket.write(&request).await.ok()?;
    // StreamProtocol has no length prefix. Both DGC results have fixed
    // layouts. Discard the connection on any unexpected reply.
    let mut response = vec![0; 22];
    read_exact(socket, &mut response).await?;
    reply(&response).ok()?;
    if dirty {
        let mut body = Vec::new();
        write_vmid(&mut body, vmid, false);
        response.resize(22 + LEASE.len() + 8 + body.len(), 0);
        read_exact(socket, &mut response[22..]).await?;
    }
    Some(response)
}
