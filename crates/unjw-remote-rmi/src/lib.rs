//! Per-Wasm-instance JRMP server. Guest handles never designate host sockets.
//! The guest supplies Java object streams, JSSE and application callbacks.
pub mod api;
pub mod binding;
mod endpoint;
mod leases;
mod wire;
use leases::Leases;
use std::{collections::HashMap, time::Instant};

// ObjID.write: object number followed by the unique, time and count of its UID.
type Id = [u8; 22];

#[derive(Default)]
pub struct Servers {
    next: i64,
    servers: HashMap<i64, Server>,
}

struct Server {
    id: Id,
    endpoint: Vec<u8>,
    tls: bool,
    leases: Leases,
    peers: endpoint::Peers,
    next_sweep: Instant,
}

// Event codes shared with the host adapter and previously compiled applications.
pub mod event {
    pub const OPEN: i32 = 0;
    pub const CLOSE: i32 = 1;
    pub const SWEEP: i32 = 2;
    pub const HANDSHAKE: i32 = 3;
    pub const OPERATION: i32 = 4;
    pub const DISPATCH: i32 = 5;
    pub const RESOLVE: i32 = 6;
    pub const AUTHENTICATED: i32 = 7;
    pub const RELEASE: i32 = 8;
    pub const RENEW: i32 = 9;
    pub const SUCCESS: i32 = 10;
    pub const FAILURE: i32 = 11;
    pub const BEGIN_ROUND: i32 = 12;
    pub const ACCEPT: i32 = 13;
    pub const NEXT: i32 = 14;
    pub const DISCONNECT: i32 = 15;
    pub const FILTER: i32 = 16;
    pub const CALL_HEADER: i32 = 17;
    pub const BOOLEAN: i32 = 18;
    pub const NO_VALUE: i32 = 19;
}
use event::*;

// Callback codes shared with the guest binding. A negative value instructs
// the binding to write that many bytes verbatim, zero closes the peer.
#[repr(i64)]
#[derive(Clone, Copy)]
pub enum Action {
    Single = 2,
    Call,
    Ack,
    List,
    Lookup,
    Clean,
    Dirty,
    Version,
    Authenticate,
    Connection,
    Void,
    Domain,
    Domains,
    Count,
    Attribute,
    Attributes,
    Registered,
    Info,
    Instance,
    InstanceOf,
    QueryNames,
    QueryBeans,
    ReadOnly,
    NotBound,
    Unknown,
    Expired,
    Unsupported,
}
use Action::*;

fn packet(bytes: Vec<u8>) -> (i64, Vec<u8>) {
    (-(bytes.len() as i64), bytes)
}
fn action(a: Action) -> (i64, Vec<u8>) {
    (a as i64, vec![])
}

impl Servers {
    pub fn request(&mut self, handle: i64, event: i32, data: &[u8]) -> (i64, Vec<u8>) {
        self.process(handle, event, data, Instant::now())
            .unwrap_or_default()
    }

    fn process(
        &mut self,
        handle: i64,
        event: i32,
        data: &[u8],
        now: Instant,
    ) -> Option<(i64, Vec<u8>)> {
        if event == OPEN {
            let (id, rest) = data.split_first_chunk::<22>()?;
            let (&tls, endpoint) = rest.split_first()?;
            if !(7..=512).contains(&endpoint.len()) {
                return None;
            }
            self.next = self.next.checked_add(1)?;
            self.servers.insert(
                self.next,
                Server {
                    id: *id,
                    tls: tls != 0,
                    endpoint: endpoint.to_vec(),
                    leases: Leases::default(),
                    peers: endpoint::Peers::default(),
                    next_sweep: now,
                },
            );
            return Some((self.next, vec![]));
        }
        if event == CLOSE {
            self.servers.remove(&handle);
            return Some((0, vec![]));
        }
        let s = self.servers.get_mut(&handle)?;
        Some(match event {
            SWEEP | BEGIN_ROUND => {
                if now >= s.next_sweep {
                    s.leases.sweep(now);
                    s.next_sweep = now + std::time::Duration::from_secs(1);
                }
                let pending = !s.leases.clients_empty();
                let value = if event == SWEEP {
                    i64::from(pending)
                } else {
                    s.peers.begin_round(pending)
                };
                (value, vec![])
            }
            ACCEPT => (s.peers.accept(), vec![]),
            NEXT => (s.peers.next(), vec![]),
            DISCONNECT => {
                let [slot] = data else {
                    return None;
                };
                s.peers.disconnect(*slot)?;
                (1, vec![])
            }
            FILTER => (i64::from(endpoint::allow_input(data)), vec![]),
            HANDSHAKE => match data.strip_prefix(b"JRMI\0\x02")? {
                [0x4b, peer @ ..] if peer.len() <= 512 => {
                    let mut ack = vec![0x4e];
                    ack.extend(peer);
                    packet(ack)
                }
                [0x4c, ..] => action(Single),
                _ => return None,
            },
            OPERATION => match data {
                [0x50] => action(Call),
                [0x52] => packet(vec![0x53]),
                [0x54] => action(Ack),
                _ => return None,
            },
            DISPATCH => s.dispatch(data, now)?,
            CALL_HEADER => {
                let (action, bytes) = s.dispatch(data, now)?;
                match action {
                    n if n == Version as i64 => packet(wire::result(&[], Some(b"\0\x031.0"))),
                    n if n == Connection as i64 => packet(wire::result(&[], Some(&bytes))),
                    n if n == Void as i64 => packet(wire::result(&[], None)),
                    _ => (action, bytes),
                }
            }
            BOOLEAN if matches!(data, [0] | [1]) => packet(wire::result(data, None)),
            NO_VALUE => packet(wire::result(&[], None)),
            RESOLVE if data == b"\0\x06jmxrmi" => packet(wire::stub(s, s.id)),
            RESOLVE => action(NotBound),
            AUTHENTICATED => {
                let id = data.try_into().ok()?;
                s.leases.open(id, now);
                packet(wire::stub(s, id))
            }
            RELEASE | RENEW => {
                let (seq, rest) = data.split_first_chunk::<8>()?;
                let sequence = i64::from_be_bytes(*seq);
                let (&strong, rest) = rest.split_first()?;
                let (length, rest) = rest.split_first_chunk::<2>()?;
                let (owner, targets) =
                    rest.split_at_checked(u16::from_be_bytes(*length) as usize)?;
                let (ids, tail) = targets.as_chunks::<22>();
                if !tail.is_empty() || ids.len() > 4096 || owner.is_empty() {
                    return None;
                }
                if event == RELEASE {
                    s.leases.clean(ids, sequence, owner, strong != 0, now);
                    action(Void)
                } else {
                    s.leases.dirty(ids, sequence, owner, now);
                    (leases::TERM.as_millis() as i64, vec![])
                }
            }
            SUCCESS | FAILURE => {
                let mut header = vec![0x51];
                header.extend(wire::RETURN);
                if event == FAILURE {
                    header[1] = 2;
                }
                (header.len() as i64, header)
            }
            _ => return None,
        })
    }
}

impl Server {
    fn dispatch(&mut self, data: &[u8], now: Instant) -> Option<(i64, Vec<u8>)> {
        let (id, rest) = data.split_first_chunk::<22>()?;
        let (op, hash) = rest.split_first_chunk::<4>()?;
        let op = i32::from_be_bytes(*op);
        let method = i64::from_be_bytes(hash.try_into().ok()?);
        let mut dgc = [0; 22];
        dgc[7] = 2;
        let a = if *id == [0; 22] && method == 4905912898345647071 {
            match op {
                1 => List,
                2 => Lookup,
                _ => ReadOnly,
            }
        } else if *id == dgc && method == -669196253586618813 {
            match op {
                0 => Clean,
                1 => Dirty,
                _ => Unknown,
            }
        } else if op != -1 {
            Unknown
        } else if *id == self.id {
            match method {
                -8081107751519807347 => Version,
                -1089742558549201240 => Authenticate,
                _ => Unknown,
            }
        } else if let Some(serial) = self.leases.lookup(id, now) {
            match method {
                -67907180346059933 => {
                    let mut name = vec![];
                    wire::utf(&mut name, &format!("rmi:  {serial}"));
                    return Some((Connection as i64, name));
                }
                -4742752445160157748 => {
                    self.leases.close(id);
                    Void
                }
                6047668923998658472 => Domain,
                -6662314179953625551 => Domains,
                -2042362057335820635 => Count,
                -1089783104982388203 => Attribute,
                6285293806596348999 => Attributes,
                8325683335228268564 => Registered,
                -7404813916326233354 => Info,
                6950095694996159938 => Instance,
                -2147516868461740814 => InstanceOf,
                9152567528369059802 => QueryNames,
                2915881009400597976 => QueryBeans,
                _ => Unsupported,
            }
        } else {
            Expired
        };
        Some(action(a))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open(servers: &mut Servers, tls: bool) -> i64 {
        let mut input = vec![3; 22];
        input.push(tls as u8);
        wire::utf(&mut input, "127.0.0.1");
        input.extend(8080i32.to_be_bytes());
        servers.request(0, OPEN, &input).0
    }

    fn call(id: Id, op: i32, method: i64) -> Vec<u8> {
        let mut data = id.to_vec();
        data.extend(op.to_be_bytes());
        data.extend(method.to_be_bytes());
        data
    }

    #[test]
    fn registry_and_transport() {
        let mut servers = Servers::default();
        for tls in [false, true] {
            let handle = open(&mut servers, tls);
            assert!(handle > 0);
            for incomplete in [b"".as_slice(), b"JRMI", b"JRMI\0\x02", b"JRMI\0\x01K"] {
                assert_eq!(servers.request(handle, HANDSHAKE, incomplete).0, 0);
            }
            assert_eq!(
                servers.request(handle, OPERATION, &[0x52]),
                packet(vec![0x53])
            );
            let lookup = call([0; 22], 2, 4905912898345647071);
            assert_eq!(servers.request(handle, DISPATCH, &lookup), action(Lookup));
            assert_eq!(servers.request(handle, RESOLVE, b"other"), action(NotBound));
            let (length, stub) = servers.request(handle, RESOLVE, b"\0\x06jmxrmi");
            assert_eq!(length, -(stub.len() as i64));
            assert!(stub.starts_with(&[0x51, 0xac, 0xed, 0, 5]));
            let text = String::from_utf8_lossy(&stub);
            assert!(text.contains("RMIServerImpl_Stub"));
            assert_eq!(text.contains("SslRMIClientSocketFactory"), tls);
        }
    }

    #[test]
    fn isolated_connections_and_close() {
        let mut servers = Servers::default();
        let a = open(&mut servers, false);
        let b = open(&mut servers, false);
        let id = [4; 22];
        let get = call(id, -1, -67907180346059933);
        assert_eq!(servers.request(a, DISPATCH, &get), action(Expired));
        assert!(servers.request(a, AUTHENTICATED, &id).0 < 0);
        assert_eq!(servers.request(a, DISPATCH, &get).0, Connection as i64);
        assert_eq!(servers.request(b, DISPATCH, &get), action(Expired));
        let close = call(id, -1, -4742752445160157748);
        assert_eq!(servers.request(a, DISPATCH, &close), action(Void));
        assert_eq!(servers.request(a, DISPATCH, &get), action(Expired));
        servers.request(a, CLOSE, &[]);
        assert_eq!(servers.request(a, AUTHENTICATED, &id).0, 0);
    }
}
