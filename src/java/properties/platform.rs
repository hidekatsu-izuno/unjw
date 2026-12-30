//! Platform identity shared by archive launchers and Java system properties.

use std::sync::LazyLock;

pub(super) fn system_name() -> String {
    unix_identity().as_ref().map_or_else(
        || {
            if cfg!(windows) {
                "Windows".into()
            } else {
                std::env::consts::OS.into()
            }
        },
        |(name, _)| {
            if cfg!(target_os = "macos") {
                "Mac OS X".into()
            } else {
                name.clone()
            }
        },
    )
}

pub(super) fn architecture() -> &'static str {
    match std::env::consts::ARCH {
        "x86_64" => "amd64",
        "x86" if !cfg!(windows) => "i386",
        arch => arch,
    }
}

pub(super) fn system_version() -> String {
    unix_identity()
        .as_ref()
        .map_or(String::new(), |(_, version)| version.clone())
}

fn unix_identity() -> &'static Option<(String, String)> {
    static IDENTITY: LazyLock<Option<(String, String)>> = LazyLock::new(|| {
        #[cfg(unix)]
        {
            let identity = nix::sys::utsname::uname().ok()?;
            Some((
                identity.sysname().to_string_lossy().into_owned(),
                identity.release().to_string_lossy().into_owned(),
            ))
        }
        #[cfg(not(unix))]
        {
            None
        }
    });
    &IDENTITY
}
