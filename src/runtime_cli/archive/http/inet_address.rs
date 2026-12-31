//! Address records used by the archive InetAddress factories.

use crate::runtime_cli::archive::object::RootedGcExt as _;
use std::{
    fmt::Write,
    net::{Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV4, SocketAddrV6},
};

use unjw::wasm::archive_runtime::{Import, MODULE, inet_address as abi};
use wasmtime::{Caller, ExternRef, Linker, Result, Rooted, error::Context};

use crate::runtime_cli::{
    archive::{Runtime, uri::inet_ipv6},
    http_io::bytes_array,
    network::{local_hostname, lookup, reverse},
};

use super::{GuestArray, array_field, char_array, payload, string};
use crate::runtime_cli::archive::object::Payload as _;
use unjw::wasm::archive_runtime::{http_layout as layout, network_interface};
use wasmtime::StructRef;

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(MODULE, Import::InetAddressReachable.name(), reachable::<T>)?;
    linker.func_wrap(
        MODULE,
        Import::InetAddressCreate.name(),
        move |mut caller: Caller<'_, T>,
              mode: i32,
              input: Option<GuestArray>,
              template: GuestArray| {
            let address = if matches!(mode, abi::RAW | abi::RAW_V6) {
                let Some(input) = input else {
                    return Ok((None, 0, abi::NO_NAME));
                };
                let length = input.len(&caller)? as i32;
                if !matches!(length, 4 | 16) {
                    return Ok((None, 0, abi::NO_NAME));
                }
                let data = payload(&mut caller, &input, 0, length)?;
                if mode == abi::RAW_V6 {
                    if length != 16 {
                        return Ok((None, 0, abi::NO_NAME));
                    }
                    return Ok((
                        Some(bytes_array(&mut caller, &template, &data)?),
                        0,
                        abi::INPUT_NAME,
                    ));
                }
                from_octets(&data, 0).map(|address| (address, abi::INPUT_NAME))
            } else {
                let name = input.map(|input| string(&mut caller, &input)).transpose()?;
                let (addresses, kind) = resolve_named(name, mode, runtime(caller.data_mut()));
                addresses.into_iter().next().map(|address| (address, kind))
            };
            let Some((address, name)) = address else {
                return Ok((None, 0, abi::NO_NAME));
            };
            let (octets, scope) = make_record(&mut caller, &template, address)?;
            Ok((Some(octets), scope, name))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::InetResolverPolicy.name(),
        move |mut caller: Caller<'_, T>, input: Option<GuestArray>| -> Result<i32> {
            let Some(input) = input else { return Ok(0) };
            let name = string(&mut caller, &input)?;
            // Numeric literals and empty names bypass the installed provider.
            if name.is_empty() || name.contains(['[', ']', ':']) || literal(&name).is_some() {
                return Ok(0);
            }
            let (v4, v6) = preferences(runtime(caller.data_mut()));
            Ok(lookup::java_policy(v4, v6))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::InetResolverLookup.name(),
        |mut caller: Caller<'_, T>, input: GuestArray, policy: i32| {
            let name = string(&mut caller, &input)?;
            let addresses = lookup::resolve(Some(name), policy);
            let count = i32::try_from(addresses.len()).context("too many addresses")?;
            if count == 0 {
                return Ok((None, 0, abi::NO_NAME));
            }
            Ok((
                Some(ExternRef::new(&mut caller, addresses)?),
                count,
                abi::INPUT_NAME,
            ))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::InetResolverReverse.name(),
        |mut caller: Caller<'_, T>,
         input: GuestArray,
         template: GuestArray|
         -> Result<Option<GuestArray>> {
            let length = input.len(&caller)? as i32;
            if !matches!(length, 4 | 16) {
                return Ok(None);
            }
            let octets = payload(&mut caller, &input, 0, length)?;
            let Some(host) =
                from_octets(&octets, 0).and_then(|address| reverse::resolve(address.ip()))
            else {
                return Ok(None);
            };
            Ok(Some(char_array(
                &mut caller,
                &template,
                host.encode_utf16(),
            )?))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::InetAddressLookupAll.name(),
        move |mut caller: Caller<'_, T>, input: Option<GuestArray>| {
            let name = input.map(|input| string(&mut caller, &input)).transpose()?;
            let (addresses, kind) = resolve_named(name, abi::LOOKUP, runtime(caller.data_mut()));
            let count = i32::try_from(addresses.len()).context("too many addresses")?;
            if count == 0 {
                return Ok((None, 0, abi::NO_NAME));
            }
            Ok((Some(ExternRef::new(&mut caller, addresses)?), count, kind))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::InetAddressLookupEntry.name(),
        |mut caller: Caller<'_, T>,
         results: Rooted<ExternRef>,
         index: i32,
         template: GuestArray| {
            let address = crate::runtime_cli::archive::host_ref_opt::<Vec<SocketAddr>, _>(&caller, &results)?
                .and_then(|addresses| addresses.get(index as usize))
                .copied()
                .context("invalid address lookup result")?;
            make_record(&mut caller, &template, address)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::InetAddressText.name(),
        |mut caller: Caller<'_, T>,
         input: GuestArray,
         name: Option<GuestArray>,
         scope: i32,
         full: i32,
         template: GuestArray| {
            let length = input.len(&caller)? as i32;
            let octets = payload(&mut caller, &input, 0, length)?;
            // A 16-byte record constructed by Inet6Address.getByAddress
            // remains IPv6 even for an IPv4-mapped address.
            let address = if let Ok(data) = <[u8; 16]>::try_from(octets.as_ref()) {
                SocketAddr::V6(SocketAddrV6::new(data.into(), 0, 0, scope as u32))
            } else {
                from_octets(&octets, scope as u32).context("invalid InetAddress record")?
            };
            let mut text = String::new();
            if full != 0 {
                if let Some(name) = name {
                    let name = string(&mut caller, &name)?;
                    text.push_str(&name);
                }
                text.push('/');
            }
            append_numeric(&mut text, address)?;
            char_array(&mut caller, &template, text.encode_utf16())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::InetAddressLocalHostName.name(),
        |mut caller: Caller<'_, T>, template: GuestArray| {
            let name = local_hostname()
                .filter(|name| !name.is_empty())
                .unwrap_or_else(|| "localhost".into());
            char_array(&mut caller, &template, name.encode_utf16())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::InetAddressReverseName.name(),
        move |mut caller: Caller<'_, T>, input: GuestArray, scope: i32, template: GuestArray| {
            let length = input.len(&caller)? as i32;
            let octets = payload(&mut caller, &input, 0, length)?;
            let address =
                from_octets(&octets, scope as u32).context("invalid InetAddress record")?;
            let (prefer_ipv4, prefer_ipv6) = preferences(runtime(caller.data_mut()));
            let policy = lookup::java_policy(prefer_ipv4, prefer_ipv6);
            let host = reverse::confirmed(address.ip(), policy);
            let name = if let Some(host) = host {
                host
            } else {
                let mut text = String::new();
                append_numeric(&mut text, address)?;
                text
            };
            char_array(&mut caller, &template, name.encode_utf16())
        },
    )?;
    Ok(())
}

fn probe_address<T>(caller: &mut Caller<'_, T>, record: &Rooted<StructRef>) -> Result<SocketAddr> {
    let input = array_field(&mut *caller, record, layout::INET_ADDRESS_BYTES)?;
    let len = input.len(&*caller)? as i32;
    let bytes = payload(&mut *caller, &input, 0, len)?;
    // An explicitly constructed Inet6Address retains IPv4-mapped octets.
    if let Ok(raw) = <[u8; 16]>::try_from(bytes.as_ref()) {
        let scope = record
            .payload_field(&mut *caller, layout::INET_ADDRESS_SCOPE as usize)?
            .unwrap_i32();
        return Ok(SocketAddrV6::new(raw.into(), 0, 0, scope as u32).into());
    }
    from_octets(&bytes, 0).context("invalid reachability address")
}

fn reachable<T>(
    mut caller: Caller<'_, T>,
    record: Rooted<StructRef>,
    interface: Option<Rooted<StructRef>>,
    ttl: i32,
    timeout: i32,
) -> Result<i32> {
    let destination = probe_address(&mut caller, &record)?;
    let mut source = None;
    if let Some(interface) = interface {
        // Use the addresses captured by this Java interface, in enumeration order.
        let addresses = array_field(&mut caller, &interface, network_interface::ADDRESSES)?;
        for index in 0..addresses.len(&caller)? {
            let value = addresses.get(&mut caller, index)?;
            let item = value
                .anyref()
                .flatten()
                .context("missing interface address")?
                .rooted_struct(&mut caller)?
                .context("invalid interface address")?;
            let address = probe_address(&mut caller, &item)?;
            if address.is_ipv4() == destination.is_ipv4() {
                source = Some(address);
                break;
            }
        }
        if source.is_none() {
            return Ok(0);
        }
    }
    Ok(crate::runtime_cli::network::probe(
        destination,
        source,
        ttl,
        timeout,
    ))
}

fn make_record<T>(
    caller: &mut Caller<'_, T>,
    template: &GuestArray,
    address: SocketAddr,
) -> Result<(GuestArray, i32)> {
    match address {
        SocketAddr::V4(address) => Ok((bytes_array(caller, template, &address.ip().octets())?, 0)),
        SocketAddr::V6(address) => Ok((
            bytes_array(caller, template, &address.ip().octets())?,
            address.scope_id() as i32,
        )),
    }
}

fn resolve_named(name: Option<String>, mode: i32, runtime: &Runtime) -> (Vec<SocketAddr>, i32) {
    let (prefer_ipv4, prefer_ipv6) = preferences(runtime);
    if mode == abi::LOOPBACK
        || (mode == abi::LOOKUP && name.as_deref().unwrap_or_default().is_empty())
    {
        let address = if !prefer_ipv4
            && prefer_ipv6.is_some_and(|value| value.eq_ignore_ascii_case("true"))
        {
            SocketAddr::new(Ipv6Addr::LOCALHOST.into(), 0)
        } else {
            SocketAddr::new(Ipv4Addr::LOCALHOST.into(), 0)
        };
        return (vec![address], abi::LOCALHOST);
    }
    let Some(name) = name else {
        return (Vec::new(), abi::NO_NAME);
    };
    if matches!(mode, abi::POSIX_V4 | abi::LITERAL_V4) {
        return (
            ipv4(&name, mode == abi::POSIX_V4).into_iter().collect(),
            abi::NO_NAME,
        );
    }
    if mode == abi::LITERAL_V6 && !name.contains(':') {
        return (Vec::new(), abi::NO_NAME);
    }
    if matches!(mode, abi::LITERAL | abi::LITERAL_V6) && name.contains(':') {
        let host = unbracket(&name).unwrap_or(&name);
        if let Some((ip, zone)) = host.split_once('%') {
            let Some(ip) = inet_ipv6(ip) else {
                return (Vec::new(), abi::NO_NAME);
            };
            if zone.is_empty() || ip.to_ipv4_mapped().is_some() {
                return (Vec::new(), abi::NO_NAME);
            }
            let (scope, kind) = if zone.bytes().all(|b| b.is_ascii_digit()) {
                let Ok(id) = zone.parse::<i32>() else {
                    return (Vec::new(), abi::NO_NAME);
                };
                (
                    id as u32,
                    if id == 0 {
                        abi::ZERO_SCOPE
                    } else {
                        abi::NO_NAME
                    },
                )
            } else {
                // The guest resolves the name against its NetworkInterface snapshot.
                (0, abi::NAMED_SCOPE)
            };
            return (vec![SocketAddrV6::new(ip, 0, 0, scope).into()], kind);
        }
    }
    if let Some(address) = literal(&name) {
        (vec![address], abi::NO_NAME)
    } else if mode == abi::LOOKUP && !name.contains(['[', ']', ':']) {
        let policy = lookup::java_policy(prefer_ipv4, prefer_ipv6);
        (lookup::resolve(Some(name), policy), abi::INPUT_NAME)
    } else {
        (Vec::new(), abi::NO_NAME)
    }
}

pub(super) fn preferences(runtime: &Runtime) -> (bool, Option<&str>) {
    let prefer_ipv4 = runtime
        .properties
        .get("java.net.preferIPv4Stack")
        .is_some_and(|value| value.eq_ignore_ascii_case("true"));
    let prefer_ipv6 = runtime
        .properties
        .get("java.net.preferIPv6Addresses")
        .map(String::as_str);
    (prefer_ipv4, prefer_ipv6)
}

fn append_numeric(text: &mut String, address: SocketAddr) -> std::fmt::Result {
    match address {
        SocketAddr::V4(address) => write!(text, "{}", address.ip()),
        SocketAddr::V6(address) => {
            for (index, part) in address.ip().segments().iter().enumerate() {
                if index > 0 {
                    text.push(':');
                }
                write!(text, "{part:x}")?;
            }
            if address.scope_id() != 0 {
                write!(text, "%{}", address.scope_id())?;
            }
            Ok(())
        }
    }
}

pub(in crate::runtime_cli::archive) fn from_octets(
    octets: &[u8],
    scope: u32,
) -> Option<SocketAddr> {
    if let Ok(octets) = <[u8; 4]>::try_from(octets) {
        return Some(SocketAddrV4::new(octets.into(), 0).into());
    }
    let address = Ipv6Addr::from(<[u8; 16]>::try_from(octets).ok()?);
    Some(match address.to_ipv4_mapped() {
        Some(mapped) => SocketAddrV4::new(mapped, 0).into(),
        None => SocketAddrV6::new(address, 0, 0, scope).into(),
    })
}

fn literal(host: &str) -> Option<SocketAddr> {
    if let Some(host) = unbracket(host).or_else(|| host.contains(':').then_some(host)) {
        let (ip, scope) = match host.split_once('%') {
            Some((text, scope)) => {
                let ip = inet_ipv6(text)?;
                if ip.to_ipv4_mapped().is_some() || !scope.bytes().all(|b| b.is_ascii_digit()) {
                    return None;
                }
                (ip, scope.parse::<i32>().ok()? as u32)
            }
            None => (inet_ipv6(host)?, 0),
        };
        return from_octets(&ip.octets(), scope);
    }
    ipv4(host, false)
}

// Java accepts one to four components. The last consumes all remaining bits.
fn ipv4(host: &str, posix: bool) -> Option<SocketAddr> {
    if !posix && host.len() > 15 {
        return None;
    }
    let mut parts = host.split('.').peekable();
    let mut address = 0;
    let mut remaining = 32;
    while let Some(part) = parts.next() {
        let (digits, radix) = if posix && (part.starts_with("0x") || part.starts_with("0X")) {
            (&part[2..], 16)
        } else if posix && part.starts_with('0') {
            (part, 8)
        } else {
            (part, 10)
        };
        if !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let part = u32::from_str_radix(digits, radix).ok()?;
        if parts.peek().is_none() {
            if remaining == 32 || part < 1 << remaining {
                return Some(SocketAddrV4::new((address | part).into(), 0).into());
            }
            return None;
        }
        if remaining <= 8 || part > 255 {
            return None;
        }
        remaining -= 8;
        address |= part << remaining;
    }
    None
}

fn unbracket(text: &str) -> Option<&str> {
    text.strip_prefix('[')?.strip_suffix(']')
}
