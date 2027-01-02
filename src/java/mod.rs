//! JVM classfiles and Java deployment archives.

pub mod access_flags;
pub mod binary_archive;
#[doc(hidden)]
pub mod case_data;
#[doc(hidden)]
pub mod character_names;
#[doc(hidden)]
pub mod grapheme;
#[doc(hidden)]
pub mod regex;
pub(crate) mod classfile;
#[doc(hidden)]
pub use classfile::{ClassFormatFailure, append_modified_utf8, append_write_utf, bound_declaration_stub, modified_utf8};
#[doc(hidden)]
pub mod collation;
pub mod compiler;
#[doc(hidden)]
pub mod data_index;
#[doc(hidden)]
pub mod bidi;
pub mod civil;
pub mod encoding;
pub mod numbers;
pub mod floating;
pub mod identifier;
#[doc(hidden)]
pub mod jar_signing;
pub(crate) mod manifest;
#[doc(hidden)]
pub mod mime_types;
pub mod module_descriptor;
pub(crate) mod platform;
#[doc(hidden)]
pub mod properties;
pub mod services;
pub mod source_version;

use std::str::FromStr;

/// The Java release targeted by the archive compiler.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum JavaVersion {
    Java8,
    /// Cross-compilation target only. No Java 10 runtime image is bundled.
    Java10,
    Java11,
    Java17,
    Java21,
    #[default]
    Java25,
}

impl JavaVersion {
    /// Releases with a runnable platform image.
    pub const ALL: [Self; 5] = [
        Self::Java8,
        Self::Java11,
        Self::Java17,
        Self::Java21,
        Self::Java25,
    ];

    pub const fn release(self) -> u16 {
        match self {
            Self::Java8 => 8,
            Self::Java10 => 10,
            Self::Java11 => 11,
            Self::Java17 => 17,
            Self::Java21 => 21,
            Self::Java25 => 25,
        }
    }

    pub const fn index(self) -> usize {
        match self {
            Self::Java8 => 0,
            Self::Java10 => 5,
            Self::Java11 => 1,
            Self::Java17 => 2,
            Self::Java21 => 3,
            Self::Java25 => 4,
        }
    }

    pub const fn from_release(release: u16) -> Option<Self> {
        match release {
            8 => Some(Self::Java8),
            11 => Some(Self::Java11),
            17 => Some(Self::Java17),
            21 => Some(Self::Java21),
            25 => Some(Self::Java25),
            _ => None,
        }
    }

    pub const fn from_release_i32(release: i32) -> Option<Self> {
        if release < 0 || release > u16::MAX as i32 {
            None
        } else {
            Self::from_release(release as u16)
        }
    }

    pub const fn compiler_release(release: u16) -> Option<Self> {
        match release {
            10 => Some(Self::Java10),
            _ => Self::from_release(release),
        }
    }

    pub const fn release_index(release: u16) -> Option<usize> {
        match Self::from_release(release) {
            Some(version) => Some(version.index()),
            None => None,
        }
    }
}

impl FromStr for JavaVersion {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value
            .parse::<u16>()
            .ok()
            .and_then(Self::from_release)
            .ok_or("expected a Java version of 8, 11, 17, 21, or 25")
    }
}

#[cfg(test)]
mod tests {
    use super::JavaVersion;

    #[test]
    fn java_version_release_and_index_roundtrip() {
        for (expected_index, version) in JavaVersion::ALL.into_iter().enumerate() {
            assert_eq!(version.index(), expected_index);
            assert_eq!(JavaVersion::from_release(version.release()), Some(version));
            assert_eq!(
                JavaVersion::from_release_i32(i32::from(version.release())),
                Some(version)
            );
            assert_eq!(JavaVersion::release_index(version.release()), Some(expected_index));
            assert_eq!(
                version.release().to_string().parse::<JavaVersion>(),
                Ok(version)
            );
        }
        assert_eq!(JavaVersion::from_release(9), None);
        assert_eq!(JavaVersion::from_release_i32(-8), None);
        assert_eq!(JavaVersion::release_index(12), None);
        assert!("22".parse::<JavaVersion>().is_err());
    }
}
