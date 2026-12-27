//! Network capabilities and local host names for Wasmtime guests.

pub(in crate::runtime_cli) mod interfaces;
pub(super) mod lookup;
mod ports;
mod proxy;
mod reachability;
pub(super) use reachability::probe;
pub(super) mod reverse;

use std::cell::OnceCell;

use tokio::net::TcpSocket;
use wasmtime_wasi::{cli::WasiCliView, p1::WasiP1Ctx, p2::bindings::cli::environment};

use super::host_text::read_word;
use super::http_host::HostState;

mod access;
pub(in crate::runtime_cli) use access::{
    Access, accept, allowed, bind_addresses, bind_http, check_http_target, configure_nio, configure_wasi, endpoint, endpoints, filters_incoming, listen, permits,
    permits_host, unrestricted,
};

pub(super) const CORE_MODULE: &str = "unjw:runtime/network";
pub(super) const COMPONENT_INTERFACE: &str = "unjw:runtime/network@0.1.0";
pub(super) const HOSTNAME_INTERFACE: &str = "unjw:runtime/network@0.2.0";
pub(super) const LOOKUP_INTERFACE: &str = "unjw:runtime/network@0.3.0";
pub(super) const REACHABILITY_INTERFACE: &str = "unjw:runtime/network@0.4.0";
pub(super) const INTERFACES_INTERFACE: &str = "unjw:runtime/network@0.5.0";
pub(super) const INTERFACE_PROPERTIES: &str = "unjw:runtime/network@0.6.0";
pub(super) const PORT_RANGE_INTERFACE: &str = "unjw:runtime/network@0.7.0";
pub(super) const DNS_CONFIGURATION_INTERFACE: &str = "unjw:runtime/network@0.8.0";
pub(super) const SYSTEM_PROXY_INTERFACE: &str = "unjw:runtime/network@0.9.0";
const SUPPORTS_IP: &str = "supports-ip";
const HOSTNAME_START: &str = "hostname-start";
const HOSTNAME_WORD: &str = "hostname-word";
const LOOKUP_START: &str = "lookup-start";
const LOOKUP_WORD: &str = "lookup-input-word";
const LOOKUP_RESOLVE: &str = "lookup-resolve";
const LOOKUP_ENTRY: &str = "lookup-entry";
const REVERSE_LOOKUP: &str = "reverse-lookup";
const PROBE_REACHABLE: &str = "probe-reachable";
const INTERFACES_START: &str = "interfaces-start";
const INTERFACES_WORD: &str = "interfaces-word";
const INTERFACE_PROPERTY: &str = "interface-property";
const EPHEMERAL_PORT_BOUND: &str = "ephemeral-port-bound";
const FALLBACK_DOMAIN_START: &str = "fallback-domain-start";
const PROXY_AVAILABLE: &str = "proxy-available";
const PROXY_RESOLVE: &str = "proxy-resolve";

#[derive(Default)]
pub(super) struct Network {
    support: OnceCell<IpSupport>,
    hostname: Vec<u8>,
    lookup: lookup::Lookup,
    interfaces: Vec<u8>,
    port_range: OnceCell<[u16; 2]>,
    proxies: Option<proxy::Settings>,
}

struct IpSupport {
    ipv4: bool,
    ipv6: bool,
}

impl Network {
    fn proxy_available(&self) -> bool {
        self.proxies
            .as_ref()
            .is_some_and(proxy::Settings::available)
    }

    fn resolve_proxy(&mut self, protocol: i32, compact: bool) -> u64 {
        let route = self
            .lookup
            .take_name()
            .and_then(|host| self.proxies.as_ref()?.select(protocol, &host));
        match route {
            Some(route) => {
                let length = super::host_text::encode(&mut self.hostname, &route.host, compact);
                u64::from(route.port as u32) << 32 | u64::from(length as u32)
            }
            None => {
                self.hostname.clear();
                0
            }
        }
    }

    fn ephemeral_port_bound(&self, upper: bool) -> i32 {
        let range = self.port_range.get_or_init(ports::range);
        i32::from(range[usize::from(upper)])
    }

    fn supports(&self, family: i32, prefer_ipv4: bool) -> bool {
        if !matches!(family, 4 | 6) {
            return false;
        }
        let snapshot = self.support.get_or_init(|| IpSupport {
            ipv4: TcpSocket::new_v4().is_ok(),
            ipv6: !prefer_ipv4 && TcpSocket::new_v6().is_ok() && ipv6_configured(),
        });
        match family {
            4 => snapshot.ipv4,
            6 => snapshot.ipv6,
            _ => unreachable!(),
        }
    }

    fn start_hostname(&mut self, compact: bool) -> i32 {
        let name = local_hostname().unwrap_or_else(|| "localhost".into());
        self.encode_hostname(&name, compact)
    }

    fn encode_hostname(&mut self, name: &str, compact: bool) -> i32 {
        super::host_text::encode(&mut self.hostname, name, compact)
    }

    fn hostname_word(&self, offset: i32) -> u64 {
        read_word(&self.hostname, offset)
    }

    fn set_interfaces(&mut self, result: std::io::Result<Vec<u8>>) -> i32 {
        self.interfaces = result.unwrap_or_default();
        i32::try_from(self.interfaces.len())
            .ok()
            .filter(|&length| length >= 4)
            .unwrap_or(-1)
    }

    fn set_interface_property(
        &mut self,
        result: std::io::Result<interfaces::PropertyValue>,
    ) -> i32 {
        match result {
            Ok(interfaces::PropertyValue::Number(number)) => number,
            Ok(interfaces::PropertyValue::Bytes(bytes)) => {
                self.interfaces = bytes;
                self.interfaces.len() as i32
            }
            Err(_) => -1,
        }
    }

    fn encode_optional_name(&mut self, name: Option<&str>, compact: bool) -> i32 {
        match name {
            Some(name) => self.encode_hostname(name, compact),
            None => {
                self.hostname.clear();
                -1
            }
        }
    }

    fn start_fallback_domain(&mut self, compact: bool) -> i32 {
        self.encode_fallback_domain(local_hostname().as_deref(), compact)
    }

    fn encode_fallback_domain(&mut self, hostname: Option<&str>, compact: bool) -> i32 {
        let domain = hostname.and_then(|name| name.split_once('.').map(|(_, suffix)| suffix));
        self.encode_optional_name(domain, compact)
    }
}

fn ipv6_configured() -> bool {
    #[cfg(target_os = "linux")]
    {
        use std::{fs::File, io::Read};

        // Linux can expose AF_INET6 before any interface has an IPv6 address.
        File::open("/proc/net/if_inet6")
            .and_then(|mut interfaces| interfaces.read_exact(&mut [0]))
            .is_ok()
    }
    #[cfg(not(target_os = "linux"))]
    {
        true
    }
}

pub(super) fn local_hostname() -> Option<String> {
    if !unrestricted() {
        return None;
    }
    platform_hostname()
}

#[cfg(unix)]
fn platform_hostname() -> Option<String> {
    let mut name = [0u8; 1025];
    // SAFETY: gethostname receives the complete writable buffer. It can omit the
    // terminator on truncation, so decoding stays inside the buffer.
    let status = unsafe { libc::gethostname(name.as_mut_ptr().cast(), name.len()) };
    if status != 0 {
        return None;
    }
    let length = name
        .iter()
        .position(|&byte| byte == 0)
        .unwrap_or(name.len());
    Some(String::from_utf8_lossy(&name[..length]).into_owned())
}

#[cfg(windows)]
struct Winsock;

#[cfg(windows)]
impl Winsock {
    fn start() -> Option<Self> {
        use windows_sys::Win32::Networking::WinSock::WSAStartup;

        let mut data = std::mem::MaybeUninit::uninit();
        // SAFETY: Winsock writes the startup data before returning success.
        if unsafe { WSAStartup(0x0202, data.as_mut_ptr()) } != 0 {
            return None;
        }
        Some(Self)
    }
}

#[cfg(windows)]
impl Drop for Winsock {
    fn drop(&mut self) {
        // SAFETY: This guard is constructed only after a successful WSAStartup.
        unsafe { windows_sys::Win32::Networking::WinSock::WSACleanup() };
    }
}

#[cfg(windows)]
fn platform_hostname() -> Option<String> {
    use windows_sys::Win32::Networking::WinSock::GetHostNameW;

    let _winsock = Winsock::start()?;
    let mut name = [0u16; 256];
    // SAFETY: GetHostNameW receives the capacity in UTF-16 units.
    let status = unsafe { GetHostNameW(name.as_mut_ptr(), name.len() as i32) };
    if status != 0 {
        return None;
    }
    let length = name
        .iter()
        .position(|&unit| unit == 0)
        .unwrap_or(name.len());
    Some(String::from_utf16_lossy(&name[..length]))
}

#[cfg(not(any(unix, windows)))]
fn platform_hostname() -> Option<String> {
    None
}

pub(super) fn link_core<T: 'static>(
    linker: &mut wasmtime::Linker<T>,
    network: fn(&mut T) -> &mut Network,
) -> wasmtime::Result<()> {
    linker.func_wrap(
        CORE_MODULE,
        SUPPORTS_IP,
        move |mut caller: wasmtime::Caller<'_, T>, family: i32, prefer_ipv4: i32| {
            i32::from(network(caller.data_mut()).supports(family, prefer_ipv4 != 0))
        },
    )?;
    linker.func_wrap(
        CORE_MODULE,
        HOSTNAME_START,
        move |mut caller: wasmtime::Caller<'_, T>, compact: i32| {
            network(caller.data_mut()).start_hostname(compact != 0)
        },
    )?;
    linker.func_wrap(
        CORE_MODULE,
        HOSTNAME_WORD,
        move |mut caller: wasmtime::Caller<'_, T>, offset: i32| {
            network(caller.data_mut()).hostname_word(offset)
        },
    )?;
    linker.func_wrap(
        CORE_MODULE,
        LOOKUP_START,
        move |mut caller: wasmtime::Caller<'_, T>, length: i32| {
            network(caller.data_mut()).lookup.start(length);
        },
    )?;
    linker.func_wrap(
        CORE_MODULE,
        LOOKUP_WORD,
        move |mut caller: wasmtime::Caller<'_, T>, word: u64| {
            network(caller.data_mut()).lookup.word(word);
        },
    )?;
    linker.func_wrap(
        CORE_MODULE,
        LOOKUP_RESOLVE,
        move |mut caller: wasmtime::Caller<'_, T>, policy: i32| {
            let lookup = &mut network(caller.data_mut()).lookup;
            let name = lookup.take_name();
            lookup.set_addresses(lookup::resolve(name, policy))
        },
    )?;
    linker.func_wrap(
        CORE_MODULE,
        LOOKUP_ENTRY,
        move |mut caller: wasmtime::Caller<'_, T>, index: i32, part: i32| {
            network(caller.data_mut()).lookup.entry(index, part)
        },
    )?;
    linker.func_wrap(
        CORE_MODULE,
        REVERSE_LOOKUP,
        move |mut caller: wasmtime::Caller<'_, T>,
              length: i32,
              low: u64,
              high: u64,
              compact: i32| {
            let name = reverse::name(length, low, high);
            network(caller.data_mut()).encode_optional_name(name.as_deref(), compact != 0)
        },
    )?;
    linker.func_wrap(
        CORE_MODULE,
        PROBE_REACHABLE,
        |length: i32,
         destination_low: u64,
         destination_high: u64,
         destination_scope: i32,
         has_source: i32,
         source_low: u64,
         source_high: u64,
         source_scope: i32,
         ttl: i32,
         timeout: i32| {
            reachability::Request::run(
                length,
                (destination_low, destination_high, destination_scope),
                (has_source != 0).then_some((source_low, source_high, source_scope)),
                ttl,
                timeout,
            )
        },
    )?;
    linker.func_wrap(
        CORE_MODULE,
        INTERFACES_START,
        move |mut caller: wasmtime::Caller<'_, T>, ipv4_only: i32| {
            let snapshot = interfaces::snapshot(ipv4_only != 0);
            network(caller.data_mut()).set_interfaces(snapshot)
        },
    )?;
    linker.func_wrap(
        CORE_MODULE,
        INTERFACES_WORD,
        move |mut caller: wasmtime::Caller<'_, T>, offset: i32| {
            read_word(&network(caller.data_mut()).interfaces, offset)
        },
    )?;
    linker.func_wrap(
        CORE_MODULE,
        INTERFACE_PROPERTY,
        move |mut caller: wasmtime::Caller<'_, T>, index: i32, kind: i32| {
            let network = network(caller.data_mut());
            let name = network.lookup.take_name();
            network.set_interface_property(interfaces::property(name.as_deref(), index, kind))
        },
    )?;
    linker.func_wrap(
        CORE_MODULE,
        EPHEMERAL_PORT_BOUND,
        move |mut caller: wasmtime::Caller<'_, T>, upper: i32| {
            network(caller.data_mut()).ephemeral_port_bound(upper != 0)
        },
    )?;
    linker.func_wrap(
        CORE_MODULE,
        FALLBACK_DOMAIN_START,
        move |mut caller: wasmtime::Caller<'_, T>, compact: i32| {
            network(caller.data_mut()).start_fallback_domain(compact != 0)
        },
    )?;
    Ok(())
}

pub(super) fn link_core_proxies<T: 'static>(
    linker: &mut wasmtime::Linker<T>,
    state: fn(&mut T) -> (&mut Network, &mut WasiP1Ctx),
) -> wasmtime::Result<()> {
    linker.func_wrap(
        CORE_MODULE,
        PROXY_AVAILABLE,
        move |mut caller: wasmtime::Caller<'_, T>| {
            Ok(i32::from(
                core_proxy(caller.data_mut(), state)?.proxy_available(),
            ))
        },
    )?;
    linker.func_wrap(
        CORE_MODULE,
        PROXY_RESOLVE,
        move |mut caller: wasmtime::Caller<'_, T>, protocol: i32, compact: i32| {
            Ok(core_proxy(caller.data_mut(), state)?.resolve_proxy(protocol, compact != 0))
        },
    )?;
    Ok(())
}

fn core_proxy<T>(
    data: &mut T,
    state: fn(&mut T) -> (&mut Network, &mut WasiP1Ctx),
) -> wasmtime::Result<&mut Network> {
    let (network, wasi) = state(data);
    if network.proxies.is_none() {
        let env = environment::Host::get_environment(&mut wasi.cli())?;
        network.proxies = Some(proxy::Settings::new(&env));
    }
    Ok(network)
}

fn component_proxy(state: &mut HostState) -> wasmtime::Result<&mut Network> {
    if state.network.proxies.is_none() {
        let env = environment::Host::get_environment(&mut state.cli())?;
        state.network.proxies = Some(proxy::Settings::new(&env));
    }
    Ok(&mut state.network)
}

pub(super) fn link(linker: &mut wasmtime::component::Linker<HostState>) -> wasmtime::Result<()> {
    for name in [
        COMPONENT_INTERFACE,
        HOSTNAME_INTERFACE,
        LOOKUP_INTERFACE,
        REACHABILITY_INTERFACE,
        INTERFACES_INTERFACE,
        INTERFACE_PROPERTIES,
        PORT_RANGE_INTERFACE,
        DNS_CONFIGURATION_INTERFACE,
        SYSTEM_PROXY_INTERFACE,
        super::datagrams::INTERFACE,
        super::datagrams::DISPATCH_INTERFACE,
        super::datagrams::selector::INTERFACE,
        super::datagrams::pipe::INTERFACE,
        super::datagrams::inherited::INTERFACE,
        super::datagrams::tcp::INTERFACE,
        super::datagrams::options::INTERFACE,
        super::datagrams::native_tcp::INTERFACE,
        super::datagrams::multicast::INTERFACE,
        super::datagrams::unix_domain::INTERFACE,
    ] {
        let mut interface = linker.instance(name)?;
        let has_unix_domain = name == super::datagrams::unix_domain::INTERFACE;
        let has_multicast = has_unix_domain || name == super::datagrams::multicast::INTERFACE;
        let has_native_tcp = has_multicast || name == super::datagrams::native_tcp::INTERFACE;
        let has_options = has_native_tcp || name == super::datagrams::options::INTERFACE;
        let has_tcp = has_options || name == super::datagrams::tcp::INTERFACE;
        if has_unix_domain {
            super::datagrams::unix_domain::link_component(&mut interface)?;
        }
        if has_multicast {
            super::datagrams::multicast::link_component(&mut interface)?;
            super::datagrams::selector::link_poll_component(&mut interface)?;
        }
        if has_native_tcp {
            super::datagrams::native_tcp::link_component(&mut interface)?;
        }
        if has_options {
            super::datagrams::options::link_component(&mut interface)?;
        }
        if has_tcp {
            super::datagrams::tcp::link_component(&mut interface)?;
        }
        if has_tcp || name == super::datagrams::inherited::INTERFACE {
            super::datagrams::inherited::link_component(&mut interface)?;
        }
        if has_tcp
            || matches!(
                name,
                super::datagrams::pipe::INTERFACE | super::datagrams::inherited::INTERFACE
            )
        {
            super::datagrams::pipe::link_component(&mut interface)?;
        }
        if has_tcp
            || matches!(
                name,
                super::datagrams::selector::INTERFACE
                    | super::datagrams::pipe::INTERFACE
                    | super::datagrams::inherited::INTERFACE
            )
        {
            super::datagrams::selector::link_component(&mut interface)?;
        }
        if has_tcp
            || matches!(
                name,
                super::datagrams::DISPATCH_INTERFACE
                    | super::datagrams::selector::INTERFACE
                    | super::datagrams::pipe::INTERFACE
                    | super::datagrams::inherited::INTERFACE
            )
        {
            super::datagrams::link_dispatch_component(&mut interface)?;
        }
        let name = if has_tcp
            || matches!(
                name,
                super::datagrams::INTERFACE
                    | super::datagrams::DISPATCH_INTERFACE
                    | super::datagrams::selector::INTERFACE
                    | super::datagrams::pipe::INTERFACE
                    | super::datagrams::inherited::INTERFACE
            ) {
            super::datagrams::link_component(&mut interface)?;
            SYSTEM_PROXY_INTERFACE
        } else {
            name
        };
        interface.func_wrap(SUPPORTS_IP, |store, (family, prefer_ipv4): (i32, bool)| {
            Ok((store.data().network.supports(family, prefer_ipv4),))
        })?;
        if name != COMPONENT_INTERFACE {
            interface.func_wrap(HOSTNAME_START, |mut store, (compact,): (bool,)| {
                Ok((store.data_mut().network.start_hostname(compact),))
            })?;
            interface.func_wrap(HOSTNAME_WORD, |store, (offset,): (i32,)| {
                Ok((store.data().network.hostname_word(offset),))
            })?;
        }
        if matches!(
            name,
            LOOKUP_INTERFACE
                | REACHABILITY_INTERFACE
                | INTERFACES_INTERFACE
                | INTERFACE_PROPERTIES
                | PORT_RANGE_INTERFACE
                | DNS_CONFIGURATION_INTERFACE
                | SYSTEM_PROXY_INTERFACE
        ) {
            interface.func_wrap(LOOKUP_START, |mut store, (length,): (i32,)| {
                store.data_mut().network.lookup.start(length);
                Ok(())
            })?;
            interface.func_wrap(LOOKUP_WORD, |mut store, (word,): (u64,)| {
                store.data_mut().network.lookup.word(word);
                Ok(())
            })?;
            interface.func_wrap_async(LOOKUP_RESOLVE, |mut store, (policy,): (i32,)| {
                Box::new(async move {
                    let name = store.data_mut().network.lookup.take_name();
                    let addresses =
                        tokio::task::spawn_blocking(move || lookup::resolve(name, policy)).await?;
                    Ok((store.data_mut().network.lookup.set_addresses(addresses),))
                })
            })?;
            interface.func_wrap(LOOKUP_ENTRY, |store, (index, part): (i32, i32)| {
                Ok((store.data().network.lookup.entry(index, part),))
            })?;
            interface.func_wrap_async(
                REVERSE_LOOKUP,
                |mut store, (length, low, high, compact): (i32, u64, u64, bool)| {
                    Box::new(async move {
                        let name =
                            tokio::task::spawn_blocking(move || reverse::name(length, low, high))
                                .await?;
                        Ok((store
                            .data_mut()
                            .network
                            .encode_optional_name(name.as_deref(), compact),))
                    })
                },
            )?;
        }
        if matches!(
            name,
            REACHABILITY_INTERFACE
                | INTERFACES_INTERFACE
                | INTERFACE_PROPERTIES
                | PORT_RANGE_INTERFACE
                | DNS_CONFIGURATION_INTERFACE
                | SYSTEM_PROXY_INTERFACE
        ) {
            interface.func_wrap_async(
                PROBE_REACHABLE,
                |_store,
                 (
                    length,
                    destination_low,
                    destination_high,
                    destination_scope,
                    has_source,
                    source_low,
                    source_high,
                    source_scope,
                    ttl,
                    timeout,
                ): (i32, u64, u64, i32, bool, u64, u64, i32, i32, i32)| {
                    Box::new(async move {
                        let result = tokio::task::spawn_blocking(move || {
                            reachability::Request::run(
                                length,
                                (destination_low, destination_high, destination_scope),
                                has_source.then_some((source_low, source_high, source_scope)),
                                ttl,
                                timeout,
                            )
                        })
                        .await?;
                        Ok((result,))
                    })
                },
            )?;
        }
        if matches!(
            name,
            INTERFACES_INTERFACE
                | INTERFACE_PROPERTIES
                | PORT_RANGE_INTERFACE
                | DNS_CONFIGURATION_INTERFACE
                | SYSTEM_PROXY_INTERFACE
        ) {
            interface.func_wrap_async(INTERFACES_START, |mut store, (ipv4_only,): (bool,)| {
                Box::new(async move {
                    let snapshot =
                        tokio::task::spawn_blocking(move || interfaces::snapshot(ipv4_only))
                            .await?;
                    Ok((store.data_mut().network.set_interfaces(snapshot),))
                })
            })?;
            interface.func_wrap(INTERFACES_WORD, |store, (offset,): (i32,)| {
                Ok((read_word(&store.data().network.interfaces, offset),))
            })?;
        }
        if matches!(
            name,
            INTERFACE_PROPERTIES
                | PORT_RANGE_INTERFACE
                | DNS_CONFIGURATION_INTERFACE
                | SYSTEM_PROXY_INTERFACE
        ) {
            interface.func_wrap_async(
                INTERFACE_PROPERTY,
                |mut store, (index, kind): (i32, i32)| {
                    Box::new(async move {
                        let name = store.data_mut().network.lookup.take_name();
                        let result = tokio::task::spawn_blocking(move || {
                            interfaces::property(name.as_deref(), index, kind)
                        })
                        .await?;
                        Ok((store.data_mut().network.set_interface_property(result),))
                    })
                },
            )?;
        }
        if matches!(
            name,
            PORT_RANGE_INTERFACE | DNS_CONFIGURATION_INTERFACE | SYSTEM_PROXY_INTERFACE
        ) {
            interface.func_wrap(EPHEMERAL_PORT_BOUND, |store, (upper,): (bool,)| {
                Ok((store.data().network.ephemeral_port_bound(upper),))
            })?;
        }
        if matches!(name, DNS_CONFIGURATION_INTERFACE | SYSTEM_PROXY_INTERFACE) {
            interface.func_wrap(FALLBACK_DOMAIN_START, |mut store, (compact,): (bool,)| {
                Ok((store.data_mut().network.start_fallback_domain(compact),))
            })?;
        }
        if name == SYSTEM_PROXY_INTERFACE {
            interface.func_wrap(PROXY_AVAILABLE, |mut store, (): ()| {
                Ok((component_proxy(store.data_mut())?.proxy_available(),))
            })?;
            interface.func_wrap(
                PROXY_RESOLVE,
                |mut store, (protocol, compact): (i32, bool)| {
                    Ok((component_proxy(store.data_mut())?.resolve_proxy(protocol, compact),))
                },
            )?;
        }
    }
    Ok(())
}
