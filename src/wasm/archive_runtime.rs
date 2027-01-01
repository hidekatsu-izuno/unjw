//! Core imports used by the Rust runtime for compiled JVM archives.

#[doc(hidden)]
pub use super::deployment_xml::declaration_label;
#[doc(hidden)]
pub use super::validation_xml::mappings::{
    MappingSet as ValidationMappingSet, CUSTOM_SCALARS as VALIDATION_CUSTOM_SCALARS,
};
mod annotation_literal;
pub use annotation_literal::{append_annotation_literal, append_annotation_primitive};
pub mod tls_algorithms;
pub mod numeric;
pub mod range_kernel;

pub const MATRIX_MIN: u32 = 128;

pub mod parallel_int {
    // A postfix expression packed into sixteen nibbles, low nibble first.
    pub mod range {
        // A binary expression has odd length, so at most 15 nibbles
        // are operands and operators. Old sum programs have a zero tag.
        pub const TAG_SHIFT: u32 = 60;
        #[derive(Clone, Copy)]
        #[repr(u64)]
        pub enum Fold {
            Add = 0,
            Mul = 1,
            And = 2,
            Or = 3,
            Xor = 4,
        }

        impl Fold {
            pub fn decode(program: u64) -> Option<Self> {
                Some(match program >> TAG_SHIFT {
                    0 => Self::Add,
                    1 => Self::Mul,
                    2 => Self::And,
                    3 => Self::Or,
                    4 => Self::Xor,
                    _ => return None,
                })
            }

            pub fn identity(self) -> i32 {
                match self {
                    Self::Mul => 1,
                    Self::And => -1,
                    _ => 0,
                }
            }

            pub fn combine(self, a: i32, b: i32) -> i32 {
                match self {
                    Self::Add => a.wrapping_add(b),
                    Self::Mul => a.wrapping_mul(b),
                    Self::And => a & b,
                    Self::Or => a | b,
                    Self::Xor => a ^ b,
                }
            }
        }

        pub const INDEX:u64=1;
        pub const FIRST:u64=2;
        pub const LAST:u64=5;
        pub const ADD:u64=6;
        pub const SUB:u64=7;
        pub const MUL:u64=8;
        pub const AND:u64=9;
        pub const OR:u64=10;
        pub const XOR:u64=11;
        pub const SHL:u64=12;
        pub const SHR:u64=13;
        pub const USHR:u64=14;
    }
    pub const GRAIN: usize = 1 << 18;
    pub const ADD: i32 = 0;
    pub const SUB: i32 = 1;
    pub const MUL: i32 = 2;
}

pub mod rmi {
    // RmiLookup returns zero for UnicastRef and distinguishes the two
    // UnicastRef2 formats even when no client factory is present.
    pub const LOOKUP_TLS: i32 = 1;
    pub const LOOKUP_REF2_PLAIN: i32 = 2;
    // Only used by RmiRegistryCall. The flag describes the bound reference,
    // independent of the connection used to send the registry update.
    pub const TLS_TARGET: i32 = 1 << 8;
}

// Font shaping mode and TextLayout metrics share the high bits.
// Styled layouts store these flags separately for each logical run.
pub mod font_features {
    pub const KERNING: i32 = 64;
    pub const LIGATURES: i32 = 128;
    pub const STRIKE: i32 = 256;
    // Three bits each. Zero is absent, 1..=6 encode the Java styles 0..=5.
    pub const UNDERLINE_SHIFT: i32 = 9;
    pub const IM_UNDERLINE_SHIFT: i32 = 12;
    pub const HAS_BACKGROUND: i32 = 1 << 15;
    pub const HAS_FOREGROUND: i32 = 1 << 16;
    // Older HarfBuzz layouts use a zero-advance space for default ignorables.
    pub const SPACE_FOR_IGNORABLES: i32 = 1 << 17;
    pub const DIRECT_CMAP: i32 = -2;
}

pub mod awt_layout {
    pub const FLOW: i32 = 0;
    pub const GRID: i32 = 1;
    pub const CARD: i32 = 2;
    pub const BORDER: i32 = 3;
    pub const BAG: i32 = 4;
    pub const FLOW_MINIMUM: i32 = 5;
    pub const BAG_MINIMUM: i32 = 6;
    // A GridBag record has an optional baseline query after the rectangle:
    // original baseline, maximum ascent, available descent and top inset.
    pub const GRID_BAG_RECORD: i32 = 9;
    pub const CHECK_BASELINE: i32 = 2;
    pub const STRETCH_BASELINE: i32 = 3;
    pub const TRACK_LIMIT: i32 = 4096;
    pub const REPORT_WORDS: i32 = 9 + 2 * TRACK_LIMIT * 6;
}

pub mod bidi {
    pub const LENGTH: i32 = 0;
    pub const BASE: i32 = 1;
    pub const DIRECTION: i32 = 2;
    pub const LEVEL: i32 = 3;
    pub const RUNS: i32 = 4;
    pub const RUN_START: i32 = 5;
    pub const RUN_LIMIT: i32 = 6;
    pub const RUN_LEVEL: i32 = 7;
}
pub mod calendar;
pub mod charset_encoder;
pub use encoding_rs::java::{charset_decoder, charsets, double_byte, single_byte};
pub mod chrono;
pub mod class_file;
pub mod collation_cursor {
    pub const NEXT: i32 = 0;
    pub const PREVIOUS: i32 = 1;
    pub const RESET: i32 = 2;
    pub const GET: i32 = 3;
    pub const SET: i32 = 4;
    pub const MAX: i32 = 5;
}
pub mod filesystem;
/// Operations sharing the JndiLdap import with the distinguished-name codec.
pub mod ldap_control {
    pub const PAGE: i32 = 30;
    pub const PAGE_RESPONSE: i32 = 31;
    pub const SORT_KEY: i32 = 32;
    pub const SORT: i32 = 33;
    pub const SORT_RESPONSE: i32 = 34;
}
pub mod form_url;
pub(crate) mod gregorian;
// Internal BufferedImage storage codes. GRAY2 and GRAY4 expose TYPE_BYTE_BINARY.
pub mod image_storage {
    // GraphicsImageRegion carries extents modulo 2^32. Each flag records
    // a signed subtraction overflow for one pair of destination endpoints.
    pub const WIDE_BLIT_X: i32 = 1 << 29;
    pub const WIDE_BLIT_Y: i32 = 1 << 30;
    pub const GRAY2: i32 = 14;
    pub const GRAY4: i32 = 15;
    // TYPE_CUSTOM. The low half holds linear gray, the high half holds alpha.
    pub const GRAY_ALPHA8: i32 = 16;
    pub const GRAY_ALPHA16: i32 = 17;
    // TYPE_BYTE_INDEXED with the 256-entry sRGB gray ramp.
    pub const GRAY_INDEXED: i32 = 18;
    // TYPE_CUSTOM, packed K:C:M:Y. The high byte is black, not alpha.
    pub const CMYK8: i32 = 19;
    // Packed ARGB with a single alpha bit at position 24.
    pub const BITMASK: i32 = 20;
    // ComponentColorModel destinations, with optional trailing alpha.
    pub const RGB8: i32 = 21;
    pub const LINEAR8: i32 = 23;
    pub const XYZ8: i32 = 25;
    pub const XYZ_ALPHA8: i32 = 26;
    // TIFF grayscale with an unspecified extra sample or associated alpha.
    pub const GRAY_AUX8: i32 = 27;
    pub const GRAY_ALPHA_PRE8: i32 = 28;
    // Two consecutive int words per pixel, each holding two unsigned shorts.
    // Word 0 stores R then G, word 1 stores B then optional A (low half first).
    pub const RGB16: i32 = 29;
    pub const RGBA16: i32 = 30;
    pub const GRAY_AUX16: i32 = 31;
    pub const GRAY_ALPHA_PRE16: i32 = 32;
    // Only for reads into an existing destination. Eight trailing row
    // masks select the pixels to update in the repeating Adam7 grid.
    pub const SPARSE_RGB:i32=256;
    pub const SPARSE_SAMPLE:i32=257;
    // The host updated the supplied destination array directly.
    pub const BANDS_WRITTEN: i32 = 258;
    // Shared by PNG and other image writers. ComponentSampleModel transfer
    // elements use logical band order in byte[] or short[] (16-bit gray).
    pub const PNG_COMPONENTS: i32 = 512;
    // Returned in the image kind, or the width alongside a null reader handle.
    pub const PROFILE_EOF: i32 = -6;
    pub const PROFILE_CONVERSION_ERROR: i32 = -7;
    pub const BAND_OPTIONS: usize = 28;
    // ImageReaderFrame selector. Low bytes hold depth, color type and interlace.
    pub const PNG_HEADER: i32 = 5;
    // ImagePngFields returns a presence flag and up to eight integer attributes.
    pub mod png_fields {
        pub const MODIFIED: i32 = 0;
        pub const CREATED: i32 = 1;
        pub const CHROMATICITY: i32 = 2;
        pub const GAMMA: i32 = 3;
        pub const INTENT: i32 = 4;
        pub const SIGNIFICANT_BITS: i32 = 5;
        pub const PROFILE: i32 = 6;
        pub const SUGGESTED: i32 = 7;
        pub const BACKGROUND: i32 = 8;
        pub const HISTOGRAM: i32 = 9;
        pub const FIRST_HISTOGRAM_ENTRY: i32 = 10;
        // At most 256 histogram entries can precede this selector.
        pub const UNKNOWN: i32 = FIRST_HISTOGRAM_ENTRY + 256;
        // Negative selectors return sPLT entries. Entry i uses -1 - i.
        pub const FIRST_SUGGESTED_ENTRY: i32 = -1;
    }
    pub const PNG_PIXELS_X: i32 = 6;
    pub const PNG_PIXELS_Y: i32 = 7;
    pub const TIFF_LITTLE_ENDIAN: i32 = 8;
    // The high byte of PNG_HEADER stores 0 (absent), 1 (unknown), 2 (meter).
    // Negative compression markers in PNG write options distinguish pHYs
    // from ordinary compression and tile settings.
    pub const PNG_UNKNOWN: i32 = -1;
    pub const PNG_METER: i32 = -2;
    // BMP readers advertising this marker in slot 14 can receive custom
    // byte offsets in the low three bytes of the result's format word.
    pub const BMP_LAYOUT_REQUEST: i32 = -2;
    pub const BMP_LAYOUT: i32 = 1 << 24;
    // Low byte contains the internal RGB, RGBA or associated RGBA kind.
    pub const TIFF_LAYOUT: i32 = 1 << 25;
    // Decoder result only. Keep the raster format and attach the profile
    // to the ColorModel so direct Raster reads retain the source samples.
    pub const BMP_LINEAR: i32 = 1 << 26;
    // Profiles without matrix colorants expose ICC_Profile, not ICC_ProfileRGB.
    pub const BMP_LUT: i32 = 1 << 27;
    // Header words before the ARGB entries of a custom IndexColorModel.
    pub const PALETTE_TRANSPARENCY: i32 = 0;
    pub const PALETTE_TRANSPARENT: i32 = 1;
    pub const PALETTE_GRAY: i32 = 2;
    pub const PALETTE_START: i32 = 3;
}
pub mod input_stream_reader;
pub mod instant;
pub mod jar_manifest;
pub mod legacy_time_zone;
pub mod local_date;
pub mod locale_display {
    // Values 0 and 1 are also used by previously compiled archives.
    pub const LANGUAGE: i32 = 0;
    pub const COUNTRY: i32 = 1;
    pub const SCRIPT: i32 = 2;
    pub const VARIANT: i32 = 3;
    pub const NAME: i32 = 4;
}

pub mod locale_builder {
    pub const LANGUAGE: i32 = 1;
    pub const SCRIPT: i32 = 2;
    pub const REGION: i32 = 3;
    pub const VARIANT: i32 = 4;
    pub const TAG: i32 = 5;
    pub const LOCALE: i32 = 6;
    pub const EXTENSION: i32 = 7;
    pub const KEYWORD: i32 = 8;
    pub const ADD: i32 = 9;
    pub const REMOVE: i32 = 10;
    pub const CLEAR: i32 = 11;
    pub const CLEAR_EXTENSIONS: i32 = 12;
}
pub mod management;
pub mod math;
pub mod method_metadata;
pub mod module_access;
pub mod nio_socket;
pub mod resources;
pub mod rest_media;
pub mod stream_tokenizer;
pub mod symbol;
pub mod native_library {
    pub const LOAD_PATH: i32 = 0;
    pub const LOAD_NAME: i32 = 1;
    pub const MAP_NAME: i32 = 2;
    pub const LOAD_FROM_LOADER: i32 = 3;

    pub const MAPPED: i32 = 0;
    pub const BAD_NAME: i32 = 1;
    pub const UNBOUND: i32 = 2;
}
pub mod sql_date_time {
    pub const DATE: i32 = 0;
    pub const TIME: i32 = 1;
    pub const TIMESTAMP: i32 = 2;

    pub const BAD_FORMAT: i32 = 1;
    pub const BAD_NUMBER: i32 = 2;
}
mod servlet;
pub mod servlet_path;
pub mod websocket_routes;
pub mod stack_trace;
pub mod rest;
pub mod uri;

pub mod url {
    pub const PROTOCOL: i32 = 0;
    pub const AUTHORITY: i32 = 1;
    pub const HOST: i32 = 2;
    pub const USER_INFO: i32 = 3;
    pub const PATH: i32 = 4;
    pub const FILE: i32 = 5;
    pub const QUERY: i32 = 6;
    pub const REF: i32 = 7;
    pub const LOCAL_FILE: i32 = 8;
    pub const MIME_NAME: i32 = 9;
    pub const MIME_PREFIX: i32 = 10;
    pub const DIRECTORY_ADDRESS: i32 = 11;
    pub const DIRECTORY_ROOT: i32 = 12;
    pub const LOADER_ROOT: i32 = 13;
    pub const WEB_LOADER_ROOT: i32 = 14;
    pub const NESTED_ARCHIVE: i32 = 15;
    pub const LOCAL_JAR_FILE: i32 = 16;
}

pub mod url_connection {
    pub const DISCONNECT: i32 = 0;
    pub const CONNECTED: i32 = 1;
    pub const CONNECT: i32 = 2;
    pub const RESPONSE_CODE: i32 = 3;
    pub const CONTENT_LENGTH: i32 = 4;
    pub const LAST_MODIFIED: i32 = 5;
    pub const SET_FOLLOW: i32 = 6;
    pub const GET_FOLLOW: i32 = 7;
    pub const SET_CONNECT_TIMEOUT: i32 = 8;
    pub const SET_READ_TIMEOUT: i32 = 9;
    pub const SET_DO_OUTPUT: i32 = 10;
    pub const OUTPUT_RETRY: i32 = 11;
    pub const AUTH_STARTED: i32 = 12;
    pub const USING_PROXY: i32 = 13;
    pub const AUTH_PROXY_PORT: i32 = 14;
    pub const CANCEL_SOCKS_AUTH: i32 = 15;

    pub const REQUEST_METHOD: i32 = 0;
    pub const SET_REQUEST_METHOD: i32 = 1;
    pub const GET_REQUEST_HEADER: i32 = 2;
    pub const SET_REQUEST_HEADER: i32 = 3;
    pub const ADD_REQUEST_HEADER: i32 = 4;
    pub const RESPONSE_HEADER: i32 = 5;
    pub const REDIRECT_LOCATION: i32 = 6;
    pub const RESPONSE_MESSAGE: i32 = 7;
    pub const AUTH_PROXY_HOST: i32 = 8;

    pub const ALREADY_CONNECTED: i32 = 1;
    pub const BAD_METHOD: i32 = 2;
    pub const BAD_HEADER: i32 = 3;
    pub const IGNORED_HEADER: i32 = 4;
    pub const TLS_HANDSHAKE_TIMEOUT: i32 = -11;
    pub const MISSING_HTTP_HOST: i32 = -17;
    pub const MISSING_HTTPS_HOST: i32 = -18;
    pub const SOCKS_FAILURE: i32 = -100;
    pub const SOCKS_NO_METHOD: i32 = -110;
    pub const SOCKS_AUTH_FAILED: i32 = -111;
    pub const SOCKS_BAD_REPLY: i32 = -112;
    pub const SOCKS_BAD_ADDRESS: i32 = -113;
    pub const SOCKS4_IPV4: i32 = -114;
    pub const SOCKS4_VERSION: i32 = -115;
    pub const SOCKS4_STATUS: i32 = -116;
    pub const SOCKS4_REJECTED: i32 = -117;
    pub const SOCKS4_UNREACHABLE: i32 = -118;
    pub const SOCKS4_AUTH_FAILED: i32 = -119;
    pub const SOCKS4_UNRESOLVED: i32 = -120;
    // RFC 1928 reply codes 1..8 map to SOCKS_FAILURE minus the wire value.
    pub const SOCKS_ERRORS: &[(i32, &str)] = &[
        (SOCKS_FAILURE - 1, "SOCKS server general failure"),
        (SOCKS_FAILURE - 2, "SOCKS: Connection not allowed by ruleset"),
        (SOCKS_FAILURE - 3, "SOCKS: Network unreachable"),
        (SOCKS_FAILURE - 4, "SOCKS: Host unreachable"),
        (SOCKS_FAILURE - 5, "SOCKS: Connection refused"),
        (SOCKS_FAILURE - 6, "SOCKS: TTL expired"),
        (SOCKS_FAILURE - 7, "SOCKS: Command not supported"),
        (SOCKS_FAILURE - 8, "SOCKS: address type not supported"),
        (SOCKS_NO_METHOD, "SOCKS : No acceptable methods"),
        (SOCKS_AUTH_FAILED, "SOCKS : authentication failed"),
        (SOCKS_BAD_REPLY, "Malformed reply from SOCKS server"),
        (SOCKS_BAD_ADDRESS, "Reply from SOCKS server contains wrong code"),
        (SOCKS4_IPV4, "SOCKS V4 requires IPv4 only addresses"),
        (SOCKS4_VERSION, "Reply from SOCKS server has bad version"),
        (SOCKS4_STATUS, "Reply from SOCKS server contains bad status"),
        (SOCKS4_REJECTED, "SOCKS request rejected"),
        (SOCKS4_UNREACHABLE, "SOCKS server couldn't reach destination"),
        (SOCKS4_AUTH_FAILED, "SOCKS authentication failed"),
    ];
    pub const SOCKS_PASSWORD: i32 = 2;
}

pub mod url_auth {
    pub const TOO_MANY_ATTEMPTS: i32 = -16;
}

pub mod url_output {
    pub const DISABLED: i32 = 1;
    pub const INPUT_STARTED: i32 = 2;
    pub const TRACE: i32 = 3;
    pub const CAPACITY: i32 = 4;
    pub const TOO_MANY_BYTES: i32 = 5;
    pub const INSUFFICIENT_BYTES: i32 = 6;
    pub const STREAM_CLOSED: i32 = 7;
    pub const WRITE_FAILED: i32 = 8;

    pub const INCOMPLETE_STREAM: i32 = -12;
    pub const INSUFFICIENT_STREAM: i32 = -13;
    pub const RESPONSE_DISABLED: i32 = -14;
    pub const RESPONSE_TRACE: i32 = -15;

    pub const FIXED_INT: i32 = 0;
    pub const FIXED_LONG: i32 = 1;
    pub const CHUNKED: i32 = 2;
    pub const RETRY_ORIGIN: i32 = 1;
    pub const RETRY_PROXY: i32 = 2;
    pub const RETRY_REDIRECT: i32 = 3;

    pub const FLUSH: i32 = 0;
    pub const CLOSE: i32 = 1;
    pub const IGNORE_WRITES: i32 = 2;
}
pub mod web;
pub mod zoned_date_time;

pub(crate) use servlet::matches_path as matches_servlet_path;
pub use servlet::{
    FilterMapping, FilterTarget, MultipartConfig, ServletAccess, ServletBasicConfig,
    ServletDescriptorSecurity, ServletMappings, ServletRoleConstraint, ServletRoleReferences,
    ServletSecurityPolicy, ServletTransportPolicy, SessionSettings, TomcatContext, valid_url_pattern,
};

pub mod zip_codec {
    pub const ADLER: i32 = 0;
    pub const RESET: i32 = 1;
    pub const END: i32 = 2;
}

pub mod zip_file {
    pub const FS_READ_ONLY: i32 = -1;
    pub const FS_MISSING: i32 = -2;
    pub const FS_EXISTS: i32 = -3;
    pub const FS_NOT_EMPTY: i32 = -4;
    pub const FS_IO: i32 = -5;
    pub const FS_MKDIR: i32 = 1;
    pub const FS_DELETE: i32 = 2;
    pub const FS_MKDIRS: i32 = 3;
    pub const FS_BAD_OPTIONS: i32 = -6;
    pub const FS_CREATE: i32 = 1;
    pub const FS_NEW: i32 = 2;
    pub const FS_APPEND: i32 = 4;
    pub const FS_STORED: i32 = 8;
    pub const FS_TRUNCATE: i32 = 16;
    pub const FS_MODE_SHIFT: i32 = 8;
    pub const MOUNT_ZIP64: i32 = 1;
    pub const MOUNT_READ_ONLY: i32 = 2;
    pub const MOUNT_READ_WRITE: i32 = 4;
    pub const MOUNT_TEMP_FILE: i32 = 8;
    pub const FS_WRITE: i32 = 64;
    pub const FS_POSITION: i32 = 0;
    pub const FS_SIZE: i32 = 1;
    pub const FS_SEEK: i32 = 2;
    pub const FS_COPY_REPLACE: i32 = 1;
    pub const FS_COPY_ATTRIBUTES: i32 = 2;
    pub const FS_MOVE: i32 = 4;

    pub const RELEASE_STRING: i32 = 1;
    pub const RELEASE_INTEGER: i32 = 2;
    pub const RELEASE_INVALID: i32 = 3;
    pub const RELEASE_ARGUMENT: i32 = -1;
    pub const RELEASE_NUMBER: i32 = -2;
    pub const RELEASE_IO: i32 = -3;

    // Timed ZIP imports originally exchanged epoch milliseconds. New modules
    // retain local DOS fields until a caller requests an instant.
    pub const RAW_DOS: i32 = 2;
    pub const LEGACY: i32 = 1;

    pub const OPEN_READ: i32 = 1;
    pub const OPEN_DELETE: i32 = 4;
    pub const LOOKUP_ENCODED: i32 = 2;
    pub const LOOKUP_UNMAPPABLE: i32 = -2;

    pub const OPEN_MISSING: i32 = -1;
    pub const OPEN_DENIED: i32 = -2;
    pub const OPEN_DIRECTORY: i32 = -3;
    pub const OPEN_EMPTY: i32 = -4;
    pub const OPEN_BAD: i32 = -5;
    pub const OPEN_INVALID_PATH: i32 = -6;
    pub const OPEN_IO: i32 = -7;

    pub const AVAILABLE: i32 = 0;
    pub const SKIP: i32 = 1;
    pub const CLOSE: i32 = 2;

    pub const EOF: i32 = -1;
    pub const STREAM_CLOSED: i32 = -2;
    pub const ZIP_CLOSED: i32 = -3;
    pub const BAD_ENTRY: i32 = -4;
    pub const OFFSET: i32 = -5;
    pub const NEGATIVE_SKIP: i32 = -6;
    pub const INPUT_IO: i32 = -7;
    pub const SIGNED_METADATA: i32 = -8;
    pub const SIGNED_MANIFEST: i32 = -9;
    pub const SIGNED_ENTRY: i32 = -10;
}

/// Runtime counterpart of the classfile namespace mapping. Class resources
/// are looked up by internal name while reflection accepts binary names.
pub fn jakarta_alias(name: &str, resource: bool) -> Option<String> {
    let (base, separator, tail) = if resource {
        (name.strip_suffix(".class")?, '/', ".class")
    } else {
        (name, '.', "")
    };
    let suffix = crate::java::classfile::jakarta_suffix(base, separator)?;
    Some(format!("jakarta{separator}{suffix}{tail}"))
}

/// Return the array rank, primitive descriptor (zero for references), and
/// binary component name using the spelling accepted by Class.forName.
pub fn class_name_parts(name: &[u16]) -> Option<(u8, u8, &[u16])> {
    let rank = u8::try_from(name.iter().take_while(|&&c| c == u16::from(b'[')).count()).ok()?;
    match (rank, &name[usize::from(rank)..]) {
        (0, name) if valid_binary_class_name(name) => Some((0, 0, name)),
        (1.., [tag, leaf @ .., end])
            if *tag == u16::from(b'L')
                && *end == u16::from(b';')
                && valid_binary_class_name(leaf) =>
        {
            Some((rank, 0, leaf))
        }
        (1.., [unit]) => {
            let tag = u8::try_from(*unit).ok()?;
            b"BCDFIJSZ".contains(&tag).then_some((rank, tag, &[]))
        }
        _ => None,
    }
}

/// Test a binary name against the runtime SDK without linking class mirrors
/// or initializing classes in the requesting application.
pub fn platform_class_exists(name: &[u16], release: u16) -> bool {
    let Some((_, primitive, leaf)) = class_name_parts(name) else {
        return false;
    };
    primitive != 0
        || String::from_utf16(leaf).is_ok_and(|binary| {
            super::bytecode::declarations::platform_class_exists(release, &binary.replace('.', "/"))
        })
}

pub fn valid_binary_class_name(name: &[u16]) -> bool {
    !name.is_empty()
        && name[0] != u16::from(b'.')
        // Modified UTF-8 can represent embedded NULs. HotSpot rejects
        // a NUL immediately before a separator or the end of the name.
        && name.last() != Some(&0)
        && !name.windows(2).any(|pair| matches!(pair, [0 | 46, 46]))
        && !name.iter().any(|&unit| matches!(unit, 47 | 59 | 91))
}

pub mod compiler_files {
    pub const LIST: i32 = 0;
    pub const FIND_JAVA: i32 = 1;
    pub const FIND_RESOURCE: i32 = 2;
    pub const RECURSE: i32 = 1 << 4;
    pub const BAD_NAME: i32 = 1;
    pub const IO_ERROR: i32 = 2;
}

pub mod compiler_modules {
    pub const RESOLUTION_ERROR: i32 = 1;
    pub const LAYER_ERROR: i32 = 2;
    pub const FIND_NAME: i32 = 0;
    pub const FIND_FILE: i32 = 1;
    pub const FIND_ARCHIVE: i32 = 2;
    pub const LIST: i32 = 3;
    pub const SET: i32 = 4;
    pub const FIND_SYSTEM_FILE: i32 = 5;
    pub const OUTPUT: i32 = 0;
    pub const BINARY_PATH: i32 = 1;
    pub const SOURCE_PATH: i32 = 2;
    pub const BAD_PATH: i32 = 1;
    pub const IO_ERROR: i32 = 2;
}

pub use unjw_host_abi::{Import, MODULE, STRING_BYTES, STRING_CHARS};
pub const HOST_CALL_COUNTER: &str = "unjw-host-calls/";

pub const STRIPPED_ASSERTIONS_SECTION: &str = "unjw-stripped-assertions";
pub const ASSERTION_OPTIONS_ENV: &str = "UNJW_ASSERTION_OPTIONS";
pub const DESKTOP_SECTION: &str = "unjw-desktop-v1";
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DisplayTarget {
    Web,
    Desktop,
}
pub const BROWSER_SECTION: &str = "unjw-browser-v1";
pub const COMMAND_SECTION: &str = "unjw-archive-command";
/// Followed by a JSON pair of module and binary class names. Legacy commands
/// have an empty payload or an unprefixed Boot configuration object.
pub const MODULE_COMMAND_PREFIX: &[u8] = b"JWM1";
pub const SERVLET_SECTION: &str = "unjw-archive-servlet";
pub const SERVLET_START: &str = "unjw-servlet-start";
pub const SERVLET_ISOLATED: &str = "unjw-servlet-isolated-v1";
pub const SERVLET_SLOTS: &str = "unjw-servlet-slots-v1";
pub const MAX_SERVLET_JOBS: usize = 3;
pub const SERVLET_COMPUTE: &str = "unjw-servlet-compute";
pub const SERVLET_LEAVE: &str = "unjw-servlet-leave";
/// Optional (servlet, token, verb) entry for initial requests without TLS attributes.
pub const SERVLET_DIRECT: &str = "unjw-servlet-direct-v1";
pub const SERVLET_HANDLE: &str = "unjw-servlet-handle";
pub const SERVLET_RELEASE_REQUEST_BEAN: &str = "unjw-servlet-release-request-bean";
pub const SERVLET_THREAD_TICK: &str = "unjw-servlet-thread-tick";
pub const SERVLET_STOP: &str = "unjw-servlet-stop";
pub const SERVLET_ASYNC_RUN: &str = "unjw-servlet-async-run";
pub const SERVLET_ASYNC_DISPATCH: &str = "unjw-servlet-async-dispatch";
pub const SERVLET_ASYNC_FINISH: &str = "unjw-servlet-async-finish";
pub const SERVLET_ASYNC_READ: &str = "unjw-servlet-async-read";
pub const SERVLET_ASYNC_WRITE: &str = "unjw-servlet-async-write";
pub const SERVLET_ASYNC_NOTIFY: &str = "unjw-servlet-async-notify";
pub const SERVLET_ASYNC_ERROR: &str = "unjw-servlet-async-error";
pub const SERVLET_ASYNC_ERROR_CAUSE: &str = "unjw-servlet-async-error-cause";
pub const SERVLET_UPGRADE_INIT: &str = "unjw-servlet-upgrade-init";
pub const SERVLET_UPGRADE_DESTROY: &str = "unjw-servlet-upgrade-destroy";
pub const SERVLET_EXPIRE_SESSION: &str = "unjw-servlet-expire-session";
pub const SERVLET_CONSUME_SESSION: &str = "unjw-servlet-consume-session";
pub const FUTURE_POLL: &str = "unjw-future-poll";
pub const WEB_SOCKET_EVENT: &str = "unjw-web-socket-event";
pub const FUTURE_HTTP_EXECUTOR: &str = "unjw-future-http-executor";
pub const FUTURE_WATCH: &str = "unjw-future-watch";
pub const FUTURE_TIMER: &str = "unjw-future-timer";
pub const FUTURE_ACTION: &str = "unjw-future-action";
pub const FUTURE_WRAP: &str = "unjw-future-wrap";
pub const FUTURE_CANCEL: &str = "unjw-future-cancel";
pub const FUTURE_TICK: &str = "unjw-future-tick";
pub const HTTP_UPLOAD_OPEN: &str = "unjw-http-upload-open";
pub const HTTP_UPLOAD_READ: &str = "unjw-http-upload-read";
pub const HTTP_UPLOAD_CLOSE: &str = "unjw-http-upload-close";
pub const HTTP_UPLOAD_WRAP: &str = "unjw-http-upload-wrap";
pub const HTTP_UPLOAD_KIND: &str = "unjw-http-upload-kind";
pub const HTTP_TLS_ENGINE: &str = "unjw-http-tls-engine";
pub const HTTP_TLS_CONSTRAINTS: &str = "unjw-http-tls-constraints";
pub const HTTP_TLS_TASK: &str = "unjw-http-tls-task";
pub const HTTP_PUSH_CALLBACK: &str = "unjw-http-push";
pub const HTTP_COOKIE_CALLBACK: &str = "unjw-http-cookies";
pub const HTTP_URL_COOKIE_CALLBACK: &str = "unjw-http-url-cookie-callback";
pub const HTTP_URL_COOKIE_IO_ERROR: &str = "unjw-http-url-cookie-io-error";
pub const HTTP_PROXY_CALLBACK: &str = "unjw-http-proxy";
pub const HTTP_AUTH_CALLBACK: &str = "unjw-http-authenticator";
pub const HTTP_PROXY_AUTH_CALLBACK: &str = "unjw-http-proxy-authenticator";
pub const HTTP_FLOW_TEMPLATE: &str = "unjw-http-flow-template";
pub const HTTP_FLOW_LENGTH: &str = "unjw-http-flow-length";
pub const HTTP_FLOW_SUBSCRIBE: &str = "unjw-http-flow-subscribe";
pub const HTTP_FLOW_REQUEST: &str = "unjw-http-flow-request";
pub const HTTP_FLOW_CANCEL: &str = "unjw-http-flow-cancel";
pub const HTTP_RESPONSE_SUBSCRIBED: &str = "unjw-http-response-subscribed";
pub const HTTP_RESPONSE_NEXT: &str = "unjw-http-response-next";
pub const HTTP_RESPONSE_END: &str = "unjw-http-response-end";
pub const HTTP_RESPONSE_ERROR: &str = "unjw-http-response-error";
pub const HTTP_RESPONSE_BODY_EOF: &str = "unjw-http-response-body-eof";
pub const HTTP_RESPONSE_CHUNK_CONTROL: &str = "unjw-http-response-chunk-control";
pub const HTTP_RESPONSE_FAIL: &str = "unjw-http-response-fail";
pub const HTTP_RESPONSE_INVALID_REQUEST: &str = "unjw-http-response-invalid-request";

pub mod transform {
    pub const NUMBER_BOUNDS: i32 = 2;
    pub const NUMBER_VERIFY: i32 = 3;

    // Bit positions for explicitly declared xsl:output properties.
    pub const OUTPUT_KEYS: [&str; 10] = [
        "method", "encoding", "version", "indent", "standalone", "omit-xml-declaration",
        "media-type", "doctype-public", "doctype-system", "cdata-section-elements",
    ];
    pub const TEXT_DEFAULTS: i32 = 1 << 10;

    pub const VERSION: i32 = 0;
    pub const ENCODING: i32 = 1;
    pub const INPUT_ENCODING: i32 = 2;
    pub const URI: i32 = 3;
    pub const STANDALONE: i32 = 4;

    pub const OK: i32 = 0;
    pub const INVALID: i32 = 1;
}

pub mod document {
    pub const RANGE_CLONE: i32 = 0;
    pub const RANGE_DELETE: i32 = 1;
    pub const RANGE_EXTRACT: i32 = 2;
    pub const RANGE_INSERT: i32 = 3;
    pub const RANGE_SURROUND: i32 = 4;
    pub const JSON: i32 = 0;
    pub const XML: i32 = 1;
    pub const XML_NAMESPACE_AWARE: i32 = 2;

    // XmlParseInput flags. The builder snapshots them at newDocumentBuilder().
    pub const PARSE_NAMESPACES: i32 = 1;
    pub const PARSE_COALESCE: i32 = 2;
    pub const PARSE_SKIP_COMMENTS: i32 = 4;
    pub const PARSE_LS: i32 = 8;
    pub const PARSE_LS_FILTERED: i32 = 16;
    pub const PARSE_SCHEMA_LOCATIONS: i32 = 32;
    pub const PARSE_VALIDATING: i32 = 64;
    pub const PARSE_SKIP_ELEMENT_SPACE: i32 = 128;
    // Private XSLT stream input, never exposed as a DOM NamedNodeMap.
    pub const PARSE_XSLT_STREAM: i32 = 256;
    pub const PARSE_XINCLUDE: i32 = 512;
    pub const PARSE_PRESERVE_ENTITIES: i32 = 1024;
    pub const WRITE_LS_NEWLINE: i32 = 4;
    pub const WRITE_LS: i32 = 8;
    pub const WRITE_VALIDATOR: i32 = 16;

    pub const OBJECT: i32 = 1;
    pub const ARRAY: i32 = 2;
    pub const STRING: i32 = 3;
    pub const NUMBER: i32 = 4;
    pub const TRUE: i32 = 5;
    pub const FALSE: i32 = 6;
    pub const NULL: i32 = 7;
    pub const DOCUMENT: i32 = 8;
    pub const ELEMENT: i32 = 9;
    pub const NODE: i32 = 10;
    pub const NODE_LIST: i32 = 11;
    pub const XML_TEXT_NODE: i32 = 12;
    pub const XML_CDATA: i32 = 13;
    pub const XML_COMMENT: i32 = 14;
    pub const XML_INSTRUCTION: i32 = 15;
    pub const XML_FRAGMENT: i32 = 16;
    pub const XML_ATTRIBUTE: i32 = 18;
    pub const XML_DOCTYPE: i32 = 80;
    pub const XML_ENTITY: i32 = 81;
    pub const XML_NOTATION: i32 = 82;
    pub const XML_ENTITY_REFERENCE: i32 = 83;
    pub const DTD_PUBLIC: i32 = 84;
    pub const DTD_SYSTEM: i32 = 85;
    pub const DTD_SUBSET: i32 = 86;
    pub const DTD_NOTATION: i32 = 87;
    pub const DTD_ATTACHED: i32 = 88;
    pub const DTD_ENCODING: i32 = 89;
    pub const DTD_VERSION: i32 = 90;
    pub const DTD_INPUT: i32 = 91;

    pub const DOM_HANDLE_FIELD: usize = 0;
    pub const DOM_OWNER_FIELD: usize = 1;
    pub const DOM_CACHE_FIELD: usize = 2;
    pub const DOM_COPY_OWNERS_FIELD: usize = 11;

    pub const MEMBER: i32 = 0;
    pub const ITEM: i32 = 1;
    pub const ROOT: i32 = 2;
    pub const CHILDREN: i32 = 3;
    pub const FIRST_CHILD: i32 = 4;
    pub const LAST_CHILD: i32 = 5;
    pub const PARENT: i32 = 6;
    pub const ELEMENTS: i32 = 7;
    pub const PREVIOUS_SIBLING: i32 = 8;
    pub const NEXT_SIBLING: i32 = 9;
    pub const ELEMENTS_NS: i32 = 10;
    pub const ATTRIBUTE_NODE: i32 = 11;
    pub const ATTRIBUTE_NODE_NS: i32 = 12;
    pub const ATTRIBUTE_ITEM: i32 = 13;
    pub const ATTRIBUTE_OWNER: i32 = 14;
    pub const ELEMENT_BY_ID: i32 = 15;
    pub const ATTRIBUTE_CHILD_ITEM: i32 = 16;
    pub const FIRST_ELEMENT_CHILD: i32 = 17;
    pub const LAST_ELEMENT_CHILD: i32 = 18;
    pub const PREVIOUS_ELEMENT_SIBLING: i32 = 19;
    pub const NEXT_ELEMENT_SIBLING: i32 = 20;
    pub const LS_FILTER_BEGIN: i32 = 21;
    pub const LS_FILTER_NEXT: i32 = 22;
    pub const OBJECT_ENTRIES: i32 = 23;
    // LS_FILTER_NEXT returns this instead of a node kind at the first XML error.
    pub const LS_FILTER_ERROR: i32 = -1;

    pub const STRING_VALUE: i32 = 0;
    pub const SERIALIZE: i32 = 1;
    pub const NAME: i32 = 2;
    pub const LOCAL_NAME: i32 = 3;
    pub const PREFIX: i32 = 4;
    pub const NAMESPACE: i32 = 5;
    pub const ATTRIBUTE: i32 = 6;
    pub const TEXT: i32 = 7;
    pub const NODE_VALUE: i32 = 8;
    pub const ATTRIBUTE_NS: i32 = 9;
    pub const WHOLE_TEXT: i32 = 10;
    pub const LOOKUP_NAMESPACE: i32 = 11;
    pub const LOOKUP_PREFIX: i32 = 12;
    pub const DOM_INPUT_ENCODING: i32 = 80;
    pub const DOM_XML_ENCODING: i32 = 81;
    pub const DOM_VERSION: i32 = 82;
    pub const DOM_URI: i32 = 83;
    pub const DOM_STANDALONE: i32 = 84;
    pub const DOM_STANDALONE_ON: i32 = 85;
    pub const DOM_STANDALONE_OFF: i32 = 86;
    pub const DOM_RENAME: i32 = 87;
    pub const DOM_NORMALIZE_DOCUMENT: i32 = 88;
    pub const DOM_BASE_URI: i32 = 92;
    pub const DOM_TYPE_NAME: i32 = 93;
    pub const DOM_TYPE_NAMESPACE: i32 = 94;

    pub const SIZE: i32 = 0;
    pub const INT_VALUE: i32 = 1;
    pub const NODE_TYPE: i32 = 2;
    pub const INTEGRAL: i32 = 3;
    pub const HAS_CHILDREN: i32 = 4;
    pub const CHARACTER_LENGTH: i32 = 5;
    pub const HAS_ATTRIBUTES: i32 = 6;
    pub const ATTRIBUTE_COUNT: i32 = 7;
    pub const ATTRIBUTE_SPECIFIED: i32 = 8;
    pub const ATTRIBUTE_IS_ID: i32 = 9;
    pub const ATTRIBUTE_CHILD_COUNT: i32 = 10;
    pub const ATTRIBUTE_MAP_ALLOCATED: i32 = 11;
    pub const CHILD_ELEMENT_COUNT: i32 = 12;
    pub const STRICT_ERROR_CHECKING: i32 = 13;
    pub const COPY_OWNER_SLOT: i32 = 14;
    pub const ELEMENT_CONTENT_WHITESPACE: i32 = 15;

    pub const DOM_APPEND: i32 = 0;
    pub const DOM_INSERT: i32 = 1;
    pub const DOM_REPLACE: i32 = 2;
    pub const DOM_REMOVE: i32 = 3;
    // First phase of replaceChild when Java listeners can observe both nodes.
    pub const DOM_REPLACE_INSERT: i32 = 4;
    // Check a child edit before guest callbacks without changing the tree.
    pub const DOM_CHECK_ONLY: i32 = 0x100;

    pub const DOM_CREATE_ELEMENT_NS: i32 = 17;
    pub const DOM_CREATE_ATTRIBUTE_NS: i32 = 19;
    pub const DOM_SET_TEXT: i32 = 0;
    pub const DOM_SET_NODE_VALUE: i32 = 1;
    pub const DOM_SET_ATTRIBUTE: i32 = 2;
    pub const DOM_REMOVE_ATTRIBUTE: i32 = 3;
    pub const DOM_SET_ATTRIBUTE_NS: i32 = 4;
    pub const DOM_REMOVE_ATTRIBUTE_NS: i32 = 5;
    pub const DOM_HAS_ATTRIBUTE: i32 = 6;
    pub const DOM_HAS_ATTRIBUTE_NS: i32 = 7;
    pub const DOM_NORMALIZE: i32 = 8;
    pub const DOM_SET_PREFIX: i32 = 9;
    pub const DOM_IS_DEFAULT_NAMESPACE: i32 = 10;
    pub const DOM_STRICT_ON: i32 = 11;
    pub const DOM_STRICT_OFF: i32 = 12;
    pub const DOM_REPLACE_WHOLE: i32 = 13;
    pub const DOM_COPY_HANDLER: i32 = 14;

    pub const DOM_ATTACH_ATTRIBUTE: i32 = 0;
    pub const DOM_ATTACH_ATTRIBUTE_NS: i32 = 1;
    pub const DOM_DETACH_ATTRIBUTE: i32 = 2;
    pub const DOM_REMOVE_NAMED_ITEM: i32 = 3;
    pub const DOM_REMOVE_NAMED_ITEM_NS: i32 = 4;
    pub const DOM_MARK_ID: i32 = 5;
    pub const DOM_MARK_ID_NS: i32 = 6;
    pub const DOM_MARK_ID_NODE: i32 = 7;

    pub const DOM_SUBSTRING: i32 = 0;
    pub const DOM_APPEND_DATA: i32 = 1;
    pub const DOM_INSERT_DATA: i32 = 2;
    pub const DOM_DELETE_DATA: i32 = 3;
    pub const DOM_REPLACE_DATA: i32 = 4;
    pub const DOM_SPLIT_TEXT: i32 = 5;

    pub const DOM_INDEX_SIZE_ERR: i32 = 1;
    pub const DOM_HIERARCHY_ERR: i32 = 3;
    pub const DOM_WRONG_DOCUMENT_ERR: i32 = 4;
    pub const DOM_INVALID_CHARACTER_ERR: i32 = 5;
    pub const DOM_NOT_FOUND_ERR: i32 = 8;
    pub const DOM_NOT_SUPPORTED_ERR: i32 = 9;
    pub const DOM_INUSE_ATTRIBUTE_ERR: i32 = 10;
    pub const DOM_NAMESPACE_ERR: i32 = 14;

    pub const LONG_VALUE: i32 = 0;
    pub const LONG_EXACT: i32 = 1;
    pub const INT_EXACT: i32 = 2;
    pub const DOUBLE_VALUE: i32 = 3;

    pub const JSON_REFERENCE: i32 = 0;
    pub const JSON_INTEGER: i32 = 1;
    pub const JSON_DOUBLE: i32 = 2;
    pub const JSON_BOOLEAN: i32 = 3;
    pub const JSON_STRING: i32 = 4;
    pub const JSON_NULL: i32 = 5;
    pub const JSON_EMPTY_OBJECT: i32 = 6;
    pub const JSON_EMPTY_ARRAY: i32 = 7;
    pub const JSON_LEGACY_DOUBLE: i32 = 8;
    pub const JSON_ARBITRARY_PRECISION: i32 = 9;
    pub const JSON_RETAINED: i32 = 10;

    pub const JSON_ADD: i32 = 0;
    pub const JSON_INSERT: i32 = 1;
    pub const JSON_SET: i32 = 2;
    pub const JSON_REMOVE: i32 = 3;
    pub const JSON_MERGE: i32 = 4;

    pub const JSON_BAD_INDEX: i32 = 1;
    pub const JSON_BAD_NUMBER: i32 = 2;
    pub const JSON_DUPLICATE_KEY: i32 = 3;
    pub const BUILDER_STRATEGY_SHIFT: i32 = 8;
}

pub mod json_pointer {
    pub const GET: i32 = 0;
    pub const CONTAINS: i32 = 1;
    pub const ADD: i32 = 2;
    pub const REPLACE: i32 = 3;
    pub const REMOVE: i32 = 4;

    pub const ERROR: i32 = -1;
    pub const TARGET: i32 = -2;
    pub const REPLACEMENT: i32 = -3;
}

pub mod json_patch {
    pub const UNCHANGED: i32 = 0;
    pub const INVALID: i32 = -1;
    pub const WRONG_MEMBER_TYPE: i32 = -2;
}

pub mod json_generator {
    pub const START_OBJECT: i32 = 0;
    pub const START_ARRAY: i32 = 1;
    pub const KEY: i32 = 2;
    pub const VALUE: i32 = 3;
    pub const END: i32 = 4;
    pub const CHECK_CLOSE: i32 = 5;
    pub const DID_CLOSE: i32 = 6;
    pub const CHECK_WRITER_CLOSE: i32 = 7;

    pub const OK: i32 = 0;
    pub const INVALID: i32 = 1;
    pub const BAD_NUMBER: i32 = 2;
    pub const INCOMPLETE: i32 = 3;
    pub const CLOSED: i32 = 4;
}

pub mod json_parser {
    pub const NONE: i32 = 0;
    pub const READY: i32 = 1;
    pub const NEED_INPUT: i32 = -1;
    pub const BAD_JSON: i32 = -2;
    pub const WRONG_STATE: i32 = -3;
    pub const BAD_NUMBER: i32 = -4;
    pub const ANY_VALUE: i32 = 0;

    pub const START_ARRAY: i32 = 1;
    pub const START_OBJECT: i32 = 2;
    pub const KEY_NAME: i32 = 3;
    pub const VALUE_STRING: i32 = 4;
    pub const VALUE_NUMBER: i32 = 5;
    pub const VALUE_TRUE: i32 = 6;
    pub const VALUE_FALSE: i32 = 7;
    pub const VALUE_NULL: i32 = 8;
    pub const END_OBJECT: i32 = 9;
    pub const END_ARRAY: i32 = 10;

    pub const HAS_NEXT: i32 = 0;
    pub const NEXT: i32 = 1;
    pub const CURRENT: i32 = 2;
    pub const SKIP_ARRAY: i32 = 3;
    pub const SKIP_OBJECT: i32 = 4;
    pub const CLOSE: i32 = 5;
    pub const NEXT_ROOT: i32 = 6;
    pub const LAST_LOCATION: i32 = 2;
    pub const ERROR_TEXT: i32 = 2;
    pub const KEY_LAST: i32 = 0;
    pub const KEY_FIRST: i32 = 1;
    pub const KEY_NONE: i32 = 2;
}

pub mod jmx_name {
    pub const TEXT: i32 = 0;
    pub const CANONICAL: i32 = 1;
    pub const DOMAIN: i32 = 2;
    pub const KEYS: i32 = 3;
    pub const CANONICAL_KEYS: i32 = 4;
    pub const PROPERTY: i32 = 5;
    pub const KEY: i32 = 6;
    pub const VALUE: i32 = 7;
    pub const QUOTE: i32 = 8;
    pub const UNQUOTE: i32 = 9;

    pub const FLAGS: i32 = 0;
    pub const MEMBER_PATTERN: i32 = 1;
    pub const SIZE: i32 = 2;
    pub const HASH: i32 = 3;
    pub const EQUALS: i32 = 4;
    pub const COMPARE: i32 = 5;
    pub const APPLY: i32 = 6;

    pub const DOMAIN_PATTERN: i32 = 1;
    pub const LIST_PATTERN: i32 = 2;
    pub const VALUE_PATTERN: i32 = 4;
}

pub mod string_tokenizer {
    pub const HAS_NEXT: i32 = 0;
    pub const NEXT: i32 = 1;
    pub const COUNT: i32 = 2;

    pub const EXHAUSTED: i64 = -1;
    pub const NULL_DELIMITERS: i64 = -2;
}

pub mod base64 {
    pub const BASIC: i32 = 0;
    pub const URL: i32 = 1;
    pub const MIME: i32 = 2;
    pub const TOO_SMALL: i32 = -1;
    pub const OUT_OF_MEMORY: i32 = -2;
    pub const INVALID: i32 = -3;

    pub mod stream {
        pub const SOURCE: u32 = 0;
        pub const WRITE: i32 = 0;
        pub const FINISH: i32 = 1;
        pub const EOF: i32 = -1;
        pub const NULL: i32 = -2;
        pub const BOUNDS: i32 = -3;
        pub const IO: i32 = -4;

        pub mod input {
            pub const DIALECT: u32 = 1;
            pub const RELEASE: u32 = 2;
            pub const CLOSED: u32 = 3;
            pub const EOF: u32 = 4;
            pub const BITS: u32 = 5;
            pub const DIGITS: u32 = 6;
            pub const PENDING: u32 = 7;
            pub const SINGLE_BYTE: u32 = 8;
        }

        pub mod output {
            pub const DIALECT: u32 = 1;
            pub const PADDING: u32 = 2;
            pub const WIDTH: u32 = 3;
            pub const NEWLINE: u32 = 4;
            pub const RELEASE: u32 = 5;
            pub const CLOSED: u32 = 6;
            pub const COLUMN: u32 = 7;
            pub const TAIL: u32 = 8;
            pub const BUFFER: u32 = 9;
            pub const DEFAULT_BUFFER: i32 = 8124;
        }
    }
}

pub mod uuid {
    pub const INVALID: i32 = 1;
    pub const INVALID_NUMBER: i32 = 2;
}

pub mod big_integer {
    pub const RANDOM_WORD: i32 = -1;
    pub const TWOS_COMPLEMENT: i32 = 2;

    pub const ADD: i32 = 0;
    pub const SUBTRACT: i32 = 1;
    pub const MULTIPLY: i32 = 2;
    pub const DIVIDE: i32 = 3;
    pub const REMAINDER: i32 = 4;
    pub const MOD: i32 = 5;
    pub const GCD: i32 = 6;
    pub const MOD_INVERSE: i32 = 7;
    pub const MIN: i32 = 8;
    pub const MAX: i32 = 9;
    pub const AND: i32 = 10;
    pub const OR: i32 = 11;
    pub const XOR: i32 = 12;
    pub const AND_NOT: i32 = 13;

    pub const NEGATE: i32 = 0;
    pub const ABS: i32 = 1;
    pub const POW: i32 = 2;
    pub const SHIFT_LEFT: i32 = 3;
    pub const SHIFT_RIGHT: i32 = 4;
    pub const NOT: i32 = 5;
    pub const SET_BIT: i32 = 6;
    pub const CLEAR_BIT: i32 = 7;
    pub const FLIP_BIT: i32 = 8;
    pub const SQRT: i32 = 9;

    pub const SIGN: i32 = 0;
    pub const BIT_LENGTH: i32 = 1;
    pub const BIT_COUNT: i32 = 2;
    pub const LOWEST_BIT: i32 = 3;
    pub const LONG: i32 = 4;
    pub const FLOAT_BITS: i32 = 5;
    pub const DOUBLE_BITS: i32 = 6;
    pub const HASH: i32 = 7;
    pub const TEST_BIT: i32 = 8;
}

pub mod half {
    pub const TO_FLOAT: i32 = 0;
    pub const FROM_FLOAT: i32 = 1;
    pub const NEXT_UP: i32 = 2;
    pub const NEXT_DOWN: i32 = 3;
    pub const ULP: i32 = 4;
}

pub mod big_decimal {
    pub const ADD: i32 = 0;
    pub const SUBTRACT: i32 = 1;
    pub const MULTIPLY: i32 = 2;
    pub const DIVIDE_EXACT: i32 = 3;
    pub const DIVIDE_INTEGRAL: i32 = 4;
    pub const NEGATE: i32 = 0;
    pub const ABS: i32 = 1;
    pub const SET_SCALE: i32 = 2;
    pub const MOVE_LEFT: i32 = 3;
    pub const MOVE_RIGHT: i32 = 4;
    pub const SCALE_BY_POWER: i32 = 5;
    pub const STRIP_ZEROES: i32 = 6;
    pub const INTEGER: i32 = 7;
    pub const INTEGER_EXACT: i32 = 8;
    pub const SET_SCALE_WITH_ROUNDING: i32 = 9;
    pub const SET_SCALE_LAST: i32 = SET_SCALE_WITH_ROUNDING + Rounding::Unnecessary as i32;
    pub const ROUND_CONTEXT: i32 = SET_SCALE_LAST + 1;
    pub const ROUND_CONTEXT_LAST: i32 = ROUND_CONTEXT + Rounding::Unnecessary as i32;
    pub const POW: i32 = ROUND_CONTEXT_LAST + 1;
    pub const PRECISION: i32 = 0;
    pub const TO_LONG: i32 = 1;
    pub const EXACT_LONG: i32 = 2;
    pub const FLOAT_BITS: i32 = 3;
    pub const DOUBLE_BITS: i32 = 4;
    pub const HALF_BITS: i32 = 5;
    pub const SCIENTIFIC: i32 = 0;
    pub const PLAIN: i32 = 1;
    pub const ENGINEERING: i32 = 2;
    pub const OK: i32 = 0;
    pub const ROUNDING: i32 = 1;
    pub const OVERFLOW: i32 = 2;
    pub const UNDERFLOW: i32 = 3;
    pub const RANGE: i32 = 4;
    pub const DIVIDE_BY_ZERO: i32 = 5;
    pub const BIG_DIVIDE_BY_ZERO: i32 = 6;
    pub const EXACT_DIVIDE_BY_ZERO: i32 = 7;
    pub const UNDEFINED_DIVISION: i32 = 8;
    pub const NON_TERMINATING_DIVISION: i32 = 9;
    pub const INVALID_OPERATION: i32 = 10;
    pub const DIVISION_IMPOSSIBLE: i32 = 11;
    pub const NEGATIVE_SQRT: i32 = 12;
    pub const INEXACT_SQRT: i32 = 13;
    pub const POWER: i32 = 5;
    pub const SQRT: i32 = 6;

    #[derive(Clone, Copy)]
    #[repr(i32)]
    pub enum Rounding {
        Up,
        Down,
        Ceiling,
        Floor,
        HalfUp,
        HalfDown,
        HalfEven,
        Unnecessary,
    }

    impl Rounding {
        pub const VALUES: [Self; 8] = [
            Self::Up,
            Self::Down,
            Self::Ceiling,
            Self::Floor,
            Self::HalfUp,
            Self::HalfDown,
            Self::HalfEven,
            Self::Unnecessary,
        ];
        pub const NAMES: [&'static str; 8] = [
            "UP",
            "DOWN",
            "CEILING",
            "FLOOR",
            "HALF_UP",
            "HALF_DOWN",
            "HALF_EVEN",
            "UNNECESSARY",
        ];
    }
}

pub mod xml_signature {
    pub const CANONICAL_BYTES: i32 = 100;
    pub const DIGEST_BYTES: i32 = 101;

    pub const OK: i32 = 0;
    pub const UNSUPPORTED: i32 = 1;
    pub const INVALID: i32 = 2;
    pub const FAILED: i32 = 3;

    pub const SIGNATURE_ALGORITHM: i32 = 0;
    pub const CANONICAL_ALGORITHM: i32 = 1;
    pub const TRANSFORM_ALGORITHM: i32 = 2;

    pub const ID: i32 = 0;
    pub const URI: i32 = 1;
    pub const TYPE: i32 = 2;
    pub const SIGNATURE_VALUE_ID: i32 = 3;
    pub const CANONICAL_URI: i32 = 4;
    pub const SIGNATURE_URI: i32 = 5;
    pub const DIGEST_URI: i32 = 6;

    pub const REFERENCES: i32 = 0;
    pub const TRANSFORMS: i32 = 1;
    pub const SIGNED_INFO: i32 = 2;
    pub const SIGNATURE_VALUE: i32 = 3;
    pub const EXPECTED_DIGEST: i32 = 4;
    pub const CALCULATED_DIGEST: i32 = 5;

    pub const SIGN: i32 = 0;
    pub const VERIFY: i32 = 1;
    pub const VERIFY_VALUE: i32 = 2;
    pub const VERIFY_REFERENCE: i32 = 3;
    pub const KEY_INFO: i32 = 6;
    pub const KEY_VALUES: i32 = 7;
    pub const X509_ENTRIES: i32 = 8;
    pub const ISSUER_SERIAL_NUMBER: i32 = 9;

    pub const KEY_VALUE_ITEM: i32 = 0;
    pub const NAME_ITEM: i32 = 1;
    pub const X509_DATA_ITEM: i32 = 2;
    pub const CERTIFICATE_ITEM: i32 = 3;
    pub const CRL_ITEM: i32 = 4;
    pub const ISSUER_SERIAL_ITEM: i32 = 5;
    pub const SKI_ITEM: i32 = 6;
    pub const SUBJECT_ITEM: i32 = 7;
    pub const PGP_ITEM: i32 = 8;
    pub const RETRIEVAL_ITEM: i32 = 9;
    pub const PGP_ID: i32 = 102;
    pub const PGP_PACKET: i32 = 103;
    pub const CACHED_DATA: i32 = 104;
}

pub mod crypto {
    // Low three bits hold the provider count. Each subsequent field is a
    // one-based registry position, or zero when that provider is absent.
    pub mod provider_order {
        pub const BITS: i32 = 3;
        pub const MASK: i32 = (1 << BITS) - 1;
        pub const SUN: i32 = BITS;
        pub const RSA: i32 = 2 * BITS;
        pub const EC: i32 = 3 * BITS;
        pub const JSSE: i32 = 4 * BITS;
        pub const JCE: i32 = 5 * BITS;
    }
    pub const DES_FACTORY: i32 = 8;
    pub const DESEDE_FACTORY: i32 = 9;
    pub const PBE_FACTORY: i32 = 16;
    pub const DES_COPY: i32 = 0;
    pub const DES_ADJUST: i32 = 1;
    pub const DES_PARITY: i32 = 2;
    pub const DES_WEAK: i32 = 3;
    pub mod path_validation {
        pub const OK: i32 = 0;
        pub const UNSPECIFIED: i32 = 1;
        pub const EXPIRED: i32 = 2;
        pub const NOT_YET_VALID: i32 = 3;
        pub const INVALID_SIGNATURE: i32 = 4;
        pub const ALGORITHM_CONSTRAINED: i32 = 5;
        pub const NAME_CHAINING: i32 = 6;
        pub const NO_TRUST_ANCHOR: i32 = 7;
        pub const NOT_CA: i32 = 8;
        pub const PATH_TOO_LONG: i32 = 9;
        pub const INVALID_KEY_USAGE: i32 = 10;
        pub const UNRECOGNIZED_CRITICAL: i32 = 11;
        pub const INVALID_NAME: i32 = 12;
        pub const REVOKED: i32 = 13;
        pub const REVOCATION_UNKNOWN: i32 = 14;
        pub const INVALID_POLICY: i32 = 15;
        pub const INVALID_POLICY_QUALIFIER: i32 = 16;
        pub const POLICY_EXPLICIT: i32 = 1;
        pub const POLICY_INHIBIT_MAPPING: i32 = 2;
        pub const POLICY_INHIBIT_ANY: i32 = 4;
        pub const POLICY_REJECT_QUALIFIERS: i32 = 8;
    }

    pub mod certificate_verify {
        pub const OK: i32 = 0;
        pub const KEY: i32 = 1;
        pub const MISMATCH: i32 = 2;
        pub const ALGORITHM: i32 = 3;
    }

    pub mod certificate_block {
        pub const BUFFER_SIZE: i32 = 16 * 1024;
        pub const EMPTY: i32 = -1;
        pub const MISSING_TAG: i32 = -2;
        pub const MISSING_LENGTH: i32 = -3;
        pub const INCOMPLETE_LENGTH: i32 = -4;
        pub const INCOMPLETE_CONTENT: i32 = -5;
        pub const LENGTH_TOO_LARGE: i32 = -6;
        pub const MULTI_OCTET_TAG: i32 = -7;
        pub const INDEFINITE_PRIMITIVE: i32 = -8;
        pub const PEM: i32 = -9;
    }

    pub mod signature {
        pub const DSA: i32 = 3;
        pub const DH: i32 = 10;
        pub const OK: i32 = 0;
        pub const ALGORITHM: i32 = 1;
        pub const NO_PROVIDER: i32 = 2;
        pub const KEY: i32 = 3;
        pub const STATE: i32 = 4;
        pub const FAILED: i32 = 5;
        pub const PARAMETERS: i32 = 6;
        pub const SIGN: i32 = 1;
        pub const VERIFY: i32 = 2;
        pub const PRIVATE: i32 = 1;
        pub const PUBLIC: i32 = 2;
    }

    pub mod cipher {
        pub const OK: i32 = 0;
        pub const ALGORITHM: i32 = 1;
        pub const PADDING: i32 = 2;
        pub const KEY: i32 = 3;
        pub const PARAMETERS: i32 = 4;
        pub const STATE: i32 = 5;
        pub const BUFFER: i32 = 6;
        pub const BLOCK: i32 = 7;
        pub const BAD_PADDING: i32 = 8;
        pub const BAD_TAG: i32 = 9;
        pub const PROVIDER: i32 = 10;
        pub const NO_PROVIDER: i32 = 11;

        pub const UPDATE: i32 = 0;
        pub const FINAL: i32 = 1;
        pub const AAD: i32 = 2;
        pub const WRAP: i32 = 3;
        pub const UNWRAP: i32 = 4;

        pub const BLOCK_SIZE: i32 = -1;
        pub const DEFAULT_IV_SIZE: i32 = -2;
        pub const READY: i32 = -3;
        pub const CLEAR: i32 = -4;

        pub const KEY_ONLY: i32 = 0;
        pub const SPEC_NULL: i32 = 1;
        pub const SPEC_IV: i32 = 2;
        pub const SPEC_GCM: i32 = 3;
        pub const PARAM_AES: i32 = 0;
        pub const PARAM_DSA: i32 = -4;
        pub const PARAM_DH: i32 = -3;
        pub const PARAM_SIGNATURE_PSS: i32 = -2;
        pub const PARAM_CERT_PSS: i32 = -1;
        pub const PARAM_GCM: i32 = 1;
    }

    pub const BIND_GET: i32 = 0;
    pub const BIND_PUT: i32 = 1;
    pub const BIND_REMOVE: i32 = 2;
    pub const SNI_EQUALS: i32 = 0;
    pub const SNI_HASH: i32 = 1;
    pub const SNI_TEXT: i32 = 2;
    pub const SNI_HOST: i32 = -1;
    pub const SNI_REJECT: i32 = 0;
    pub const SNI_ACCEPT: i32 = 1;
    pub const SNI_FAILED: i32 = 2;
    pub const SESSION_CREATION: i32 = 0;
    pub const SESSION_VALID: i32 = 1;
    pub const SESSION_INVALIDATE: i32 = 2;
    pub const SESSION_LAST_ACCESS: i32 = 3;
    pub const EXPORT_LABEL: i32 = 1;
    pub const EXPORT_CONTEXT: i32 = 2;
    pub const EXPORT_LENGTH: i32 = 3;
    pub const EXPORT_MISSING: i32 = 4;
    pub const EXPORT_UNSUPPORTED: i32 = 5;
    pub const EXPORT_EXTENDED_MASTER_REQUIRED: i32 = 6;
    pub const EXPORT_RESERVED_LABEL: i32 = 7;
    pub const EXPORT_FAILED: i32 = 8;
    pub const EXPORT_MEMORY: i32 = 9;
    pub const CACHE_GET_SIZE: i32 = 0;
    pub const CACHE_SET_SIZE: i32 = 1;
    pub const CACHE_GET_TIMEOUT: i32 = 2;
    pub const CACHE_SET_TIMEOUT: i32 = 3;
    pub const HASH: i32 = 0;
    pub const HMAC: i32 = 1;
    pub const XML_DIGEST: i32 = 2;

    pub const OK: i32 = 0;
    pub const UNINITIALIZED: i32 = 1;
    pub const INVALID_KEY: i32 = 2;
    pub const FAILED: i32 = 3;
    pub const UNSUPPORTED: i32 = 4;

    pub const TLS_1_2: i32 = 1;
    pub const TLS_1_3: i32 = 2;

    pub const PARAMETERS_PROTOCOLS: usize = 0;
    pub const PARAMETERS_ENDPOINT: usize = 1;
    pub const PARAMETERS_CIPHERS: usize = 2;
    pub const PARAMETERS_APPLICATION_PROTOCOLS: usize = 3;
    pub const PARAMETERS_CLIENT_AUTH: usize = 4;
    pub const PARAMETERS_SERVER_NAMES: usize = 5;
    pub const PARAMETERS_SNI_MATCHERS: usize = 6;
    pub const PARAMETERS_CIPHER_ORDER: usize = 7;
    pub const PARAMETERS_PACKET_SIZE: usize = 8;
    pub const PARAMETERS_RETRANSMISSIONS: usize = 9;
    pub const PARAMETERS_CONSTRAINTS: usize = 10;
    pub const PARAMETERS_SCHEMES: usize = 11;
    pub const PARAMETERS_GROUPS: usize = 12;
    pub const CIPHERS_CONTEXT_DEFAULT: i32 = 0;
    pub const CIPHERS_CONTEXT_SUPPORTED: i32 = 1;
    pub const CIPHERS_ENGINE_ENABLED: i32 = 2;
    pub const CIPHERS_ENGINE_SUPPORTED: i32 = 3;
    pub const PKCS12_KEYSTORE: i32 = 0;
    pub const JKS_STORE_PASSWORD: i32 = 5;
    pub const JKS_KEY_PASSWORD: i32 = 6;
    pub const JKS_NULL_PASSWORD: i32 = 7;
    pub const JKS_FORMAT: i32 = 8;
    pub const PKCS12_STORE_PASSWORD: i32 = 9;
    pub const KEYSTORE_JKS: i32 = 1;
    pub const KEYSTORE_COMPATIBLE: i32 = 2;
    pub const KEYSTORE_CASE_EXACT: i32 = 4;
    pub const ATTRIBUTE_TRUNCATED: i32 = 2;
    pub const X509_CERTIFICATES: i32 = 1;
    pub const X509_TRUST_MANAGER: i32 = 2;
    pub const X509_KEY_MANAGER: i32 = 3;
    pub const TRUST_REJECT: i32 = 0;
    pub const TRUST_ACCEPT: i32 = 1;
    pub const TRUST_ACCEPT_VERIFIED: i32 = 2;
    pub const STORE_TRUSTED_CERTIFICATE: i32 = 1;
    pub const STORE_PRIVATE_KEY: i32 = 2;

    pub const ENGINE_BEGIN: i32 = 0;
    pub const ENGINE_HANDSHAKE: i32 = 1;
    pub const ENGINE_GET_MODE: i32 = 2;
    pub const ENGINE_SET_SERVER: i32 = 3;
    pub const ENGINE_SET_CLIENT: i32 = 4;
    pub const ENGINE_CLOSE_INBOUND: i32 = 5;
    pub const ENGINE_CLOSE_OUTBOUND: i32 = 6;
    pub const ENGINE_INBOUND_DONE: i32 = 7;
    pub const ENGINE_OUTBOUND_DONE: i32 = 8;
    pub const ENGINE_PROTOCOLS: i32 = 9;
    pub const ENGINE_SESSION_READY: i32 = 10;
    pub const ENGINE_CLIENT_AUTH: i32 = 11;
    pub const ENGINE_SET_CLIENT_AUTH: i32 = 12;
    pub const ENGINE_SET_ALPN_SELECTOR: i32 = 15;
    pub const ENGINE_CLEAR_ALPN_SELECTOR: i32 = 16;
    pub const ENGINE_CIPHER_ORDER: i32 = 17;
    pub const ENGINE_SET_SESSION_CREATION: i32 = 18;
    pub const ENGINE_CONSTRAINT_PROTOCOLS: i32 = 20;
    pub const ENGINE_CHECK_PEER_KEY: i32 = 21;
    pub const ENGINE_REJECT_PEER_KEY: i32 = 22;
    pub const ENGINE_ACCEPT_PEER_KEY: i32 = 23;
    pub const ENGINE_PENDING_PEER_KEY: i32 = 24;
    pub const ENGINE_HAS_PEER_KEY: i32 = 25;
    pub const ENGINE_DECLINE_SHARE: i32 = 26;
    pub const OPTIONS_CONSTRAINED: i32 = 2;
    pub const TLS_KEY_TRY: i32 = 0;
    pub const TLS_KEY_EMPTY: i32 = 1;
    pub const TLS_KEY_ERROR: i32 = 2;
    pub const SSL_CONTEXT_KEYS: u32 = 4;
    pub const SSL_CONTEXT_TRUST: u32 = 5;
    pub const CLIENT_AUTH_NONE: i32 = 0;
    pub const CLIENT_AUTH_WANT: i32 = 1;
    pub const CLIENT_AUTH_NEED: i32 = 2;

    pub const TLS_STATE_ERROR: i32 = -1;
    pub const TLS_FAILURE: i32 = -2;
    pub const TLS_HANDSHAKE_FAILURE: i32 = -3;
    pub const TLS_MODE_LOCKED: i32 = -4;

    pub const UNDERFLOW: i32 = 0;
    pub const OVERFLOW: i32 = 1;
    pub const ENGINE_OK: i32 = 2;
    pub const CLOSED: i32 = 3;
    pub const NOT_HANDSHAKING: i32 = 0;
    pub const FINISHED: i32 = 1;
    pub const SESSION_PENDING: i32 = 1;
    pub const SESSION_ESTABLISHED: i32 = 2;
    pub const NEED_TASK: i32 = 2;
    pub const NEED_WRAP: i32 = 3;
    pub const NEED_UNWRAP: i32 = 4;
    pub const APPLICATION_SIZE: i32 = 16 * 1024;
    pub const PACKET_SIZE: i32 = 5 + APPLICATION_SIZE + 2048;
}

pub mod socket {
    pub const IO: i32 = -2;
    pub const TIMEOUT: i32 = -3;
    pub const CLOSED: i32 = -4;
    pub const UNCONNECTED: i32 = -5;
    pub const CONNECT: i32 = -6;
    pub const BAD_HOST: i32 = -7;
    pub const HANDSHAKE: i32 = -8;
    pub const ARGUMENT: i32 = -9;
    pub const BIND: i32 = -10;
    pub const TLS: i32 = -11;
    pub const TLS_CONTEXT: i32 = -12;
    pub const LAYER_BUSY: i32 = -13;
    pub const SHUTDOWN: i32 = -14;
    pub const PEER_KEY_TASK: i32 = -16;
    pub const HANDSHAKE_TASK: i32 = -15;
    pub const CLIENT_HELLO_TASK: i32 = HANDSHAKE_TASK;
    pub const MATCH_SNI: i32 = HANDSHAKE_TASK;

    pub const CLOSE: i32 = 0;
    pub const IS_CLOSED: i32 = 1;
    pub const IS_CONNECTED: i32 = 2;
    pub const IS_BOUND: i32 = 3;
    pub const LOCAL_PORT: i32 = 4;
    pub const PEER_PORT: i32 = 5;
    pub const GET_TIMEOUT: i32 = 6;
    pub const SET_TIMEOUT: i32 = 7;
    pub const STREAM: i32 = 8;
    pub const HANDSHAKE_START: i32 = 9;
    pub const GET_CLIENT_MODE: i32 = 10;
    pub const SET_CLIENT_MODE: i32 = 11;
    pub const GET_PROTOCOLS: i32 = 12;
    pub const GET_CLIENT_AUTH: i32 = 13;
    pub const SET_CLIENT_AUTH: i32 = 14;
    pub const SHUTDOWN_INPUT: i32 = 15;
    pub const SHUTDOWN_OUTPUT: i32 = 16;
    pub const IS_INPUT_SHUTDOWN: i32 = 17;
    pub const IS_OUTPUT_SHUTDOWN: i32 = 18;
    pub const SET_ALPN_SELECTOR: i32 = 19;
    pub const GET_CIPHER_ORDER: i32 = 20;
    pub const SET_SESSION_CREATION: i32 = 21;
    pub const CONSTRAINT_PROTOCOLS: i32 = 22;
    pub const CHECK_PEER_KEY: i32 = 23;
    pub const ACCEPT_PEER_KEY: i32 = 24;
    pub const REJECT_PEER_KEY: i32 = 25;
    pub const DECLINE_SHARE: i32 = 26;
    pub const SEND_URGENT: i32 = 27;
    pub const AVAILABLE: i32 = 28;

    const TCP_OPTIONS: i32 = 32;
    pub const RECEIVE_BUFFER: usize = 0;
    pub const SEND_BUFFER: usize = 1;
    pub const KEEP_ALIVE: usize = 2;
    pub const REUSE_ADDRESS: usize = 3;
    pub const NO_DELAY: usize = 4;
    pub const OOB_INLINE: usize = 5;
    pub const LINGER: usize = 6;
    pub const TRAFFIC_CLASS: usize = 7;
    pub const REUSE_PORT: usize = 8;
    pub const QUICK_ACK: usize = 9;
    pub const OPTION_COUNT: usize = 10;

    pub const fn option_control(key: usize, set: bool) -> i32 {
        TCP_OPTIONS + key as i32 * 2 + set as i32
    }

    pub const fn is_tcp_option(operation: i32) -> bool {
        TCP_OPTIONS <= operation && operation <= option_control(OPTION_COUNT - 1, true)
    }

    pub const fn tcp_option(operation: i32) -> (usize, bool) {
        let key = operation - TCP_OPTIONS;
        ((key / 2) as usize, key & 1 != 0)
    }

    pub const ENDPOINT_FIELD: u32 = 3;
    pub const ALPN_FIELD: u32 = 4;
    pub const SESSION_FIELD: u32 = 5;
    pub const SERVER_NAMES_FIELD: u32 = 6;
    pub const SNI_MATCHERS_FIELD: u32 = 7;
    pub const HANDSHAKE_MATCHERS_FIELD: u32 = 8;
    pub const ALPN_SELECTOR_FIELD: u32 = 9;
    pub const HANDSHAKE_SELECTOR_FIELD: u32 = 10;
    pub const KEY_MANAGER_FIELD: u32 = 11;
    pub const HANDSHAKE_SESSION_FIELD: u32 = 12;
    pub const TRUST_MANAGER_FIELD: u32 = 13;
    pub const SERVER_ENDPOINT_FIELD: u32 = 1;
    pub const SERVER_ALPN_FIELD: u32 = 2;
    pub const LISTENER_SERVER_NAMES_FIELD: u32 = 3;
    pub const LISTENER_SNI_MATCHERS_FIELD: u32 = 4;
    pub const LISTENER_KEYS_FIELD: u32 = 5;
    pub const LISTENER_TRUST_FIELD: u32 = 6;
}

pub mod command_line {
    pub const FILE_OK: i32 = 0;
    pub const FILE_MISSING: i32 = 1;
    pub const FILE_DENIED: i32 = 2;
    pub const FILE_IO: i32 = 3;
    pub const FILE_DIRECTORY: i32 = 4;

    pub const START: i32 = 0;
    pub const READ: i32 = 0;
    pub const APPEND: i32 = 1;
    pub const END_TOKEN: i32 = 2;
    pub const END_INPUT: i32 = 3;
    pub use super::text_decoder::NEED_BYTES;
}

pub mod text_writer {
    pub const PRINT: i32 = 3;
    pub const PRINTLN: i32 = 4;
}

pub mod text_decoder {
    pub const NEED_BYTES: i32 = -2;
}

pub mod formatter {
    pub mod date;
    pub mod pattern;

    pub const END: i32 = -1;
    pub const MISSING: i32 = -2;
    pub const NO_ARGUMENT: i32 = -3;

    pub const TEXT: i32 = 1;
    pub const HASH: i32 = 2;
    pub const RAW: i32 = 3;
    pub const INTEGER: i32 = 4;
    // A date conversion requests just the fields it needs from the argument.
    pub const DATE_TIME: i32 = 1 << 24;

    pub const NULL: i32 = 0;
    pub const OBJECT: i32 = 1;
    pub const BOOLEAN: i32 = 2;
    pub const BYTE: i32 = 3;
    pub const SHORT: i32 = 4;
    pub const CHAR: i32 = 5;
    pub const INT: i32 = 6;
    pub const LONG: i32 = 7;
    pub const FLOAT: i32 = 8;
    pub const DOUBLE: i32 = 9;
    pub const BIG_INTEGER: i32 = 10;
    pub const LOCAL_TIME: i32 = 11; // Nanoseconds since local midnight.
    pub const TEMPORAL: i32 = 12;
    pub const CALENDAR: i32 = 13;

    #[derive(Clone, Copy, Eq, PartialEq)]
    #[repr(i32)]
    pub enum Error {
        Format = 1,
        UnknownConversion,
        DuplicateFlags,
        IllegalFlags,
        MissingWidth,
        IllegalWidth,
        IllegalPrecision,
        MissingArgument,
        IllegalConversion,
        IllegalCodePoint,
        FlagMismatch,
        ArgumentIndex,
        UnknownFlags,
    }

    impl Error {
        pub const ALL: [Self; 13] = [
            Self::Format,
            Self::UnknownConversion,
            Self::DuplicateFlags,
            Self::IllegalFlags,
            Self::MissingWidth,
            Self::IllegalWidth,
            Self::IllegalPrecision,
            Self::MissingArgument,
            Self::IllegalConversion,
            Self::IllegalCodePoint,
            Self::FlagMismatch,
            Self::ArgumentIndex,
            Self::UnknownFlags,
        ];

        pub const NULL_POINTER: i32 = -1;
        pub const OUT_OF_MEMORY: i32 = -2;
        pub const UNSUPPORTED: i32 = -3;

        pub fn name(self) -> &'static str {
            match self {
                Self::Format => "java/util/IllegalFormatException",
                Self::UnknownConversion => "java/util/UnknownFormatConversionException",
                Self::DuplicateFlags => "java/util/DuplicateFormatFlagsException",
                Self::IllegalFlags => "java/util/IllegalFormatFlagsException",
                Self::MissingWidth => "java/util/MissingFormatWidthException",
                Self::IllegalWidth => "java/util/IllegalFormatWidthException",
                Self::IllegalPrecision => "java/util/IllegalFormatPrecisionException",
                Self::MissingArgument => "java/util/MissingFormatArgumentException",
                Self::IllegalConversion => "java/util/IllegalFormatConversionException",
                Self::IllegalCodePoint => "java/util/IllegalFormatCodePointException",
                Self::FlagMismatch => "java/util/FormatFlagsConversionMismatchException",
                Self::UnknownFlags => "java/util/UnknownFormatFlagsException",
                Self::ArgumentIndex => "java/util/IllegalFormatArgumentIndexException",
            }
        }
    }
}

pub mod message_format {
    // Field ids follow SimpleDateFormat's FieldPosition numbering.
    pub const DATE_FIELDS: &[&str] = &[
        "ERA", "YEAR", "MONTH", "DAY_OF_MONTH", "HOUR_OF_DAY1", "HOUR_OF_DAY0",
        "MINUTE", "SECOND", "MILLISECOND", "DAY_OF_WEEK", "DAY_OF_YEAR",
        "DAY_OF_WEEK_IN_MONTH", "WEEK_OF_YEAR", "WEEK_OF_MONTH", "AM_PM",
        "HOUR1", "HOUR0", "TIME_ZONE",
    ];
    pub const DATE_BASE: usize = 1 + super::decimal_format::FIELDS.len();
    pub const CALENDAR_FIELDS: [i32; 18] = [
        0, 1, 2, 5, -1, 11, 12, 13, 14, 7, 6, 8, 3, 4, 9, -1, 10, -1,
    ];
    pub const END: i32 = -2;
    pub const LITERAL: i32 = -1;
    pub const PLAIN: i32 = 0;
    pub const NUMBER: i32 = 1;
    pub const CHOICE: i32 = 2;
    pub const DATE: i32 = 3;
    pub const TEMPORAL: i32 = 4;
    pub const LIST: i32 = 5;
    pub const INSTANT_ONLY: i32 = 128;
    pub const UNSUPPORTED: i32 = 1;
    pub const NULL_LOCALE: i32 = 2;
}

pub mod decimal_format {
    // The first two ordinals also match NumberFormat.INTEGER_FIELD and FRACTION_FIELD.
    #[repr(i32)]
    #[derive(Clone, Copy)]
    pub enum Field {
        Integer,
        Fraction,
        Exponent,
        DecimalSeparator,
        Sign,
        GroupingSeparator,
        ExponentSymbol,
        Percent,
        Permille,
        Currency,
        ExponentSign,
        Prefix,
        Suffix,
    }

    pub const FIELDS: &[&str] = &[
        "INTEGER",
        "FRACTION",
        "EXPONENT",
        "DECIMAL_SEPARATOR",
        "SIGN",
        "GROUPING_SEPARATOR",
        "EXPONENT_SYMBOL",
        "PERCENT",
        "PERMILLE",
        "CURRENCY",
        "EXPONENT_SIGN",
        "PREFIX",
        "SUFFIX",
    ];

    // Zero selects a standard pattern, positive styles select locale data.
    pub const LOCALIZED_PATTERN: i32 = -1;
    pub const NUMBER: i32 = 1;
    pub const INTEGER: i32 = 2;
    pub const CURRENCY: i32 = 3;
    pub const PERCENT_STYLE: i32 = 4;
    pub const COMPACT_SHORT: i32 = 5;
    pub const COMPACT_LONG: i32 = 6;

    pub const MIN_FRACTION: i32 = 0;
    pub const MAX_FRACTION: i32 = 1;
    pub const MIN_INTEGER: i32 = 2;
    pub const MAX_INTEGER: i32 = 3;
    pub const GROUPING_USED: i32 = 4;
    pub const GROUPING_SIZE: i32 = 5;
    pub const ALWAYS_DECIMAL: i32 = 6;
    pub const ROUNDING: i32 = 7;
    pub const MULTIPLIER: i32 = 8;
    pub const STRICT: i32 = 9;

    pub const ZERO_DIGIT: i32 = 0;
    pub const GROUPING_SEPARATOR: i32 = 1;
    pub const DECIMAL_SEPARATOR: i32 = 2;
    pub const PER_MILL: i32 = 3;
    pub const PERCENT: i32 = 4;
    pub const DIGIT: i32 = 5;
    pub const PATTERN_SEPARATOR: i32 = 6;
    pub const MINUS_SIGN: i32 = 7;
    pub const MONETARY_DECIMAL_SEPARATOR: i32 = 8;
    pub const MONETARY_GROUPING_SEPARATOR: i32 = 9;

    pub const INFINITY: i32 = 0;
    pub const NAN: i32 = 1;
    pub const CURRENCY_SYMBOL: i32 = 2;
    pub const INTERNATIONAL_CURRENCY: i32 = 3;
    pub const EXPONENT_SEPARATOR: i32 = 4;
}

pub mod string_case {
    pub const LOWER: i32 = 0;
    pub const UPPER: i32 = 1;
    pub const TITLE: i32 = 2;
    pub const IS_LOWER: i32 = 3;
    pub const IS_UPPER: i32 = 4;
    pub const IS_TITLE: i32 = 5;

    pub const COMPARE: i32 = 0;
    pub const EQUALS: i32 = 1;
    pub const REGION_FOLD: i32 = 2;
    pub const REGION_EXACT: i32 = 3;
}

pub mod assertions {
    pub const DEFAULT: i32 = 0;
    pub const CLASS: i32 = 1;
    pub const PACKAGE: i32 = 2;
    pub const CLEAR: i32 = 3;
}

pub mod regex {
    pub mod compact;
    pub mod dfa;
    // ScannerScan accepts flags in its original legacy-mode argument.
    pub const SCANNER_LEGACY: i32 = 1;
    pub const SCANNER_OPEN: i32 = 2;
    pub const SCANNER_PRESENCE: i32 = 4;
    pub const SCANNER_NEED_INPUT: i32 = -3;
    // The third ScannerScan result is a refill hint only on NEED_INPUT.
    // Non-negative values from older runtimes mean one read at a time.
    pub const REFILL_LINE: i32 = -1;
    pub const REFILL_LEADING: i32 = -2;
    pub const REFILL_TOKEN: i32 = -3;
    pub const REFILL_PRESENCE: i32 = -4;
    // Low byte of the lazy numeric match descriptor. The upper bits
    // preserve the decimal separator in effect at the time of scanning.
    pub const SCANNER_INTEGER: i32 = 3;
    pub const SCANNER_DECIMAL: i32 = 4;
    pub const SCANNER_FLOAT: i32 = 5;

    pub const UNIX_LINES: i32 = 1;
    pub const CASE_INSENSITIVE: i32 = 2;
    pub const COMMENTS: i32 = 4;
    pub const MULTILINE: i32 = 8;
    pub const LITERAL: i32 = 16;
    pub const DOTALL: i32 = 32;
    pub const UNICODE_CASE: i32 = 64;
    pub const CANON_EQ: i32 = 128;
    pub const UNICODE_CHARACTER_CLASS: i32 = 256;
    pub const ALL_FLAGS: i32 = 511;

    pub const FIND: i32 = 0;
    pub const FIND_AT: i32 = 1;
    pub const MATCHES: i32 = 2;
    pub const LOOKING_AT: i32 = 3;
    // RegexStep only. Set for immutable String input.
    pub const STRING_INPUT: i32 = 4;

    pub const RESET: i32 = 0;
    pub const REGION: i32 = 1;
    pub const USE_PATTERN: i32 = 2;
    pub const SET_ANCHORING: i32 = 3;
    pub const SET_TRANSPARENT: i32 = 4;
    pub const COMMIT_APPEND: i32 = 5;

    pub const REGION_START: i32 = 0;
    pub const REGION_END: i32 = 1;
    pub const ANCHORING: i32 = 2;
    pub const TRANSPARENT: i32 = 3;
    pub const HIT_END: i32 = 4;
    pub const REQUIRE_END: i32 = 5;
    pub const HAS_MATCH: i32 = 6;
    pub const GROUP_COUNT: i32 = 7;
    pub const APPEND_POSITION: i32 = 8;

    pub const GROUP: i32 = 0;
    pub const WHOLE_MATCH: i32 = 1;
    pub const NAME: i32 = 2;

    pub const REPLACE_FIRST: i32 = 0;
    pub const REPLACE_ALL: i32 = 1;
    pub const APPEND_REPLACEMENT: i32 = 2;
    pub const APPEND_TAIL: i32 = 3;
    pub const QUOTE: i32 = 0;
    pub const QUOTE_REPLACEMENT: i32 = 1;

    pub const UNMATCHED: i32 = -2;
    pub const BAD_INDEX: i32 = -3;
    pub const BAD_NAME: i32 = -4;
    pub const BAD_REPLACEMENT: i32 = -5;
    pub const NULL_REPLACEMENT: i32 = -6;
}

pub mod break_iterator {
    pub const CHARACTER: i32 = 0;
    pub const WORD: i32 = 1;
    pub const LINE: i32 = 2;
    pub const SENTENCE: i32 = 3;

    pub const FIRST: i32 = 0;
    pub const LAST: i32 = 1;
    pub const STEP: i32 = 2;
    pub const FOLLOWING: i32 = 3;
    pub const PRECEDING: i32 = 4;
    pub const BOUNDARY: i32 = 5;
    pub const RANK: i32 = 6;
    pub const DONE: i32 = -1;
    pub const INVALID: i32 = -2;
}

pub mod process {
    pub const STDIN: i32 = 0;
    pub const STDOUT: i32 = 1;
    pub const STDERR: i32 = 2;
    pub const DESTROY: i32 = 3;
    pub const DESTROY_FORCIBLY: i32 = 4;
    pub const ABORT_STAGE: i32 = 5;

    pub const DONE: i32 = 0;
    pub const EOF: i32 = -1;
    pub const PENDING: i32 = -2;
    pub const IO: i32 = -3;
}

pub mod rest_configuration {
    pub const DELEGATE: i32 = 0;
    pub const CLIENT: i32 = 1;
    pub const SSE: i32 = 2;
}

pub mod el_configuration {
    pub const MALFORMED: i32 = 1;
    pub const IO: i32 = 2;
}

pub mod system_properties {
    pub const CURRENT: i32 = 0;
    pub const INSTALL: i32 = 1;
    pub const REPLACE: i32 = 2;
}

#[doc(hidden)]
pub fn floating_text(bits: i64, double: bool) -> String {
    if double {
        super::strings::floating_decimal(f64::from_bits(bits as u64))
    } else {
        super::strings::floating_decimal(f32::from_bits(bits as u32))
    }
}

#[doc(hidden)]
pub fn legacy_floating_text(bits: i64, double: bool) -> String {
    super::strings::legacy_floating_text(bits, double, true)
}

#[doc(hidden)]
pub fn floating_text_for_release(bits: i64, double: bool, release: u16) -> String {
    if release <= 17 {
        legacy_floating_text(bits, double)
    } else {
        floating_text(bits, double)
    }
}

#[doc(hidden)]
pub fn formatter_floating_text(value: f64, release: i32) -> String {
    let bits = value.to_bits() as i64;
    if release <= 17 {
        super::strings::legacy_floating_text(bits, true, false)
    } else {
        floating_text(bits, true)
    }
}

pub const TEXT: i32 = 0;
pub const TEXT_LINE: i32 = 1;
pub const LINE: i32 = 2;
pub const INTEGER: i32 = 0;
pub const BOOLEAN: i32 = 1;
pub const CHARACTER: i32 = 2;

pub const HTTP_TEXT: i32 = 0;
pub const HTTP_BYTES: i32 = 1;
pub const HTTP_DISCARD: i32 = 2;
pub const HTTP_STREAM: i32 = 3;
pub const HTTP_PUBLISH: i32 = 4;
pub const HTTP_RESPONSE_COMPLETE: i32 = 0;
pub const HTTP_RESPONSE_IO_ERROR: i32 = 1;
pub const HTTP_RESPONSE_BAD_DEMAND: i32 = 2;
pub const HTTP_RESPONSE_DUPLICATE: i32 = 3;
pub const HTTP_RESPONSE_CALLBACK_ERROR: i32 = 4;
pub mod http_body_eof {
    pub const FIXED: i32 = 0;
    pub const CHUNK_DATA: i32 = 1;
    pub const UNPROCESSED: i32 = 2;
    pub const CANCELLED_FIXED: i32 = 3;
    pub const CANCELLED_CHUNK_DATA: i32 = 4;
    pub const CANCELLED_CHUNK_LENGTH: i32 = 5;
    pub const CANCELLED_UNTIL_CLOSE: i32 = 6;
    pub const CANCELLED_HTTP2: i32 = 7;
}

pub mod http_chunk_control {
    pub const LENGTH_EOF: i32 = 0;
    pub const INVALID_SIZE: i32 = 1;
    pub const INVALID_HEADER: i32 = 2;
    pub const EXPECTED_CR: i32 = 3;
    pub const EXPECTED_LF: i32 = 4;
}

pub const HTTP_BODY_IO_ERROR: i32 = -2;
pub const HTTP_BODY_CAPACITY: i32 = -3;
pub const HTTP_BODY_TIMEOUT: i32 = -4;
pub const HTTP_BODY_AVAILABLE: i32 = 0;
pub const HTTP_BODY_CLOSE: i32 = 1;
pub const HTTP_BODY_WAIT_SLICE: i32 = 2;
pub const HTTP_IO_ERROR: i32 = -1;
pub const HTTP_TIMEOUT: i32 = -2;
pub const HTTP_CONNECT_TIMEOUT: i32 = -3;
pub const HTTP_UPLOAD_FAILURE: i32 = -4;
pub const HTTP_TLS_FAILURE: i32 = -5;
pub const HTTP_TLS_CALLBACK_FAILURE: i32 = -6;
pub const HTTP_COOKIE_CALLBACK_FAILURE: i32 = -7;
pub const HTTP_CLIENT_CLOSED: i32 = -8;
pub const HTTP_CLIENT_ABORTED: i32 = -9;
pub const HTTP_BIND_FAILURE: i32 = -10;
pub const HTTP_RETRY_LIMIT: i32 = -11;
pub const HTTP_PROTOCOL_FAILURE: i32 = -12;
pub const HTTP_NO_RESPONSE_HEAD: i32 = -13;
pub const HTTP_NO_HEAD_RETRY_LIMIT: i32 = -14;
pub const HTTP_MISSING_LOCATION: i32 = -15;
pub const HTTP_MALFORMED_LOCATION: i32 = -16;
pub const HTTP_MISSING_REDIRECT_AUTHORITY: i32 = -17;
pub const HTTP_INVALID_ENDPOINT: i32 = -18;
pub const HTTP_CONNECT_REFUSED: i32 = -19;
pub const HTTP_CONNECT_CLOSED: i32 = -20;
pub const HTTP_CONNECT_RETRY_LIMIT: i32 = -21;
pub const HTTP_REQUEST_CANCELLED: i32 = -22;
pub const HTTP_UNPROCESSED: i32 = -23;
pub const HTTP_UNPROCESSED_RETRY_LIMIT: i32 = -24;
pub const HTTP_EARLY_UPGRADE: i32 = -25;
pub const HTTP_UNEXPECTED_CONTENT_204: i32 = -26;
pub const HTTP_VERSION_UNSPECIFIED: i32 = 0;
pub const HTTP_VERSION_1_1: i32 = 1;
pub const HTTP_VERSION_2: i32 = 2;

pub mod websocket {
    pub const OPEN: i32 = 0;
    pub const PENDING: i32 = 1;
    pub const ARGUMENT: i32 = 2;
    pub const IO: i32 = 3;
    pub const TIMEOUT: i32 = 4;
    pub const REJECTED: i32 = 5;
    pub const UNSUPPORTED: i32 = 6;
    pub const SEND_STATE: i32 = 7;
    pub const TLS: i32 = 8;
    pub const CONNECT_TIMEOUT: i32 = 9;
    pub const PROXY_CALLBACK: i32 = 10;
    pub const FRAME_TEXT: i32 = 1;
    pub const FRAME_BINARY: i32 = 2;
    pub const FRAME_CLOSE: i32 = 8;
    pub const FRAME_PING: i32 = 9;
    pub const FRAME_PONG: i32 = 10;
    pub const FRAME_PROTOCOL: i32 = 11;
    pub const FRAME_IO: i32 = 12;
    // Internal write request only. The wire opcode remains CLOSE (8).
    pub const JAKARTA_CLOSE: i32 = 13;
    // Writer commands only. Never encode these as WebSocket opcodes.
    pub const JAKARTA_BATCH: i32 = 14;
    pub const BATCH_DISABLE: i32 = 0;
    pub const BATCH_ENABLE: i32 = 1;
    pub const BATCH_FLUSH: i32 = 2;
}
pub const HTTP_UPLOAD_BYTES: i32 = 0;
pub const HTTP_UPLOAD_STREAM: i32 = 1;
pub const HTTP_UPLOAD_FLOW: i32 = 2;
pub const HTTP_EXPECT_DISABLED: i32 = 0;
pub const HTTP_EXPECT_CONTINUE: i32 = 1;
pub const HTTP_EXPECT_FALLBACK: i32 = 2;

pub mod cookie {
    // PARSE packs the Java date profile above the operation byte.
    pub const PROFILE_SHIFT: u32 = 8;
    pub const NAME_CHECK: i32 = 0;
    pub const PARSE: i32 = 1;
    pub const DOMAIN_MATCH: i32 = 2;
    pub const TEXT: i32 = 3;
    pub const EQUAL: i32 = 4;
    pub const HASH: i32 = 5;
    pub const EXPIRED: i32 = 6;
    pub const LOWER_CASE: i32 = 7;

    pub const ADD: i32 = 0;
    pub const REMOVE: i32 = 1;
    pub const CLEAR: i32 = 2;
    pub const GET: i32 = 3;
    pub const GET_ALL: i32 = 4;
    pub const GET_URIS: i32 = 5;
    pub const PREPARE: i32 = 6;
    pub const POLICY_MATCH: i32 = 7;
    pub const SELECT: i32 = 8;
    pub const MEMBERS: i32 = 9;
    pub const SELECT_LEGACY: i32 = 10;

    pub const INVALID_NAME: i32 = 1;
    pub const INVALID_PAIR: i32 = 2;
    pub const EMPTY_HEADER: i32 = 3;
    pub const INVALID_AGE: i32 = 4;
    pub const INVALID_VERSION: i32 = 5;

    pub const NAME: u32 = 0;
    pub const VALUE: u32 = 1;
    pub const COMMENT: u32 = 2;
    pub const COMMENT_URL: u32 = 3;
    pub const DOMAIN: u32 = 4;
    pub const PATH: u32 = 5;
    pub const PORTS: u32 = 6;
    pub const MAX_AGE: u32 = 7;
    pub const CREATED: u32 = 8;
    pub const FLAGS: u32 = 9;
    pub const VERSION: u32 = 10;

    pub const SECURE: i32 = 1;
    pub const HTTP_ONLY: i32 = 2;
    pub const DISCARD: i32 = 4;
}

pub mod http_file {
    pub const MISSING: i64 = -2;
    pub const WAIT: i32 = 0;
    pub const DATA: i32 = 1;
    pub const END: i32 = 2;
    pub const OPEN_FAILED: i32 = 3;
    pub const READ_FAILED: i32 = 4;
    pub const BAD_DEMAND: i32 = 5;
}
pub const HTTP_FLOW_SUBSCRIBED: i32 = 0;
pub const HTTP_FLOW_COMPLETED: i32 = 1;
pub const HTTP_FLOW_FAILED: i32 = 2;
pub const HTTP_REDIRECT_NEVER: i32 = 0;
pub const HTTP_REDIRECT_ALWAYS: i32 = 1;
pub const HTTP_REDIRECT_NORMAL: i32 = 2;
pub const HTTP_REDIRECT_URL: i32 = 3;
// New guests opt in to the retry budget and its explicit failure status.
pub const HTTP_ENFORCE_RETRY_LIMIT: i32 = 4;
pub const HTTP_ENFORCE_INTERIM_LIMIT: i32 = 8;
pub const HTTP_REPLAY_EMPTY_HEAD: i32 = 16;
pub const HTTP_OBSERVE_CHUNK_CONTROL: i32 = 32;
pub const HTTP_RETRY_CONNECT: i32 = 64;
pub const HTTP_RETRY_UNPROCESSED: i32 = 128;
pub const HTTP_REPORT_EARLY_UPGRADE: i32 = 256;
pub const HTTP_PENDING: i32 = 1;
pub const HTTP_EXECUTOR_DEFERRED: i32 = 1;
pub const HTTP_EXECUTOR_IMMEDIATE: i32 = 2;
pub const HTTP_TASKS_WAIT: i32 = 0;
pub const HTTP_TASKS_CANCEL: i32 = 1;
pub const HTTP_TASKS_AWAIT_TERMINATION: i32 = 2;
pub const HTTP_TASKS_SHUTDOWN: i32 = 3;

/// SAX parse flags, input state and callbacks shared by the guest and host.
pub mod sax {
    pub mod namespace {
        pub const PUSH: i32 = 1;
        pub const POP: i32 = 2;
        pub const DECLARE: i32 = 3;
        pub const ENABLE: i32 = 4;
        pub const DISABLE: i32 = 5;
        pub const ENABLED: i32 = 6;
        pub const URI: i32 = 7;
        pub const PREFIX: i32 = 8;
        pub const PREFIXES: i32 = 9;
        pub const DECLARED: i32 = 10;
        pub const FILTERED: i32 = 11;
        pub const ELEMENT: i32 = 12;
        pub const ATTRIBUTE: i32 = 13;
    }
    pub const READER_SLOT: usize = 0;
    pub const OPTIONS: usize = 4;
    pub const READ_COUNT: usize = 3;
    pub const CHARACTERS: i32 = 1;
    pub const NAMESPACES: i32 = 2;
    pub const NAMESPACE_PREFIXES: i32 = 4;
    pub const XMLNS_URIS: i32 = 8;
    pub const VALIDATION: i32 = 32;
    pub const XINCLUDE: i32 = 64;
    pub const START_DOCUMENT: i32 = 0;
    pub const END_DOCUMENT: i32 = 1;
    pub const START_ELEMENT: i32 = 2;
    pub const END_ELEMENT: i32 = 3;
    pub const TEXT: i32 = 4;
    pub const PROCESSING_INSTRUCTION: i32 = 5;
    pub const START_PREFIX: i32 = 6;
    pub const END_PREFIX: i32 = 7;
    pub const FATAL: i32 = 8;
    pub const UNSUPPORTED_ENCODING: i32 = 9;
    pub const COMMENT: i32 = 10;
    pub const START_CDATA: i32 = 11;
    pub const END_CDATA: i32 = 12;
    pub const VALIDITY_ERROR: i32 = 13;
    pub const IGNORABLE_WHITESPACE: i32 = 14;
    pub const MALFORMED_BYTES: i32 = 15;
    pub const LOCATOR_ENCODING: i32 = 16;
    pub const XML_DECLARATION: i32 = 17;
    pub const START_ENTITY: i32 = 18;
    pub const END_ENTITY: i32 = 19;
    pub const START_DTD: i32 = 20;
    pub const END_DTD: i32 = 21;
    pub const SKIPPED_ENTITY: i32 = 22;
    pub const ELEMENT_DECL: i32 = 23;
    pub const ATTRIBUTE_DECL: i32 = 24;
    pub const INTERNAL_ENTITY_DECL: i32 = 25;
    pub const EXTERNAL_ENTITY_DECL: i32 = 26;
    pub const NOTATION_DECL: i32 = 27;
    pub const UNPARSED_ENTITY_DECL: i32 = 28;
    pub const LEXICAL_EVENTS: i32 = 256;
    pub const SKIP_EXTERNAL_GENERAL: i32 = 512;
    pub const LEGACY_BYTE_ERRORS: i32 = 64;
    pub const LEGACY_DTD_ERRORS: i32 = 128;
    // Attribute flag characters retain declared/specified in the low bits.
    pub const ATTRIBUTE_TYPES: [&str;9] = ["CDATA","ID","IDREF","IDREFS","NMTOKEN","NMTOKENS","ENTITY","ENTITIES","NOTATION"];
}

/// XMLStreamReader event types, cursor operations and query selectors.
pub mod stax {
    pub mod output {
        pub const START: i32 = 0;
        pub const EMPTY: i32 = 1;
        pub const END: i32 = 2;
        pub const ATTR: i32 = 3;
        pub const NS: i32 = 4;
        pub const BIND: i32 = 5;
        pub const PREFIX: i32 = 6;
        pub const DOC: i32 = 7;
        pub const END_DOC: i32 = 8;
        pub const TEXT: i32 = 9;
        pub const RAW: i32 = 10;
        pub const CDATA: i32 = 11;
        pub const COMMENT: i32 = 12;
        pub const ENTITY: i32 = 13;
        pub const PI: i32 = 14;
    }

    // XmlSchemaEvent only. SAX reports mappings before their start tag.
    pub const SAX_PREFIX_MAPPING: i32 = -13;
    pub const SAX_ATTRIBUTE: i32 = -10;
    pub const SAX_START: i32 = -START_ELEMENT;
    pub const SAX_END: i32 = -END_ELEMENT;
    // StaxOpen input flags.
    pub const CHARACTER_INPUT: i32 = 1;
    pub const ACTIVE_PREFIXES_ONLY: i32 = 2;

    pub const START_ELEMENT: i32 = 1;
    pub const END_ELEMENT: i32 = 2;
    pub const PROCESSING_INSTRUCTION: i32 = 3;
    pub const CHARACTERS: i32 = 4;
    pub const COMMENT: i32 = 5;
    pub const START_DOCUMENT: i32 = 7;
    pub const END_DOCUMENT: i32 = 8;
    pub const DTD: i32 = 11;

    pub const NEXT: i32 = 0;
    pub const NEXT_TAG: i32 = 1;
    pub const ELEMENT_TEXT: i32 = 2;
    pub const OK: i32 = 0;
    pub const STREAM_ERROR: i32 = -1;
    pub const NO_MORE: i32 = -2;
    pub const ILLEGAL_STATE: i32 = -3;
    pub const BAD_INDEX: i32 = -4;

    pub const EVENT: i32 = 0;
    pub const HAS_NEXT: i32 = 1;
    pub const HAS_NAME: i32 = 2;
    pub const HAS_TEXT: i32 = 3;
    pub const WHITE_SPACE: i32 = 4;
    pub const ATTRIBUTE_COUNT: i32 = 5;
    pub const NAMESPACE_COUNT: i32 = 6;
    pub const TEXT_LENGTH: i32 = 7;
    pub const STANDALONE: i32 = 8;
    pub const STANDALONE_SET: i32 = 9;
    pub const ATTRIBUTE_SPECIFIED: i32 = 10;
    pub const COALESCING: i32 = 11;

    pub const TEXT: i32 = 0;
    pub const LOCAL_NAME: i32 = 1;
    pub const PREFIX: i32 = 2;
    pub const URI: i32 = 3;
    pub const SCOPE_URI: i32 = 4;
    pub const DECL_PREFIX: i32 = 5;
    pub const DECL_URI: i32 = 6;
    pub const ATTR_LOCAL_NAME: i32 = 7;
    pub const ATTR_PREFIX: i32 = 8;
    pub const ATTR_URI: i32 = 9;
    pub const ATTR_VALUE: i32 = 10;
    pub const ATTR_TYPE: i32 = 11;
    pub const ATTR_LOOKUP: i32 = 12;
    pub const PI_TARGET: i32 = 13;
    pub const PI_DATA: i32 = 14;
    pub const ENCODING: i32 = 15;
    pub const ENCODING_SCHEME: i32 = 16;
    pub const VERSION: i32 = 17;
    pub const RESULT_TEXT: i32 = 18;
    pub const REQUIRE: i32 = 19;
    pub const SCOPE_PREFIX: i32 = 20;
}

/// Fields of the WasmGC objects accepted and constructed by SendHttpWithClient.
pub mod http_layout {
    pub const REQUEST_URI: u32 = 0;
    pub const REQUEST_METHOD: u32 = 1;
    pub const REQUEST_PUBLISHER: u32 = 2;
    pub const REQUEST_HEADERS: u32 = 3;
    pub const REQUEST_TIMEOUT: u32 = 4;
    pub const REQUEST_VERSION: u32 = 5;
    pub const REQUEST_EXPECT_CONTINUE: u32 = 6;
    pub const REQUEST_HEADERS_VIEW: u32 = 7;
    pub const RESPONSE_BODY: u32 = 1;
    pub const RESPONSE_HEADERS: u32 = 3;
    pub const RESPONSE_PREVIOUS: u32 = 4;
    pub const RESPONSE_SSL_SESSION: u32 = 5;
    pub const RESPONSE_VERSION: u32 = 6;
    pub const RESPONSE_CONNECTION_LABEL: u32 = 7;
    pub const CLIENT_CONNECT_TIMEOUT: u32 = 0;
    pub const CLIENT_SHUTDOWN: u32 = 1;
    pub const CLIENT_TASKS: u32 = 3;
    pub const CLIENT_SSL_CONTEXT: u32 = 4;
    pub const CLIENT_SSL_PARAMETERS: u32 = 5;
    pub const CLIENT_VERSION: u32 = 6;
    pub const CLIENT_COOKIE_HANDLER: u32 = 7;
    pub const CLIENT_PROXY_SELECTOR: u32 = 8;
    pub const CLIENT_EFFECTIVE_PROXY: u32 = 9;
    pub const CLIENT_AUTHENTICATOR: u32 = 10;
    pub const CLIENT_AUTH_RELEASE: u32 = 11;
    pub const CLIENT_EXECUTOR: u32 = 12;
    pub const CLIENT_LOCAL_ADDRESS: u32 = 13;
    pub const INET_ADDRESS_BYTES: u32 = 0;
    pub const INET_ADDRESS_NAME: u32 = 1;
    pub const INET_ADDRESS_SCOPE: u32 = 2;
    pub const INET_ADDRESS_CANONICAL: u32 = 3;
    pub const INET6_ADDRESS_INTERFACE: u32 = 4;
    pub const INET6_EXPLICIT_ZERO: u32 = 5;
    pub const HANDLED_PUBLISHER: u32 = 5;
}

pub mod http_proxy {
    pub const ARGUMENT_ERROR: i32 = -1;
    pub const DIRECT: i32 = 0;
    pub const HTTP: i32 = 1;
    pub const SOCKS: i32 = 2;
}

pub mod network_interface {
    pub const ALL: i32 = 0;
    pub const NAME_QUERY: i32 = 1;
    pub const INDEX_QUERY: i32 = 2;
    pub const ADDRESS_QUERY: i32 = 3;

    pub const UP: i32 = 0;
    pub const LOOPBACK: i32 = 1;
    pub const POINT_TO_POINT: i32 = 2;
    pub const MULTICAST: i32 = 3;
    pub const MTU: i32 = 4;
    pub const HARDWARE: i32 = 5;

    pub const NAME: u32 = 0;
    pub const DISPLAY: u32 = 1;
    pub const INDEX_FIELD: u32 = 2;
    pub const ADDRESSES: u32 = 3;
    pub const BINDINGS: u32 = 4;
    pub const CHILDREN: u32 = 5;
    pub const PARENT: u32 = 6;
    pub const VIRTUAL: u32 = 7;

    pub const BOUND_ADDRESS: u32 = 0;
    pub const BROADCAST: u32 = 1;
    pub const PREFIX: u32 = 2;
}

pub mod inet_address {
    pub const RAW: i32 = 0;
    pub const LOOKUP: i32 = 1;
    pub const LOOPBACK: i32 = 2;
    pub const LITERAL: i32 = 3;
    pub const LITERAL_V4: i32 = 4;
    pub const POSIX_V4: i32 = 5;
    pub const LITERAL_V6: i32 = 6;
    pub const RAW_V6: i32 = 7;
    pub const NAMED_SCOPE: i32 = 3;
    pub const ZERO_SCOPE: i32 = 4;
    pub const NO_NAME: i32 = 0;
    pub const INPUT_NAME: i32 = 1;
    pub const LOCALHOST: i32 = 2;
}

/// Shared fields and operation codes for archive completion stages.
pub mod future {
    pub const STATE: u32 = 0;
    pub const OUTCOME: u32 = 1;
    pub const LISTENERS: u32 = 2;
    pub const PRODUCER: u32 = 3;
    pub const CANCEL_ORIGIN: u32 = 4;
    pub const HTTP_EXECUTOR: u32 = 9;

    pub const PENDING: i32 = 0;
    pub const SUCCESS: i32 = 1;
    pub const FAILURE: i32 = 2;
    pub const CANCELLED: i32 = 3;

    pub const NEXT: u32 = 0;
    pub const SOURCE: u32 = 1;
    pub const TARGET: u32 = 2;
    pub const ACTION: u32 = 3;
    pub const KIND: u32 = 4;
    pub const LISTENER_EXPORTS: u32 = 5;

    pub const APPLY: i32 = 0;
    pub const ACCEPT: i32 = 1;
    pub const RUN: i32 = 2;
    pub const COMPOSE: i32 = 3;
    pub const RECOVER: i32 = 4;
    pub const RECOVER_COMPOSE: i32 = 5;
    pub const HANDLE: i32 = 6;
    pub const OBSERVE: i32 = 7;
    pub const RELAY: i32 = 8;
    pub const SUPPRESS: i32 = 9;
    pub const HTTP_HANDLER: i32 = 10;
    pub const HTTP_BODY: i32 = 11;
    pub const HTTP_SUBSCRIBE: i32 = 12;
    pub const HTTP_BODY_STAGE: i32 = 13;
    pub const HTTP_ABORT: i32 = 14;
    pub const ALL_LEFT: i32 = 15;
    pub const ALL_RIGHT: i32 = 16;
    pub const COMBINE: i32 = 17;
    pub const ACCEPT_BOTH: i32 = 18;
    pub const RUN_BOTH: i32 = 19;
    pub const APPLY_EITHER: i32 = 20;
    pub const ACCEPT_EITHER: i32 = 21;
    pub const RUN_EITHER: i32 = 22;
    pub const ANY_OF: i32 = 23;

    pub const SUBMIT: i32 = 24;
    pub const ASYNC: i32 = 0x100;
    pub const ASYNC_RELAY_FAILURE: i32 = 0x200;
    pub const STAGE_FLAGS: i32 = ASYNC | ASYNC_RELAY_FAILURE;
    pub const ASYNC_EXECUTOR: u32 = 0;
    pub const ASYNC_CALLBACK: u32 = 1;
    pub const ASYNC_NODE: u32 = 2;

    pub fn is_pair(kind: i32) -> bool {
        matches!(
            kind & !STAGE_FLAGS,
            COMBINE | ACCEPT_BOTH | RUN_BOTH | APPLY_EITHER | ACCEPT_EITHER | RUN_EITHER
        )
    }

    pub const TIMER_TIMEOUT: i32 = 0;
    pub const TIMER_VALUE: i32 = 1;
    pub const TIMER_EXECUTE: i32 = 2;

    pub const PAIR_LEFT: u32 = 0;
    pub const PAIR_RIGHT: u32 = 1;
    pub const PAIR_CALLBACK: u32 = 2;
}

// Stable wire tags are one-based. Zero requires virtual getMethod().
pub const SERVLET_VERBS: [&str; 8] = [
    "GET", "HEAD", "PATCH", "POST", "PUT", "DELETE", "OPTIONS", "TRACE",
];

pub const SERVLET_METHOD: i32 = 0;
pub const SERVLET_URI: i32 = 1;
pub const SERVLET_QUERY: i32 = 2;
pub const SERVLET_PATH: i32 = 3;
pub const SERVLET_PATH_INFO: i32 = 4;
pub const SERVLET_HEADER_VALUE: i32 = 5;
pub const SERVLET_INVALID_HEADER_DATE: i64 = i64::MIN;
/// Default Tomcat connector maxLocaleCount for a request.
pub const SERVLET_MAX_ACCEPT_LANGUAGES: i32 = 10;
pub const SERVLET_PARAMETER: i32 = 6;
pub const REST_COOKIE: i32 = 101;
pub const REST_FORM: i32 = 102;
pub const REST_MATRIX: i32 = 103;
pub const REST_ENCODED_MATRIX: i32 = 104;
pub const REST_ENCODED_QUERY: i32 = 105;
pub const REST_ENCODED_FORM: i32 = 106;
pub const SERVLET_CONTEXT: i32 = 7;
pub const SERVLET_DISPATCH_ATTRIBUTE: i32 = 8;
pub const SERVLET_MAPPING_SCOPES: [&str; 4] = ["current", "include", "forward", "async"];
pub const SERVLET_MAPPING_PATTERN: i32 = 9;
pub const SERVLET_MAPPING_VALUE: i32 = 10;
pub const SERVLET_MAPPING_NAME: i32 = 11;
pub const SERVLET_MAPPING_KIND: i32 = 12;
pub const SERVLET_LEGACY_DISPATCH_ATTRIBUTE: i32 = 13;
pub const SERVLET_ERROR_ATTRIBUTE: i32 = 14;
pub const SERVLET_CONTENT_TYPE: i32 = 15;
pub const SERVLET_RESPONSE_ENCODING: i32 = 16;
pub const SERVLET_REQUEST_ENCODING: i32 = 17;
pub const SERVLET_REQUEST_CONTENT_TYPE: i32 = 18;
pub const SERVLET_CONTEXT_REQUEST_ENCODING: i32 = 19;
pub const SERVLET_CONTEXT_RESPONSE_ENCODING: i32 = 20;
pub const SERVLET_RESPONSE_HEADER_VALUE: i32 = 21;
pub const SERVLET_REQUEST_READER_ENCODING: i32 = 32;
pub const SERVLET_CONTEXT_SERVER_INFO: i32 = 33;
pub const SERVLET_REQUEST_CONTEXT_PATH: i32 = 38;
pub const SERVLET_HEADER_INTEGER: i32 = 2;
pub const SERVLET_HEADER_NULL_VALUE: i32 = 4;
pub const SERVLET_COOKIE_OK: i32 = 0;
pub const SERVLET_COOKIE_INVALID: i32 = 1;
pub const SERVLET_COOKIE_NULL: i32 = 2;
pub const SERVLET_RESPONSE_MEDIA_TYPE: i32 = 0;
pub const SERVLET_RESPONSE_CHARSET: i32 = 1;
pub const SERVLET_WRITER_UNSUPPORTED_ENCODING: i32 = -1;
pub const SERVLET_OUTPUT_STREAM: i32 = 0;
pub const SERVLET_OUTPUT_LENGTH: i32 = 1;
pub const SERVLET_OUTPUT_RESET_BUFFER: i32 = 2;
pub const SERVLET_OUTPUT_RESET: i32 = 3;
pub const SERVLET_OUTPUT_GET_BUFFER_SIZE: i32 = 4;
pub const SERVLET_OUTPUT_SET_BUFFER_SIZE: i32 = 5;
pub const SERVLET_OUTPUT_WRITER: i32 = 6;
pub const SERVLET_STATIC_HEAD: i32 = 1;
pub const SERVLET_STATIC_LENGTH: i32 = 2;
pub const SERVLET_STATIC_TEXT: i32 = 4;
pub const SERVLET_STATIC_WRITER_LENGTH: i32 = 8;
pub const SERVLET_STATIC_MULTIPART: i32 = 16;
pub const SERVLET_STATIC_INCLUDE_MISSING: i32 = -1;
pub const SERVLET_STATIC_ERROR_MESSAGE: i32 = -2;
/// Guest path of the private, writable directory owned by a Servlet deployment.
pub const SERVLET_TEMP_MOUNT: &str = "/.unjw-tmp";
pub const SERVLET_TEMP_ATTRIBUTE: &str = "jakarta.servlet.context.tempdir";
pub const SERVLET_ERROR_ATTRIBUTES: [&str; 8] = [
    "status_code",
    "exception_type",
    "message",
    "exception",
    "request_uri",
    "query_string",
    "servlet_name",
    "method",
];
pub const SERVLET_MAPPING_KINDS: [&str; 5] =
    ["CONTEXT_ROOT", "DEFAULT", "EXACT", "EXTENSION", "PATH"];
pub const DISPATCH_FORWARD: i32 = 0;
pub const DISPATCH_INCLUDE: i32 = 1;
pub const DISPATCH_REQUEST: i32 = 2;
pub const DISPATCH_ASYNC: i32 = 3;
pub const DISPATCH_ERROR: i32 = 4;
pub const SERVLET_ERROR_EXCEPTION_ALLOW_COMMITTED: i32 = 2;
pub const DISPATCH_TYPES: [&str; 5] = ["FORWARD", "INCLUDE", "REQUEST", "ASYNC", "ERROR"];
pub const DISPATCH_ABSOLUTE: i32 = 0;
pub const DISPATCH_RELATIVE: i32 = 1;
pub const DISPATCH_NAMED: i32 = 2;
pub const DISPATCH_NOT_FOUND: i32 = -1;
pub const DISPATCH_COMMITTED: i32 = -2;
pub const DISPATCH_INACTIVE: i32 = -3;
pub const SERVLET_BODY_AVAILABLE: i32 = 0;
pub const SERVLET_BODY_FINISHED: i32 = 1;
pub const SERVLET_BODY_CLOSE: i32 = 2;
pub const SERVLET_BODY_SELECT: i32 = 3;
pub const SERVLET_BODY_READY: i32 = 4;
pub const SERVLET_BODY_BLOCKING: i32 = 5;
pub const SERVLET_BODY_TRAILERS_READY: i32 = 6;
pub const SERVLET_BODY_SELECT_READER: i32 = 7;
pub const SERVLET_BODY_READER_SELECTED: i32 = 8;
pub const SERVLET_BODY_ERROR: i32 = -2;
pub const SERVLET_BODY_NOT_READY: i32 = -3;
pub const SERVLET_BODY_READ_ONLY: i32 = -4;
pub const SERVLET_READ_BUFFER: i32 = 2;
pub const SERVLET_READ_ONLY_BUFFER: i32 = 3;
pub const ASYNC_SUPPORTED: i32 = 0;
pub const ASYNC_STARTED: i32 = 1;
pub const ASYNC_START: i32 = 2;
pub const ASYNC_ATTACH: i32 = 3;
pub const ASYNC_QUEUE: i32 = 4;
pub const ASYNC_COMPLETE: i32 = 5;
pub const ASYNC_SET_TIMEOUT: i32 = 6;
pub const ASYNC_GET_TIMEOUT: i32 = 7;
pub const ASYNC_VALID: i32 = 8;
pub const ASYNC_HAS_CONTEXT: i32 = 9;
pub const ASYNC_ABORT: i32 = 10;
pub const ASYNC_READ_LISTENER: i32 = 11;
pub const ASYNC_FAILURE: i32 = 12;
pub const ASYNC_WRITE_LISTENER: i32 = 13;
pub const ASYNC_WRITE_READY: i32 = 14;
pub const ASYNC_DISPATCH_READY: i32 = 15;
pub const ASYNC_DISPATCH_TARGET: i32 = 16;
pub const ASYNC_DISPATCH_INVALID_PATH: i64 = -1;
pub const ASYNC_DISPATCH_NO_TARGET: i64 = -2;
pub const ASYNC_VALIDATE_REQUEST_RESPONSE: i64 = 1;
pub const ASYNC_START_ORIGINAL_REQUEST: i64 = 1;
pub const ASYNC_START_SUPPLIED_REQUEST: i64 = 2;
pub const UPGRADE_CHECK: i32 = 0;
pub const UPGRADE_REGISTER: i32 = 1;
pub const UPGRADE_CLOSE: i32 = 2;
pub const ASYNC_READ_DATA: i32 = 0;
pub const ASYNC_READ_END: i32 = 1;
pub const ASYNC_READ_ERROR: i32 = 2;
pub const SERVLET_OUTPUT_NOT_READY: i32 = -1;
pub const BUFFER_POSITION_FIELD: u32 = 1;
pub const ASYNC_ON_COMPLETE: i32 = 0;
pub const ASYNC_ON_TIMEOUT: i32 = 1;
pub const ASYNC_ON_ERROR: i32 = 2;
pub const ASYNC_ON_START: i32 = 3;
pub const ASYNC_STORE_ERROR: i32 = 4;

pub mod servlet_authentication {
    pub const AUTH_TYPE: i32 = 34;
    pub const REMOTE_USER: i32 = 35;
    pub const PRINCIPAL_SLOT: i32 = 3;
    pub const CHECK: i32 = 0;
    pub const BEGIN: i32 = 1;
    pub const IS_USER_IN_ROLE: i32 = 2;
}

pub mod servlet_credentials {
    pub const CHALLENGE_TEXT: i32 = 37;
    pub const CHECK: i32 = 0;
    pub const AUTHENTICATE: i32 = 1;
    pub const LOGIN: i32 = 2;
    pub const LOGOUT: i32 = 3;
    pub const CACHE: i32 = 4;

    pub const FAILED: i32 = 0;
    pub const SUCCESS: i32 = 1;
    pub const CHALLENGE: i32 = 2;
    pub const ROTATE: i32 = 3;
    pub const ALREADY_AUTHENTICATED: i32 = 4;

    pub const DENIED_FLAG: i32 = 1;
    pub const ROTATE_FLAG: i32 = 2;
}

pub mod servlet_request_origin {
    pub const PROTOCOL: i32 = 22;
    pub const SCHEME: i32 = 23;
    pub const SERVER_NAME: i32 = 24;
    pub const REMOTE_ADDR: i32 = 25;
    pub const LOCAL_ADDR: i32 = 26;
    pub const REQUEST_URL: i32 = 27;
    pub const REQUEST_ID: i32 = 28;
    pub const CONNECTION_ID: i32 = 29;
    pub const CONNECTION_PROTOCOL: i32 = 30;
    pub const PROTOCOL_REQUEST_ID: i32 = 31;
    pub const LOCAL_NAME: i32 = 36;

    pub const SERVER_PORT: i32 = 0;
    pub const REMOTE_PORT: i32 = 1;
    pub const LOCAL_PORT: i32 = 2;
    pub const SECURE: i32 = 3;

    pub const REQUEST_ID_SLOT: i32 = 0;
    pub const CONNECTION_SLOT: i32 = 1;
    pub const PROTOCOL_REQUEST_ID_SLOT: i32 = 2;
}

pub mod servlet_request_tls {
    pub const PROTOCOL: i32 = 39;
    pub const CIPHER_SUITE: i32 = 40;
    pub const SESSION_ID: i32 = 41;
    pub const KEY_SIZE: i32 = 4;

    pub const KEY_SIZE_ATTRIBUTE: &str = "jakarta.servlet.request.key_size";
    pub const TEXT_ATTRIBUTES: [(i32, &str); 3] = [
        (PROTOCOL, "jakarta.servlet.request.secure_protocol"),
        (CIPHER_SUITE, "jakarta.servlet.request.cipher_suite"),
        (SESSION_ID, "jakarta.servlet.request.ssl_session_id"),
    ];
}

pub mod servlet_context_settings {
    pub const CHECK_STARTING: i32 = 0;
    pub const SESSION_TIMEOUT: i32 = 1;
    pub const SERVLET_ASYNC_ENABLE: i32 = 2;
    pub const SERVLET_ASYNC_DISABLE: i32 = 3;
    pub const FILTER_ASYNC_ENABLE: i32 = 4;
    pub const FILTER_ASYNC_DISABLE: i32 = 5;
    pub const SESSION_TRACKING_MODES: i32 = 6;

    pub const TRACK_COOKIE: i32 = 1;
    pub const TRACK_URL: i32 = 2;
    pub const DEFAULT_TRACKING: i32 = TRACK_COOKIE | TRACK_URL;
}

pub mod servlet_registration_mappings {
    pub const READ: i32 = 0;
    pub const ADD: i32 = 1;
    pub const READ_FILTER_SERVLET_NAMES: i32 = 2;
    pub const READ_FILTER_URL_PATTERNS: i32 = 3;
    // Object[][] rows contain method name (null for the default), empty role
    // semantic, transport guarantee and String[] roles. Return conflicting URLs.
    pub const SET_SECURITY: i32 = 4;
    pub const OK: i32 = 0;
    pub const INVALID: i32 = 1;
    pub const INITIALIZED: i32 = 2;
}

pub mod servlet_parameters {
    // Newer guests can retrieve named values from a dispatch's live map.
    pub const DISPATCH_AWARE: i32 = 0x100;
    pub const REST_QUERY_VALUES: i32 = 4;
    pub const REST_FORM_VALUES: i32 = 5;
    pub const REST_HEADER_VALUES: i32 = 6;
    pub const REST_COOKIE_VALUES: i32 = 7;
    pub const REST_MATRIX_VALUES: i32 = 8;
    pub const REST_ENCODED_MATRIX_VALUES: i32 = 9;
    pub const REST_ENCODED_QUERY_VALUES: i32 = 10;
    pub const REST_ENCODED_FORM_VALUES: i32 = 11;

    pub fn is_rest_values(mode: i32) -> bool {
        matches!(mode, REST_QUERY_VALUES | REST_FORM_VALUES | REST_HEADER_VALUES
            | REST_COOKIE_VALUES | REST_MATRIX_VALUES | REST_ENCODED_MATRIX_VALUES
            | REST_ENCODED_QUERY_VALUES | REST_ENCODED_FORM_VALUES)
    }
    pub const USE_MAP: i32 = 6;
    pub const FIRST: i32 = 0;
    pub const VALUES: i32 = 1;
    pub const NAMES: i32 = 2;
    pub const MAP: i32 = 3;
    pub const OK: i32 = 0;
    pub const INVALID: i32 = 1;
    pub const LIMIT: i32 = 2;
    pub const IO: i32 = 3;
    pub const REENTRANT: i32 = 4;
    pub const BODY_ACCESS_CONFLICT: i32 = 5;
}
pub mod servlet_multipart {
    pub const OK: i32 = 0;
    pub const UNCONFIGURED: i32 = 1;
    pub const INVALID: i32 = 2;
    pub const LIMIT: i32 = 3;
    pub const IO: i32 = 4;
    pub const REENTRANT: i32 = 5;
    pub const NAME: i32 = 0;
    pub const FILENAME: i32 = 1;
    pub const CONTENT_TYPE: i32 = 2;
    pub const HEADER: i32 = 3;
    pub const HEADERS: i32 = 4;
    pub const HEADER_NAMES: i32 = 5;
    pub const SIZE: i32 = 0;
    pub const OPEN: i32 = 1;
    pub const DELETE: i32 = 2;
    pub const WRITE: i32 = 3;
    pub const CLOSE: i32 = 4;
}
pub const SERVLET_FILTER_END: i32 = -1;
pub const SERVLET_FILTER_INACTIVE: i32 = -2;
pub const SERVLET_REDIRECT_BAD_INPUT: i32 = -1;
pub const SESSION_HANDLE_FIELD: u32 = 0;
pub const SESSION_CONTEXT_FIELD: u32 = 1;
pub const SESSION_ATTRIBUTES_FIELD: u32 = 2;
pub const SESSION_ID_FIELD: u32 = 3;
pub const SESSION_REQUESTED_ID: i32 = 0;
pub const SESSION_ROTATE_ID: i32 = 1;
pub const SESSION_VALID: i32 = 0;
pub const SESSION_NEW: i32 = 1;
pub const SESSION_CREATED: i32 = 2;
pub const SESSION_ACCESSED: i32 = 3;
pub const SESSION_INTERVAL: i32 = 4;
pub const SESSION_SET_INTERVAL: i32 = 5;
pub const SESSION_INVALIDATE: i32 = 6;
pub const SESSION_REQUESTED_VALID: i32 = 7;
pub const SESSION_REQUESTED_COOKIE: i32 = 8;
pub const SESSION_BEGIN_INVALIDATE: i32 = 9;
pub const SESSION_FINISH_INVALIDATE: i32 = 10;
pub const SESSION_REQUESTED_URL: i32 = 11;
pub const SESSION_ACCESSIBLE: i32 = 12;
pub const SESSION_STORE_READY: i32 = 13;
pub const SESSION_STORE_RESTORED: i32 = 14;
pub const SESSION_STORE_FAILED: i32 = 15;
pub const SESSION_STORE_NEEDS_TOUCH: i32 = 16;
pub const SESSION_INVALID: i64 = i64::MIN;

pub mod arc {
    pub const START: i32 = 0;
    pub const END: i32 = 1;
    pub const BOUNDS: i32 = 2;
    pub const ANGLE: i32 = 3;
    pub const POINT: i32 = 4;
    pub const SET_START: i32 = 5;
    pub const SET_ANGLES: i32 = 6;
    pub const TANGENT: i32 = 7;
    pub const INTERSECTS: i32 = 8;
    pub const CONTAINS: i32 = 9;
}
pub mod affine {
    pub const COPY: i32 = 0;
    pub const TRANSLATE: i32 = 1;
    pub const SCALE: i32 = 2;
    pub const SHEAR: i32 = 3;
    pub const ROTATE: i32 = 4;
    pub const VECTOR: i32 = 5;
    pub const QUADRANT: i32 = 6;
    pub const CONCAT: i32 = 7;
    pub const PRE: i32 = 8;
    pub const INVERSE: i32 = 9;
    pub const TYPE: i32 = 0;
    pub const HASH: i32 = 1;
    pub const HASH_SIGNED_ZERO: i32 = 2;
}


/// Conversation operations shared by the WAR compiler and the Servlet host.
pub mod conversation {
    pub const ACTIVE: i32 = 0;
    pub const INACTIVE: i32 = 1;
    pub const MISSING: i32 = 2;
    pub const BUSY: i32 = 3;
    pub const END: i32 = 0;
    pub const TRANSIENT: i32 = 1;
    pub const TIMEOUT: i32 = 2;
    pub const SET_TIMEOUT: i32 = 3;
}

pub mod trace_state {
    pub const PARSE: i32 = 0;
    pub const GET: i32 = 1;
    pub const PUT: i32 = 2;
    pub const REMOVE: i32 = 3;
}
