//! The CLI runs one deployment per process. Resolve trusted grants once,
//! before workers start. Guest DNS cannot change the granted addresses.
use std::{
    net::{IpAddr, SocketAddr, ToSocketAddrs},
    sync::OnceLock,
};

#[derive(Default)]
pub struct Access {
    restrict_incoming: bool,
    restrict_outgoing: bool,
    incoming: Vec<Grant>,
    outgoing: Vec<Grant>,
}

struct Grant {
    address: IpAddr,
    prefix: u8,
    port: Option<u16>,
    name: Option<String>,
}

impl Grant {
    fn matches(&self, address: IpAddr) -> bool {
        let difference = match (self.address, address.to_canonical()) {
            (IpAddr::V4(a), IpAddr::V4(b)) => (a.to_bits() ^ b.to_bits()).leading_zeros(),
            (IpAddr::V6(a), IpAddr::V6(b)) => (a.to_bits() ^ b.to_bits()).leading_zeros(),
            _ => return false,
        };
        difference >= u32::from(self.prefix)
    }
}

impl Access {
    pub fn add(&mut self, option: &str, spec: &str) -> Result<(), String> {
        let (restricted, grants) = match option {
            "--allow-incoming" => (&mut self.restrict_incoming, &mut self.incoming),
            "--allow-outgoing" => (&mut self.restrict_outgoing, &mut self.outgoing),
            _ => return Err(format!("unknown network option {option}")),
        };
        *restricted = true;
        if spec.is_empty() {
            grants.clear();
            return Ok(());
        }
        let invalid = || format!("invalid {option} value {spec:?}, expected HOST[:PORT] or CIDR");
        if let Some((ip, prefix)) = spec.split_once('/') {
            let address = ip.parse::<IpAddr>().map_err(|_| invalid())?;
            let prefix = prefix.parse::<u8>().map_err(|_| invalid())?;
            if address != address.to_canonical()
                || prefix > if address.is_ipv4() { 32 } else { 128 }
            {
                return Err(invalid());
            }
            grants.push(Grant {
                address,
                prefix,
                port: None,
                name: None,
            });
            return Ok(());
        }
        let (host, port) = if spec.parse::<IpAddr>().is_ok() {
            (spec, None)
        } else if let Some((host, port)) = spec.rsplit_once(':') {
            let host = host
                .strip_prefix('[')
                .and_then(|h| h.strip_suffix(']'))
                .unwrap_or(host);
            (host, Some(port.parse::<u16>().map_err(|_| invalid())?))
        } else {
            (spec, None)
        };
        let name = if host.parse::<IpAddr>().is_ok() {
            None
        } else {
            if host.is_empty()
                || !host
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b".-_".contains(&c))
            {
                return Err(invalid());
            }
            Some(host.to_ascii_lowercase())
        };
        let before = grants.len();
        for addr in (host, 0)
            .to_socket_addrs()
            .map_err(|e| format!("{option} {spec}: {e}"))?
        {
            let address = addr.ip().to_canonical();
            grants.push(Grant {
                address,
                prefix: if address.is_ipv4() { 32 } else { 128 },
                port,
                name: name.clone(),
            });
        }
        if before == grants.len() {
            return Err(invalid());
        }
        Ok(())
    }

    fn permits(&self, addr: SocketAddr) -> bool {
        !self.restrict_outgoing
            || self
                .outgoing
                .iter()
                .any(|g| g.port.is_none_or(|p| p == addr.port()) && g.matches(addr.ip()))
    }

    fn listen(&self, port: u16) -> bool {
        !self.restrict_incoming
            || self
                .incoming
                .iter()
                .any(|g| g.port.is_none_or(|p| p == port))
    }

    fn accept(&self, peer: SocketAddr, port: u16) -> bool {
        !self.restrict_incoming
            || self
                .incoming
                .iter()
                .any(|g| g.port.is_none_or(|p| p == port) && g.matches(peer.ip()))
    }

    pub fn install(self) -> Result<(), String> {
        POLICY
            .set(self)
            .map_err(|_| "network policy already configured".into())
    }
}

static POLICY: OnceLock<Access> = OnceLock::new();

fn policy() -> &'static Access {
    POLICY.get_or_init(Access::default)
}

pub fn unrestricted() -> bool {
    !policy().restrict_outgoing && !policy().restrict_incoming
}

pub fn allowed() -> bool {
    !policy().restrict_outgoing
        || !policy().restrict_incoming
        || !policy().incoming.is_empty()
        || !policy().outgoing.is_empty()
}

pub fn permits(address: SocketAddr) -> bool {
    policy().permits(address)
}

pub fn outgoing_unrestricted() -> bool {
    !policy().restrict_outgoing
}

pub fn filters_incoming() -> bool {
    policy().restrict_incoming
}

pub fn listen(port: u16) -> bool {
    policy().listen(port)
}

pub fn accept(peer: SocketAddr, port: u16) -> bool {
    policy().accept(peer, port)
}

pub async fn bind_http(address: &str) -> std::io::Result<tokio::net::TcpListener> {
    let addresses: Vec<_> = tokio::net::lookup_host(address)
        .await?
        .filter(|a| listen(a.port()))
        .collect();
    if addresses.is_empty() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            "no listener address permitted by --allow-incoming",
        ));
    }
    tokio::net::TcpListener::bind(&addresses[..]).await
}

pub fn endpoint(address: SocketAddr, connect: bool) -> bool {
    if connect {
        permits(address)
    } else {
        listen(address.port())
    }
}

pub fn pinned(host: &str) -> Vec<SocketAddr> {
    let grants = &policy().outgoing;
    if let Ok(ip) = host.parse::<IpAddr>() {
        return grants
            .iter()
            .any(|g| g.matches(ip))
            .then_some(SocketAddr::new(ip, 0))
            .into_iter()
            .collect();
    }
    grants
        .iter()
        .filter(|g| {
            g.name
                .as_deref()
                .is_some_and(|name| name.eq_ignore_ascii_case(host))
        })
        .map(|g| SocketAddr::new(g.address, 0))
        .collect()
}

// ServerSocket.bind may use a local address unrelated to the remote peer.
// Do not perform arbitrary DNS lookups to resolve a guest's local address.
pub async fn bind_addresses(host: &str, port: u16) -> std::io::Result<Vec<SocketAddr>> {
    if !policy().restrict_outgoing {
        return Ok(tokio::net::lookup_host((host, port)).await?.collect());
    }
    if let Ok(ip) = host.parse::<IpAddr>() {
        return Ok(vec![SocketAddr::new(ip, port)]);
    }
    if host.eq_ignore_ascii_case("localhost") {
        return Ok(vec![
            ([127, 0, 0, 1], port).into(),
            (std::net::Ipv6Addr::LOCALHOST, port).into(),
        ]);
    }
    Ok(policy()
        .incoming
        .iter()
        .chain(&policy().outgoing)
        .filter(|g| {
            g.name
                .as_deref()
                .is_some_and(|name| name.eq_ignore_ascii_case(host))
        })
        .map(|g| SocketAddr::new(g.address, port))
        .collect())
}

// A proxy connection only checks the relay's address. Check the requested
// origin separately, even when the connection comes from a pool.
pub fn permits_host(host: &str, port: u16) -> bool {
    !policy().restrict_outgoing
        || pinned(crate::host_name(host))
            .into_iter()
            .any(|a| permits(SocketAddr::new(a.ip(), port)))
}

pub async fn endpoints(
    (host, port): (&str, u16),
) -> std::io::Result<std::vec::IntoIter<SocketAddr>> {
    let addresses: Vec<_> = if !policy().restrict_outgoing {
        tokio::net::lookup_host((host, port)).await?.collect()
    } else {
        pinned(host)
            .into_iter()
            .map(|mut address| {
                address.set_port(port);
                address
            })
            .filter(|a| permits(*a))
            .collect()
    };
    if addresses.is_empty() && policy().restrict_outgoing {
        return Err(std::io::ErrorKind::PermissionDenied.into());
    }
    Ok(addresses.into_iter())
}

/// A WASI receive check sees only the peer. Java sockets also check the
/// destination port before delivering data, while raw WASI cannot do so.
pub fn permits_peer(address: SocketAddr, nio: bool) -> bool {
    let rules = &policy().incoming;
    if !policy().restrict_incoming {
        true
    } else if nio {
        rules.iter().any(|g| g.matches(address.ip()))
    } else {
        rules
            .iter()
            .any(|g| g.port.is_none() && g.matches(address.ip()))
            || (!rules.is_empty()
                && rules
                    .iter()
                    .all(|g| g.port.is_some_and(|p| accept(address, p))))
    }
}

#[test]
fn directional_grants_do_not_mix_peer_and_listener_ports() {
    let mut access = Access::default();
    access.add("--allow-outgoing", "127.0.0.1:443").unwrap();
    access.add("--allow-incoming", "127.0.0.1:8080").unwrap();
    let peer = "127.0.0.1:443".parse().unwrap();
    assert!(access.permits(peer));
    assert!(!access.permits("127.0.0.1:8080".parse().unwrap()));
    assert!(access.accept(peer, 8080));
    assert!(!access.accept(peer, 443));
    access.add("--allow-outgoing", "").unwrap();
    assert!(!access.permits(peer));
    assert!(access.accept(peer, 8080));
}
