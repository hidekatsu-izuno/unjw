//! The host network namespace supplies the guest's ephemeral socket ports.

#[cfg(target_os = "linux")]
pub fn range() -> [u16; 2] {
    std::fs::read_to_string("/proc/sys/net/ipv4/ip_local_port_range")
        .ok()
        .and_then(|text| parse(&text))
        .unwrap_or([32768, 61000])
}

#[cfg(target_os = "linux")]
fn parse(text: &str) -> Option<[u16; 2]> {
    let mut values = text.split_whitespace();
    let lower: u16 = values.next()?.parse().ok()?;
    let upper: u16 = values.next()?.parse().ok()?;
    (lower != 0 && lower <= upper && values.next().is_none()).then_some([lower, upper])
}

#[cfg(target_os = "macos")]
pub fn range() -> [u16; 2] {
    match (
        sysctl_port(c"net.inet.ip.portrange.first"),
        sysctl_port(c"net.inet.ip.portrange.last"),
    ) {
        (Some(first), Some(last)) => [first.min(last), first.max(last)],
        _ => [49152, 65535],
    }
}

#[cfg(target_os = "macos")]
fn sysctl_port(name: &std::ffi::CStr) -> Option<u16> {
    let mut value: libc::c_int = 0;
    let mut length = size_of::<libc::c_int>();
    // SAFETY: The sysctl writes one C int into the provided buffer.
    let result = unsafe {
        libc::sysctlbyname(
            name.as_ptr(),
            std::ptr::from_mut(&mut value).cast(),
            &mut length,
            std::ptr::null_mut(),
            0,
        )
    };
    if result != 0 || length != size_of::<libc::c_int>() {
        return None;
    }
    u16::try_from(value).ok().filter(|&port| port != 0)
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub fn range() -> [u16; 2] {
    [49152, 65535]
}
