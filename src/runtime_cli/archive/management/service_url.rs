//! The JMX service URL grammar differs from java.net.URL. Parsing never
//! contacts the named host or restricts the port to the TCP port range.
use std::net::Ipv6Addr;
use super::super::uri::inet_ipv6;

use unjw::wasm::archive_runtime::{Import, MODULE};
use wasmtime::{Caller, Linker, Result};

use crate::runtime_cli::archive::http::{GuestArray, char_array, string, units};

const PREFIX: &str = "service:jmx:";
const NO_HOST: &str = "Cannot give port number without host name";
const NOT_IPV6: &str = "Address inside [...] must be numeric IPv6 address";

#[derive(Debug)]
struct Address {
    protocol: String,
    host: String,
    port: i32,
    path: Vec<u16>,
}

impl Address {
    fn parse(input: &[u16]) -> Result<Self, String> {
        for &ch in input {
            if !(32..127).contains(&ch) {
                return Err(format!("Service URL contains non-ASCII character 0x{ch:x}"));
            }
        }
        let text = String::from_utf16_lossy(input);
        if !text
            .get(..PREFIX.len())
            .is_some_and(|s| s.eq_ignore_ascii_case(PREFIX))
        {
            return Err("Service URL must start with service:jmx:".into());
        }
        let (protocol, rest) = text[PREFIX.len()..]
            .split_once(':')
            .and_then(|(p, tail)| Some((p, tail.strip_prefix("//")?)))
            .ok_or("Missing \"://\" after protocol name")?;
        let (host, suffix) = if let Some(tail) = rest.strip_prefix('[') {
            let (v6, tail) = tail.split_once(']').ok_or("Bad host name: [ without ]")?;
            if !v6.contains(':') {
                return Err(NOT_IPV6.into());
            }
            (v6, tail)
        } else {
            let n = rest
                .bytes()
                .take_while(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-'))
                .count();
            rest.split_at(n)
        };
        let (port, path) = if let Some(tail) = suffix.strip_prefix(':') {
            if host.is_empty() {
                return Err(NO_HOST.into());
            }
            let (number, path) = tail.split_at(tail.bytes().take_while(u8::is_ascii_digit).count());
            let port = number.parse().map_err(|_| format!("Bad port number: \"{number}\": java.lang.NumberFormatException: For input string: \"{number}\""))?;
            (port, path)
        } else {
            (0, suffix)
        };
        Self::validate(
            &protocol.to_lowercase(),
            host,
            port,
            path.encode_utf16().collect(),
        )
    }

    fn parts(protocol: &str, host: &str, port: i32, path: Vec<u16>) -> Result<Self, String> {
        let host = if let Some(tail) = host.strip_prefix('[') {
            let h = tail
                .strip_suffix(']')
                .ok_or("Host starts with [ but does not end with ]")?;
            if !h.contains(':') {
                return Err(NOT_IPV6.into());
            }
            if h.starts_with('[') {
                return Err("More than one [[...]]".into());
            }
            h
        } else {
            host
        };
        Self::validate(&protocol.to_lowercase(), host, port, path)
    }

    // Serialized components are already in their stored form. Preserve the
    // protocol's case and require unbracketed host names, even for IPv6.
    fn restore(
        protocol: Option<String>,
        host: Option<String>,
        port: i32,
        path: Option<Vec<u16>>,
    ) -> Result<Self, String> {
        const INVALID: &str = "Trying to deserialize an invalid instance of JMXServiceURL";
        let missing = [
            protocol.is_none().then_some("protocol=null"),
            host.is_none().then_some("host=null"),
            path.is_none().then_some("urlPath=null"),
        ];
        let (Some(protocol), Some(host), Some(path)) = (protocol, host, path) else {
            let fields = missing.into_iter().flatten().collect::<Vec<_>>().join(",");
            return Err(format!("{INVALID}[{fields}]"));
        };
        if host.contains(['[', ']']) {
            return Err(format!("Invalid host name: {host}"));
        }
        Self::validate(&protocol, &host, port, path)
            .map_err(|detail| format!("{INVALID}: {detail}"))
    }

    fn validate(protocol: &str, host: &str, port: i32, path: Vec<u16>) -> Result<Self, String> {
        if !protocol
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphabetic)
            || !protocol
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-'))
        {
            return Err(format!("Missing or invalid protocol name: \"{protocol}\""));
        }
        if host.is_empty() {
            if port != 0 {
                return Err(NO_HOST.into());
            }
        } else if host.contains(':') {
            let (ip, zone) = host
                .split_once('%')
                .map_or((host, None), |(ip, zone)| (ip, Some(zone)));
            if !inet_ipv6(ip).is_some_and(|addr| zone.is_none_or(|name| valid_scope(addr, name)))
            {
                return Err(format!("Bad IPv6 address: {host}"));
            }
        } else if !valid_host(host) {
            return Err(format!("Bad host: \"{host}\""));
        }
        if port < 0 {
            return Err(format!("Bad port: {port}"));
        }
        if let Some(&ch) = path.first()
            && ch != b'/' as u16
            && ch != b';' as u16
        {
            return Err(format!("Bad URL path: {}", String::from_utf16_lossy(&path)));
        }
        Ok(Self {
            protocol: protocol.into(),
            host: host.into(),
            port,
            path,
        })
    }

    fn render(&self) -> Vec<u16> {
        let mut text = format!("{PREFIX}{}://", self.protocol);
        if self.host.contains(':') {
            text.push('[');
            text.push_str(&self.host);
            text.push(']');
        } else {
            text.push_str(&self.host);
        }
        if self.port != 0 {
            text.push(':');
            text.push_str(&self.port.to_string());
        }
        text.encode_utf16()
            .chain(self.path.iter().copied())
            .collect()
    }
}

fn valid_scope(address: Ipv6Addr, name: &str) -> bool {
    if name.is_empty() || address.to_ipv4_mapped().is_some() {
        return false;
    }
    if name.bytes().all(|b| b.is_ascii_digit()) {
        return name.parse::<i32>().is_ok();
    }
    // Use the same permission-filtered snapshot as NetworkInterface. A
    // scoped local address needs another address of its own scope on the NIC.
    let prefix = address.segments()[0] & 0xffc0;
    crate::runtime_cli::network::interfaces::records(false).is_ok_and(|interfaces| {
        interfaces.iter().any(|interface| {
            interface.name == name
                && interface.addresses.iter().any(|binding| {
                    let std::net::SocketAddr::V6(other) = binding.address else {
                        return false;
                    };
                    !matches!(prefix, 0xfe80 | 0xfec0)
                        || other.ip().segments()[0] & 0xffc0 == prefix
                })
        })
    })
}

fn valid_host(host: &str) -> bool {
    // A dotted host with a numeric-leading final label must be IPv4.
    if let Some((_, last)) = host.rsplit_once('.')
        && last.as_bytes().first().is_some_and(u8::is_ascii_digit)
    {
        return host.split('.').count() == 4
            && host
                .split('.')
                .all(|s| s.bytes().all(|b| b.is_ascii_digit()) && s.parse::<u8>().is_ok());
    }
    host.split('.').all(|s| {
        !s.is_empty()
            && !s.starts_with('-')
            && !s.ends_with('-')
            && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    })
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::JmxRestoreUrl.name(),
        |mut c: Caller<'_, T>,
         template: GuestArray,
         protocol: Option<GuestArray>,
         host: Option<GuestArray>,
         port: i32,
         path: Option<GuestArray>|
         -> Result<_> {
            let address = Address::restore(
                protocol.map(|a| string(&mut c, &a)).transpose()?,
                host.map(|a| string(&mut c, &a)).transpose()?,
                port,
                path.map(|a| units(&mut c, &a)).transpose()?,
            );
            Ok(match address {
                Ok(url) => (0, char_array(&mut c, &template, url.render())?),
                Err(detail) => (1, char_array(&mut c, &template, detail.encode_utf16())?),
            })
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::JmxServiceUrl.name(),
        |mut c: Caller<'_, T>,
         input: GuestArray,
         host: Option<GuestArray>,
         port: i32,
         path: Option<GuestArray>|
         -> Result<_> {
            let address = if let Some(host) = host {
                let path = path
                    .map(|a| units(&mut c, &a))
                    .transpose()?
                    .unwrap_or_default();
                Address::parts(
                    &string(&mut c, &input)?,
                    &string(&mut c, &host)?,
                    port,
                    path,
                )
            } else {
                Address::parse(&units(&mut c, &input)?)
            };
            Ok(match address {
                Ok(a) => (
                    char_array(&mut c, &input, a.protocol.encode_utf16())?,
                    char_array(&mut c, &input, a.host.encode_utf16())?,
                    char_array(&mut c, &input, a.path.iter().copied())?,
                    char_array(&mut c, &input, a.render())?,
                    a.port,
                ),
                // A negative port reports a malformed URL. Return the detail
                // in the first array and reuse the input for unused slots.
                Err(detail) => (
                    char_array(&mut c, &input, detail.encode_utf16())?,
                    input,
                    input,
                    input,
                    if detail.starts_with("Bad IPv6 address:") {
                        -2
                    } else {
                        -1
                    },
                ),
            })
        },
    )?;
    Ok(())
}
