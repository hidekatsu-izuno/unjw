//! Standard settings are internal API inputs, never new WASI preopens.
use super::{ErrorCode, Location, Runtime, read_chunks};
use crate::runtime_cli::unix_filesystem::open::resolve_mount_entry;
#[cfg(any(unix, windows))]
use std::path::PathBuf;

use std::sync::atomic::{AtomicBool, Ordering};

// Process-level launcher diagnostic. No environment variable, Java property,
// path, parsed key or value can enable it or supply its labels.
static TRACE_SOURCES: AtomicBool = AtomicBool::new(false);

pub(in crate::runtime_cli) fn trace_config_sources(enabled: bool) {
    TRACE_SOURCES.store(enabled, Ordering::Relaxed);
}

pub(in crate::runtime_cli::archive) fn trace_source(setting: &'static str, origin: &'static str) {
    use std::io::Write;
    if TRACE_SOURCES.load(Ordering::Relaxed) {
        let _ = writeln!(std::io::stderr().lock(), "unjw config {setting} {origin}");
    }
}

#[derive(Clone, Copy)]
pub(in crate::runtime_cli::archive) enum Configuration<'a> {
    Guest(&'a [u16], &'static str, &'static str),
    Logging,
    Network,
    Xml,
}

impl Configuration<'_> {
    pub(super) fn chunks(
        self,
        runtime: &Runtime,
        release: i32,
        mut consume: impl FnMut(Vec<u8>),
    ) -> Result<(), ErrorCode> {
        // An existing empty file is a full replacement. Never fall back
        // after a partial read, an access error or an explicit guest path.
        if let Self::Guest(path, setting, origin) = self {
            let location = Location::resolve(runtime, path, release).ok_or(ErrorCode::Access)?;
            return read_chunks(location, consume).inspect(|_| trace_source(setting, origin));
        }
        let name = match self {
            Self::Logging => "logging.properties",
            Self::Network => "net.properties",
            Self::Xml => "jaxp.properties",
            Self::Guest(..) => unreachable!(),
        };
        let mut started = false;
        let result = Self::read_override(name, runtime, release, |chunk| {
            started = true;
            consume(chunk);
        });
        if matches!(result, Err(ErrorCode::NoEntry)) && !started {
            consume(self.bundled(release)?);
            trace_source(name, "runtime");
            return Ok(());
        }
        result.map(|origin| trace_source(name, origin))
    }

    fn bundled(self, release: i32) -> Result<Vec<u8>, ErrorCode> {
        let block: &[u8] = match self {
            Self::Logging => {
                include_bytes!("../../../runtime_data/configuration/logging.properties.lz4")
            }
            Self::Network => {
                include_bytes!("../../../runtime_data/configuration/net.properties.lz4")
            }
            Self::Xml => include_bytes!("../../../runtime_data/configuration/jaxp.properties.lz4"),
            Self::Guest(..) => return Err(ErrorCode::NoEntry),
        };
        let bit: u8 = match release {
            8 => 1,
            11 => 2,
            17 => 4,
            21 => 8,
            25 => 16,
            _ => return Err(ErrorCode::NoEntry),
        };
        let [presence, lo, hi, compressed @ ..] = block else {
            return Err(ErrorCode::Io);
        };
        if presence & bit == 0 {
            return Err(ErrorCode::NoEntry);
        }
        let len = usize::from(u16::from_le_bytes([*lo, *hi]));
        let mut rows = lz4_flex::block::decompress(compressed, len).map_err(|_| ErrorCode::Io)?;
        // Compact in place. The mask itself may be CR or LF, so only scan
        // for a line terminator after consuming the mask.
        let (mut read, mut written) = (0, 0);
        while read < rows.len() {
            let mask = rows[read];
            read += 1;
            let end = read + memchr::memchr(b'\n', &rows[read..]).ok_or(ErrorCode::Io)? + 1;
            if mask & bit != 0 {
                rows.copy_within(read..end, written);
                written += end - read;
            }
            read = end;
        }
        rows.truncate(written);
        Ok(rows)
    }

    fn read_override(
        name: &'static str,
        runtime: &Runtime,
        release: i32,
        consume: impl FnMut(Vec<u8>),
    ) -> Result<&'static str, ErrorCode> {
        let (home, explicit) = runtime.startup_java_home();
        if home.is_empty() {
            return Err(ErrorCode::NoEntry);
        }
        let dir = if release == 8 { "lib" } else { "conf" };
        let path = format!("{home}/{dir}/{name}");
        if explicit {
            let path: Vec<_> = path.encode_utf16().collect();
            let location = Location::resolve(runtime, &path, release).ok_or(ErrorCode::NoEntry)?;
            return read_chunks(location, consume).map(|_| "java-home");
        }
        // Dedicated mounts override user settings. The default root mount
        // must not bypass the checked, fixed-name user file reader.
        if let Ok((prefix, dir, suffix)) = resolve_mount_entry(&runtime.mounts, path.as_bytes())
            && !prefix.is_empty()
        {
            let location = Location {
                dir: dir.clone(),
                path: String::from_utf8(suffix.to_vec()).map_err(|_| ErrorCode::Access)?,
            };
            return read_chunks(location, consume).map(|_| "mount");
        }
        #[cfg(any(unix, windows))]
        if let Some(base) = runtime
            .configuration_home
            .as_deref()
            .and_then(std::path::Path::parent)
        {
            return user_file(base, dir, name, consume)
                .map(|_| "user")
                .map_err(|err| match err.kind() {
                    std::io::ErrorKind::NotFound => ErrorCode::NoEntry,
                    _ => ErrorCode::Access,
                });
        }
        Err(ErrorCode::NoEntry)
    }
}

#[cfg(any(unix, windows))]
pub(in crate::runtime_cli::archive) fn configuration_base() -> Option<PathBuf> {
    let absolute = |key| {
        std::env::var_os(key)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    if cfg!(windows) {
        absolute("APPDATA")
    } else if cfg!(target_os = "macos") {
        Some(absolute("HOME")?.join("Library/Application Support"))
    } else {
        absolute("XDG_CONFIG_HOME").or_else(|| Some(absolute("HOME")?.join(".config")))
    }
}

#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows::open_user_file;

#[cfg(unix)]
fn open_user_file(base: &std::path::Path, dir: &str, name: &str) -> std::io::Result<std::fs::File> {
    use rustix::fs::{Mode, OFlags, open, openat};
    use std::io::{Error, ErrorKind};
    use std::os::unix::fs::MetadataExt;

    // Resolve each fixed component against its open parent, never a path
    // supplied by Java. Do not block on pipes or accept linked files.
    let flags = OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK;
    let directory = flags | OFlags::DIRECTORY;
    let base = open(base, directory, Mode::empty())?;
    let root = openat(&base, "unjw", directory, Mode::empty())?;
    let parent = openat(&root, dir, directory, Mode::empty())?;
    let file = std::fs::File::from(openat(&parent, name, flags, Mode::empty())?);
    let meta = file.metadata()?;
    if !meta.is_file() || meta.nlink() != 1 {
        return Err(Error::from(ErrorKind::PermissionDenied));
    }
    Ok(file)
}

#[cfg(any(unix, windows))]
fn user_file(
    base: &std::path::Path,
    dir: &str,
    name: &str,
    mut consume: impl FnMut(Vec<u8>),
) -> std::io::Result<()> {
    use std::io::Read;
    let mut file = open_user_file(base, dir, name)?;
    let mut buf = [0; 16384];
    loop {
        let count = file.read(&mut buf)?;
        if count == 0 {
            return Ok(());
        }
        consume(buf[..count].to_vec());
    }
}
