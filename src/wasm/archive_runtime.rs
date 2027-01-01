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

pub const MODULE: &str = "unjw:archive-runtime";
pub const HOST_CALL_COUNTER: &str = "unjw-host-calls/";

/// Typed nulls let host-created strings use the guest's nominal array types.
pub const STRING_BYTES: &str = "unjw-string-bytes";
pub const STRING_CHARS: &str = "unjw-string-chars";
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

mod import_table {
    use wasm_encoder::ValType::{F32, F64, I32, I64, Ref};
    use wasm_encoder::{AbstractHeapType, HeapType, RefType, ValType};

    const ARRAY: HeapType = HeapType::Abstract {
        shared: false,
        ty: AbstractHeapType::Array,
    };
    const ARRAY_REF: ValType = Ref(RefType {
        nullable: false,
        heap_type: ARRAY,
    });
    const NULLABLE_ARRAY: ValType = Ref(RefType {
        nullable: true,
        heap_type: ARRAY,
    });
    const STRUCT: HeapType = HeapType::Abstract {
        shared: false,
        ty: AbstractHeapType::Struct,
    };
    const STRUCT_REF: ValType = Ref(RefType {
        nullable: false,
        heap_type: STRUCT,
    });
    const NULLABLE_STRUCT: ValType = Ref(RefType {
        nullable: true,
        heap_type: STRUCT,
    });
    const EXTERN: ValType = Ref(RefType::EXTERNREF);
    const EQ: ValType = Ref(RefType {
        nullable: true,
        heap_type: HeapType::Abstract {
            shared: false,
            ty: AbstractHeapType::Eq,
        },
    });
    const EXTERN_REF: ValType = Ref(RefType {
        nullable: false,
        heap_type: RefType::EXTERNREF.heap_type,
    });

    macro_rules! define_imports {
        (
            $(
                $(#[$attr:meta])* $variant:ident => $name:literal : $params:tt -> $results:tt,
            )*
        ) => {
            #[derive(Clone, Copy, Eq, Hash, PartialEq)]
            pub enum Import {
                $( $(#[$attr])* $variant,)*
            }

            impl Import {
                #[cfg(test)]
                pub(crate) const ALL: &'static [Self] = &[$( $(#[$attr])* Self::$variant),*];

                pub fn name(self) -> &'static str {
                    match self {
                        $( $(#[$attr])* Self::$variant => $name,)*
                    }
                }

                pub fn signature(self) -> (&'static [ValType], &'static [ValType]) {
                    match self {
                        $( $(#[$attr])* Self::$variant => (&$params, &$results),)*
                    }
                }
            }
        };
    }

    define_imports! {
        AwtLayoutBounds => "awt-layout-bounds" : [I32, STRUCT_REF, ARRAY_REF, ARRAY_REF, ARRAY_REF, STRUCT_REF, I32, I32, I32, ARRAY_REF, ARRAY_REF] -> [I32],
        AwtLayoutSize => "awt-layout-size" : [I32, STRUCT_REF, ARRAY_REF, ARRAY_REF, ARRAY_REF] -> [I32, I32],
        BrowserExchange => "browser-exchange" : [NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY] -> [I32],
        ProcessEnvironment => "process-environment" : [ARRAY_REF, ARRAY_REF] -> [ARRAY_REF],
        ProcessStartRedirected => "process-start-redirected" : [ARRAY_REF, NULLABLE_ARRAY, NULLABLE_ARRAY, ARRAY_REF, I32, I32, NULLABLE_ARRAY, I32, NULLABLE_ARRAY, I32, NULLABLE_ARRAY, I32] -> [EXTERN, NULLABLE_ARRAY, NULLABLE_ARRAY],
        ProcessStartStage => "process-start-stage" : [ARRAY_REF, NULLABLE_ARRAY, NULLABLE_ARRAY, ARRAY_REF, I32, I32, NULLABLE_ARRAY, I32, NULLABLE_ARRAY, I32, NULLABLE_ARRAY, I32, EXTERN, I32] -> [EXTERN, NULLABLE_ARRAY, NULLABLE_ARRAY],
        ProcessIdentity => "process-identity" : [EXTERN, I32] -> [I64],
        ProcessFind => "process-find" : [I64, I32] -> [EXTERN],
        ProcessArgument => "process-argument" : [EXTERN_REF, I32, ARRAY_REF] -> [ARRAY_REF],
        ProcessStatus => "process-status" : [EXTERN_REF] -> [I32, I32],
        ProcessAction => "process-action" : [EXTERN_REF, I32] -> [],
        ProcessAvailable => "process-available" : [EXTERN_REF, I32] -> [I32],
        ProcessRead => "process-read" : [EXTERN_REF, I32, NULLABLE_ARRAY, I32, I32] -> [I32],
        ProcessWrite => "process-write" : [EXTERN_REF, NULLABLE_ARRAY, I32, I32] -> [I32],
        DirectoryOpen => "directory-open" : [ARRAY_REF] -> [EXTERN, I32],
        DirectoryNext => "directory-next" : [EXTERN_REF, ARRAY_REF] -> [I32, NULLABLE_ARRAY],
        DirectoryClose => "directory-close" : [EXTERN_REF] -> [],
        ReadSymbolicLink => "read-symbolic-link" : [ARRAY_REF] -> [I32, NULLABLE_ARRAY],
        PathLink => "path-link" : [ARRAY_REF, ARRAY_REF, I32] -> [I32, NULLABLE_ARRAY],
        PathMove => "path-move" : [ARRAY_REF, ARRAY_REF, I32] -> [I32, I32, NULLABLE_ARRAY],
        PathCopy => "path-copy" : [ARRAY_REF, ARRAY_REF, I32] -> [I32, I32, NULLABLE_ARRAY],
        NioTemporaryDirectory => "nio-temporary-directory" : [ARRAY_REF, I32] -> [NULLABLE_ARRAY],
        NioTemporaryName => "nio-temporary-name" : [ARRAY_REF, ARRAY_REF] -> [ARRAY_REF],
        FileTemporaryCreate => "file-temporary-create" : [ARRAY_REF, ARRAY_REF, ARRAY_REF, I32] -> [I32, NULLABLE_ARRAY],
        NioCreateEntry => "nio-create-entry" : [ARRAY_REF, I32, I32] -> [I32],
        StringIndent => "string-indent" : [ARRAY_REF, I32, I32] -> [NULLABLE_ARRAY],
        BidiCreate => "bidi-create" : [ARRAY_REF, I32, NULLABLE_ARRAY, I32, I32, I32] -> [EXTERN],
        BidiLine => "bidi-line" : [EXTERN_REF, I32, I32] -> [EXTERN],
        BidiQuery => "bidi-query" : [EXTERN_REF, I32, I32] -> [I32],
        BidiText => "bidi-text" : [EXTERN_REF, ARRAY_REF] -> [ARRAY_REF],
        BidiRequires => "bidi-requires" : [ARRAY_REF, I32, I32] -> [I32],
        BidiReorder => "bidi-reorder" : [ARRAY_REF, I32, ARRAY_REF, I32, I32] -> [I32],
        Idn => "idn" : [ARRAY_REF, I32, I32] -> [NULLABLE_ARRAY],
        NormalizeString => "normalize-string" : [ARRAY_REF, I32, I32, I32] -> [NULLABLE_ARRAY],
        StringTranslateEscapes => "string-translate-escapes" : [ARRAY_REF] -> [I32, ARRAY_REF],
        StringJavaLiteral => "string-java-literal" : [ARRAY_REF] -> [ARRAY_REF],
        StringOffset => "string-offset" : [ARRAY_REF, I32, I32] -> [I32],
        StringIntern => "string-intern" : [STRUCT_REF, ARRAY_REF] -> [STRUCT_REF],
        SystemInputRead => "system-input-read" : [NULLABLE_ARRAY, I32, I32] -> [I32],
        SystemOutputClose => "system-output-close" : [I32] -> [],
        SystemInputClose => "system-input-close" : [] -> [],
        ArrayListStep => "array-list-step" : [EQ] -> [EQ, I32],
        CharacterLoop => "character-loop" : [I32, I32] -> [I32],
        WeakQueue => "weak-queue" : [] -> [EXTERN_REF],
        WeakReference => "weak-reference" : [EQ, EQ, EXTERN] -> [EXTERN],
        SoftReference => "soft-reference" : [EQ, EQ, EXTERN] -> [EXTERN],
        PhantomReference => "phantom-reference" : [EQ, EQ, EXTERN] -> [EXTERN],
        WeakGet => "weak-get" : [EXTERN] -> [EQ],
        WeakClear => "weak-clear" : [EXTERN] -> [],
        WeakTake => "weak-take" : [EXTERN_REF] -> [EQ],
        ReachabilityFence => "reachability-fence" : [EQ] -> [],
        CollectGarbage => "collect-garbage" : [] -> [],
        FinalizerOwner => "finalizer-owner" : [] -> [I64],
        FinalizerRegister => "finalizer-register" : [I64, Ref(RefType { nullable: false, heap_type: RefType::EQREF.heap_type })] -> [],
        FinalizerPoll => "finalizer-poll" : [I64] -> [Ref(RefType::EQREF)],
        ArgumentCount => "argument-count" : [] -> [I32],
        ArgumentLength => "argument-length" : [I32] -> [I32],
        ReadArgument => "read-argument" : [I32, ARRAY_REF] -> [],
        DesiredAssertionStatus => "desired-assertion-status" : [EXTERN, ARRAY_REF, I32] -> [I32],
        UpdateAssertionStatus => "update-assertion-status" : [EXTERN, NULLABLE_ARRAY, I32, I32] -> [EXTERN_REF],
        RegexCompile => "regex-compile" : [ARRAY_REF, I32, I32] -> [EXTERN, NULLABLE_ARRAY, I32, I32],
        RegexDiagnosticPattern => "regex-diagnostic-pattern" : [ARRAY_REF, I32] -> [ARRAY_REF],
        RegexCompactMatch => "regex-compact-match" : [ARRAY_REF, I64, I64, I64] -> [I32],
        RegexDfaMatch => "regex-dfa-match-v1" : [ARRAY_REF, ARRAY_REF, I32] -> [I32],
        RegexState => "regex-state" : [I32] -> [EXTERN_REF],
        RegexSnapshot => "regex-snapshot" : [EXTERN_REF] -> [EXTERN_REF],
        RegexStep => "regex-step" : [EXTERN_REF, EXTERN_REF, ARRAY_REF, I32, I32] -> [I32],
        RegexFastMatch => "regex-fast-match" : [EXTERN_REF, ARRAY_REF, ARRAY_REF, I32] -> [I32],
        RegexControl => "regex-control" : [EXTERN_REF, I32, I32, I32, I32] -> [I32],
        RegexProperty => "regex-property" : [EXTERN_REF, EXTERN_REF, I32] -> [I32],
        RegexOffsets => "regex-offsets" : [EXTERN_REF, EXTERN_REF, NULLABLE_ARRAY, I32, I32] -> [I32, I32],
        RegexNames => "regex-names" : [EXTERN_REF, ARRAY_REF, ARRAY_REF, STRUCT_REF] -> [ARRAY_REF],
        RegexReplace => "regex-replace" : [EXTERN_REF, EXTERN_REF, ARRAY_REF, NULLABLE_ARRAY, I32] -> [NULLABLE_ARRAY, I32],
        RegexQuote => "regex-quote" : [ARRAY_REF, I32] -> [ARRAY_REF],
        RegexSplitOffsets => "regex-split-offsets" : [EXTERN_REF, ARRAY_REF, I32, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        RegexSplit => "regex-split" : [EXTERN_REF, ARRAY_REF, I32, I32, ARRAY_REF, STRUCT_REF] -> [ARRAY_REF],
        PrintText => "print-text" : [I32, NULLABLE_ARRAY, I32] -> [],
        PrintBytes => "print-bytes" : [I32, NULLABLE_ARRAY, I32, I32] -> [],
        PrintError => "print-error" : [I32] -> [I32],
        PrintInt => "print-int" : [I32, I32, I32, I32] -> [],
        PrintLong => "print-long" : [I32, I64, I32] -> [],
        FormatFloating => "format-floating" : [ARRAY_REF, I64, I32] -> [ARRAY_REF],
        FormatLegacyFloating => "format-legacy-floating" : [ARRAY_REF, I64, I32] -> [ARRAY_REF],
        WriteFloatingToChars => "write-floating-to-chars" : [ARRAY_REF, I32, I64, I32, I32] -> [I32],
        FormatHexFloating => "format-hex-floating" : [ARRAY_REF, I64, I32] -> [ARRAY_REF],
        ConvertHalf => "convert-half" : [I32, I32] -> [I32],
        ParseFloating => "parse-floating" : [ARRAY_REF, I32, I32] -> [I64, NULLABLE_ARRAY],
        ParseSignedInteger => "parse-signed-integer" : [ARRAY_REF, I32, I32, I32] -> [I64, NULLABLE_ARRAY],
        ParseUnsignedInteger => "parse-unsigned-integer" : [ARRAY_REF, I32, I32, I32] -> [I64, NULLABLE_ARRAY],
        PackageVersionCompatible => "package-version-compatible" : [ARRAY_REF, NULLABLE_ARRAY, I32] -> [I32, NULLABLE_ARRAY],
        TemplateFormatCheck => "template-format-check" : [ARRAY_REF, I32] -> [NULLABLE_ARRAY, NULLABLE_ARRAY, I32, I32],
        FormatterStart => "formatter-start" : [ARRAY_REF, NULLABLE_STRUCT, I32, I32] -> [EXTERN, NULLABLE_ARRAY, NULLABLE_ARRAY, I32, I32],
        FormatterNext => "formatter-next" : [EXTERN_REF, I32] -> [I32, I32],
        FormatterCallback => "formatter-callback" : [EXTERN_REF] -> [I32, I32, I32],
        FormatterCaseLocale => "formatter-case-locale" : [EXTERN_REF, STRUCT_REF] -> [],
        FormatterField => "formatter-field" : [EXTERN_REF, I32, I64] -> [],
        FormatterWrite => "formatter-write" : [EXTERN_REF, ARRAY_REF, I32, I32, I64, NULLABLE_ARRAY] -> [NULLABLE_ARRAY, NULLABLE_ARRAY, I32, I32],
        FormatterFinish => "formatter-finish" : [EXTERN_REF, ARRAY_REF] -> [ARRAY_REF],
        DateStyle => "date-style" : [ARRAY_REF, STRUCT_REF, I32, I32] -> [ARRAY_REF],
        DatePattern => "date-pattern" : [ARRAY_REF, NULLABLE_STRUCT, EXTERN, I32, I32] -> [EXTERN, NULLABLE_ARRAY, ARRAY_REF],
        DateCentury => "date-century" : [EXTERN_REF, EXTERN, I64] -> [I64, I32],
        LegacyDateParse => "legacy-date-parse" : [EXTERN_REF, ARRAY_REF, EXTERN_REF, I32, I64, I32] -> [I64, I32, I32, NULLABLE_ARRAY],
        DateDescribe => "date-describe" : [ARRAY_REF, I64, I32] -> [ARRAY_REF],
        ZoneDisplayName => "zone-display-name" : [STRUCT_REF, ARRAY_REF, I32, I32] -> [ARRAY_REF],
        TimeDisplayName => "time-display-name" : [STRUCT_REF, ARRAY_REF, I32, I32, I32, I32] -> [ARRAY_REF],
        DateSymbolsApply => "date-symbols-apply" : [EXTERN_REF, STRUCT_REF] -> [EXTERN_REF],
        DateTranslate => "date-translate" : [ARRAY_REF, ARRAY_REF, I32] -> [ARRAY_REF, I32],
        DateZones => "date-zones" : [STRUCT_REF, STRUCT_REF, ARRAY_REF, ARRAY_REF, ARRAY_REF, I32] -> [ARRAY_REF],
        DateSymbolsLoad => "date-symbols-load" : [STRUCT_REF, STRUCT_REF, STRUCT_REF, ARRAY_REF, ARRAY_REF, I32] -> [],
        SqlDateTimeCompose => "sql-date-time-compose" : [I32, I32, I32, I32, I32, I32] -> [I64],
        SqlDateTimeParts => "sql-date-time-parts" : [I64] -> [I32, I32, I32, I32, I32, I32],
        SqlDateTimeText => "sql-date-time-text" : [ARRAY_REF, I64, I32, I32] -> [ARRAY_REF],
        SqlDateTimeParse => "sql-date-time-parse" : [ARRAY_REF, I32, I32] -> [I64, I32, I32, NULLABLE_ARRAY],
        JakartaAlias => "jakarta-alias" : [ARRAY_REF, I32] -> [NULLABLE_ARRAY],
        ClassNameParts => "class-name-parts" : [ARRAY_REF] -> [I32, I32, NULLABLE_ARRAY],
        ClassLookupParts => "class-lookup-parts" : [ARRAY_REF, I32] -> [I32, I32, NULLABLE_ARRAY],
        PlatformClassExists => "platform-class-exists" : [ARRAY_REF, I32] -> [I32],
        PrepareDefinedClass => "prepare-defined-class" : [NULLABLE_ARRAY, ARRAY_REF, I32, I32, ARRAY_REF, I32, I32, I32] -> [EXTERN, I32, I32, NULLABLE_ARRAY, NULLABLE_ARRAY, I32],
        BeginDefinedClass => "begin-defined-class" : [EXTERN_REF, STRUCT_REF, I64, ARRAY_REF] -> [NULLABLE_ARRAY],
        CheckDefinedSupertype => "check-defined-supertype" : [EXTERN_REF, I32, STRUCT_REF, I64, ARRAY_REF] -> [NULLABLE_ARRAY],
        EndDefinedClass => "end-defined-class" : [EXTERN_REF] -> [],
        VerifyDefinedOverrides => "verify-defined-overrides" : [EXTERN_REF, STRUCT_REF, STRUCT_REF, ARRAY_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        PreparedClassKind => "prepared-class-kind" : [EXTERN_REF] -> [I32],
        PreparedHiddenClassName => "prepared-hidden-class-name" : [EXTERN_REF, ARRAY_REF] -> [ARRAY_REF],
        PreparedClassModifiers => "prepared-class-modifiers" : [EXTERN_REF] -> [I32],
        PreparedClassInterface => "prepared-class-interface" : [EXTERN_REF, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        PreparedClassSamePackage => "prepared-class-same-package" : [EXTERN_REF, ARRAY_REF] -> [I32],
        PublishDefinedClass => "publish-defined-class" : [EXTERN_REF, STRUCT_REF] -> [],
        ReadHiddenClassDataElement => "read-hidden-class-data-element" : [I32, EQ, I32] -> [EQ],
        RecordDefinedSupertype => "record-defined-supertype" : [EXTERN_REF, STRUCT_REF] -> [],
        ReadDefinedClassMirror => "read-defined-class-mirror" : [I32] -> [STRUCT_REF],
        ReadArchiveDefinition => "read-archive-definition" : [ARRAY_REF, ARRAY_REF] -> [ARRAY_REF],
        RegisterArchiveClass => "register-archive-class" : [STRUCT_REF, STRUCT_REF, ARRAY_REF, ARRAY_REF, I32, I32, I32] -> [],
        RecordLoaderInitiation => "record-loader-initiation" : [STRUCT_REF, STRUCT_REF, ARRAY_REF] -> [I32],
        ImposeLoadingConstraint => "impose-loading-constraint" : [I32, I32, ARRAY_REF] -> [I32],
        EnsureClassPrepared => "ensure-class-prepared" : [I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        ReadArchiveClassId => "read-archive-class-id" : [STRUCT_REF] -> [I32],
        TransferArchiveStaticReference => "transfer-archive-static-reference" : [EQ, I32] -> [EQ],
        DefinedVirtualReceiver => "defined-virtual-receiver" : [STRUCT_REF, I32] -> [I32],
        DefinedClassSimpleName => "defined-class-simple-name" : [I32, ARRAY_REF] -> [ARRAY_REF],
        DefinedClassEnclosingName => "defined-class-enclosing-name" : [I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        DefinedEnclosingExecutable => "defined-enclosing-executable" : [I32, I32, ARRAY_REF] -> [NULLABLE_ARRAY, NULLABLE_ARRAY],
        LookupDefinedExecutable => "lookup-defined-executable" : [I32, ARRAY_REF, ARRAY_REF, ARRAY_REF] -> [I32, I32, I32, NULLABLE_ARRAY],
        DefinedClassAnnotations => "defined-class-annotations" : [I32, NULLABLE_ARRAY] -> [I32],
        DefinedClassInterface => "defined-class-interface" : [I32, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        DefinedClassPermits => "defined-class-permits" : [I32, I32, ARRAY_REF] -> [I32, NULLABLE_ARRAY],
        RegisterNest => "register-nest" : [STRUCT_REF, NULLABLE_STRUCT, NULLABLE_ARRAY, ARRAY_REF] -> [],
        GetNestHost => "get-nest-host" : [STRUCT_REF, Ref(RefType::FUNCREF), ARRAY_REF] -> [STRUCT_REF],
        GetNestMembers => "get-nest-members" : [STRUCT_REF, Ref(RefType::FUNCREF), ARRAY_REF, ARRAY_REF, I32] -> [NULLABLE_ARRAY],
        DefinedClassAllowsSubtype => "defined-class-allows-subtype" : [I32, ARRAY_REF] -> [I32],
        ReadDefinedConstructors => "read-defined-constructors" : [I32, I32, ARRAY_REF, ARRAY_REF, ARRAY_REF] -> [ARRAY_REF, ARRAY_REF],
        ReadDefinedMethods => "read-defined-methods" : [I32, I32, ARRAY_REF, ARRAY_REF, ARRAY_REF] -> [ARRAY_REF, ARRAY_REF],
        QueryDefinedMethods => "query-defined-methods" : [STRUCT_REF, NULLABLE_ARRAY, NULLABLE_ARRAY, I32, ARRAY_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [NULLABLE_ARRAY, NULLABLE_STRUCT],
        ReadDefinedFields => "read-defined-fields" : [I32, I32, ARRAY_REF, ARRAY_REF, ARRAY_REF] -> [ARRAY_REF, ARRAY_REF],
        ReadDefinedFieldMetadata => "read-defined-field-metadata" : [I32, I32, EQ] -> [EQ],
        QueryDefinedFields => "query-defined-fields" : [STRUCT_REF, NULLABLE_ARRAY, I32, ARRAY_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [NULLABLE_ARRAY, NULLABLE_STRUCT],
        AccessDefinedField => "access-defined-field" : [I32, Ref(RefType::EQREF), I32, I64, Ref(RefType::EQREF)] -> [I64, Ref(RefType::EQREF)],
        InitializeDefinedStaticField => "initialize-defined-static-field" : [I32] -> [],
        CheckModulePackageAccess => "check-module-package-access" : [STRUCT_REF, STRUCT_REF, STRUCT_REF, I32] -> [I32],
        ModuleCanUse => "module-can-use" : [STRUCT_REF, STRUCT_REF] -> [I32],
        ModuleUsesClass => "module-uses-class" : [STRUCT_REF, STRUCT_REF] -> [I32],
        UpdateModule => "update-module" : [STRUCT_REF, NULLABLE_STRUCT, STRUCT_REF, NULLABLE_STRUCT, I32] -> [I32],
        ReadModuleNativeAccess => "read-module-native-access" : [STRUCT_REF] -> [I32],
        ReadProxyModule => "read-proxy-module" : [STRUCT_REF, STRUCT_REF] -> [I32],
        ReadProxyModuleDescriptor => "read-proxy-module-descriptor" : [STRUCT_REF, STRUCT_REF] -> [STRUCT_REF],
        RegisterOriginModuleDescriptor => "register-origin-module-descriptor" : [STRUCT_REF, Ref(RefType::FUNCREF)] -> [],
        ReadOriginModuleDescriptor => "read-origin-module-descriptor" : [STRUCT_REF] -> [NULLABLE_STRUCT],
        RegisterLoaderPackageName => "register-loader-package-name" : [EQ, STRUCT_REF, I32] -> [],
        ReadLoaderPackageNames => "read-loader-package-names" : [EQ, I32, ARRAY_REF] -> [ARRAY_REF],
        CheckProxyModulePackage => "check-proxy-module-package" : [STRUCT_REF, NULLABLE_STRUCT, STRUCT_REF, I32] -> [I32],
        CheckProxyInterfacesAccess => "proxy-denied-interface-index" : [STRUCT_REF, ARRAY_REF, I32] -> [I32],
        ResolveArchiveClassName => "resolve-archive-class-name" : [STRUCT_REF, I32] -> [NULLABLE_STRUCT],
        ConfigureProxyModule => "configure-proxy-module" : [STRUCT_REF, STRUCT_REF, ARRAY_REF, STRUCT_REF, NULLABLE_STRUCT, I32] -> [],
        ReadDefinedInterfaces => "read-defined-interfaces" : [I32, ARRAY_REF, ARRAY_REF] -> [ARRAY_REF],
        ResolveClassConstant => "resolve-class-constant" : [STRUCT_REF, I32, ARRAY_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [STRUCT_REF],
        AllocateResolvedObject => "allocate-resolved-object" : [STRUCT_REF] -> [STRUCT_REF],
        ReadDeclaredMemberClasses => "read-declared-member-classes" : [STRUCT_REF, ARRAY_REF, ARRAY_REF, ARRAY_REF, NULLABLE_STRUCT, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [ARRAY_REF],
        ReadPublicMemberClasses => "read-public-member-classes" : [STRUCT_REF, ARRAY_REF, Ref(RefType::FUNCREF)] -> [ARRAY_REF],
        ReadDefinedParameters => "read-defined-parameters" : [I32, ARRAY_REF, ARRAY_REF, ARRAY_REF] -> [NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY],
        ReadDefinedExecutableMetadata => "read-defined-executable-metadata" : [I32, I32, I32, EQ, EQ] -> [EQ],
        ReadDefinedClassMetadata => "read-defined-class-metadata" : [I32, I32] -> [EQ],
        ReadDefinedClassAnnotation => "read-defined-class-annotation" : [I32, I32, EQ] -> [EQ],
        MergeDefinedClassAnnotations => "merge-defined-class-annotations" : [STRUCT_REF, ARRAY_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [ARRAY_REF],
        ReadDefinedRecordComponentMetadata => "read-defined-record-component-metadata" : [I32, I32, I32] -> [EQ],
        ReadDefinedRecordComponentAnnotations => "read-defined-record-component-annotations" : [I32, I32, I32, EQ] -> [EQ],
        ReadDefinedRecordAccessor => "read-defined-record-accessor" : [I32, I32] -> [I32, I32],
        CallDefinedTypedMethod => "call-defined-typed-method" : [I32, NULLABLE_ARRAY, ARRAY_REF] -> [I64, I32, I32, NULLABLE_ARRAY, Ref(RefType::EQREF)],
        CallDefinedInstance => "call-defined-instance" : [I32, Ref(RefType::EQREF), NULLABLE_ARRAY, ARRAY_REF] -> [I64, I32, I32, NULLABLE_ARRAY, Ref(RefType::EQREF)],
        CallDefinedSpecial => "call-defined-special" : [I32, Ref(RefType::EQREF), NULLABLE_ARRAY, ARRAY_REF] -> [I64, I32, I32, NULLABLE_ARRAY, Ref(RefType::EQREF)],
        RegisterArrayClass => "register-array-class" : [ARRAY_REF, STRUCT_REF] -> [],
        ReadArrayClass => "read-array-class" : [ARRAY_REF] -> [STRUCT_REF],
        ArrayIdentityHash => "array-identity-hash" : [ARRAY_REF] -> [I32],
        AbstractMapView => "abstract-map-view" : [STRUCT_REF, I32, NULLABLE_STRUCT] -> [NULLABLE_STRUCT],
        RegisterDefinedObjectClass => "register-defined-object-class" : [STRUCT_REF, I32] -> [],
        ReadDefinedObjectClass => "read-defined-object-class" : [STRUCT_REF] -> [NULLABLE_STRUCT],
        DefinedObjectSize => "defined-object-size" : [STRUCT_REF] -> [I64],
        ReadTransferredObjectClass => "read-transferred-object-class" : [EQ] -> [NULLABLE_STRUCT],
        PublishSharedObject => "publish-shared-object" : [EQ] -> [],
        PublishStandardStream => "publish-standard-stream" : [EQ] -> [],
        RegisterClassHierarchy => "register-class-hierarchy" : [STRUCT_REF, ARRAY_REF, I32] -> [],
        InternLambdaProxyClass => "intern-lambda-proxy-class" : [STRUCT_REF, EQ, I32] -> [STRUCT_REF],
        InternProxyClass => "intern-proxy-class" : [STRUCT_REF, EQ, I32] -> [STRUCT_REF],
        RegisterProxyExecutables => "register-proxy-executables" : [STRUCT_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        RegisterProxyFields => "register-proxy-fields" : [STRUCT_REF, Ref(RefType::FUNCREF)] -> [],
        ReadProxyExecutables => "read-proxy-executables" : [STRUCT_REF, I32, I32] -> [NULLABLE_ARRAY],
        RegisterProxyExecutable => "register-proxy-executable" : [STRUCT_REF, STRUCT_REF, I64, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [STRUCT_REF],
        CreateRuntimeProxy => "create-runtime-proxy" : [EQ, ARRAY_REF, EQ, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [STRUCT_REF],
        ReadLocalProxyIndex => "read-local-proxy-index" : [I32] -> [I32],
        ReadProxyInterfaces => "read-proxy-interfaces" : [STRUCT_REF, ARRAY_REF] -> [ARRAY_REF],
        RegisterSyntheticMethod => "register-synthetic-method" : [STRUCT_REF, EQ, Ref(RefType::FUNCREF)] -> [],
        RegisterHandleProxy => "register-handle-proxy" : [STRUCT_REF, STRUCT_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        RegisterReflectionObject => "register-reflection-object" : [STRUCT_REF, STRUCT_REF] -> [STRUCT_REF],
        RegisterProxyMethod => "register-proxy-method" : [STRUCT_REF, Ref(RefType::FUNCREF)] -> [],
        InvokeProxyDefault => "invoke-proxy-default" : [STRUCT_REF, STRUCT_REF, STRUCT_REF, STRUCT_REF, ARRAY_REF, NULLABLE_ARRAY, I32, Ref(RefType::FUNCREF)] -> [EQ, I32],
        CallProxyMethod => "call-proxy-method" : [STRUCT_REF, EQ, NULLABLE_ARRAY, STRUCT_REF, Ref(RefType::FUNCREF)] -> [I32, EQ],
        RegisterReflectionMetadata => "register-reflection-metadata" : [STRUCT_REF, STRUCT_REF, I64, Ref(RefType::FUNCREF)] -> [STRUCT_REF],
        ResolveMethodInvocation => "resolve-method-invocation" : [STRUCT_REF, STRUCT_REF] -> [EQ],
        ResolveConstructorInvocation => "resolve-constructor-invocation" : [STRUCT_REF, STRUCT_REF] -> [EQ],
        InvokeLinkedBuiltinMethod => "invoke-linked-builtin-method" : [STRUCT_REF, STRUCT_REF, EQ, NULLABLE_ARRAY, I32] -> [EQ],
        ResolveFieldStorage => "resolve-field-storage" : [STRUCT_REF, STRUCT_REF] -> [EQ],
        RegisterLinkedField => "register-linked-field" : [STRUCT_REF, STRUCT_REF, I64, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [STRUCT_REF],
        AccessLinkedBuiltinField => "access-linked-builtin-field" : [STRUCT_REF, EQ, I32, EQ] -> [EQ],
        ReadLinkedMethodMetadata => "read-linked-method-metadata" : [STRUCT_REF, STRUCT_REF, I32, EQ] -> [I32, I32, EQ],
        RegisteredClassAssignable => "registered-class-assignable" : [STRUCT_REF, STRUCT_REF] -> [I32],
        TransferredObjectAssignable => "transferred-object-assignable" : [EQ, STRUCT_REF] -> [I32],
        InternPrimitiveClass => "intern-primitive-class" : [STRUCT_REF] -> [STRUCT_REF],
        InternBuiltinClass => "intern-builtin-class" : [STRUCT_REF] -> [STRUCT_REF],
        CalendarBuilderNew => "calendar-builder-new" : [] -> [EXTERN_REF],
        CalendarBuilderSet => "calendar-builder-set" : [EXTERN_REF, I32, I64, NULLABLE_ARRAY] -> [I32],
        CalendarBuilderApply => "calendar-builder-apply" : [EXTERN_REF, EXTERN_REF, STRUCT_REF] -> [I32],
        CalendarNewZone => "calendar-new-zone" : [NULLABLE_STRUCT, EXTERN_REF, I32, I32, I64] -> [EXTERN_REF],
        CalendarCopyZone => "calendar-copy-zone" : [EXTERN_REF, EXTERN_REF] -> [EXTERN_REF],
        CalendarSetZone => "calendar-set-zone" : [EXTERN_REF, EXTERN_REF] -> [],
        CalendarCopy => "calendar-copy" : [EXTERN_REF] -> [EXTERN_REF],
        LegacyZoneIds => "legacy-zone-ids" : [I32, I32, I32, ARRAY_REF, ARRAY_REF, STRUCT_REF] -> [ARRAY_REF],
        SimpleZoneNew => "simple-zone-new" : [ARRAY_REF, I32] -> [EXTERN_REF],
        SimpleZoneRule => "simple-zone-rule" : [EXTERN_REF, I32, ARRAY_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        ZoneInfoText => "zone-info-text" : [EXTERN_REF, I32, ARRAY_REF] -> [ARRAY_REF],
        CalendarText => "calendar-text" : [EXTERN_REF, ARRAY_REF, ARRAY_REF] -> [ARRAY_REF],
        ScannerText => "scanner-text" : [ARRAY_REF, I32, I32, I32, STRUCT_REF, I32] -> [ARRAY_REF],
        SimpleZoneText => "simple-zone-text" : [EXTERN_REF, ARRAY_REF] -> [ARRAY_REF],
        LegacyZoneNew => "legacy-zone-new" : [ARRAY_REF, I32] -> [ARRAY_REF, EXTERN_REF],
        LegacyZoneCopy => "legacy-zone-copy" : [EXTERN_REF] -> [EXTERN_REF],
        LegacyZoneSetDefault => "legacy-zone-set-default" : [EXTERN, I32] -> [],
        LegacyZoneOp => "legacy-zone-op" : [EXTERN_REF, I32, I64] -> [I32],
        LegacyZoneId => "legacy-zone-id" : [EXTERN_REF, ARRAY_REF, I32] -> [ARRAY_REF],
        LegacyZoneCompare => "legacy-zone-compare" : [EXTERN_REF, EXTERN_REF, I32] -> [I32],
        LegacyZoneLocalOffset => "legacy-zone-local-offset" : [EXTERN_REF, I32, I32, I32, I32, I32, I32] -> [I32, I32],
        LegacyZoneDisplayName => "legacy-zone-display-name" : [STRUCT_REF, ARRAY_REF, I32, I32] -> [ARRAY_REF],
        LegacyZoneOffsetName => "legacy-zone-offset-name" : [ARRAY_REF, I32] -> [ARRAY_REF],
        CalendarCompare => "calendar-compare" : [EXTERN_REF, EXTERN_REF, I32] -> [I32, I32],
        ParseDeclaration => "parse-declaration" : [ARRAY_REF, I32] -> [EXTERN],
        DeclarationPart => "declaration-part" : [EXTERN_REF, I32, I32, ARRAY_REF] -> [I32, NULLABLE_ARRAY],
        SymbolicDescriptor => "symbolic-descriptor" : [ARRAY_REF, I32, I32, I32] -> [I32, NULLABLE_ARRAY],
        ComposeDescriptor => "compose-descriptor" : [ARRAY_REF, NULLABLE_ARRAY, NULLABLE_ARRAY, I32, I32, I32] -> [I32, NULLABLE_ARRAY],
        ClassFileParseOptions => "class-file-parse-options" : [ARRAY_REF, ARRAY_REF, I32] -> [EXTERN, NULLABLE_ARRAY],
        ClassFileFindEntry => "class-file-find-entry" : [EXTERN_REF, I32, ARRAY_REF] -> [I32],
        ClassFileLoadLocal => "class-file-load-local" : [NULLABLE_ARRAY, ARRAY_REF, I32, I32] -> [I32],
        ClassFileStoreLocal => "class-file-store-local" : [NULLABLE_ARRAY, I32, I32, ARRAY_REF] -> [ARRAY_REF],
        ClassFileFrameLocals => "class-file-frame-locals" : [NULLABLE_ARRAY, NULLABLE_ARRAY, I32, ARRAY_REF] -> [I32, ARRAY_REF],
        ClassFileNumber => "class-file-number" : [EXTERN_REF, I32, I32, I32] -> [I32],
        ClassFileText => "class-file-text" : [EXTERN_REF, I32, I32, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        CalendarNames => "calendar-names" : [EXTERN_REF, I32, I32, STRUCT_REF, I32, I32] -> [EXTERN, I32],
        CalendarNameEntry => "calendar-name-entry" : [EXTERN_REF, I32, ARRAY_REF] -> [NULLABLE_ARRAY, I32],
        CalendarSync => "calendar-sync" : [STRUCT_REF, EXTERN_REF, I32] -> [],
        CalendarOp => "calendar-op" : [EXTERN_REF, I32, I32, I64] -> [I64, I32],
        LocalDateOp => "local-date-op" : [I32, I32, I64, I64, I64] -> [I64, I32],
        DatesUntil => "dates-until" : [I64, I64, I64, I64, ARRAY_REF] -> [I64, NULLABLE_ARRAY],
        PeriodBetween => "period-between" : [I64, I64] -> [I32, I32, I32],
        LocalDateMessage => "local-date-message" : [I32, I32, I64, I64, I64, ARRAY_REF] -> [ARRAY_REF],
        MonthDayParse => "month-day-parse" : [ARRAY_REF] -> [I64, I32, NULLABLE_ARRAY, NULLABLE_ARRAY],
        MonthDayFormat => "month-day-format" : [I64, ARRAY_REF] -> [ARRAY_REF],
        StrictYearParse => "strict-year-parse" : [ARRAY_REF] -> [I64, I32, NULLABLE_ARRAY, NULLABLE_ARRAY],
        YearParse => "year-parse" : [ARRAY_REF] -> [I64, I32, NULLABLE_ARRAY, NULLABLE_ARRAY],
        YearFormat => "year-format" : [I64, ARRAY_REF] -> [ARRAY_REF],
        YearMonthParse => "year-month-parse" : [ARRAY_REF] -> [I64, I32, NULLABLE_ARRAY, NULLABLE_ARRAY],
        YearMonthFormat => "year-month-format" : [I64, ARRAY_REF] -> [ARRAY_REF],
        LocalDateParse => "local-date-parse" : [ARRAY_REF] -> [I64, I32, NULLABLE_ARRAY, NULLABLE_ARRAY],
        LocalDateFormat => "local-date-format" : [I64, ARRAY_REF] -> [ARRAY_REF],
        ZonedParse => "zoned-parse" : [ARRAY_REF, I32, I32] -> [I64, I32, I32, I32, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY],
        ZonedFormat => "zoned-format" : [ARRAY_REF, I32, I64, I32, I32, NULLABLE_ARRAY] -> [ARRAY_REF, I32],
        ZonedLocalized => "zoned-localized" : [STRUCT_REF, I32, I32] -> [EXTERN_REF],
        ZonedLocalizedPattern => "zoned-localized-pattern" : [ARRAY_REF, STRUCT_REF, I32, I32] -> [ARRAY_REF],
        ZonedResumeParse => "zoned-resume-parse" : [ARRAY_REF, EXTERN_REF, EXTERN_REF, I32, I64] -> [EXTERN, NULLABLE_ARRAY, I32, NULLABLE_ARRAY, NULLABLE_ARRAY],
        ZonedPatternDecimal => "zoned-pattern-decimal" : [EXTERN, I32, STRUCT_REF, I32, I32, I32, I32, I32] -> [EXTERN_REF],
        ZonedPatternLocale => "zoned-pattern-locale" : [EXTERN, STRUCT_REF] -> [EXTERN],
        ZonedPatternCompile => "zoned-pattern-compile" : [ARRAY_REF, STRUCT_REF, I32] -> [EXTERN, NULLABLE_ARRAY],
        ZonedPatternPreset => "zoned-pattern-preset" : [I32, STRUCT_REF, I32] -> [EXTERN_REF],
        ZonedPatternLayout => "zoned-pattern-layout-v1" : [I64, I64, I64, STRUCT_REF, I32] -> [EXTERN_REF],
        ZonedBuilderNew => "zoned-builder-new" : [] -> [EXTERN_REF],
        ZonedDescription => "zoned-description" : [ARRAY_REF, I32, EXTERN, EXTERN] -> [ARRAY_REF, I32, EXTERN],
        ZonedResolverFields => "zoned-resolver-fields" : [I32, EXTERN, STRUCT_REF, I32, I64] -> [EXTERN_REF],
        ZonedParsePosition => "zoned-parse-position" : [ARRAY_REF, I32, EXTERN, I32, NULLABLE_ARRAY, I32, STRUCT_REF, I32, I32, EXTERN, I64] -> [EXTERN, NULLABLE_ARRAY, I32, I32],
        ZonedBuilderDirective => "zoned-builder-directive" : [EXTERN_REF, I32, I32, I32, I32, I64, NULLABLE_ARRAY, NULLABLE_ARRAY, ARRAY_REF] -> [NULLABLE_ARRAY, I32],
        ZonedSkeleton => "zoned-skeleton" : [ARRAY_REF, STRUCT_REF, I32] -> [ARRAY_REF, I32],
        ZonedBuilderOptional => "zoned-builder-optional" : [EXTERN_REF, I32] -> [I32],
        ZonedBuilderCase => "zoned-builder-case" : [EXTERN_REF, I32] -> [],
        ZonedBuilderAppend => "zoned-builder-append" : [EXTERN_REF, ARRAY_REF, I32] -> [NULLABLE_ARRAY],
        ZonedBuilderCompose => "zoned-builder-compose" : [EXTERN_REF, EXTERN, I32, I32] -> [],
        ZonedLookupNew => "zoned-lookup-new" : [] -> [EXTERN_REF],
        ZonedLookupPut => "zoned-lookup-put" : [EXTERN_REF, I32, I64, NULLABLE_ARRAY] -> [],
        ZonedBuilderLookup => "zoned-builder-lookup" : [EXTERN_REF, I32, EXTERN_REF] -> [I32],
        ZonedBuilderNumber => "zoned-builder-number" : [EXTERN_REF, I32, I32, I32, I32, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        ZonedBuilderInstant => "zoned-builder-instant" : [EXTERN_REF, I32, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        ZonedParsedInfo => "zoned-parsed-info" : [EXTERN_REF, I32] -> [I32],
        ZonedBuilderOffset => "zoned-builder-offset" : [EXTERN_REF] -> [],
        ZonedBuilderFinish => "zoned-builder-finish" : [EXTERN_REF, STRUCT_REF, I32] -> [EXTERN_REF],
        ZonedPatternParse => "zoned-pattern-parse" : [ARRAY_REF, I32, EXTERN, I32, NULLABLE_ARRAY, I32, EXTERN, I64] -> [I64, I32, I32, I32, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, EXTERN],
        ZonedTemporalParse => "zoned-temporal-parse" : [ARRAY_REF, I32, EXTERN, I32, NULLABLE_ARRAY, I32] -> [EXTERN, NULLABLE_ARRAY, I32, NULLABLE_ARRAY, NULLABLE_ARRAY],
        ZonedTemporalFieldValue => "zoned-temporal-field-value" : [EXTERN_REF, I32, I32] -> [I64, I32],
        ZonedTemporalParts => "zoned-temporal-parts" : [EXTERN_REF] -> [I64, I32, I32, I32],
        ZonedField => "zoned-field" : [I32, I64, I32, I32] -> [I64],
        ZonedZone => "zoned-zone" : [ARRAY_REF, I32] -> [I32, I32, ARRAY_REF],
        ZonedOffsetAt => "zoned-offset-at" : [ARRAY_REF, I64] -> [I32],
        ZonedSeasonOffsets => "zoned-season-offsets" : [ARRAY_REF, I64] -> [I32, I32],
        ZonedLocalOffsets => "zoned-local-offsets" : [ARRAY_REF, I64] -> [I32, I32, I32],
        ZonedTransition => "zoned-transition" : [ARRAY_REF, I64, I32, I32] -> [I32, I64, I32, I32],
        ZonedRulesFixed => "zoned-rules-fixed" : [ARRAY_REF] -> [I32],
        LocalZoneOffset => "local-zone-offset" : [I64] -> [I32],
        ChronoOp => "chrono-op" : [I32, I32, I32, I64, I64, I64, I64, ARRAY_REF] -> [I64, I64, I64, I64, I32, NULLABLE_ARRAY],
        CharacterCase => "character-case" : [I32, I32, I32] -> [I32],
        ChangeStringCase => "change-string-case" : [ARRAY_REF, STRUCT_REF, I32, I32] -> [NULLABLE_ARRAY],
        StringTokenizerNew => "string-tokenizer-new" : [ARRAY_REF, NULLABLE_ARRAY, I32] -> [EXTERN_REF],
        ScannerSource => "scanner-source" : [ARRAY_REF] -> [EXTERN_REF],
        ScannerScan => "scanner-scan" : [EXTERN_REF, EXTERN, I32, I32] -> [I32, I32, I32],
        ScannerNumber => "scanner-number" : [ARRAY_REF, I32, I32, I32] -> [NULLABLE_ARRAY],
        StringTokenizerDelimiters => "string-tokenizer-delimiters" : [EXTERN_REF, NULLABLE_ARRAY] -> [],
        StringTokenizerScan => "string-tokenizer-scan" : [EXTERN_REF, I32] -> [I64],
        UuidGenerate => "uuid-generate" : [NULLABLE_ARRAY] -> [I64, I64],
        UuidParse => "uuid-parse" : [ARRAY_REF, I32] -> [I64, I64, I32, NULLABLE_ARRAY],
        UuidRender => "uuid-render" : [I64, I64, ARRAY_REF] -> [ARRAY_REF],
        ReplaceSequence => "replace-sequence" : [ARRAY_REF, ARRAY_REF, ARRAY_REF, I32] -> [NULLABLE_ARRAY, I32],
        CompareStringCase => "compare-string-case" : [ARRAY_REF, ARRAY_REF, I32, I32, I32, I32, I32] -> [I32],
        BreakScan => "break-scan" : [ARRAY_REF, STRUCT_REF, I32, I32, I32, I32, I32] -> [EXTERN_REF],
        BreakMove => "break-move" : [EXTERN_REF, I32, I32, I32] -> [I32, I32],
        BreakWindow => "break-window" : [ARRAY_REF, STRUCT_REF, I32, I32, I32, I32, I32, I32, I32, I32] -> [I32, I32, I32, I32],
        BreakChecksum => "break-checksum" : [EXTERN_REF] -> [I64],
        BreakDescription => "break-description" : [EXTERN_REF, ARRAY_REF] -> [ARRAY_REF],
        BreakEqual => "break-equal" : [EXTERN_REF, EXTERN_REF] -> [I32],
        JstlFormattingLocale => "jstl-formatting-locale" : [STRUCT_REF, STRUCT_REF, ARRAY_REF, NULLABLE_ARRAY, I32] -> [NULLABLE_STRUCT],
        TextFormatLocales => "text-format-locales" : [STRUCT_REF, STRUCT_REF, ARRAY_REF, ARRAY_REF, I32] -> [ARRAY_REF],
        SharedProviders => "shared-providers" : [I32] -> [STRUCT_REF],
        TextSpiEnabled => "text-spi-enabled" : [] -> [I32],
        TextSpiCandidates => "text-spi-candidates" : [STRUCT_REF, STRUCT_REF, ARRAY_REF, ARRAY_REF, I32, I32] -> [ARRAY_REF],
        TextSpiMerge => "text-spi-merge" : [ARRAY_REF, ARRAY_REF, STRUCT_REF, STRUCT_REF, ARRAY_REF] -> [ARRAY_REF],
        AvailableLocales => "available-locales" : [STRUCT_REF, STRUCT_REF, ARRAY_REF, ARRAY_REF, I32] -> [ARRAY_REF],
        BreakLocales => "break-locales" : [STRUCT_REF, STRUCT_REF, ARRAY_REF, ARRAY_REF, I32] -> [ARRAY_REF],
        ResourceIndex => "resource-index" : [I32, I32, I64, ARRAY_REF] -> [ARRAY_REF],
        ResourceBytes => "resource-bytes" : [I32, I32, I64, ARRAY_REF] -> [ARRAY_REF],
        ResourceCopy => "resource-copy" : [ARRAY_REF, I32, I32, I32, I64] -> [],
        ResourceWindow => "resource-window" : [ARRAY_REF, I32, I32, I64] -> [I32],
        ResourceZipOpen => "resource-zip-open" : [I64] -> [EXTERN, I32],
        ResourceZipOpenNested => "resource-zip-open-nested" : [I64] -> [EXTERN, I32],
        DirectoryListing => "directory-listing" : [ARRAY_REF, STRUCT_REF, I32] -> [ARRAY_REF],
        CollatorCompile => "collator-compile" : [ARRAY_REF, I32] -> [EXTERN, NULLABLE_ARRAY, I32],
        CollatorCompareWithRules => "collator-compare-with-rules" : [ARRAY_REF, ARRAY_REF, I32, I32, I32, I32, EXTERN] -> [I32],
        CollationKeyWithRules => "collation-key-with-rules" : [ARRAY_REF, I32, I32, I32, I32, EXTERN] -> [ARRAY_REF],
        CollationCursorWithRules => "collation-cursor-with-rules" : [ARRAY_REF, I32, I32, I32, I32, EXTERN] -> [EXTERN_REF],
        CollationMove => "collation-move" : [EXTERN_REF, I32, I32, I32, I32] -> [I32],
        CollatorProfile => "collator-profile" : [STRUCT_REF, I32] -> [I32, I32, I32],
        CollatorRules => "collator-rules" : [ARRAY_REF, I32, I32] -> [ARRAY_REF],
        CollatorHash => "collator-hash" : [I32, I32] -> [I32],
        CollationKey => "collation-key" : [ARRAY_REF, I32, I32, I32, I32] -> [ARRAY_REF],
        CollationKeyBytes => "collation-key-bytes" : [ARRAY_REF, ARRAY_REF] -> [ARRAY_REF],
        CollatorLocales => "collator-locales" : [STRUCT_REF, STRUCT_REF, ARRAY_REF, ARRAY_REF, I32] -> [ARRAY_REF],
        MessageCompile8 => "message-compile-8" : [ARRAY_REF, NULLABLE_STRUCT, EXTERN] -> [EXTERN, NULLABLE_ARRAY, I32],
        MessageCompile => "message-compile" : [ARRAY_REF, I32, NULLABLE_STRUCT] -> [EXTERN, NULLABLE_ARRAY, I32],
        DecimalFormatText => "decimal-format-text" : [EXTERN_REF, EXTERN_REF, I32, NULLABLE_ARRAY, ARRAY_REF] -> [EXTERN_REF, ARRAY_REF],
        DecimalFormatEqual => "decimal-format-equal" : [EXTERN, EXTERN] -> [I32],
        DecimalSymbolsMeta => "decimal-symbols-meta" : [EXTERN_REF, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        DecimalSymbolsCompare => "decimal-symbols-compare" : [EXTERN_REF, EXTERN] -> [I32],
        DecimalSymbolsNew => "decimal-symbols-new" : [STRUCT_REF, I32] -> [EXTERN_REF],
        DecimalSymbolsClone => "decimal-symbols-clone" : [EXTERN_REF] -> [EXTERN_REF],
        DecimalSymbolsChar => "decimal-symbols-char" : [EXTERN_REF, I32, I32] -> [I32],
        DecimalSymbolsText => "decimal-symbols-text" : [EXTERN_REF, I32, I32, NULLABLE_ARRAY, ARRAY_REF] -> [NULLABLE_ARRAY],
        CompactFormatCompile => "compact-format-compile" : [ARRAY_REF, ARRAY_REF, NULLABLE_ARRAY, I32] -> [EXTERN, NULLABLE_ARRAY],
        DecimalFormatCompile => "decimal-format-compile" : [ARRAY_REF, EXTERN_REF, I32] -> [EXTERN, NULLABLE_ARRAY],
        DecimalFormatParse => "decimal-format-parse" : [EXTERN_REF, EXTERN_REF, ARRAY_REF, I32, I32, I32, I32] -> [I64, I32, I32, EXTERN],
        DecimalFormatSetting => "decimal-format-setting" : [EXTERN, I32, I32, I32] -> [EXTERN_REF, I32],
        MessageCounts => "message-counts" : [EXTERN_REF] -> [I32, I32, I32, I32],
        MessageSlot => "message-slot" : [EXTERN_REF, I32] -> [I32],
        MessageDateState => "message-date-state" : [EXTERN_REF, I32, ARRAY_REF] -> [EXTERN_REF, ARRAY_REF, EXTERN_REF],
        MessageDefault => "message-default" : [EXTERN_REF, I32, ARRAY_REF, NULLABLE_STRUCT, I32] -> [I32, EXTERN, NULLABLE_ARRAY],
        MessageLiteralHash => "message-literal-hash" : [EXTERN_REF] -> [I32],
        MessageShapeEqual => "message-shape-equal" : [EXTERN_REF, EXTERN_REF] -> [I32],
        MessagePatternSlots => "message-pattern-slots" : [EXTERN_REF, ARRAY_REF, NULLABLE_ARRAY, NULLABLE_STRUCT, I32] -> [ARRAY_REF],
        DecimalPattern => "decimal-pattern" : [EXTERN_REF, ARRAY_REF] -> [ARRAY_REF],
        ChoiceFromArrays => "choice-from-arrays" : [ARRAY_REF, ARRAY_REF, I32] -> [EXTERN_REF],
        ChoiceCount => "choice-count" : [EXTERN_REF] -> [I32],
        ChoiceLimit => "choice-limit" : [EXTERN_REF, I32] -> [F64],
        ChoiceLabel => "choice-label" : [EXTERN_REF, I32, ARRAY_REF] -> [ARRAY_REF],
        ChoiceEqual => "choice-equal" : [EXTERN_REF, EXTERN_REF] -> [I32],
        ChoiceHash => "choice-hash" : [EXTERN_REF] -> [I32],
        ChoiceCompileChecked => "choice-compile-checked" : [ARRAY_REF, I32] -> [EXTERN, NULLABLE_ARRAY, I32],
        ChoiceRender => "choice-render" : [EXTERN_REF, ARRAY_REF, F64] -> [NULLABLE_ARRAY],
        ChoiceParse => "choice-parse" : [EXTERN_REF, ARRAY_REF, I32] -> [F64, I32],
        ChoicePattern => "choice-pattern" : [EXTERN_REF, ARRAY_REF] -> [ARRAY_REF],
        FormatRuns => "format-runs" : [] -> [EXTERN_REF],
        FormatArgument => "format-argument" : [EXTERN_REF, I32, I32, I32] -> [],
        FormatRange => "format-range" : [EXTERN_REF, I32, I32, I64] -> [I32, I32, I64, I32],
        MessageRenderAttributed => "message-render-attributed" : [EXTERN_REF, ARRAY_REF, I32, I32, I64, NULLABLE_STRUCT, I32, EXTERN_REF, I32] -> [NULLABLE_ARRAY],
        FormatMerge => "format-merge" : [EXTERN_REF, EXTERN_REF, I32] -> [],
        DecimalFields => "decimal-fields" : [EXTERN_REF, EXTERN_REF, ARRAY_REF, EXTERN, I64, I32, I32, EXTERN] -> [NULLABLE_ARRAY, I32, I32],
        DateFields => "date-fields" : [EXTERN_REF, ARRAY_REF, I64, I32, EXTERN_REF, EXTERN] -> [ARRAY_REF, I32, I32, NULLABLE_ARRAY],
        MessageStep => "message-step" : [EXTERN_REF, ARRAY_REF, I32] -> [I32, I32, NULLABLE_ARRAY],
        ListCustom => "list-custom" : [ARRAY_REF] -> [EXTERN],
        ListCreate => "list-create" : [STRUCT_REF, I32, I32] -> [EXTERN_REF],
        ListPattern => "list-pattern" : [EXTERN_REF, ARRAY_REF, I32] -> [ARRAY_REF],
        MessageList => "message-list" : [EXTERN_REF, ARRAY_REF, I32, I32] -> [ARRAY_REF],
        MessageTemporal => "message-temporal" : [EXTERN_REF, ARRAY_REF, I32, I64, I32, I32, NULLABLE_ARRAY, I32] -> [ARRAY_REF, I32],
        MessageRender => "message-render" : [EXTERN_REF, ARRAY_REF, I32, I32, I64, NULLABLE_STRUCT, I32] -> [NULLABLE_ARRAY],
        MessageParseRange => "message-parse-range" : [EXTERN_REF, NULLABLE_ARRAY, I32, STRUCT_REF, ARRAY_REF, STRUCT_REF, STRUCT_REF, STRUCT_REF, ARRAY_REF, NULLABLE_STRUCT, I32, NULLABLE_ARRAY, NULLABLE_ARRAY, I32] -> [NULLABLE_ARRAY, I32, I32, I32],
        MessageParse => "message-parse" : [EXTERN_REF, NULLABLE_ARRAY, I32, STRUCT_REF, ARRAY_REF, STRUCT_REF, STRUCT_REF, STRUCT_REF, ARRAY_REF, NULLABLE_STRUCT, I32] -> [NULLABLE_ARRAY, I32, I32],
        ServiceProviderNameError => "service-provider-name-error" : [ARRAY_REF, I32] -> [NULLABLE_ARRAY],
        IdentifierFlags => "identifier-flags" : [I32, I32] -> [I32],
        CharacterProperty => "character-property" : [I32, I32, I32, I32] -> [I32],
        CharacterName => "character-name" : [I32, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        CharacterCodePoint => "character-code-point" : [ARRAY_REF, I32] -> [I32],
        UnicodeBlockName => "unicode-block-name" : [ARRAY_REF, I32] -> [I32],
        UnicodeScriptName => "unicode-script-name" : [ARRAY_REF, I32] -> [I32],
        MathSin => "math-sin" : [F64] -> [F64],
        MathCos => "math-cos" : [F64] -> [F64],
        MathPow => "math-pow" : [F64, F64] -> [F64],
        MathAtan2 => "math-atan2" : [F64, F64] -> [F64],
        MathHypot => "math-hypot" : [F64, F64] -> [F64],
        MathScaleDouble => "math-scale-double" : [F64, I32] -> [F64],
        MathScaleFloat => "math-scale-float" : [F32, I32] -> [F32],
        MathRemainder => "math-remainder" : [F64, F64] -> [F64],
        StrictUnary => "strict-unary" : [F64, I32] -> [F64],
        StrictSin => "strict-sin" : [F64] -> [F64],
        StrictCos => "strict-cos" : [F64] -> [F64],
        StrictAtan2 => "strict-atan2" : [F64, F64] -> [F64],
        StrictHypot => "strict-hypot" : [F64, F64] -> [F64],
        StrictPow => "strict-pow" : [F64, F64] -> [F64],
        MathUnary => "math-unary" : [F64, I32] -> [F64],
        MathFmaDouble => "math-fma-double" : [F64, F64, F64] -> [F64],
        MathFmaFloat => "math-fma-float" : [F32, F32, F32] -> [F32],
        RandomInitialSeed => "random-initial-seed" : [I64] -> [I64],
        RandomGrid => "random-grid" : [F64, F64, I32, I32] -> [I32, I64, I64],
        RandomSample => "random-sample" : [I32, I64, I64, F64, I64] -> [I32, I64, I64, F64],
        RandomGaussianScale => "random-gaussian-scale" : [F64] -> [F64],
        FormatIntegerRadix => "format-integer-radix" : [I64, I32, I32, ARRAY_REF] -> [ARRAY_REF],
        SourceNameCheck => "source-name-check" : [ARRAY_REF, I32, I32, I32] -> [I32],
        ParseRuntimeVersion => "parse-runtime-version" : [ARRAY_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        CompareRuntimeVersions => "compare-runtime-versions" : [ARRAY_REF, ARRAY_REF, I32] -> [I32],
        ScanModulePath => "scan-module-path" : [ARRAY_REF, I32, I32] -> [EXTERN, I32, NULLABLE_ARRAY],
        PathModuleEntry => "path-module-entry" : [EXTERN_REF, I32, ARRAY_REF] -> [EXTERN_REF, EXTERN_REF, I32, ARRAY_REF, ARRAY_REF],
        PathModuleResource => "path-module-resource" : [EXTERN_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        PathModuleNames => "path-module-names" : [EXTERN_REF, ARRAY_REF, STRUCT_REF, ARRAY_REF] -> [ARRAY_REF],
        ReadModuleDescriptor => "read-module-descriptor" : [ARRAY_REF, ARRAY_REF, I32, I32] -> [EXTERN, I32, I32, ARRAY_REF],
        ModuleDescriptorText => "module-descriptor-text" : [EXTERN_REF, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        ModuleDescriptorNames => "module-descriptor-names" : [EXTERN_REF, I32, ARRAY_REF, STRUCT_REF, ARRAY_REF] -> [ARRAY_REF],
        ModuleDescriptorDirectives => "module-descriptor-directives" : [EXTERN_REF, I32, ARRAY_REF, STRUCT_REF, ARRAY_REF, STRUCT_REF] -> [ARRAY_REF],
        IsModuleVersion => "is-module-version" : [ARRAY_REF] -> [I32],
        HashModuleVersion => "hash-module-version" : [ARRAY_REF] -> [I32],
        CompareModuleVersions => "compare-module-versions" : [NULLABLE_ARRAY, NULLABLE_ARRAY] -> [I32],
        AccessFlagQuery => "access-flag-query" : [I32, I32, I32, I32, I32] -> [I32],
        CommandLineTokens => "command-line-tokens" : [ARRAY_REF, ARRAY_REF, STRUCT_REF] -> [NULLABLE_ARRAY],
        ReadCommandArguments => "read-command-arguments" : [ARRAY_REF, I32, ARRAY_REF, STRUCT_REF] -> [I32, NULLABLE_ARRAY],
        CommandLineTokenStep => "command-line-token-step" : [I32, I32] -> [I32, I32, I32],
        JavadocOption => "javadoc-option" : [ARRAY_REF, I32] -> [I32],
        RunJavadoc => "run-javadoc" : [ARRAY_REF, I32, ARRAY_REF] -> [I32, NULLABLE_ARRAY],
        JavadocTask => "javadoc-task" : [ARRAY_REF, ARRAY_REF, I32] -> [I32],
        JavaCompilerOption => "java-compiler-option" : [ARRAY_REF, I32] -> [I32],
        RunJavaCompiler => "run-java-compiler" : [ARRAY_REF, I32, ARRAY_REF] -> [I32, NULLABLE_ARRAY],
        JavaCompilationLevelError => "java-compilation-level-error" : [ARRAY_REF, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        ValidateJavaCompilationTask => "validate-java-compilation-task" : [ARRAY_REF, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        CompileJavaTaskWithEncoding => "compile-java-task-with-encoding" : [ARRAY_REF, ARRAY_REF, I32, I32, ARRAY_REF, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, EXTERN, NULLABLE_ARRAY] -> [I32, I64, I64, I64, I64, NULLABLE_ARRAY, EXTERN],
        JavaCompilationSourcePath => "java-compilation-source-path" : [EXTERN_REF, I32, ARRAY_REF] -> [ARRAY_REF],
        JavaCompilationOutputModule => "java-compilation-output-module" : [EXTERN_REF, I32, ARRAY_REF] -> [ARRAY_REF],
        JavaCompilationOutput => "java-compilation-output" : [EXTERN_REF, I32, ARRAY_REF, ARRAY_REF] -> [I32, NULLABLE_ARRAY, NULLABLE_ARRAY],
        ReadJavaCompilerFile => "read-java-compiler-file" : [ARRAY_REF, I32, ARRAY_REF] -> [I32, NULLABLE_ARRAY],
        SearchJavaCompilerFiles => "search-java-compiler-files" : [NULLABLE_ARRAY, ARRAY_REF, NULLABLE_ARRAY, I32, I32, I32, I32, EXTERN_REF] -> [I32, NULLABLE_ARRAY, EXTERN],
        SearchJavaCompilerFilesInModule => "search-java-compiler-files-in-module" : [NULLABLE_ARRAY, ARRAY_REF, NULLABLE_ARRAY, I32, I32, I32, I32, EXTERN_REF, NULLABLE_ARRAY] -> [I32, NULLABLE_ARRAY, EXTERN],
        JavaCompilerFileAt => "java-compiler-file-at" : [EXTERN_REF, I32, ARRAY_REF] -> [I32, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, EXTERN],
        ReadJavaCompilerArchiveMember => "read-java-compiler-archive-member" : [EXTERN_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        InferJavaCompilerBinaryName => "infer-java-compiler-binary-name" : [NULLABLE_ARRAY, ARRAY_REF, NULLABLE_ARRAY] -> [NULLABLE_ARRAY],
        JavaCompilerResolveServices => "java-compiler-resolve-services" : [ARRAY_REF, I32, ARRAY_REF, STRUCT_REF] -> [NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, I32],
        ExpandJavaCompilerClassPath => "expand-java-compiler-class-path" : [ARRAY_REF, I32, ARRAY_REF, STRUCT_REF] -> [ARRAY_REF],
        NewJavaCompilerArchiveCache => "new-java-compiler-archive-cache" : [] -> [EXTERN_REF],
        JavaCompilationTaskTarget => "java-compilation-task-target" : [ARRAY_REF, I32] -> [I32],
        NewJavaCompilerModuleTable => "new-java-compiler-module-table" : [] -> [EXTERN_REF],
        ResetJavaCompilerModules => "reset-java-compiler-modules" : [EXTERN_REF, ARRAY_REF] -> [],
        ConfigureJavaModuleSources => "configure-java-module-sources" : [EXTERN_REF, ARRAY_REF, ARRAY_REF, I32, ARRAY_REF, STRUCT_REF, STRUCT_REF] -> [I32, NULLABLE_ARRAY],
        ResolveJavaCompilerModules => "resolve-java-compiler-modules" : [EXTERN_REF, ARRAY_REF, I32, NULLABLE_ARRAY, I32, NULLABLE_ARRAY, NULLABLE_ARRAY, I32, ARRAY_REF, STRUCT_REF, STRUCT_REF] -> [I32, NULLABLE_ARRAY, NULLABLE_ARRAY],
        Utf8DecoderNew => "utf8-decoder-new" : [] -> [EXTERN_REF],
        Utf8DecoderPush => "utf8-decoder-push" : [EXTERN_REF, ARRAY_REF, I32] -> [],
        Utf8DecoderRead => "utf8-decoder-read" : [EXTERN_REF] -> [I32],
        TextDecoderNew => "text-decoder-new" : [NULLABLE_ARRAY] -> [EXTERN_REF],
        CharsetKindFor => "charset-kind-for" : [ARRAY_REF, I32] -> [I32],
        TextEncodeFor => "text-encode-for" : [ARRAY_REF, NULLABLE_ARRAY, ARRAY_REF, I32] -> [NULLABLE_ARRAY],
        StreamWriterFor => "stream-writer-for" : [NULLABLE_ARRAY, I32, I32] -> [EXTERN],
        CharsetContains => "charset-contains" : [ARRAY_REF, NULLABLE_ARRAY, I32, I32] -> [I32],
        CharsetEntry => "charset-entry" : [ARRAY_REF, I32, I32] -> [NULLABLE_ARRAY, I32, I32, I32],
        CharsetAliases => "charset-aliases" : [ARRAY_REF, I32, ARRAY_REF, STRUCT_REF] -> [ARRAY_REF],
        CharsetDecoderDecode => "charset-decoder-decode" : [ARRAY_REF, I32, I32, I32, ARRAY_REF, I32, I32] -> [NULLABLE_ARRAY, I32, I32, I32],
        CharsetDecoderStep => "charset-decoder-step" : [ARRAY_REF, I32, I32, I32, I32, I32, ARRAY_REF, I32, I32] -> [NULLABLE_ARRAY, I32, I32, I32, I32],
        CharsetEncoderStep => "charset-encoder-step" : [ARRAY_REF, I32, I32, I32, I32, I32, ARRAY_REF, I32, I32] -> [ARRAY_REF, I32, I32, I32, I32],
        CharsetEncoderLegalReplacement => "charset-encoder-legal-replacement" : [I32, ARRAY_REF] -> [I32],
        CharsetEncoderCanEncode => "charset-encoder-can-encode" : [I32, ARRAY_REF, I32, I32] -> [I32],
        InputReaderOpen => "input-reader-open" : [NULLABLE_ARRAY, ARRAY_REF] -> [EXTERN, NULLABLE_ARRAY],
        InputReaderPrepare => "input-reader-prepare" : [EXTERN_REF, ARRAY_REF] -> [I32],
        InputReaderFeed => "input-reader-feed" : [EXTERN_REF, ARRAY_REF, I32] -> [],
        InputReaderRead => "input-reader-read-chars" : [EXTERN_REF, ARRAY_REF, I32, I32, I32, I32, NULLABLE_ARRAY, I32] -> [I32, I32],
        InputReaderBuffered => "input-reader-buffered" : [EXTERN_REF] -> [I32],
        FormUrlDecode => "form-url-decode" : [NULLABLE_ARRAY, NULLABLE_ARRAY, I32, I32, ARRAY_REF] -> [I32, NULLABLE_ARRAY],
        FormUrlEncode => "form-url-encode" : [NULLABLE_ARRAY, NULLABLE_ARRAY, I32, I32, ARRAY_REF] -> [I32, NULLABLE_ARRAY],
        JstlUrl => "jstl-url" : [NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, I32] -> [I32, NULLABLE_ARRAY],
        StreamTokenizerNew => "stream-tokenizer-new" : [] -> [EXTERN_REF],
        StreamTokenizerSet => "stream-tokenizer-set" : [EXTERN_REF, I32, I32, I32] -> [],
        StreamTokenizerNext => "stream-tokenizer-next" : [EXTERN_REF, I32, I32, I32, ARRAY_REF] -> [I32, I32, F64, NULLABLE_ARRAY],
        StreamTokenizerInfo => "stream-tokenizer-info" : [EXTERN_REF, I32] -> [I32, I32],
        TextDecoderLine => "text-decoder-line" : [EXTERN_REF, ARRAY_REF] -> [I32, NULLABLE_ARRAY],
        TextDecoderDiscardLine => "text-decoder-discard-line" : [EXTERN_REF] -> [],
        ElDeclaredStatic => "el-declared-static" : [STRUCT_REF, ARRAY_REF, I32] -> [I32],
        RestConfiguration => "rest-configuration" : [NULLABLE_ARRAY, I32, I32] -> [NULLABLE_ARRAY],
        ElConfiguration => "el-configuration" : [NULLABLE_ARRAY, I32] -> [I32, NULLABLE_ARRAY],
        LoggingConfiguration => "logging-configuration" : [NULLABLE_ARRAY, NULLABLE_ARRAY, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        FilePathText => "file-path-text" : [ARRAY_REF, NULLABLE_ARRAY, I32] -> [NULLABLE_ARRAY],
        CompareFilePaths => "compare-file-paths" : [ARRAY_REF, ARRAY_REF] -> [I32],
        CredentialPermissionOpen => "credential-permission-open" : [ARRAY_REF] -> [EXTERN, I32],
        CredentialPermissionPart => "credential-permission-part" : [EXTERN_REF, I32, ARRAY_REF] -> [ARRAY_REF],
        CredentialPermissionImplies => "credential-permission-implies" : [EXTERN_REF, EXTERN_REF, I32] -> [I32],
        DocFlavorText => "doc-flavor-text" : [ARRAY_REF, ARRAY_REF, I32] -> [NULLABLE_ARRAY],
        JndiLdap => "jndi-ldap" : [EXTERN, EXTERN, I32, I32, ARRAY_REF, ARRAY_REF, ARRAY_REF] -> [EXTERN, I32, ARRAY_REF],
        IppPrinter => "ipp-printer" : [ARRAY_REF] -> [NULLABLE_ARRAY],
        IppSubmit => "ipp-submit" : [ARRAY_REF, ARRAY_REF, ARRAY_REF, I32] -> [I32],
        MidiHeader => "midi-header" : [ARRAY_REF] -> [I32, I32, I32, I32, I32],
        MidiTrack => "midi-track" : [ARRAY_REF, I32] -> [I32, I32],
        MidiPacket => "midi-packet" : [ARRAY_REF, I32, I32, I32] -> [I32, I32, I32, I32, NULLABLE_ARRAY],
        SampledInspect => "sampled-inspect" : [ARRAY_REF] -> [I32, I32, I32, I32, I32, I32, I32, I32],
        SampledEncode => "sampled-encode" : [ARRAY_REF, I32, I32, I32, I32, I32, I32] -> [NULLABLE_ARRAY],
        SampledConvert => "sampled-convert" : [ARRAY_REF, I32, I32, I32, I32, I32, ARRAY_REF, I32, I32] -> [I32],
        SampledResample => "sampled-resample" : [ARRAY_REF, I32, I32, I32, I32, F32, F32, I32, ARRAY_REF, I32, I32] -> [I32, F32],
        JndiName => "jndi-name" : [EXTERN, EXTERN, I32, I32, ARRAY_REF, ARRAY_REF] -> [EXTERN, I32, ARRAY_REF],
        UrlPermissionOpen => "url-permission-open" : [ARRAY_REF, ARRAY_REF] -> [EXTERN, ARRAY_REF, ARRAY_REF, I32],
        SocketPermissionOpen => "socket-permission-open" : [ARRAY_REF, ARRAY_REF] -> [EXTERN, ARRAY_REF, ARRAY_REF, I32],
        UrlPermissionImplies => "url-permission-implies" : [EXTERN_REF, EXTERN_REF, I32] -> [I32],
        SocketPermissionImplies => "socket-permission-implies" : [EXTERN_REF, EXTERN_REF, I32] -> [I32],
        PropertyPermissionActions => "property-permission-actions" : [ARRAY_REF] -> [I32],
        FilePermissionActions => "file-permission-actions" : [ARRAY_REF, I32] -> [I32],
        FilePermissionPath => "file-permission-path" : [ARRAY_REF, I32] -> [I32, I32, ARRAY_REF],
        FilePermissionContains => "file-permission-contains" : [ARRAY_REF, I32, ARRAY_REF, I32] -> [I32],
        FileAttribute => "file-attribute" : [ARRAY_REF, I32, I32] -> [I64],
        FileMutation => "file-mutation" : [ARRAY_REF, NULLABLE_ARRAY, I64, I32, I32] -> [I32],
        RegisterFileDeletion => "register-file-deletion" : [ARRAY_REF, I32] -> [I32],
        DeleteFilesOnExit => "delete-files-on-exit" : [] -> [],
        FileList => "file-list" : [ARRAY_REF, I32, ARRAY_REF, STRUCT_REF] -> [NULLABLE_ARRAY],
        NioPathNew => "nio-path-new" : [ARRAY_REF, NULLABLE_ARRAY] -> [I32, ARRAY_REF],
        NioPathText => "nio-path-text" : [ARRAY_REF, NULLABLE_ARRAY, I32, I32, I32] -> [NULLABLE_ARRAY],
        NioFileTest => "nio-file-test" : [ARRAY_REF, I32, I32] -> [I32],
        NioCheckAccess => "nio-check-access" : [ARRAY_REF, I32] -> [I32],
        DirectoryCreate => "directory-create" : [ARRAY_REF, I32] -> [I32],
        PathDelete => "path-delete" : [ARRAY_REF] -> [I32],
        PathReal => "path-real" : [ARRAY_REF, I32, I32] -> [I32, ARRAY_REF],
        FileTimeConvert => "file-time-convert" : [I64, I32, I32, I32] -> [I64],
        FileTimeInstant => "file-time-instant" : [I64, I32, I32] -> [I64, I32],
        FileTimeCompare => "file-time-compare" : [I64, I32, I32, I64, I32, I32] -> [I32],
        FileTimeString => "file-time-string" : [ARRAY_REF, I64, I32, I32, I32] -> [ARRAY_REF],
        FileBasicOpen => "file-basic-open" : [ARRAY_REF, I32, I32] -> [EXTERN, I32],
        FileBasicNumber => "file-basic-number" : [EXTERN_REF, I32] -> [I64],
        FileBasicTime => "file-basic-time" : [EXTERN_REF, I32] -> [I64, I32, I32],
        FileBasicPrincipal => "file-basic-principal" : [EXTERN_REF, ARRAY_REF, I32, I32] -> [ARRAY_REF, I32],
        FileBasicSetTimes => "file-basic-set-times" : [ARRAY_REF, I32, I32, I32, I64, I64] -> [I32],
        FileOwnerGet => "file-owner-get" : [ARRAY_REF, I32, I32] -> [ARRAY_REF, I32, I32],
        FilePrincipalSet => "file-principal-set" : [ARRAY_REF, I32, I32, I32] -> [I32],
        FilePrincipalLookup => "file-principal-lookup" : [ARRAY_REF, I32, I32] -> [I32, I32],
        FileStoreOpen => "file-store-open" : [ARRAY_REF, I32] -> [EXTERN, I32],
        FileStoreNext => "file-store-next" : [ARRAY_REF, I32, I32] -> [EXTERN, NULLABLE_ARRAY, I32],
        FileStoreText => "file-store-text" : [EXTERN_REF, ARRAY_REF, I32] -> [ARRAY_REF],
        FileStoreValue => "file-store-value" : [EXTERN_REF, I32] -> [I64],
        FileStoreSpace => "file-store-space" : [EXTERN_REF, I32] -> [I64, I32],
        FileAttributeValue => "file-attribute-value" : [ARRAY_REF, I32, I32, I32] -> [I32],
        WatchCreate => "watch-create" : [] -> [EXTERN],
        WatchRegister => "watch-register" : [EXTERN_REF, ARRAY_REF, I32] -> [I32],
        WatchAction => "watch-action" : [EXTERN_REF, I32, I32] -> [I32],
        WatchNext => "watch-next" : [EXTERN_REF, I32, ARRAY_REF] -> [I32, I32, NULLABLE_ARRAY],
        FileUserOpen => "file-user-open" : [ARRAY_REF, ARRAY_REF, I32] -> [EXTERN, I32],
        FileUserNext => "file-user-next" : [EXTERN_REF, ARRAY_REF, NULLABLE_ARRAY] -> [NULLABLE_ARRAY, NULLABLE_ARRAY, I32],
        FileUserWrite => "file-user-write" : [ARRAY_REF, ARRAY_REF, I32, ARRAY_REF] -> [I32],
        FileUserValue => "file-user-value" : [ARRAY_REF, ARRAY_REF, I32, I32, ARRAY_REF] -> [NULLABLE_ARRAY, I32, I32],
        NioOutputOpen => "nio-output-open" : [ARRAY_REF, I32] -> [EXTERN, I32, NULLABLE_ARRAY],
        NioChannelTransferBuffer => "nio-channel-transfer-buffer" : [EXTERN_REF, EQ, I32, I32, I64, I32] -> [I32],
        NioChannelTransferRange => "nio-channel-transfer-range" : [EXTERN_REF, EXTERN_REF, I64, I64, I32] -> [I64],
        NioChannelState => "nio-channel-state" : [EXTERN_REF, I32, I64] -> [I64],
        DatagramOpen => "datagram-open" : [I32] -> [I32],
        DatagramControl => "datagram-control" : [I32, I32, I32, I32] -> [I32],
        DatagramEndpoint => "datagram-endpoint" : [I32, I32, NULLABLE_ARRAY, I32] -> [I32],
        DatagramLocal => "datagram-local" : [I32, ARRAY_REF] -> [ARRAY_REF, I32],
        DatagramTransfer => "datagram-transfer" : [I32, ARRAY_REF, I32, I32, NULLABLE_ARRAY, I32, I32] -> [I32, NULLABLE_ARRAY, I32],
        NioSocketInherited => "nio-socket-inherited" : [] -> [I32, I32],
        NioSocketOpenForOptions => "nio-socket-open-for-options" : [I32] -> [I32],
        NioSocketOption => "nio-socket-option" : [I32, I32, I32, I32] -> [I64],
        NioSocketOpenFamily => "nio-socket-open-family" : [I32] -> [I32],
        NioSocketAddress => "nio-socket-address" : [I32, I32, NULLABLE_ARRAY, I32] -> [I32],
        NioSocketControl => "nio-socket-control" : [I32, I32, I32] -> [I32],
        NioSocketTransfer => "nio-socket-transfer" : [I32, EQ, I32, I32, I32] -> [I32],
        NioSocketEndpoint => "nio-socket-endpoint" : [I32, ARRAY_REF] -> [I32, NULLABLE_ARRAY],
        NioSocketPeer => "nio-socket-peer" : [I32, ARRAY_REF] -> [I32, NULLABLE_ARRAY],
        NioSelectorReady => "nio-selector-ready" : [I32, I32] -> [I32],
        NioStandardChannel => "nio-standard-channel" : [I32] -> [EXTERN_REF],
        NioChannelEmpty => "nio-channel-empty" : [] -> [EXTERN_REF],
        NioChannelLock => "nio-channel-lock" : [EXTERN_REF, I64, I64, I32] -> [I64],
        NioChannelLockState => "nio-channel-lock-state" : [EXTERN_REF, I64, I32] -> [I32],
        NioChannelMap => "nio-channel-map" : [EXTERN_REF, I32, I64, I64] -> [EXTERN, I32, I32],
        NioMappedBits => "nio-mapped-bits" : [EXTERN_REF, I32, I32, I32, I32, I64] -> [I64, I32],
        NioMappedCopy => "nio-mapped-copy" : [EQ, I32, EQ, I32, I32] -> [I32],
        NioMappedControl => "nio-mapped-control" : [EXTERN_REF, I32, I32, I32] -> [I32],
        NioAsyncFileSubmitBuffer => "nio-async-file-submit-buffer" : [EXTERN_REF, EQ, I32, I32, I64, I32, I32] -> [EXTERN_REF],
        NioAsyncFilePollBuffer => "nio-async-file-poll-buffer" : [EXTERN_REF, EQ, I32] -> [I32, I32],
        NioAsyncFileCancel => "nio-async-file-cancel" : [EXTERN_REF] -> [I32],
        NioAsyncLockSubmit => "nio-async-lock-submit" : [EXTERN_REF, I64] -> [EXTERN_REF],
        NioOutputWrite => "nio-output-write" : [EXTERN_REF, NULLABLE_ARRAY, I32, I32] -> [I32],
        NioOutputClose => "nio-output-close" : [EXTERN_REF] -> [],
        NioPathNumber => "nio-path-number" : [ARRAY_REF, NULLABLE_ARRAY, I32] -> [I32],
        NioSchemeLowercase => "nio-scheme-lowercase" : [ARRAY_REF] -> [ARRAY_REF],
        NioMatcherCreate => "nio-matcher-create" : [ARRAY_REF, I32] -> [I32, EXTERN, NULLABLE_ARRAY, NULLABLE_ARRAY, I32],
        NioMatcherMatches => "nio-matcher-matches" : [EXTERN_REF, ARRAY_REF] -> [I32],
        RmiEndpoint => "rmi-endpoint" : [ARRAY_REF] -> [I32, I32, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY],
        RmiRegistryList => "rmi-registry-list" : [ARRAY_REF, I32, EXTERN, ARRAY_REF, STRUCT_REF] -> [I32, NULLABLE_ARRAY],
        RmiListenWritable => "rmi-listen-writable" : [I32] -> [I32],
        RmiStop => "rmi-stop" : [I32] -> [],
        RmiRegistryCall => "rmi-registry-call" : [ARRAY_REF, I32, EXTERN, I32, ARRAY_REF, NULLABLE_ARRAY, I32] -> [I32, NULLABLE_ARRAY, I32],
        RmiRegistryBind => "rmi-registry-bind" : [ARRAY_REF, I32, EXTERN, I32, ARRAY_REF] -> [I32],
        RmiLookup => "rmi-lookup" : [ARRAY_REF, I32, EXTERN, ARRAY_REF, ARRAY_REF, STRUCT_REF, ARRAY_REF] -> [I32, NULLABLE_ARRAY, I32, NULLABLE_ARRAY, NULLABLE_ARRAY, I32],
        RmiInvokeTracked => "rmi-invoke-tracked" : [ARRAY_REF, I64, EXTERN, ARRAY_REF] -> [I32, NULLABLE_ARRAY, NULLABLE_ARRAY],
        RmiDgcAck => "rmi-dgc-ack" : [ARRAY_REF, EXTERN, ARRAY_REF] -> [],
        RmiRegistryAck => "rmi-registry-ack" : [ARRAY_REF, I32, EXTERN, ARRAY_REF] -> [],
        RmiDgcRegister => "rmi-dgc-register" : [ARRAY_REF] -> [EXTERN],
        RmiDgcTls => "rmi-dgc-tls" : [ARRAY_REF, EXTERN] -> [EXTERN],
        RmiDgcStream => "rmi-dgc-stream" : [ARRAY_REF, EXTERN] -> [EXTERN],
        RmiDgcActive => "rmi-dgc-active" : [EXTERN] -> [I32],
        RmiRefParts => "rmi-ref-parts" : [ARRAY_REF, ARRAY_REF] -> [ARRAY_REF, I32],
        RmiRefToken => "rmi-ref-token" : [ARRAY_REF, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        RestRegister => "rest-register" : [EXTERN, ARRAY_REF, I32] -> [EXTERN],
        RestRegisterMedia => "rest-register-media" : [EXTERN, ARRAY_REF, I32, NULLABLE_ARRAY, NULLABLE_ARRAY] -> [EXTERN],
        RestRequest => "rest-request" : [EXTERN_REF, ARRAY_REF, I32, EXTERN] -> [EXTERN, NULLABLE_ARRAY],
        RestPreconditions => "rest-preconditions" : [ARRAY_REF, I32, I64] -> [I32],
        RestSelectVariant => "rest-select-variant" : [EXTERN_REF, ARRAY_REF] -> [I32],
        RestArgument => "rest-argument" : [EXTERN_REF, I32, ARRAY_REF, ARRAY_REF] -> [I32, NULLABLE_ARRAY],
        RestMatch => "rest-match" : [EXTERN_REF, EXTERN, ARRAY_REF] -> [NULLABLE_ARRAY],
        RestRebind => "rest-rebind" : [EXTERN_REF, EXTERN, ARRAY_REF, ARRAY_REF, NULLABLE_ARRAY, I32] -> [I32],
        RestHeader => "rest-header" : [EXTERN_REF, ARRAY_REF, ARRAY_REF] -> [I32],
        RestReceive => "rest-receive" : [EXTERN_REF, ARRAY_REF] -> [EXTERN, NULLABLE_ARRAY],
        RestReply => "rest-reply" : [EXTERN_REF, I32, ARRAY_REF] -> [],
        RestUriTransform => "rest-uri-transform" : [EXTERN, I32, ARRAY_REF, I32, ARRAY_REF] -> [EXTERN, NULLABLE_ARRAY, I32],
        UriCheckVersioned => "uri-check-versioned" : [ARRAY_REF, I32] -> [I32, NULLABLE_ARRAY],
        UriCheckServer => "uri-check-server" : [ARRAY_REF] -> [I32, NULLABLE_ARRAY],
        UriAuthorityParts => "uri-authority-parts" : [NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, I32, ARRAY_REF] -> [ARRAY_REF, I32, NULLABLE_ARRAY],
        UriServerParts => "uri-server-parts" : [NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, I32, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, I32, ARRAY_REF] -> [ARRAY_REF, I32, NULLABLE_ARRAY],
        UriSpecificParts => "uri-specific-parts" : [NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, I32, ARRAY_REF] -> [ARRAY_REF, I32, NULLABLE_ARRAY],
        UriComponent => "uri-component" : [ARRAY_REF, I32, I32] -> [NULLABLE_ARRAY],
        UriPort => "uri-port" : [ARRAY_REF] -> [I32],
        UriTransform => "uri-transform" : [ARRAY_REF, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, I32, ARRAY_REF] -> [I32, NULLABLE_ARRAY, NULLABLE_ARRAY],
        UriRelativize => "uri-relativize" : [ARRAY_REF, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, I32, ARRAY_REF] -> [I32, NULLABLE_ARRAY, NULLABLE_ARRAY],
        UriCompare => "uri-compare" : [ARRAY_REF, NULLABLE_ARRAY, ARRAY_REF, NULLABLE_ARRAY, I32] -> [I32],
        UriDerivedComponent => "uri-derived-component" : [ARRAY_REF, I32, I32] -> [NULLABLE_ARRAY],
        UriDerivedPort => "uri-derived-port" : [ARRAY_REF] -> [I32],
        UriDerivedValue => "uri-derived-value" : [ARRAY_REF, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY] -> [I32],
        FileUriPath => "file-uri-path" : [ARRAY_REF, I32] -> [I32, ARRAY_REF],
        SecurityProviderOrder => "security-provider-order" : [I32] -> [I32, I32],
        ArchiveSignerFilter => "archive-signer-filter" : [ARRAY_REF, ARRAY_REF, I32] -> [NULLABLE_ARRAY, I32],
        SecurityPropertyChanged => "security-property-changed" : [ARRAY_REF, ARRAY_REF] -> [],
        SecurityProperty => "security-property" : [ARRAY_REF, I32, I32] -> [I32, NULLABLE_ARRAY],
        SystemProperty => "system-property" : [ARRAY_REF, I32] -> [NULLABLE_ARRAY],
        StartupProperty => "startup-property" : [ARRAY_REF] -> [NULLABLE_ARRAY],
        JaxpAccessDefaults => "jaxp-access-defaults" : [I32, NULLABLE_ARRAY, ARRAY_REF] -> [I32, NULLABLE_ARRAY, NULLABLE_ARRAY],
        JaxpSchemaDefaults => "jaxp-schema-defaults" : [I32, NULLABLE_ARRAY, ARRAY_REF] -> [I32, NULLABLE_ARRAY, NULLABLE_ARRAY],
        #[cfg(feature = "native-access")]
        NativeWarning => "native-warning" : [ARRAY_REF, ARRAY_REF, ARRAY_REF] -> [I32],
        #[cfg(feature = "native-access")]
        NativeOpen => "native-open" : [ARRAY_REF] -> [I32],
        #[cfg(feature = "native-access")]
        NativeLoader => "native-loader" : [STRUCT_REF] -> [I32],
        #[cfg(feature = "native-access")]
        NativeClose => "native-close" : [I32] -> [],
        #[cfg(feature = "native-access")]
        NativeFind => "native-find" : [I32, ARRAY_REF] -> [I64],
        #[cfg(feature = "native-access")]
        NativeDowncall => "native-downcall" : [I64, ARRAY_REF, ARRAY_REF, I32, I32] -> [I64, I32, I32],
        #[cfg(feature = "native-access")]
        NativeInvoke => "native-invoke" : [I64, ARRAY_REF, ARRAY_REF, I32, I32] -> [I64, I32],
        NativeLibrary => "native-library" : [ARRAY_REF, I32, I32, I32] -> [I32, ARRAY_REF],
        SystemLineSeparator => "system-line-separator" : [ARRAY_REF] -> [ARRAY_REF],
        SetSystemProperty => "set-system-property" : [ARRAY_REF, NULLABLE_ARRAY, I32] -> [NULLABLE_ARRAY],
        SystemPropertiesMap => "system-properties-map" : [I32, EQ] -> [EQ],
        SystemPropertiesSnapshot => "system-properties-snapshot" : [ARRAY_REF, ARRAY_REF, STRUCT_REF, I32] -> [ARRAY_REF],
        SystemEnvironment => "system-environment" : [ARRAY_REF] -> [NULLABLE_ARRAY],
        SystemEnvironmentPresent => "system-environment-present" : [ARRAY_REF] -> [NULLABLE_ARRAY],
        SystemEnvironmentSnapshot => "system-environment-snapshot" : [ARRAY_REF, ARRAY_REF, STRUCT_REF] -> [ARRAY_REF],
        LocaleInitialize => "locale-initialize" : [STRUCT_REF, STRUCT_REF, ARRAY_REF, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, I32, I32] -> [],
        LocaleText => "locale-text" : [STRUCT_REF, ARRAY_REF] -> [ARRAY_REF],
        LocaleLanguageTag => "locale-language-tag" : [STRUCT_REF, ARRAY_REF] -> [ARRAY_REF],
        LocaleParseLanguageTag => "locale-parse-language-tag" : [STRUCT_REF, STRUCT_REF, ARRAY_REF, I32] -> [],
        LocaleCaseFold => "locale-case-fold" : [ARRAY_REF] -> [ARRAY_REF, I32],
        LocaleBuilderNew => "locale-builder-new" : [] -> [EXTERN_REF],
        LocaleBuilderUpdate => "locale-builder-update" : [EXTERN_REF, I32, I32, NULLABLE_STRUCT, NULLABLE_STRUCT, ARRAY_REF] -> [NULLABLE_ARRAY, I32],
        LocaleBuilderBuild => "locale-builder-build" : [EXTERN_REF, STRUCT_REF, STRUCT_REF, ARRAY_REF, I32] -> [],
        LocaleTimeZone => "locale-time-zone" : [STRUCT_REF, ARRAY_REF, I32] -> [NULLABLE_ARRAY],
        LocaleExtensionValue => "locale-extension-value" : [STRUCT_REF, ARRAY_REF, I32] -> [NULLABLE_ARRAY, I32],
        LocaleExtensionKeys => "locale-extension-keys" : [STRUCT_REF] -> [I32],
        LocaleExtensionKeyMask => "locale-extension-key-mask" : [STRUCT_REF] -> [I64],
        LocaleUnicodeNames => "locale-unicode-names" : [STRUCT_REF, I32, ARRAY_REF, ARRAY_REF, STRUCT_REF] -> [ARRAY_REF],
        LocaleRangeNew => "locale-range-new" : [ARRAY_REF, F64, I32] -> [ARRAY_REF, I32],
        LocaleRangeParse => "locale-range-parse" : [ARRAY_REF, STRUCT_REF, STRUCT_REF, ARRAY_REF, I32] -> [ARRAY_REF, NULLABLE_ARRAY],
        LocaleRangeKeys => "locale-range-keys" : [ARRAY_REF, ARRAY_REF, ARRAY_REF] -> [],
        LocaleMatch => "locale-match" : [ARRAY_REF, ARRAY_REF, I32, I32, NULLABLE_STRUCT, STRUCT_REF, ARRAY_REF, ARRAY_REF] -> [ARRAY_REF, NULLABLE_ARRAY],
        LocaleIsoCodes => "locale-iso-codes" : [I32, I32, ARRAY_REF, ARRAY_REF, STRUCT_REF] -> [ARRAY_REF],
        LocaleIsoThree => "locale-iso-three" : [ARRAY_REF, I32, I32] -> [NULLABLE_ARRAY],
        LocaleDisplayNamePart => "locale-display-name-part" : [STRUCT_REF, STRUCT_REF, ARRAY_REF, I32, I32] -> [ARRAY_REF],
        CurrencyCodeInfo => "currency-code-info" : [ARRAY_REF, I32] -> [I32, I32, NULLABLE_ARRAY],
        CurrencyRegion => "currency-region" : [STRUCT_REF, ARRAY_REF, I32] -> [I32, NULLABLE_ARRAY],
        LocaleWeek => "locale-week" : [STRUCT_REF, I32] -> [I32, I32],
        WeekYearDays => "week-year-days" : [I32; 6] -> [I64],
        WeekProviderOp => "week-provider-op" : [I32; 9] -> [I64, I64, I32],
        WeekFieldOp => "week-field-op" : [I32, I32, I64, I32, I32, I64] -> [I64, I64],
        CurrencyText => "currency-text" : [ARRAY_REF, STRUCT_REF, I32, I32] -> [ARRAY_REF],
        CurrencyCodes => "currency-codes" : [ARRAY_REF, I32] -> [ARRAY_REF],
        LocaleHash => "locale-hash" : [STRUCT_REF, I32] -> [I32],
        BundleAccessError => "bundle-access-error" : [ARRAY_REF, I32] -> [NULLABLE_ARRAY],
        BundleName => "bundle-name" : [ARRAY_REF, STRUCT_REF] -> [ARRAY_REF],
        AlternateBundleName => "alternate-bundle-name" : [ARRAY_REF, ARRAY_REF, STRUCT_REF] -> [NULLABLE_ARRAY],
        BundleCandidates8 => "bundle-candidates-8" : [ARRAY_REF, STRUCT_REF, STRUCT_REF, ARRAY_REF] -> [ARRAY_REF],
        BundleCandidates => "bundle-candidates" : [ARRAY_REF, STRUCT_REF, STRUCT_REF, ARRAY_REF] -> [ARRAY_REF],
        InitializePropertyBundle => "initialize-property-bundle" : [] -> [],
        PropertyBundleEntries => "property-bundle-entries" : [EXTERN_REF, ARRAY_REF, STRUCT_REF, ARRAY_REF, I32, I32] -> [I32, NULLABLE_ARRAY],
        PackedBundleEntries => "packed-bundle-entries" : [ARRAY_REF, ARRAY_REF, STRUCT_REF, ARRAY_REF] -> [ARRAY_REF],
        ParseSerialFilter => "parse-serial-filter" : [STRUCT_REF, I32] -> [EXTERN, NULLABLE_STRUCT, I32],
        CheckSerialFilter => "check-serial-filter" : [EXTERN_REF, NULLABLE_STRUCT, NULLABLE_STRUCT, I64, I64, I64, I64] -> [I32],
        PropertyLookup => "property-lookup" : [ARRAY_REF, STRUCT_REF] -> [NULLABLE_STRUCT],
        PropertyLoadChunk => "property-load-chunk" : [EXTERN, ARRAY_REF, I32, ARRAY_REF, STRUCT_REF, ARRAY_REF, I32, I32] -> [EXTERN_REF, ARRAY_REF, I32],
        PropertyStoreText => "property-store-text" : [ARRAY_REF, ARRAY_REF, I32, I32] -> [ARRAY_REF],
        PreferencesEpoch => "preferences-epoch" : [] -> [I32],
        PreferencesRead => "preferences-read" : [STRUCT_REF, I32, I32, STRUCT_REF, ARRAY_REF, ARRAY_REF] -> [ARRAY_REF, I32],
        PreferencesChange => "preferences-change" : [STRUCT_REF, I32, NULLABLE_STRUCT, NULLABLE_STRUCT] -> [I32],
        PreferencesXmlLoad => "preferences-xml-load" : [STRUCT_REF, Ref(RefType::FUNCREF), ARRAY_REF, STRUCT_REF, ARRAY_REF, ARRAY_REF, I32] -> [ARRAY_REF, EQ, NULLABLE_ARRAY, I32],
        PreferencesXmlStore => "preferences-xml-store" : [ARRAY_REF, I32, ARRAY_REF] -> [ARRAY_REF],
        RowSetXmlStore => "rowset-xml-store" : [ARRAY_REF, I32, ARRAY_REF, I32] -> [NULLABLE_ARRAY],
        RowSetXmlLoad => "rowset-xml-load" : [EXTERN_REF, I32, ARRAY_REF, STRUCT_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        PropertyXmlLoad => "property-xml-load" : [STRUCT_REF, Ref(RefType::FUNCREF), ARRAY_REF, STRUCT_REF, ARRAY_REF, ARRAY_REF, I32] -> [ARRAY_REF, EQ, NULLABLE_ARRAY, I32],
        PropertyXmlStore => "property-xml-store" : [ARRAY_REF, NULLABLE_ARRAY, NULLABLE_ARRAY, ARRAY_REF, I32] -> [NULLABLE_ARRAY],
        PropertyStoreComment => "property-store-comment" : [ARRAY_REF] -> [ARRAY_REF],
        CaptureStackTrace => "capture-stack-trace" : [ARRAY_REF, STRUCT_REF, STRUCT_REF, ARRAY_REF] -> [ARRAY_REF],
        IncludeHttpExceptionDetails => "include-http-exception-details" : [] -> [I32],
        HttpMethodError => "http-method-error" : [ARRAY_REF, I32] -> [NULLABLE_ARRAY],
        InetAddressReachable => "inet-address-reachable" : [STRUCT_REF, NULLABLE_STRUCT, I32, I32] -> [I32],
        InetAddressCreate => "inet-address-create" : [I32, NULLABLE_ARRAY, ARRAY_REF] -> [NULLABLE_ARRAY, I32, I32],
        InetAddressLookupAll => "inet-address-lookup-all" : [NULLABLE_ARRAY] -> [EXTERN, I32, I32],
        InetResolverPolicy => "inet-resolver-policy" : [NULLABLE_ARRAY] -> [I32],
        InetResolverLookup => "inet-resolver-lookup" : [ARRAY_REF, I32] -> [EXTERN, I32, I32],
        InetResolverReverse => "inet-resolver-reverse" : [ARRAY_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        InetAddressLookupEntry => "inet-address-lookup-entry" : [EXTERN_REF, I32, ARRAY_REF] -> [ARRAY_REF, I32],
        InetAddressText => "inet-address-text" : [ARRAY_REF, NULLABLE_ARRAY, I32, I32, ARRAY_REF] -> [ARRAY_REF],
        InetAddressLocalHostName => "inet-address-local-host-name" : [ARRAY_REF] -> [ARRAY_REF],
        InetAddressReverseName => "inet-address-reverse-name" : [ARRAY_REF, I32, ARRAY_REF] -> [ARRAY_REF],
        NetworkInterfaceSnapshot => "network-interface-snapshot" : [I32, I32, NULLABLE_ARRAY, ARRAY_REF, ARRAY_REF, ARRAY_REF, ARRAY_REF, ARRAY_REF, STRUCT_REF, STRUCT_REF, STRUCT_REF, STRUCT_REF, STRUCT_REF] -> [NULLABLE_ARRAY],
        NetworkInterfaceProperty => "network-interface-property" : [ARRAY_REF, I32, I32, ARRAY_REF] -> [I32, NULLABLE_ARRAY],
        HttpDefaultProxy => "http-default-proxy" : [ARRAY_REF, I32] -> [I32, I32, NULLABLE_ARRAY],
        InitializeHttpHeaders => "initialize-http-headers" : [] -> [],
        SetHttpRequestHeader => "set-http-request-header" : [ARRAY_REF, STRUCT_REF, STRUCT_REF, I32] -> [NULLABLE_ARRAY, NULLABLE_ARRAY],
        CopyHttpRequestViews => "copy-http-request-views" : [STRUCT_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        BuildHttpRequestHeaders => "build-http-request-headers" : [ARRAY_REF, ARRAY_REF, STRUCT_REF] -> [ARRAY_REF, ARRAY_REF],
        WriteHttpRequestHeader => "write-http-request-header" : [ARRAY_REF, ARRAY_REF, ARRAY_REF, I32] -> [NULLABLE_ARRAY, NULLABLE_ARRAY],
        RestEventOpen => "rest-event-open" : [EXTERN_REF, EXTERN, EXTERN] -> [EXTERN_REF],
        RestEventWrite => "rest-event-write" : [EXTERN_REF, ARRAY_REF, I64] -> [EXTERN],
        RestEventControl => "rest-event-control" : [EXTERN_REF, I32] -> [I32],
        RestRetry => "rest-retry" : [STRUCT_REF] -> [I64],
        RestEvents => "rest-events" : [EXTERN, ARRAY_REF, I32, I32, STRUCT_REF, ARRAY_REF] -> [EXTERN_REF, ARRAY_REF, I32],
        RestMultipart => "rest-multipart" : [I32, STRUCT_REF, ARRAY_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        RestCacheParse => "rest-cache-parse" : [STRUCT_REF, STRUCT_REF, ARRAY_REF] -> [NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY],
        RestCacheText => "rest-cache-text" : [STRUCT_REF, STRUCT_REF, ARRAY_REF, ARRAY_REF, ARRAY_REF, ARRAY_REF] -> [NULLABLE_STRUCT],
        RestRequestValues => "rest-request-values" : [I32, STRUCT_REF, ARRAY_REF] -> [ARRAY_REF],
        RestCookieParse => "rest-cookie-parse" : [I32, STRUCT_REF, STRUCT_REF, STRUCT_REF, STRUCT_REF, STRUCT_REF, STRUCT_REF] -> [NULLABLE_STRUCT],
        RestCookieText => "rest-cookie-text" : [I32, STRUCT_REF, STRUCT_REF] -> [NULLABLE_STRUCT],
        HttpCookieOperation => "http-cookie-operation" : [I32, NULLABLE_STRUCT, NULLABLE_STRUCT, NULLABLE_ARRAY] -> [I32, NULLABLE_ARRAY, NULLABLE_STRUCT],
        NewHttpCookieStore => "new-http-cookie-store" : [] -> [EXTERN_REF],
        HttpCookieStoreOperation => "http-cookie-store-operation" : [I32, EXTERN, NULLABLE_STRUCT, NULLABLE_STRUCT, NULLABLE_ARRAY, NULLABLE_STRUCT] -> [I32, NULLABLE_ARRAY],
        EncodeUtf8 => "encode-utf8" : [ARRAY_REF, ARRAY_REF] -> [ARRAY_REF],
        SendHttpWithClient => "send-http-with-client" : [STRUCT_REF, STRUCT_REF, I32, I64, I64, I32, ARRAY_REF, STRUCT_REF] -> [I32, NULLABLE_STRUCT],
        ReadHttpBody => "read-http-body" : [EXTERN, NULLABLE_ARRAY, I32, I32, I32] -> [I32],
        ReadHttpBodyArray => "read-http-body-array" : [EXTERN, ARRAY_REF, I32] -> [I32, NULLABLE_ARRAY],
        SkipHttpBody => "skip-http-body" : [EXTERN, I64] -> [I64],
        HttpBodyControl => "http-body-control" : [EXTERN, I32] -> [I32],
        HttpBodyFailure => "http-body-failure" : [EXTERN] -> [EQ],
        HttpFlowSignal => "http-flow-signal" : [EXTERN, I32, Ref(RefType::EQREF)] -> [],
        HttpFlowBuffer => "http-flow-buffer" : [EXTERN, EQ, I32, I32] -> [I32],
        SubscribeHttpResponse => "subscribe-http-response" : [EXTERN, Ref(RefType::EQREF), STRUCT_REF, ARRAY_REF] -> [],
        RequestHttpResponse => "request-http-response" : [EXTERN, I64] -> [],
        CancelHttpResponse => "cancel-http-response" : [EXTERN] -> [],
        SubscribeManagedHttpResponse => "subscribe-managed-http-response" : [EXTERN, Ref(RefType::EQREF), STRUCT_REF, ARRAY_REF, STRUCT_REF] -> [Ref(RefType::EQREF)],
        AbortHttpResponse => "abort-http-response" : [EXTERN] -> [],
        PrepareHttp => "prepare-http" : [STRUCT_REF, STRUCT_REF, I32, I64, I64, I32, I32] -> [EXTERN_REF],
        PrepareHttpPush => "prepare-http-push" : [STRUCT_REF, STRUCT_REF, I32, I64, I64, I32, I32, EQ, STRUCT_REF] -> [EXTERN_REF],
        AcceptHttpPush => "accept-http-push" : [EXTERN_REF, I32] -> [EXTERN],
        ActivateHttp => "activate-http" : [EXTERN_REF] -> [],
        PollHttp => "poll-http" : [EXTERN, NULLABLE_STRUCT, NULLABLE_STRUCT, NULLABLE_ARRAY, I64] -> [I32, NULLABLE_STRUCT],
        StartWebSocketWithCookies => "start-web-socket-with-cookies" : [ARRAY_REF, ARRAY_REF, ARRAY_REF, I64, I64, I32, I32, STRUCT_REF, ARRAY_REF] -> [EXTERN_REF],
        PollWebSocketWithClient => "poll-web-socket-with-client" : [EXTERN_REF, ARRAY_REF, ARRAY_REF, STRUCT_REF, STRUCT_REF] -> [I32, I32, EXTERN, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_STRUCT],
        StopWebSocketOpening => "stop-web-socket-opening" : [EXTERN_REF, I32] -> [I32],
        AbortWebSocket => "abort-web-socket" : [EXTERN_REF] -> [],
        ActivateWebSocketFrames => "activate-web-socket-frames" : [EXTERN_REF, STRUCT_REF, ARRAY_REF, ARRAY_REF] -> [],
        SetWebSocketIdle => "set-web-socket-idle" : [EXTERN_REF, I64] -> [],
        RequestWebSocketFrames => "request-web-socket-frames" : [EXTERN_REF, I64] -> [],
        WebSocketFrameState => "web-socket-frame-state" : [EXTERN_REF, I32] -> [I32],
        StartWebSocketWrite => "start-web-socket-write" : [EXTERN_REF, ARRAY_REF, I32, I32, I64] -> [EXTERN_REF],
        PollWebSocketWrite => "poll-web-socket-write" : [EXTERN_REF, ARRAY_REF] -> [I32, NULLABLE_ARRAY],
        ReplyWebSocketClose => "reply-web-socket-close" : [EXTERN_REF, I32] -> [],
        ReleaseHttp => "release-http" : [EXTERN, I32] -> [],
        HttpReceiving => "http-receiving" : [EXTERN] -> [I32],
        InterruptHttp => "interrupt-http" : [EXTERN] -> [],
        HttpTaskAborted => "http-task-aborted" : [EXTERN] -> [I32],
        HttpClientTasks => "http-client-tasks" : [STRUCT_REF, I32, I64] -> [I32],
        FutureSchedule => "future-schedule" : [STRUCT_REF, Ref(RefType::EQREF), I64, I32] -> [],
        FutureDrive => "future-drive" : [STRUCT_REF, I64] -> [],
        FutureHttpExecutor => "future-http-executor" : [STRUCT_REF] -> [Ref(RefType::EQREF)],
        FutureAttach => "future-attach" : [STRUCT_REF] -> [],
        FutureResume => "future-resume" : [STRUCT_REF] -> [],
        FutureNotify => "future-notify" : [STRUCT_REF] -> [],
        FutureWatch => "future-watch" : [STRUCT_REF, EXTERN, I32] -> [],
        FutureEvents => "future-events" : [I64] -> [I32],
        FutureCancelSource => "future-cancel-source" : [STRUCT_REF] -> [],
        FirstHttpHeader => "first-http-header" : [ARRAY_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        IntSetScan => "int-set-scan" : [ARRAY_REF, I32] -> [I32],
        MaxIntFrequency => "max-int-frequency" : [ARRAY_REF] -> [I32],
        SortLongArray => "sort-long-array" : [ARRAY_REF] -> [],
        SortPrimitiveArray => "sort-primitive-array" : [ARRAY_REF, I32, I32, I32] -> [],
        ParallelSortPrimitiveArray => "parallel-sort-primitive-array" : [ARRAY_REF, I32, I32, I32] -> [],
        ComparePrimitiveArrays => "compare-primitive-arrays" : [ARRAY_REF, I32, ARRAY_REF, I32, I32, I32, I32] -> [I32],
        HashPrimitiveArray => "hash-primitive-array" : [ARRAY_REF, I32] -> [I32],
        SearchChars => "search-chars" : [ARRAY_REF, I32, I32, NULLABLE_ARRAY, I32, I32, I32] -> [I32],
        ParallelIntArray => "parallel-int-array" : [ARRAY_REF, I32, ARRAY_REF, I32, ARRAY_REF, I32, I32, I32] -> [I32],
        ParallelIntDot => "parallel-int-dot" : [ARRAY_REF, ARRAY_REF, I32] -> [I32, I32],
        ParallelIntSum => "parallel-int-sum" : [ARRAY_REF, I32] -> [I32, I32],
        ParallelIntMap => "parallel-int-map" : [ARRAY_REF, ARRAY_REF, I32, I32, I32] -> [I32],
        ParallelMatrix => "parallel-matrix" : [ARRAY_REF, ARRAY_REF, ARRAY_REF, I32] -> [I32],
        ThreadRangeSubmit => "thread-range-submit" : [I64, I32, I32, I32, I32, I32] -> [I32],
        ThreadReduce => "thread-reduce" : [ARRAY_REF, NULLABLE_ARRAY, I32] -> [I32],
        ThreadComputeJoin => "thread-compute-join" : [I32, I32] -> [I32, I32],
        TimedIntRange => "int-range-timed" : [I64, I32, I32, I32, I32, I32] -> [I32, I32],
        TimedParallelIntArray => "parallel-int-array-timed" : [ARRAY_REF, I32, ARRAY_REF, I32, ARRAY_REF, I32, I32, I32] -> [I32],
        TimedParallelIntDot => "parallel-int-dot-timed" : [ARRAY_REF, ARRAY_REF, I32] -> [I32, I32],
        TimedParallelIntSum => "parallel-int-sum-timed" : [ARRAY_REF, I32] -> [I32, I32],
        TimedParallelIntMap => "parallel-int-map-timed" : [ARRAY_REF, ARRAY_REF, I32, I32, I32] -> [I32],
        TimedParallelMatrix => "parallel-matrix-timed" : [ARRAY_REF, ARRAY_REF, ARRAY_REF, I32] -> [I32],
        ComputeFinish => "compute-finish" : [I32] -> [],
        FilterBytes => "filter-bytes" : [ARRAY_REF, I32, I32, I32] -> [I32, I64],
        FillByteStride => "fill-byte-stride" : [ARRAY_REF, I32, I32, I32, I32] -> [I32],
        StageArrayToMemory => "stage-array-to-memory" : [ARRAY_REF, I32, I32, I32, I32] -> [],
        StageArrayFromMemory => "stage-array-from-memory" : [ARRAY_REF, I32, I32, I32, I32] -> [],
        EncodeObjectArrayBlock => "encode-object-array-block" : [ARRAY_REF, I32, I32, ARRAY_REF] -> [],
        DecodeObjectArrayBlock => "decode-object-array-block" : [ARRAY_REF, I32, I32, ARRAY_REF] -> [],
        HttpHeaderFirstValue => "http-header-first-value" : [ARRAY_REF, ARRAY_REF, I32] -> [NULLABLE_ARRAY],
        HttpHeaderEntries => "http-header-entries" : [ARRAY_REF, ARRAY_REF, ARRAY_REF, STRUCT_REF, STRUCT_REF, I32] -> [ARRAY_REF],
        HttpHeadersEqual => "http-headers-equal" : [ARRAY_REF, ARRAY_REF, I32] -> [I32],
        HttpHeadersHash => "http-headers-hash" : [ARRAY_REF, I32] -> [I32],
        HttpHeadersText => "http-headers-text" : [ARRAY_REF, ARRAY_REF, I32] -> [ARRAY_REF],
        NewHttpHeaders => "new-http-headers" : [I32] -> [EXTERN_REF],
        AddHttpHeaderValues => "add-http-header-values" : [EXTERN_REF, ARRAY_REF, ARRAY_REF] -> [I32],
        HttpHeaderSnapshot => "http-header-snapshot" : [EXTERN_REF, ARRAY_REF] -> [ARRAY_REF],
        FinishHttpHeaders => "finish-http-headers" : [EXTERN_REF, ARRAY_REF, ARRAY_REF] -> [ARRAY_REF],
        CheckHttpDownloadDirectory => "check-http-download-directory" : [ARRAY_REF] -> [NULLABLE_ARRAY],
        HttpDownloadFilename => "http-download-filename" : [ARRAY_REF, ARRAY_REF, I32, I32] -> [NULLABLE_ARRAY, NULLABLE_ARRAY],
        HttpFileLength => "http-file-length" : [ARRAY_REF] -> [I64],
        HttpBufferSize => "http-buffer-size" : [I32] -> [I32],
        ReadHttpFileInto => "read-http-file-into" : [EXTERN_REF, ARRAY_REF] -> [I32, I32],
        OpenHttpFile => "open-http-file" : [ARRAY_REF] -> [EXTERN_REF, I32],
        RequestHttpFile => "request-http-file" : [EXTERN_REF, I64, I32] -> [I32],
        CloseHttpFile => "close-http-file" : [EXTERN_REF] -> [],
        HttpResponseCharsetLabel => "http-response-charset-label" : [NULLABLE_ARRAY, ARRAY_REF] -> [ARRAY_REF],
        HttpResponseCharsetForRelease => "http-response-charset-for-release" : [NULLABLE_ARRAY, ARRAY_REF, I32] -> [ARRAY_REF],
        TextCharsetName => "text-charset-name" : [ARRAY_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        JavaCharsetName => "java-charset-name" : [ARRAY_REF, I32] -> [NULLABLE_ARRAY],
        ProcessCharset => "process-charset" : [ARRAY_REF] -> [ARRAY_REF],
        TextDefaultCharset => "text-default-charset" : [ARRAY_REF] -> [ARRAY_REF],
        ConfigureConsole => "configure-console" : [I32] -> [],
        ConsoleCharset => "console-charset" : [I32, ARRAY_REF] -> [ARRAY_REF],
        TextDecodeKnown => "text-decode-known" : [ARRAY_REF, I32, I32, I32, ARRAY_REF] -> [ARRAY_REF],
        TextDecode => "text-decode" : [ARRAY_REF, I32, I32, NULLABLE_ARRAY, ARRAY_REF] -> [NULLABLE_ARRAY],
        TextEncodeKnown => "text-encode-known" : [ARRAY_REF, I32, ARRAY_REF] -> [ARRAY_REF],
        StreamWriterEncoding => "stream-writer-encoding" : [EXTERN_REF, ARRAY_REF] -> [ARRAY_REF],
        StreamWriterEncode => "stream-writer-encode" : [EXTERN_REF, NULLABLE_ARRAY, I32, I32, I32, ARRAY_REF, ARRAY_REF] -> [ARRAY_REF],
        StreamWriterEncodeChecked => "stream-writer-encode-checked" : [EXTERN_REF, NULLABLE_ARRAY, I32, I32, I32, ARRAY_REF, ARRAY_REF] -> [ARRAY_REF, I32],
        StreamBufferBytes => "stream-buffer-bytes" : [EXTERN_REF, ARRAY_REF] -> [ARRAY_REF],
        XmlFilterOmit => "xml-filter-omit" : [EXTERN_REF, EXTERN_REF] -> [],
        XmlAssociatedStylesheet => "xml-associated-stylesheet" : [EXTERN_REF, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, ARRAY_REF] -> [NULLABLE_ARRAY],
        XmlStylesheetInstance => "xml-stylesheet-instance" : [EXTERN_REF] -> [EXTERN_REF],
        XmlStylesheetPrepare => "xml-stylesheet-prepare" : [EXTERN_REF, NULLABLE_ARRAY, NULLABLE_ARRAY] -> [EXTERN, EXTERN],
        XmlStylesheetRequest => "xml-stylesheet-request" : [EXTERN_REF, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        XmlStylesheetSupply => "xml-stylesheet-supply" : [EXTERN_REF, EXTERN_REF, NULLABLE_ARRAY] -> [I32],
        XmlStylesheetFinish => "xml-stylesheet-finish" : [EXTERN_REF] -> [EXTERN],
        XmlStylesheetEvaluate => "xml-stylesheet-evaluate" : [EXTERN_REF, EXTERN_REF, STRUCT_REF, I32, EXTERN] -> [EXTERN, EXTERN, I32],
        XmlStylesheetOptions => "xml-stylesheet-options" : [EXTERN, I32] -> [EXTERN_REF],
        XmlStylesheetOutputMask => "xml-stylesheet-output-mask" : [EXTERN] -> [I32],
        XmlStylesheetParameter => "xml-stylesheet-parameter" : [EXTERN_REF, ARRAY_REF, I32, NULLABLE_ARRAY, F64] -> [],
        XmlStylesheetClear => "xml-stylesheet-clear" : [EXTERN] -> [],
        XmlOptionsNew => "xml-options-new" : [] -> [EXTERN_REF],
        XmlOptionsSet => "xml-options-set" : [EXTERN_REF, ARRAY_REF, ARRAY_REF] -> [I32],
        XmlOutputEncoding => "xml-output-encoding" : [EXTERN_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        XmlOptionsGet => "xml-options-get" : [EXTERN_REF, ARRAY_REF, ARRAY_REF] -> [I32, NULLABLE_ARRAY],
        XmlWrite => "xml-write" : [EXTERN, EXTERN_REF, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        XmlSchemaStep => "xml-schema-step" : [EXTERN_REF, EXTERN_REF, I32] -> [EXTERN, I32, EXTERN, I32],
        XmlSchemaFlag => "xml-schema-flag" : [EXTERN_REF, I32, I32] -> [I32],
        XmlSchemaItem => "xml-schema-item" : [EXTERN_REF, I32, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        XmlSchemaDerived => "xml-schema-derived" : [EXTERN_REF, I32, NULLABLE_ARRAY, NULLABLE_ARRAY, I32] -> [I32],
        XmlSchemaMark => "xml-schema-mark" : [EXTERN_REF, I32, I32, I32, NULLABLE_ARRAY, NULLABLE_ARRAY] -> [],
        XmlSchemaDiagnosticId => "xml-schema-diagnostic-id" : [EXTERN_REF, I32, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        XmlSchemaSystemId => "xml-schema-system-id" : [ARRAY_REF, ARRAY_REF] -> [ARRAY_REF],
        XmlSchemaText => "xml-schema-text" : [EXTERN_REF, ARRAY_REF, I32, I32] -> [I32],
        XmlSchemaStage => "xml-schema-stage" : [EXTERN, EXTERN, NULLABLE_ARRAY, I32] -> [EXTERN, I32],
        XmlSchemaRequest => "xml-schema-request" : [EXTERN_REF, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        XmlSchemaEvent => "xml-schema-event" : [EXTERN, I32, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY] -> [EXTERN],
        XmlSchemaCheck => "xml-schema-check" : [EXTERN_REF, EXTERN_REF, I32] -> [EXTERN, I32],
        XmlSchemaDiagnostic => "xml-schema-diagnostic" : [EXTERN_REF, I32, ARRAY_REF] -> [ARRAY_REF],
        XmlSchemaLocation => "xml-schema-location" : [EXTERN_REF, I32, I32] -> [I32],
        ValidationLiteral => "validation-literal" : [ARRAY_REF, I64, I32, I32] -> [ARRAY_REF],
        ValidationQuote => "validation-quote" : [ARRAY_REF, I32] -> [ARRAY_REF],
        ValidationMappings => "validation-mappings" : [ARRAY_REF, NULLABLE_ARRAY, NULLABLE_ARRAY, I32] -> [I32],
        XmlParseInput => "xml-parse-input" : [EXTERN_REF, I32, NULLABLE_ARRAY, NULLABLE_ARRAY] -> [I32, EXTERN],
        XmlParseResolver => "xml-parse-resolver" : [EXTERN_REF, I32, NULLABLE_ARRAY, NULLABLE_ARRAY, EQ, STRUCT_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), ARRAY_REF, ARRAY_REF] -> [I32, EXTERN, EQ],
        SaxNamespaceNew => "sax-namespace-new" : [] -> [EXTERN_REF],
        SaxNamespaceEdit => "sax-namespace-edit" : [EXTERN_REF, I32, NULLABLE_ARRAY, NULLABLE_ARRAY] -> [I32],
        SaxNamespaceQuery => "sax-namespace-query" : [EXTERN_REF, I32, NULLABLE_ARRAY, ARRAY_REF, STRUCT_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        SaxParse => "sax-parse" : [STRUCT_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), ARRAY_REF, ARRAY_REF, STRUCT_REF, ARRAY_REF, NULLABLE_ARRAY, I32] -> [EQ],
        SaxParseResolved => "sax-parse-resolved" : [STRUCT_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), ARRAY_REF, ARRAY_REF, STRUCT_REF, ARRAY_REF, NULLABLE_ARRAY, I32, EQ, STRUCT_REF, Ref(RefType::FUNCREF), ARRAY_REF, NULLABLE_ARRAY] -> [EQ],
        StaxOpen => "stax-open" : [I32, NULLABLE_ARRAY, I32] -> [EXTERN_REF],
        StaxAdvance => "stax-advance" : [EXTERN_REF, STRUCT_REF, Ref(RefType::FUNCREF), ARRAY_REF, I32] -> [I32, EQ],
        StaxInt => "stax-int" : [EXTERN_REF, I32, I32] -> [I32],
        StaxText => "stax-text" : [EXTERN_REF, I32, I32, NULLABLE_ARRAY, NULLABLE_ARRAY, ARRAY_REF] -> [I32, NULLABLE_ARRAY],
        StaxCopyText => "stax-copy-text" : [EXTERN_REF, ARRAY_REF, I32, I32, I32] -> [I32],
        StaxSnapshot => "stax-snapshot" : [EXTERN_REF] -> [EXTERN_REF],
        StaxLocation => "stax-location" : [EXTERN_REF] -> [I32, I32, I32],
        StaxPrefixes => "stax-prefixes" : [EXTERN_REF, ARRAY_REF, ARRAY_REF, STRUCT_REF, ARRAY_REF] -> [ARRAY_REF],
        StaxOutput => "stax-output" : [I32] -> [EXTERN_REF],
        StaxWrite => "stax-write" : [EXTERN_REF, I32, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, ARRAY_REF] -> [NULLABLE_ARRAY],
        StaxClose => "stax-close" : [EXTERN_REF] -> [],
        XmlCopy => "xml-copy" : [EXTERN, EXTERN, EXTERN] -> [I32, EXTERN],
        XmlSchemaCopy => "xml-schema-copy" : [EXTERN, EXTERN, EXTERN] -> [I32, EXTERN],
        XmlMetadataGet => "xml-metadata-get" : [EXTERN_REF, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        XmlMetadataSet => "xml-metadata-set" : [EXTERN_REF, I32, NULLABLE_ARRAY] -> [I32],
        XmlStandalone => "xml-standalone" : [EXTERN_REF, I32] -> [I32],
        DocumentBuffer => "document-buffer" : [I32] -> [EXTERN_REF],
        DocumentAppend => "document-append" : [EXTERN_REF, ARRAY_REF, I32] -> [],
        InputBufferTake => "input-buffer-take" : [EXTERN_REF, ARRAY_REF] -> [ARRAY_REF],
        DocumentNode => "document-node" : [EXTERN_REF, I32, NULLABLE_ARRAY, I32] -> [I32, EXTERN],
        DocumentText => "document-text" : [EXTERN_REF, I32, NULLABLE_ARRAY, ARRAY_REF] -> [NULLABLE_ARRAY],
        DocumentInt => "document-int" : [EXTERN_REF, I32] -> [I32],
        DocumentNumber => "document-number" : [EXTERN_REF, I32] -> [I64, I32],
        DomIteratorNew => "dom-iterator-new" : [EXTERN_REF] -> [EXTERN_REF],
        DomIteratorPosition => "dom-iterator-position" : [EXTERN_REF] -> [I32, I32, I32],
        DomIteratorAccept => "dom-iterator-accept" : [EXTERN_REF, EXTERN_REF, I32] -> [],
        DomRangeText => "dom-range-text" : [EXTERN_REF, I32, EXTERN_REF, I32, ARRAY_REF] -> [ARRAY_REF],
        DomRangeCompare => "dom-range-compare" : [EXTERN_REF, I32, EXTERN_REF, I32] -> [I32],
        DomRangeMutate => "dom-range-mutate" : [EXTERN_REF, I32, EXTERN_REF, EXTERN, I32] -> [I32, EXTERN],
        DomRangeBulk => "dom-range-bulk" : [EXTERN_REF, I32, NULLABLE_ARRAY, I32] -> [I32, EXTERN],
        DomRangeAdjust => "dom-range-adjust" : [EXTERN_REF, EXTERN_REF, I32] -> [I32, I32, I32],
        DomRangeEdit => "dom-range-edit" : [EXTERN_REF, I32, EXTERN_REF, I32, I32, EXTERN] -> [I32, I32, I32, I32, I32, I32, I32, I32],
        DomRangeEditTracked => "dom-range-edit-tracked" : [EXTERN_REF, I32, EXTERN_REF, I32, I32, EXTERN, I32] -> [I32, I32, I32, I32, I32, I32, I32, I32, EXTERN],
        DomFeatures => "dom-features" : [NULLABLE_ARRAY, NULLABLE_ARRAY, I32] -> [I32],
        DomLsParse => "dom-ls-parse" : [EXTERN_REF, STRUCT_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), ARRAY_REF, NULLABLE_ARRAY, NULLABLE_ARRAY, I32] -> [I32, I32, EQ],
        DomNew => "dom-new" : [] -> [EXTERN_REF],
        DomCreate => "dom-create" : [EXTERN_REF, I32, NULLABLE_ARRAY, NULLABLE_ARRAY] -> [I32, I32],
        DomDocumentType => "dom-document-type" : [EXTERN_REF, ARRAY_REF, NULLABLE_ARRAY, NULLABLE_ARRAY] -> [I32, I32],
        DomSelect => "dom-select" : [EXTERN_REF, I32, NULLABLE_ARRAY, NULLABLE_ARRAY, I32] -> [I32, I32, EXTERN],
        DomHandle => "dom-handle" : [EXTERN_REF, I32] -> [EXTERN_REF],
        DomCompare => "dom-compare" : [EXTERN_REF, EXTERN_REF, I32] -> [I32],
        DomMutate => "dom-mutate" : [EXTERN_REF, I32, EXTERN_REF, EXTERN] -> [I32],
        DomDerived => "dom-derived" : [EXTERN_REF, NULLABLE_ARRAY, NULLABLE_ARRAY, I32] -> [I32],
        DomSet => "dom-set" : [EXTERN_REF, I32, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY] -> [I32],
        DomAttribute => "dom-attribute" : [EXTERN_REF, I32, EXTERN, NULLABLE_ARRAY, NULLABLE_ARRAY, I32] -> [I32, I32],
        DomCopyStart => "dom-copy-start" : [EXTERN_REF, EXTERN, I32] -> [I32, I32, I32, EXTERN, EXTERN],
        DomCopyNext => "dom-copy-next" : [EXTERN_REF, I32] -> [I32, I32, I32, I32],
        DomAdopt => "dom-adopt" : [STRUCT_REF, STRUCT_REF] -> [I32],
        DomText => "dom-text" : [EXTERN_REF, I32, NULLABLE_ARRAY, NULLABLE_ARRAY, ARRAY_REF] -> [NULLABLE_ARRAY],
        DomCharacters => "dom-characters" : [EXTERN_REF, I32, I32, I32, NULLABLE_ARRAY, ARRAY_REF] -> [I32, I32, NULLABLE_ARRAY],
        JsonValueNew => "json-value-new" : [I32, I64, NULLABLE_ARRAY] -> [EXTERN],
        JsonBuilderNew => "json-builder-new" : [I32, EXTERN] -> [EXTERN_REF],
        JsonBuilderUpdate => "json-builder-update" : [EXTERN_REF, I32, NULLABLE_ARRAY, I32, I32, I64, NULLABLE_ARRAY, EXTERN] -> [I32],
        JsonBuilderBuild => "json-builder-build" : [EXTERN_REF] -> [EXTERN_REF],
        JsonRetainedGet => "json-retained-get" : [EXTERN_REF, ARRAY_REF] -> [EQ],
        JsonRetainedProject => "json-retained-project" : [EXTERN_REF, NULLABLE_ARRAY, NULLABLE_ARRAY] -> [NULLABLE_ARRAY],
        JsonRetainedResolve => "json-retained-resolve" : [EXTERN_REF, ARRAY_REF] -> [EXTERN_REF],
        JsonPointerNew => "json-pointer-new" : [ARRAY_REF] -> [EXTERN],
        JsonPointerRetainedApply => "json-pointer-retained-apply" : [EXTERN_REF, EXTERN_REF, NULLABLE_ARRAY, I32, EXTERN, NULLABLE_ARRAY, NULLABLE_ARRAY] -> [I32, EXTERN, EQ, NULLABLE_ARRAY],
        JsonMerge => "json-merge" : [EXTERN_REF, EXTERN_REF, I32] -> [EXTERN_REF],
        JsonMergeRetained => "json-merge-retained" : [EXTERN_REF, NULLABLE_ARRAY, EXTERN_REF, NULLABLE_ARRAY, I32, ARRAY_REF, Ref(RefType::FUNCREF)] -> [EXTERN_REF, NULLABLE_ARRAY],
        JsonPatchApply => "json-patch-apply" : [EXTERN_REF, EXTERN_REF] -> [I32, EXTERN],
        JsonPatchRetainedApply => "json-patch-retained-apply" : [EXTERN_REF, EQ, NULLABLE_ARRAY, EXTERN_REF, NULLABLE_ARRAY, ARRAY_REF, Ref(RefType::FUNCREF)] -> [I32, EXTERN, EQ, NULLABLE_ARRAY],
        JsonPatchDiff => "json-patch-diff" : [EXTERN_REF, EXTERN_REF] -> [EXTERN_REF],
        JsonPatchDiffRetained => "json-patch-diff-retained" : [STRUCT_REF, STRUCT_REF, ARRAY_REF, Ref(RefType::FUNCREF)] -> [EXTERN_REF, NULLABLE_ARRAY],
        JsonQuote => "json-quote" : [ARRAY_REF] -> [ARRAY_REF],
        JsonGeneratorNew => "json-generator-new" : [] -> [EXTERN_REF],
        JsonGeneratorPretty => "json-generator-pretty" : [] -> [EXTERN_REF],
        JsonGeneratorStep => "json-generator-step" : [EXTERN_REF, I32, NULLABLE_ARRAY, I32, I64, NULLABLE_ARRAY, EXTERN] -> [I32],
        JsonGeneratorDrain => "json-generator-drain" : [EXTERN_REF, I32, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        JsonParserOpen => "json-parser-open" : [I32] -> [EXTERN_REF],
        JsonParserModel => "json-parser-model" : [EXTERN, NULLABLE_ARRAY] -> [EXTERN_REF],
        JsonParserModelNext => "json-parser-model-next" : [EXTERN_REF, NULLABLE_ARRAY] -> [I32, EQ],
        JsonParserFeed => "json-parser-feed" : [EXTERN_REF, ARRAY_REF, I32] -> [],
        JsonParserStep => "json-parser-step" : [EXTERN_REF, I32] -> [I32],
        JsonParserText => "json-parser-text" : [EXTERN_REF, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        JsonParserNumber => "json-parser-number" : [EXTERN_REF, I32] -> [I32, I64],
        JsonParserLocation => "json-parser-location" : [EXTERN_REF, I32] -> [I64, I64, I64],
        JsonParserValue => "json-parser-value" : [EXTERN_REF, I32] -> [I32, I32, EXTERN],
        JsonParserContext => "json-parser-context" : [EXTERN_REF] -> [I32, I64],
        JsonParserKeyStrategy => "json-parser-key-strategy" : [EXTERN_REF, I32] -> [],
        Base64Encode => "base64-encode" : [I32, I32, I32, NULLABLE_ARRAY, ARRAY_REF, NULLABLE_ARRAY] -> [I32, NULLABLE_ARRAY],
        Base64Decode => "base64-decode" : [I32, I32, ARRAY_REF, NULLABLE_ARRAY, ARRAY_REF] -> [I32, NULLABLE_ARRAY, NULLABLE_ARRAY],
        Base64Separator => "base64-separator" : [ARRAY_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        Base64StreamRead => "base64-stream-read" : [STRUCT_REF, NULLABLE_ARRAY, I32, I32, Ref(RefType::FUNCREF), ARRAY_REF] -> [I32, NULLABLE_ARRAY],
        Base64StreamWrite => "base64-stream-write" : [STRUCT_REF, NULLABLE_ARRAY, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), ARRAY_REF] -> [I32, NULLABLE_ARRAY],
        BigIntegerRandom => "big-integer-random" : [EXTERN, NULLABLE_ARRAY, I32, I32, I32, I32] -> [EXTERN_REF, I32],
        BigIntegerPrime => "big-integer-prime" : [EXTERN_REF, I32, I32] -> [EXTERN_REF, I32],
        BigIntegerParse => "big-integer-parse" : [ARRAY_REF, I32] -> [EXTERN],
        BigIntegerFromLong => "big-integer-from-long" : [I64] -> [EXTERN_REF],
        BigIntegerFromBytes => "big-integer-from-bytes" : [I32, ARRAY_REF, I32, I32] -> [EXTERN],
        BigIntegerRender => "big-integer-render" : [EXTERN_REF, I32, ARRAY_REF] -> [ARRAY_REF],
        BigIntegerToBytes => "big-integer-to-bytes" : [EXTERN_REF, ARRAY_REF] -> [ARRAY_REF],
        BigIntegerRead => "big-integer-read" : [EXTERN_REF, I32, I32] -> [I64],
        BigIntegerUnary => "big-integer-unary" : [EXTERN_REF, I32, I32] -> [EXTERN],
        BigIntegerBinary => "big-integer-binary" : [EXTERN_REF, EXTERN_REF, I32] -> [EXTERN],
        BigIntegerPair => "big-integer-pair" : [EXTERN_REF, EXTERN, I32] -> [EXTERN, EXTERN],
        BigIntegerCompare => "big-integer-compare" : [EXTERN_REF, EXTERN_REF] -> [I32],
        BigIntegerModPow => "big-integer-mod-pow" : [EXTERN_REF, EXTERN_REF, EXTERN_REF] -> [EXTERN],
        BigDecimalParse => "big-decimal-parse" : [ARRAY_REF, I32, I32, I32] -> [EXTERN, I32, NULLABLE_ARRAY],
        MathContextParse => "math-context-parse" : [ARRAY_REF, I32] -> [I32, I32],
        BigDecimalExactDouble => "big-decimal-exact-double" : [I64] -> [EXTERN, I32],
        BigDecimalContext => "big-decimal-context" : [EXTERN_REF, I32, EXTERN_REF, I32, I32, I32, I32] -> [EXTERN, I32, I32],
        BigDecimalBinary => "big-decimal-binary" : [EXTERN_REF, I32, EXTERN_REF, I32, I32] -> [EXTERN, I32, I32],
        BigDecimalDivide => "big-decimal-divide" : [EXTERN_REF, I32, EXTERN_REF, I32, I32, I32] -> [EXTERN, I32, I32],
        BigDecimalUnary => "big-decimal-unary" : [EXTERN_REF, I32, I32, I32] -> [EXTERN, I32, I32],
        BigDecimalRead => "big-decimal-read" : [EXTERN_REF, I32, I32, I32] -> [I32, I64],
        BigDecimalCompare => "big-decimal-compare" : [EXTERN_REF, I32, EXTERN_REF, I32] -> [I32],
        BigDecimalRender => "big-decimal-render" : [EXTERN_REF, I32, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        CrlEncode => "crl-encode" : [EXTERN_REF, ARRAY_REF] -> [ARRAY_REF],
        CrlRevoked => "crl-revoked" : [EXTERN_REF, EXTERN_REF] -> [I32],
        CrlDate => "crl-date" : [EXTERN_REF, I32] -> [I64],
        CrlInteger => "crl-integer" : [EXTERN_REF, I32] -> [I32],
        CrlBinary => "crl-binary" : [EXTERN_REF, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        CrlAlgorithm => "crl-algorithm" : [EXTERN_REF, I32, ARRAY_REF] -> [ARRAY_REF],
        CrlEntryAt => "crl-entry-at" : [EXTERN_REF, I32] -> [EXTERN_REF],
        CrlSerial => "crl-serial" : [EXTERN_REF] -> [EXTERN_REF],
        CrlNumber => "crl-number" : [ARRAY_REF] -> [EXTERN],
        CrlExtension => "crl-extension" : [EXTERN_REF, I32, ARRAY_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        CrlIssuer => "crl-issuer" : [EXTERN_REF] -> [EXTERN_REF],
        X500Aliases => "x500-aliases" : [EXTERN, ARRAY_REF, ARRAY_REF] -> [EXTERN_REF],
        X500ParseMapped => "x500-parse-mapped" : [ARRAY_REF, EXTERN] -> [EXTERN],
        X500NameMapped => "x500-name-mapped" : [EXTERN_REF, NULLABLE_ARRAY, ARRAY_REF, EXTERN] -> [NULLABLE_ARRAY],
        X500Parse => "x500-parse" : [ARRAY_REF] -> [EXTERN],
        XmlDsigPgp => "xml-dsig-pgp" : [NULLABLE_ARRAY, NULLABLE_ARRAY] -> [EXTERN],
        XmlDsigRetrieval => "xml-dsig-retrieval" : [ARRAY_REF, NULLABLE_ARRAY, NULLABLE_ARRAY] -> [EXTERN],
        XmlDsigMarshalKey => "xml-dsig-marshal-key" : [EXTERN_REF, EXTERN_REF, NULLABLE_ARRAY] -> [I32],
        XmlDsigKeyName => "xml-dsig-key-name" : [ARRAY_REF] -> [EXTERN_REF],
        XmlDsigX509Data => "xml-dsig-x509-data" : [ARRAY_REF] -> [I32, EXTERN],
        XmlDsigIssuerSerial => "xml-dsig-issuer-serial" : [ARRAY_REF, EXTERN_REF] -> [EXTERN],
        XmlDsigKeyItem => "xml-dsig-key-item" : [EXTERN_REF, I32, ARRAY_REF, ARRAY_REF] -> [I32, EXTERN, NULLABLE_ARRAY, NULLABLE_ARRAY],
        XmlDsigReadKeyInfo => "xml-dsig-read-key-info" : [EXTERN_REF] -> [EXTERN],
        CertificateSerial => "certificate-serial" : [EXTERN_REF] -> [EXTERN_REF],
        XmlDsigKeyValue => "xml-dsig-key-value" : [ARRAY_REF] -> [EXTERN],
        XmlDsigKeyInfo => "xml-dsig-key-info" : [ARRAY_REF, NULLABLE_ARRAY] -> [I32, EXTERN],
        XmlDsigPublicKey => "xml-dsig-public-key" : [EXTERN_REF] -> [EXTERN_REF],
        XmlDsigAlgorithm => "xml-dsig-algorithm" : [I32, ARRAY_REF] -> [I32],
        XmlDsigApply => "xml-dsig-apply" : [EXTERN, I32, EXTERN_REF] -> [EXTERN_REF],
        XmlDsigCachedNode => "xml-dsig-cached-node" : [EXTERN_REF, I32] -> [I32, I32],
        XmlDsigReference => "xml-dsig-reference" : [NULLABLE_ARRAY, ARRAY_REF, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY] -> [I32, EXTERN],
        XmlDsigInfo => "xml-dsig-info" : [ARRAY_REF, ARRAY_REF, ARRAY_REF, NULLABLE_ARRAY] -> [I32, EXTERN],
        XmlDsigNew => "xml-dsig-new" : [EXTERN_REF, NULLABLE_ARRAY, NULLABLE_ARRAY, EXTERN] -> [EXTERN_REF],
        XmlDsigRead => "xml-dsig-read" : [EXTERN_REF] -> [I32, EXTERN],
        XmlDsigRun => "xml-dsig-run" : [I32, EXTERN_REF, EXTERN_REF, EXTERN, NULLABLE_ARRAY, NULLABLE_ARRAY, EXTERN] -> [I32, I32],
        XmlDsigText => "xml-dsig-text" : [EXTERN_REF, I32, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        XmlDsigValue => "xml-dsig-value" : [EXTERN_REF, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        XmlDsigPart => "xml-dsig-part" : [EXTERN_REF, I32, I32] -> [EXTERN],
        XmlDsigCount => "xml-dsig-count" : [EXTERN_REF, I32] -> [I32],
        XmlDsigId => "xml-dsig-id" : [EXTERN, EXTERN_REF, NULLABLE_ARRAY, ARRAY_REF] -> [I32, EXTERN],
        SignatureOpen => "signature-open" : [ARRAY_REF, NULLABLE_ARRAY, I32] -> [I32, EXTERN],
        SignatureInit => "signature-init" : [EXTERN_REF, I32, EXTERN, NULLABLE_ARRAY] -> [I32],
        SignatureParams => "signature-params" : [EXTERN_REF, ARRAY_REF, ARRAY_REF, ARRAY_REF, I32, I32] -> [I32],
        SignatureLegacyJsse => "signature-legacy-jsse" : [EXTERN_REF, I32] -> [I32],
        SignatureNeedsDigest => "signature-needs-digest" : [EXTERN_REF] -> [I32],
        SignatureProvider => "signature-provider" : [EXTERN_REF] -> [I32],
        SignatureUpdate => "signature-update" : [EXTERN_REF, NULLABLE_ARRAY, I32, I32] -> [I32],
        SignatureFinish => "signature-finish" : [EXTERN_REF, I32, NULLABLE_ARRAY, I32, I32, ARRAY_REF] -> [I32, I32, NULLABLE_ARRAY],
        FontItalicAngle => "font-italic-angle" : [EXTERN_REF, F32] -> [F32],
        FontStrike => "font-strike" : [EXTERN_REF, F64, F64, F64, F64, F64, F64, I32] -> [EXTERN_REF],
        FontLineMetrics => "font-line-metrics" : [EXTERN_REF, F32] -> [EXTERN_REF],
        TextLayout => "text-layout" : [EXTERN_REF, ARRAY_REF, F32, I32] -> [EXTERN_REF],
        TextLayoutTracked => "text-layout-tracked" : [EXTERN_REF, ARRAY_REF, F32, I32, F32] -> [EXTERN_REF],
        TextMeasure => "text-measure" : [EXTERN_REF, I32] -> [F32],
        TextPixels => "text-pixels" : [EXTERN_REF, EXTERN_REF, F32, F32, F32, I32, I32, F64, F64, F64, F64, F64, F64] -> [I32, I32, I32, I32],
        GlyphPixels => "glyph-pixels" : [EXTERN_REF, I32, F32, F32, I32, I32, F64, F64, F64, F64, F64, F64] -> [I32, I32, I32, I32],
        TextGeometry => "text-geometry" : [EXTERN_REF, EXTERN_REF, F32, I32, I32, I32, F32, F32] -> [EXTERN_REF],
        TextLine => "text-line" : [EXTERN_REF, EXTERN_REF, ARRAY_REF, I32] -> [EXTERN_REF],
        TextStyled => "text-styled" : [ARRAY_REF, ARRAY_REF, ARRAY_REF, I32] -> [EXTERN_REF],
        TextBackground => "text-background" : [EXTERN_REF, I32, F32, F32] -> [EXTERN_REF],
        TextDecoration => "text-decoration" : [EXTERN_REF, I32, F32, F32] -> [EXTERN],
        TextStyleRun => "text-style-run" : [EXTERN_REF, I32] -> [EXTERN_REF],
        TextRun => "text-run" : [EXTERN_REF, EXTERN_REF, F32] -> [EXTERN_REF],
        TextJustify => "text-justify" : [EXTERN_REF,F32] -> [EXTERN_REF],
        TextVisualRanges => "text-visual-ranges" : [EXTERN_REF, I32, I32, ARRAY_REF] -> [ARRAY_REF],
        TextHighlight => "text-highlight" : [EXTERN_REF, I32, I32, I32, I32, F64, F64, F64, F64] -> [EXTERN_REF],
        TextHasPath => "text-has-path" : [EXTERN_REF] -> [I32],
        TextMapPoint => "text-map-point" : [EXTERN_REF, F64, F64, I32, I32] -> [F64, F64, I32],
        TextHitTest => "text-hit-test" : [EXTERN_REF, F32, F32, I32, F64, F64] -> [I32],
        TextCaret => "text-caret" : [EXTERN_REF, I32, I32, F32] -> [I32],
        TextLevel => "text-level" : [EXTERN_REF, I32] -> [I32],
        GraphicsTransform => "graphics-transform" : [F64, F64, F64, F64, F64, F64] -> [EXTERN, I32, I32],
        GraphicsClipPath => "graphics-clip-path" : [EXTERN, EXTERN_REF, EXTERN, I32, I32, I32] -> [I32, I32, I32, I32, EXTERN_REF, I32],
        GraphicsContains => "graphics-contains" : [EXTERN_REF, F64, F64] -> [I32],
        GraphicsPath => "graphics-path" : [I32, I32, EXTERN, I32, EXTERN_REF, I32, I32, I32] -> [EXTERN],
        GraphicsClip => "graphics-clip" : [EXTERN, EXTERN, I32, I32, I32, I32, I32, I32] -> [I32, I32, I32, I32, EXTERN_REF, I32],
        GraphicsClipBounds => "graphics-clip-bounds" : [EXTERN_REF, EXTERN, I32, I32] -> [I32, I32, I32, I32],
        GraphicsPreciseBounds => "graphics-precise-bounds" : [EXTERN_REF] -> [F64, F64, F64, F64],
        GraphicsPathIterator => "graphics-path-iterator" : [EXTERN_REF, F64, F64, F64, F64, F64, F64, F64] -> [EXTERN_REF, I32, I32],
        GraphicsReadSegment => "graphics-read-segment" : [EXTERN_REF, I32] -> [I32, I32, F64, F64, F64, F64, F64, F64],
        AreaOperation => "area-operation" : [EXTERN_REF, EXTERN, I32] -> [I32],
        PathStroke => "path-stroke" : [EXTERN_REF, F32, I32, I32, F32, NULLABLE_ARRAY, F32] -> [I32],
        GradientRaster => "gradient-raster" : [ARRAY_REF, ARRAY_REF, ARRAY_REF, I32, I32, I32, I32, I32, ARRAY_REF] -> [],
        PathEdit => "path-edit" : [EXTERN_REF, I32, I32, F64, F64, F64, F64, F64, F64] -> [I32],
        PathInfo => "path-info" : [EXTERN_REF, I32] -> [F64, F64, F64, F64],
        PathQuery => "path-query" : [EXTERN_REF, I32, F64, F64, F64, F64] -> [I32],
        PathCursor => "path-cursor" : [EXTERN_REF] -> [EXTERN_REF, I32, I32],
        GraphicsBeginPath => "graphics-begin-path" : [I32, I32] -> [EXTERN_REF],
        GraphicsAddSegment => "graphics-add-segment" : [EXTERN_REF, I32, F64, F64, F64, F64, F64, F64] -> [],
        GraphicsFinishPath => "graphics-finish-path" : [EXTERN_REF] -> [I32, I32, I32, I32, EXTERN_REF, I32],
        GraphicsRectanglePath => "graphics-rectangle-path" : [F64, F64, F64, F64, I32] -> [EXTERN_REF],
        GraphicsClipSpan => "graphics-clip-span" : [EXTERN_REF, I32, I32, I32] -> [I32, I32],
        GraphicsBounds => "graphics-bounds" : [EXTERN_REF, I32, I32, I32, I32, I32] -> [I32, I32, I32, I32],
        GraphicsPolygon => "graphics-polygon" : [I32, I32, EXTERN, I32, I32, ARRAY_REF, ARRAY_REF, I32, I32, I32] -> [EXTERN],
        GraphicsCurve => "graphics-curve" : [I32, I32, EXTERN, I32, I32, I32, I32, I32, I32, I32, I32] -> [EXTERN],
        GraphicsShape => "graphics-shape" : [I32, I32, EXTERN, I32, I32, I32, I32, I32, I32] -> [EXTERN],
        GraphicsGlyphs => "graphics-glyphs" : [I32, I32, EXTERN, I32, EXTERN_REF, F32, EXTERN, NULLABLE_ARRAY, F32, F32] -> [EXTERN],
        GraphicsSpan => "graphics-span" : [EXTERN_REF, I32] -> [I32, I32, I32, I32, I32],
        GraphicsImage => "graphics-image" : [I32, I32, EXTERN, I32, ARRAY_REF, I32, I32, I32, I32, I32, I32] -> [EXTERN],
        GraphicsImageRegion => "graphics-image-region" : [I32, I32, EXTERN, I32, ARRAY_REF, I32, I32, I32, I32, I32, I32, I32, I32, I32, I32, I64] -> [EXTERN],
        GraphicsImageSpan => "graphics-image-span" : [EXTERN_REF, I32] -> [I32, I32, I32, I32, I32],
        Affine => "affine" : [I32, F64, F64, F64, F64, F64, F64, F64, F64, F64, F64, F64, F64] -> [F64, F64, F64, F64, F64, F64, I32],
        CurveBounds => "curve-bounds" : [I32, F64, F64, F64, F64, F64, F64, F64, F64] -> [F64, F64, F64, F64],
        ArcSegment => "arc-segment" : [F64, F64, F64, F64, F64, F64, I32, I32] -> [I32, F64, F64, F64, F64, F64, F64],
        ArcGeometry => "arc-geometry" : [I32, I32, F64, F64, F64, F64, F64, F64, F64, F64, F64, F64] -> [F64, F64, F64, F64],
        CurveRegion => "curve-region" : [I32, F64, F64, F64, F64, F64, F64, F64, F64, F64, F64, F64, F64] -> [I32],
        CurveRoots => "curve-roots" : [F64, F64, F64, F64] -> [F64, F64, F64, I32],
        AffineInfo => "affine-info" : [I32, F64, F64, F64, F64, F64, F64] -> [I32],
        FontRegisterHint => "font-register-hint" : [EQ, EQ, I32] -> [I32],
        NumericShape => "numeric-shape" : [ARRAY_REF, I32, I32, I64, I32, I32, I32] -> [],
        NumericDescription => "numeric-description" : [ARRAY_REF, I64, I32, I32, I32, I32] -> [ARRAY_REF],
        FontCodesTracked => "font-codes-tracked" : [EXTERN_REF, ARRAY_REF, F32, I32, F32] -> [EXTERN_REF],
        ColorFromHsb => "color-from-hsb" : [F32,F32,F32] -> [I32],
        ColorToHsb => "color-to-hsb" : [I32,I32,I32] -> [F32,F32,F32],
        FontCoverage => "font-coverage" : [EXTERN, ARRAY_REF, I32, I32] -> [I32],
        FontCoverageCmap => "font-coverage-cmap" : [EXTERN, ARRAY_REF, I32, I32] -> [I32],
        FontBoundsTracked => "font-bounds-tracked" : [EXTERN_REF, ARRAY_REF, I32, I32, F32, I32, F32] -> [F32,F32,F32],
        FontDescribe => "font-describe" : [EXTERN_REF, ARRAY_REF, I32, I32, I32, I32] -> [ARRAY_REF],
        FontDecode => "font-decode" : [ARRAY_REF] -> [ARRAY_REF, I32, I32],
        FontOpen => "font-open" : [ARRAY_REF, I32] -> [EXTERN],
        FontCollection => "font-collection" : [EXTERN_REF] -> [EXTERN, I32],
        FontFaceAt => "font-face-at" : [EXTERN_REF, I32] -> [EXTERN_REF],
        FontLoad => "font-load" : [EXTERN_REF, I32] -> [EXTERN],
        FontName => "font-name" : [EXTERN_REF, ARRAY_REF] -> [ARRAY_REF],
        FontGlyph => "font-glyph" : [EXTERN_REF, I32] -> [I32],
        FontGlyphCmap => "font-glyph-cmap" : [EXTERN_REF, I32] -> [I32],
        FontShapeTracked => "font-shape-tracked" : [EXTERN_REF, ARRAY_REF, I32, I32, F32, I32, I32, F32] -> [EXTERN_REF],
        GlyphInfo => "glyph-info" : [EXTERN_REF, I32, I32] -> [I32],
        GlyphStrikeMetrics => "glyph-strike-metrics" : [EXTERN_REF, EXTERN_REF, I32, F32, I32] -> [F32, F32, F32, F32, F32, F32],
        GlyphEdit => "glyph-edit" : [EXTERN_REF, I32, F32, F32] -> [],
        GlyphSetMatrix => "glyph-set-matrix" : [EXTERN_REF, I32, F64, F64, F64, F64, F64, F64] -> [],
        GlyphMatrix => "glyph-matrix" : [EXTERN_REF, I32] -> [F64, F64, F64, F64, F64, F64],
        GlyphEquals => "glyph-equals" : [EXTERN_REF, EXTERN_REF] -> [I32],
        GlyphGeometry => "glyph-geometry" : [EXTERN_REF, I32, I32, F32, F32, I32] -> [EXTERN_REF],
        GlyphVisual => "glyph-visual" : [EXTERN_REF, I32] -> [F32, F32, F32, F32],
        GlyphLogical => "glyph-logical" : [EXTERN_REF] -> [F32, F32, F32, F32],
        GlyphPosition => "glyph-position" : [EXTERN_REF, I32] -> [F32, F32],
        ImageSniff => "image-sniff" : [ARRAY_REF, I32] -> [I32],
        ImageReaderOpen => "image-reader-open" : [EXTERN_REF, ARRAY_REF] -> [EXTERN, I32, I32],
        ImagePngTextOpen => "image-png-text-open" : [EXTERN_REF, I32, I32] -> [EXTERN, I32, I32, I32],
        ImagePngFields => "image-png-fields" : [EXTERN_REF, I32] -> [I32, I32, I32, I32, I32, I32, I32, I32, I32],
        ImagePngTextValue => "image-png-text-value" : [EXTERN_REF, I32, I32, I32, ARRAY_REF] -> [ARRAY_REF],
        ImagePngColors => "image-png-metadata-colors" : [EXTERN_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        ImageGifHeader => "image-gif-header" : [EXTERN_REF, I32, I32] -> [EXTERN, I32],
        ImageGifStart => "image-gif-start" : [I32, I32] -> [EXTERN_REF],
        ImageGifMerge => "image-gif-merge" : [EXTERN_REF, I32, ARRAY_REF, NULLABLE_ARRAY] -> [I32],
        ImageGifFinish => "image-gif-finish" : [EXTERN] -> [EXTERN_REF, I32],
        ImageGifOutput => "image-gif-output" : [EXTERN, EXTERN] -> [EXTERN_REF],
        ImageGifTree => "image-gif-tree" : [EXTERN_REF, I32] -> [EXTERN_REF, I32],
        ImageMetadataStep => "image-metadata-step" : [EXTERN_REF, I32, ARRAY_REF, ARRAY_REF] -> [I32, NULLABLE_ARRAY, NULLABLE_ARRAY],
        ImageReaderFrame => "image-reader-frame" : [EXTERN_REF, I32, I32] -> [I32],
        ImageReaderRead => "image-reader-read-layout" : [EXTERN_REF, ARRAY_REF, ARRAY_REF] -> [ARRAY_REF, I32, I32, I32, I32, I32, NULLABLE_ARRAY],
        ImageJpegOptions => "image-jpeg-options" : [ARRAY_REF, ARRAY_REF, ARRAY_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        ImageDecode => "image-decode-layout" : [EXTERN_REF, I32, ARRAY_REF] -> [ARRAY_REF, I32, I32, I32, NULLABLE_ARRAY],
        ImageIccPlan => "image-icc-plan" : [ARRAY_REF, ARRAY_REF, ARRAY_REF, ARRAY_REF, I32, I32, I32] -> [EXTERN],
        ImageIccRow => "image-icc-row" : [ARRAY_REF, ARRAY_REF, EXTERN_REF] -> [I32],
        ImageIccData => "image-icc-data" : [I32, I32, I32, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        ImageIccEdit => "image-icc-edit" : [ARRAY_REF, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        ImageIccIdentify => "image-icc-identify" : [ARRAY_REF] -> [I32],
        ImageIccCmyk => "image-icc-cmyk" : [ARRAY_REF, I32, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        ImageIccColor => "image-icc-color" : [NULLABLE_ARRAY, I32, I32, I32, F32, F32, F32] -> [F32, F32, F32, I32],
        ImageBmpProfile => "image-bmp-profile" : [ARRAY_REF, ARRAY_REF] -> [ARRAY_REF, EXTERN_REF],
        ImageBmpPixel => "image-bmp-pixel" : [I32, I32, I32, EXTERN] -> [I32],
        ImageConvertPixel => "image-convert-pixel" : [I32, I32, I32] -> [I32],
        ImageCmyk => "image-cmyk" : [I32, I32] -> [I32],
        ImageEncode => "image-encode-palette" : [ARRAY_REF, ARRAY_REF, I32, I32, I32, I32, NULLABLE_ARRAY, ARRAY_REF, NULLABLE_ARRAY] -> [ARRAY_REF, I32],
        ImageEncodeText => "image-encode-text" : [ARRAY_REF, ARRAY_REF, I32, I32, I32, I32, NULLABLE_ARRAY, ARRAY_REF, NULLABLE_ARRAY, EXTERN] -> [ARRAY_REF, I32],
        ImagePngSamples => "image-png-samples-palette" : [ARRAY_REF, I32, I32, I32, I32, I32, NULLABLE_ARRAY, ARRAY_REF, NULLABLE_ARRAY] -> [ARRAY_REF, I32],
        ImagePngSamplesText => "image-png-samples-text" : [ARRAY_REF, I32, I32, I32, I32, I32, NULLABLE_ARRAY, ARRAY_REF, NULLABLE_ARRAY, EXTERN] -> [ARRAY_REF, I32],
        CatalogOpen => "catalog-open" : [ARRAY_REF, ARRAY_REF, I32] -> [EXTERN],
        CatalogQuery => "catalog-query" : [EXTERN_REF, I32, ARRAY_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        XmlDatatype => "xml-datatype" : [ARRAY_REF, I32, ARRAY_REF, ARRAY_REF, I64] -> [NULLABLE_ARRAY, I32],
        GssOid => "gss-oid" : [I32, ARRAY_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        XPathCompile => "xpath-compile" : [ARRAY_REF, I32, I32] -> [EXTERN],
        XPathEvaluate => "xpath-evaluate" : [EXTERN_REF, EXTERN, ARRAY_REF, I32] -> [EXTERN, NULLABLE_ARRAY, F64, I32],
        SaslExchange => "sasl-exchange" : [I32, ARRAY_REF, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY] -> [NULLABLE_ARRAY],
        XPathFrame => "xpath-frame" : [EXTERN_REF] -> [EXTERN],
        XPathBound => "xpath-bound" : [EXTERN_REF, EXTERN, ARRAY_REF, I32, EXTERN_REF, STRUCT_REF, Ref(RefType::FUNCREF)] -> [EXTERN, NULLABLE_ARRAY, F64, I32],
        XPathArgument => "xpath-argument" : [EXTERN_REF, ARRAY_REF, I32] -> [EXTERN, NULLABLE_ARRAY, F64, I32, Ref(RefType::EQREF)],
        XPathReturn => "xpath-return" : [EXTERN_REF, I32, NULLABLE_ARRAY, F64, EXTERN, Ref(RefType::EQREF)] -> [],
        XPathNamespace => "xpath-namespace" : [EXTERN_REF, ARRAY_REF, NULLABLE_ARRAY] -> [NULLABLE_ARRAY],
        KerberosText => "kerberos-text" : [I32, ARRAY_REF, ARRAY_REF, I32] -> [NULLABLE_ARRAY],
        KerberosDerive => "kerberos-derive" : [ARRAY_REF, ARRAY_REF, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        KerberosTab => "kerberos-tab" : [ARRAY_REF, NULLABLE_STRUCT, ARRAY_REF, STRUCT_REF, ARRAY_REF, I32] -> [ARRAY_REF, I32],
        AgreementAccepts => "agreement-accepts" : [EXTERN_REF, I32] -> [I32],
        AgreementDerive => "agreement-derive" : [EXTERN_REF, EXTERN_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        SecurityKeyKind => "security-key-kind" : [EXTERN_REF, I32] -> [I32],
        SecurityKeyComponent => "security-key-component" : [EXTERN_REF, I32, I32] -> [EXTERN],
        SecurityKeyBytes => "security-key-bytes" : [EXTERN_REF, I32, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        DsaConfigure => "dsa-configure" : [EXTERN_REF, EXTERN_REF, EXTERN_REF] -> [EXTERN],
        DsaGenerate => "dsa-generate" : [EXTERN_REF] -> [EXTERN, EXTERN],
        DsaParameters => "dsa-parameters" : [I32, I32, NULLABLE_ARRAY] -> [EXTERN, EXTERN, EXTERN],
        DsaParameterDer => "dsa-parameter-der" : [EXTERN_REF, EXTERN_REF, EXTERN_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        DsaParameterText => "dsa-parameter-text" : [EXTERN_REF, EXTERN_REF, EXTERN_REF, ARRAY_REF] -> [ARRAY_REF],
        DhParameters => "dh-parameters" : [I32, I32, NULLABLE_ARRAY] -> [EXTERN, EXTERN, I32],
        DhParameterDer => "dh-parameter-der" : [EXTERN_REF, EXTERN_REF, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        DhParameterText => "dh-parameter-text" : [EXTERN_REF, EXTERN_REF, I32, ARRAY_REF] -> [ARRAY_REF],
        DhConfigure => "dh-configure" : [EXTERN, EXTERN, I32] -> [EXTERN, I32],
        DhGenerate => "dh-generate" : [EXTERN_REF, NULLABLE_ARRAY] -> [EXTERN, EXTERN, I32],
        DhLength => "dh-length" : [EXTERN_REF, I32] -> [I32],
        DhComponent => "dh-component" : [EXTERN_REF, I32, I32] -> [EXTERN_REF],
        DhImport => "dh-import" : [I32, EXTERN_REF, EXTERN_REF, EXTERN_REF] -> [EXTERN],
        PbkdfOpen => "pbkdf-open" : [ARRAY_REF, NULLABLE_ARRAY, I32] -> [I32, I32],
        PbkdfDerive => "pbkdf-derive" : [I32, ARRAY_REF, ARRAY_REF, I32, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        SecretKeyName => "secret-key-name" : [I32, ARRAY_REF] -> [ARRAY_REF],
        PbePassword => "pbe-password" : [ARRAY_REF, ARRAY_REF, I32] -> [NULLABLE_ARRAY],
        PbeRecover => "pbe-recover" : [ARRAY_REF, ARRAY_REF, ARRAY_REF, ARRAY_REF, I32] -> [NULLABLE_ARRAY],
        DesMaterial => "des-material" : [ARRAY_REF, I32, I32, I32] -> [NULLABLE_ARRAY, I32],
        AsymmetricOpen => "asymmetric-open" : [ARRAY_REF, NULLABLE_ARRAY, I32] -> [I32, I32],
        AsymmetricParams => "asymmetric-params" : [I32, I32, NULLABLE_ARRAY, I32] -> [I32],
        AsymmetricGenerate => "asymmetric-generate" : [I32, I32, I32] -> [EXTERN, EXTERN],
        AsymmetricDecode => "asymmetric-decode" : [I32, I32, ARRAY_REF] -> [EXTERN],
        PublicKeyAlgorithm => "public-key-algorithm" : [EXTERN_REF, ARRAY_REF] -> [ARRAY_REF],
        PublicKeyEncode => "public-key-encode" : [EXTERN_REF, ARRAY_REF] -> [ARRAY_REF],
        CertificatePublicKey => "certificate-public-key" : [EXTERN_REF] -> [EXTERN],
        CertificateCanVerify => "certificate-can-verify" : [EXTERN_REF] -> [I32],
        DigestOpen => "digest-open" : [I32, ARRAY_REF] -> [I32, EXTERN],
        DigestInit => "digest-init" : [EXTERN_REF, ARRAY_REF] -> [I32],
        DigestUpdate => "digest-update" : [EXTERN_REF, NULLABLE_ARRAY, I32, I32] -> [I32],
        DigestFinish => "digest-finish" : [EXTERN_REF, ARRAY_REF] -> [I32, NULLABLE_ARRAY],
        DigestClone => "digest-clone" : [EXTERN_REF] -> [EXTERN],
        DigestReset => "digest-reset" : [EXTERN_REF] -> [I32],
        CipherOpen => "cipher-open" : [ARRAY_REF, NULLABLE_ARRAY] -> [I32, EXTERN],
        CipherInit => "cipher-init" : [EXTERN_REF, I32, ARRAY_REF, ARRAY_REF, NULLABLE_ARRAY, I32, I32] -> [I32],
        CipherSize => "cipher-size" : [EXTERN_REF, I32] -> [I32, I32],
        CipherIv => "cipher-iv" : [EXTERN_REF, I32, ARRAY_REF] -> [I32, I32, NULLABLE_ARRAY],
        CipherParametersText => "cipher-parameters-text" : [ARRAY_REF, I32, ARRAY_REF] -> [ARRAY_REF],
        CipherParametersName => "cipher-parameters-name" : [ARRAY_REF, NULLABLE_ARRAY] -> [I32, I32],
        CertificatePssSpec => "certificate-pss-spec" : [ARRAY_REF, ARRAY_REF] -> [ARRAY_REF, ARRAY_REF, I32],
        CipherParametersDer => "cipher-parameters-der" : [I32, I32, I32, ARRAY_REF, NULLABLE_ARRAY] -> [I32, I32, NULLABLE_ARRAY],
        CipherTransfer => "cipher-transfer" : [EXTERN_REF, I32, NULLABLE_ARRAY, I32, I32, NULLABLE_ARRAY, I32, I32, I32, ARRAY_REF] -> [I32, I32, NULLABLE_ARRAY],
        CryptoRandomBytes => "crypto-random-bytes" : [ARRAY_REF] -> [I32],
        SecureRandomSha1 => "secure-random-sha1" : [I32] -> [EXTERN_REF],
        SecureRandomBytes => "secure-random-bytes" : [EXTERN, ARRAY_REF] -> [I32],
        SecureRandomSeed => "secure-random-seed" : [EXTERN, NULLABLE_ARRAY, I64] -> [],
        TlsOpenConfigured => "tls-open-configured" : [ARRAY_REF, I32, I32, I32] -> [I32, EXTERN],
        TlsOpen => "tls-open" : [ARRAY_REF] -> [I32, EXTERN],
        TlsOpenWithCipherOrder => "tls-open-with-cipher-order" : [ARRAY_REF, I32] -> [I32, EXTERN],
        TlsOpenWithPeerTrust => "tls-open-with-peer-trust" : [ARRAY_REF, I32] -> [I32, EXTERN],
        TlsInit => "tls-init" : [EXTERN_REF] -> [I32],
        TlsProtocols => "tls-protocols" : [EXTERN_REF] -> [I32],
        TlsEngine => "tls-engine" : [EXTERN_REF, NULLABLE_ARRAY] -> [I32, EXTERN],
        TlsEngineWithPeer => "tls-engine-with-peer" : [EXTERN_REF, NULLABLE_ARRAY, I32] -> [I32, EXTERN],
        TlsEngineControl => "tls-engine-control" : [EXTERN_REF, I32] -> [I32],
        TlsEnginePeerKey => "tls-engine-peer-key" : [EXTERN_REF] -> [EXTERN_REF],
        TlsEngineTransfer => "tls-engine-transfer" : [EXTERN_REF, I32, ARRAY_REF, I32, I32, ARRAY_REF, I32, I32] -> [I32, I32, I32, I32],
        TlsEngineSessionCertificates => "tls-engine-session-certificates" : [EXTERN_REF] -> [EXTERN],
        TlsEngineOptions => "tls-engine-options" : [EXTERN_REF, I32, I32, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY] -> [I32],
        TlsEngineParameters => "tls-engine-parameters" : [EXTERN_REF, I32, STRUCT_REF] -> [I32],
        TlsEngineDefaultName => "tls-engine-default-name" : [EXTERN_REF, STRUCT_REF] -> [NULLABLE_STRUCT],
        TlsEngineSniTask => "tls-engine-sni-task" : [EXTERN_REF, ARRAY_REF, STRUCT_REF, STRUCT_REF] -> [EXTERN, NULLABLE_ARRAY],
        TlsEngineAlpnTask => "tls-engine-alpn-task" : [EXTERN_REF, ARRAY_REF, STRUCT_REF] -> [EXTERN, NULLABLE_ARRAY],
        SocketAlpnTask => "socket-alpn-task" : [EXTERN_REF, ARRAY_REF, STRUCT_REF] -> [EXTERN, NULLABLE_ARRAY],
        AlpnDecision => "alpn-decision" : [EXTERN_REF, NULLABLE_ARRAY, I32] -> [],
        TlsCipherSuites => "tls-cipher-suites" : [EXTERN_REF, I32, ARRAY_REF, STRUCT_REF] -> [ARRAY_REF],
        TlsEngineAlpn => "tls-engine-alpn" : [EXTERN_REF, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        KeyStoreOpen => "key-store-open" : [] -> [EXTERN_REF],
        KeyStoreOpenCompatible => "key-store-open-compatible" : [I32] -> [EXTERN_REF],
        KeyStoreDomainOpen => "key-store-domain-open" : [] -> [EXTERN_REF],
        KeyStoreDomainPlan => "key-store-domain-plan" : [ARRAY_REF, ARRAY_REF, I32, ARRAY_REF, ARRAY_REF, STRUCT_REF] -> [EXTERN, NULLABLE_ARRAY, NULLABLE_ARRAY],
        KeyStoreDomainMember => "key-store-domain-member" : [EXTERN_REF, I32, I32, I32, NULLABLE_ARRAY, ARRAY_REF] -> [NULLABLE_ARRAY],
        KeyStoreDomainFinish => "key-store-domain-finish" : [EXTERN_REF, EXTERN_REF] -> [],
        KeyStoreProbe => "key-store-probe" : [ARRAY_REF] -> [I32],
        KeyStoreLoad => "key-store-load" : [EXTERN_REF, EXTERN, NULLABLE_ARRAY] -> [I32],
        KeyStoreStore => "key-store-store" : [EXTERN_REF, NULLABLE_ARRAY, ARRAY_REF] -> [I32, NULLABLE_ARRAY],
        KeyStoreSetProtectedKey => "key-store-set-protected-key" : [EXTERN_REF, ARRAY_REF, ARRAY_REF, NULLABLE_ARRAY] -> [I32],
        KeyStoreSetPrivateKey => "key-store-set-private-key" : [EXTERN_REF, ARRAY_REF, EXTERN, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY] -> [I32],
        KeyStoreSize => "key-store-size" : [EXTERN_REF] -> [I32],
        KeyStoreAliases => "key-store-aliases" : [EXTERN_REF, ARRAY_REF, ARRAY_REF, STRUCT_REF] -> [ARRAY_REF],
        KeyStoreCertificate => "key-store-certificate" : [EXTERN_REF, ARRAY_REF] -> [EXTERN],
        KeyStoreSetCertificate => "key-store-set-certificate" : [EXTERN_REF, ARRAY_REF, EXTERN] -> [I32],
        CertificateRead => "certificate-read" : [EXTERN_REF] -> [EXTERN],
        CertificateBlockStart => "certificate-block-start" : [] -> [EXTERN_REF],
        CertificateBlockFeed => "certificate-block-feed" : [EXTERN_REF, ARRAY_REF, I32] -> [I32],
        CertificateBlockDecode => "certificate-block-decode" : [EXTERN_REF, I32] -> [EXTERN],
        CertificateBlockPkcs7 => "certificate-block-pkcs7" : [EXTERN_REF, ARRAY_REF, STRUCT_REF] -> [NULLABLE_ARRAY],
        CertificateBlockPkcs7Crls => "certificate-block-pkcs7-crls" : [EXTERN_REF, ARRAY_REF, STRUCT_REF] -> [NULLABLE_ARRAY],
        CertificatePathEncode => "certificate-path-encode" : [ARRAY_REF, I32, ARRAY_REF] -> [I32, NULLABLE_ARRAY],
        CertificatePathDecode => "certificate-path-decode" : [EXTERN_REF, I32, ARRAY_REF, STRUCT_REF] -> [NULLABLE_ARRAY],
        CertificateEncode => "certificate-encode" : [EXTERN_REF, ARRAY_REF] -> [ARRAY_REF],
        CertificateCompare => "certificate-compare" : [EXTERN_REF, EXTERN_REF] -> [I32],
        TlsTrustManager => "tls-trust-manager" : [EXTERN] -> [EXTERN],
        TlsTrustIssuers => "tls-trust-issuers" : [EXTERN_REF, ARRAY_REF, STRUCT_REF] -> [ARRAY_REF],
        TlsTrustCheck => "tls-trust-check" : [EXTERN_REF, ARRAY_REF, I32] -> [I32],
        TlsTrustPath => "tls-trust-path" : [EXTERN_REF, ARRAY_REF, I32, STRUCT_REF] -> [ARRAY_REF],
        TlsTrustPurpose => "tls-trust-purpose" : [ARRAY_REF, ARRAY_REF, I32] -> [I32],
        TlsTrustEndpoint => "tls-trust-endpoint" : [ARRAY_REF, ARRAY_REF, NULLABLE_ARRAY, NULLABLE_ARRAY] -> [I32],
        TrustAlgorithm => "trust-algorithm" : [I32, ARRAY_REF] -> [I32],
        CertificateHash => "certificate-hash" : [EXTERN_REF] -> [I32],
        CertificateBasicConstraints => "certificate-basic-constraints" : [EXTERN_REF] -> [I32],
        CertificateVersion => "certificate-version" : [EXTERN_REF] -> [I32],
        CertificateDate => "certificate-date" : [EXTERN_REF, I32] -> [I64],
        CertificateBinary => "certificate-binary" : [EXTERN_REF, I32, ARRAY_REF] -> [ARRAY_REF],
        CertificateVerify => "certificate-verify" : [EXTERN_REF, EXTERN, NULLABLE_ARRAY] -> [I32],
        CertificateAlgorithm => "certificate-algorithm" : [EXTERN_REF, I32, ARRAY_REF] -> [ARRAY_REF],
        CertificateParameters => "certificate-parameters" : [EXTERN_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        CertificateExtensionValue => "certificate-extension-value" : [EXTERN_REF, NULLABLE_ARRAY, ARRAY_REF] -> [NULLABLE_ARRAY],
        SelectorAddName => "selector-add-name" : [EXTERN, I32, NULLABLE_ARRAY, NULLABLE_ARRAY] -> [EXTERN],
        SelectorNameCount => "selector-name-count" : [EXTERN_REF] -> [I32],
        SelectorNamesText => "selector-names-text" : [EXTERN_REF, I32, ARRAY_REF] -> [ARRAY_REF],
        CertificateHexDump => "certificate-hex-dump" : [ARRAY_REF, ARRAY_REF] -> [ARRAY_REF],
        SelectorPathNames => "selector-path-names" : [EXTERN_REF, NULLABLE_ARRAY] -> [I32],
        SelectorConstraints => "selector-constraints" : [ARRAY_REF, ARRAY_REF, NULLABLE_ARRAY] -> [I32],
        SelectorMatchNames => "selector-match-names" : [EXTERN_REF, NULLABLE_ARRAY, I32] -> [I32],
        SelectorOidValid => "selector-oid-valid" : [ARRAY_REF] -> [I32],
        SelectorPublicKey => "selector-public-key" : [ARRAY_REF] -> [EXTERN],
        SelectorKeyAlgorithm => "selector-key-algorithm" : [ARRAY_REF, ARRAY_REF] -> [I32],
        SelectorExtension => "selector-extension" : [NULLABLE_ARRAY, NULLABLE_ARRAY, I64, I32] -> [I32],
        CertificateIdentifierMatch => "certificate-identifier-match" : [NULLABLE_ARRAY, ARRAY_REF] -> [I32],
        CertificateExtensionOids => "certificate-extension-oids" : [EXTERN, NULLABLE_ARRAY, I32] -> [EXTERN, I32],
        CertificateAltNames => "certificate-alt-names" : [EXTERN, NULLABLE_ARRAY, I32, I32] -> [EXTERN, I32],
        CertificateAltName => "certificate-alt-name" : [EXTERN_REF, I32, ARRAY_REF, ARRAY_REF] -> [I32, I32, ARRAY_REF, NULLABLE_ARRAY, I32, NULLABLE_ARRAY],
        CertificateAnchorConstraints => "certificate-anchor-constraints" : [ARRAY_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        CertificatePathSearch => "certificate-path-search" : [] -> [EXTERN_REF],
        CertificatePathNext => "certificate-path-next" : [ARRAY_REF, ARRAY_REF, ARRAY_REF, I32, I32, I64, ARRAY_REF, EXTERN] -> [NULLABLE_ARRAY],
        CertificatePathValidateAnchors => "certificate-path-validate-anchors" : [ARRAY_REF, ARRAY_REF, ARRAY_REF, I64, I32] -> [I32, I32, I32, EXTERN],
        CertificatePathCheckCrls => "certificate-path-check-crls" : [ARRAY_REF, ARRAY_REF, ARRAY_REF, I32, ARRAY_REF, I64] -> [I32, I32, I64, I32, EXTERN],
        CertificateInvalidityDate => "certificate-invalidity-date" : [ARRAY_REF] -> [I64],
        CertificateUniqueId => "certificate-unique-id" : [EXTERN_REF, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        CertificateDescription => "certificate-description" : [EXTERN_REF, ARRAY_REF] -> [ARRAY_REF],
        CertificateKeyUsage => "certificate-key-usage" : [EXTERN_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        CertificatePolicyTreeOptions => "certificate-policy-tree-options" : [ARRAY_REF, ARRAY_REF, I32] -> [I32, I32, I32, EXTERN],
        CertificatePolicyNode => "certificate-policy-node" : [EXTERN_REF, I32, ARRAY_REF, ARRAY_REF, ARRAY_REF] -> [I32, I32, I32, ARRAY_REF, ARRAY_REF],
        CertificatePolicyText => "certificate-policy-text" : [EXTERN_REF, I32, ARRAY_REF] -> [ARRAY_REF],
        CertificatePolicyExpected => "certificate-policy-expected" : [EXTERN_REF, I32, ARRAY_REF, ARRAY_REF, STRUCT_REF] -> [ARRAY_REF],
        CertificatePolicyQualifier => "certificate-policy-qualifier" : [ARRAY_REF, ARRAY_REF] -> [NULLABLE_ARRAY, NULLABLE_ARRAY],
        KeyStoreEntryType => "key-store-entry-type" : [EXTERN_REF, ARRAY_REF] -> [I32],
        KeyStoreCreationDate => "key-store-creation-date" : [EXTERN_REF, ARRAY_REF] -> [I32, I64],
        KeyStoreUnqualifyAlias => "key-store-unqualify-alias" : [EXTERN_REF, ARRAY_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        KeyStoreReadAttributes => "key-store-read-attributes" : [EXTERN_REF, ARRAY_REF, ARRAY_REF, ARRAY_REF] -> [ARRAY_REF],
        Pkcs12AttributeEncode => "pkcs12-attribute-encode" : [ARRAY_REF, ARRAY_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        Pkcs12AttributeDecode => "pkcs12-attribute-decode" : [ARRAY_REF, ARRAY_REF, I32] -> [I32, NULLABLE_ARRAY, NULLABLE_ARRAY],
        KeyStorePrivateKey => "key-store-private-key" : [EXTERN_REF, ARRAY_REF, NULLABLE_ARRAY] -> [I32, EXTERN],
        KeyManagerOpen => "key-manager-open" : [EXTERN, NULLABLE_ARRAY] -> [I32, EXTERN],
        KeyManagerPrivateKey => "key-manager-private-key" : [EXTERN_REF, ARRAY_REF] -> [EXTERN],
        KeyCertificateChain => "key-certificate-chain" : [EXTERN_REF, I32, ARRAY_REF, ARRAY_REF, STRUCT_REF] -> [NULLABLE_ARRAY],
        PrivateKeyAlgorithm => "private-key-algorithm" : [EXTERN_REF, ARRAY_REF] -> [ARRAY_REF],
        PrivateKeyEncode => "private-key-encode" : [EXTERN_REF, ARRAY_REF] -> [ARRAY_REF],
        TlsInitManagers => "tls-init-managers" : [EXTERN_REF, EXTERN, I32, EXTERN] -> [I32],
        TlsInitJavaKeys => "tls-init-java-keys" : [EXTERN_REF, EXTERN, I32] -> [I32],
        TlsInitJavaPeerTrust => "tls-init-java-peer-trust" : [EXTERN_REF, EXTERN, I32] -> [I32],
        TlsEngineTrustTask => "tls-engine-trust-task" : [EXTERN_REF, ARRAY_REF, STRUCT_REF, STRUCT_REF] -> [EXTERN, NULLABLE_ARRAY, NULLABLE_STRUCT],
        SocketTrustTask => "socket-trust-task" : [EXTERN_REF, ARRAY_REF, STRUCT_REF, STRUCT_REF] -> [EXTERN, NULLABLE_ARRAY, NULLABLE_STRUCT],
        TlsTrustDecision => "tls-trust-decision" : [EXTERN_REF, I32] -> [],
        TlsTrustSetIssuers => "tls-trust-set-issuers" : [EXTERN_REF, NULLABLE_ARRAY] -> [],
        TlsEngineKeyTask => "tls-engine-key-task" : [EXTERN_REF, ARRAY_REF, STRUCT_REF, ARRAY_REF, STRUCT_REF] -> [EXTERN, NULLABLE_ARRAY, NULLABLE_ARRAY],
        SocketKeyTask => "socket-key-task" : [EXTERN_REF, ARRAY_REF, STRUCT_REF, ARRAY_REF, STRUCT_REF] -> [EXTERN, NULLABLE_ARRAY, NULLABLE_ARRAY],
        TlsKeyDecision => "tls-key-decision" : [EXTERN_REF, EXTERN, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, I32] -> [I32],
        TlsKeyCertificate => "tls-key-certificate" : [NULLABLE_ARRAY] -> [EXTERN],
        SocketHandshakeAlpn => "socket-handshake-alpn" : [EXTERN_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        KeyManagerAliases => "key-manager-aliases" : [EXTERN_REF, NULLABLE_ARRAY, NULLABLE_ARRAY, I32, ARRAY_REF, STRUCT_REF] -> [NULLABLE_ARRAY],
        SocketOpen => "socket-open" : [EXTERN, I32] -> [I32, EXTERN],
        SocketOpenDatagram => "socket-open-datagram" : [STRUCT_REF, I32] -> [I32, EXTERN],
        SocketSetProxy => "socket-set-proxy" : [EXTERN_REF, I32, STRUCT_REF] -> [],
        SocketLayer => "socket-layer" : [EXTERN_REF, EXTERN_REF, NULLABLE_ARRAY, EXTERN, I32, I32] -> [I32, EXTERN],
        SocketConnect => "socket-connect" : [EXTERN_REF, NULLABLE_ARRAY, I32, I32] -> [I32],
        SocketBindAddress => "socket-bind-address" : [EXTERN_REF, NULLABLE_STRUCT, I32] -> [I32],
        SocketConnectAddress => "socket-connect-address" : [EXTERN_REF, STRUCT_REF, I32, NULLABLE_STRUCT, I32, I32] -> [I32],
        SocketPeerAddress => "socket-peer-address" : [EXTERN_REF] -> [NULLABLE_STRUCT],
        SocketAccept => "socket-accept" : [EXTERN_REF] -> [I32, EXTERN],
        SocketPeerKey => "socket-peer-key" : [EXTERN_REF] -> [EXTERN_REF],
        SocketControl => "socket-control" : [EXTERN_REF, I32, I32] -> [I32],
        SocketGenericOption => "socket-generic-option" : [EXTERN, I32, I32, I32] -> [I32],
        SocketAddressInfo => "socket-address-info" : [EXTERN_REF, I32, ARRAY_REF, ARRAY_REF] -> [NULLABLE_ARRAY, I32, I32, NULLABLE_ARRAY],
        UrlParse => "url-parse" : [NULLABLE_ARRAY, ARRAY_REF, I32] -> [I32, NULLABLE_ARRAY],
        BootUrlParse => "boot-url-parse" : [NULLABLE_ARRAY, ARRAY_REF, I32] -> [I32, NULLABLE_ARRAY],
        JarUrlResolve => "jar-url-resolve" : [ARRAY_REF, ARRAY_REF, I32] -> [ARRAY_REF],
        MountedDirectoryResource => "mounted-directory-resource" : [ARRAY_REF, ARRAY_REF, I32] -> [NULLABLE_ARRAY],
        MountedJarResource => "mounted-jar-resource" : [ARRAY_REF, ARRAY_REF] -> [ARRAY_REF],
        JarLoaderResource => "jar-loader-resource" : [ARRAY_REF, ARRAY_REF] -> [NULLABLE_ARRAY, NULLABLE_ARRAY],
        DirectoryLookupName => "directory-lookup-name" : [ARRAY_REF, I32] -> [NULLABLE_ARRAY],
        UrlHandlerStart => "url-handler-start" : [NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, ARRAY_REF, I32] -> [I32, I32, I32, I32, NULLABLE_ARRAY, NULLABLE_ARRAY],
        UrlHandlerParse => "url-handler-parse" : [ARRAY_REF, ARRAY_REF, I32, I32, I32] -> [I32, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, I32],
        UrlConstructPartsWithHandler => "url-construct-parts-with-handler" : [NULLABLE_ARRAY, NULLABLE_ARRAY, I32, NULLABLE_ARRAY, ARRAY_REF, I32, I32] -> [I32, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, I32],
        UrlMimeInit => "url-mime-init" : [I32] -> [],
        UrlText => "url-text" : [ARRAY_REF, I32, I32] -> [NULLABLE_ARRAY],
        UrlPort => "url-port" : [ARRAY_REF, I32, I32] -> [I32],
        HttpUrlRedirectLimit => "http-url-redirect-limit" : [] -> [I32],
        ConfigureHttpUrlTls => "configure-http-url-tls" : [EXTERN_REF, EXTERN] -> [I32],
        NewHttpUrlConnection => "new-http-url-connection" : [ARRAY_REF, I32] -> [EXTERN_REF],
        HttpUrlAuthenticatedProxy => "http-url-authenticated-proxy" : [EXTERN_REF, Ref(RefType::EQREF)] -> [],
        HttpUrlSocksProxy => "http-url-socks-proxy" : [EXTERN_REF, Ref(RefType::EQREF)] -> [],
        HttpUrlConnectionNumber => "http-url-connection-number" : [EXTERN_REF, I32, I32] -> [I64],
        HttpUrlIfModifiedSince => "http-url-if-modified-since" : [EXTERN_REF, I64] -> [],
        HttpUrlConnectionText => "http-url-connection-text" : [EXTERN_REF, I32, NULLABLE_ARRAY, NULLABLE_ARRAY, ARRAY_REF] -> [I32, NULLABLE_ARRAY],
        HttpUrlConnectionBody => "http-url-connection-body" : [EXTERN_REF, I32] -> [I32, EXTERN],
        HttpUrlConnectionIndexedHeader => "http-url-connection-indexed-header" : [EXTERN_REF, I32, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        NewHttpUrlAuthCache => "new-http-url-auth-cache" : [] -> [EXTERN_REF],
        PrepareHttpUrlAuth => "prepare-http-url-auth" : [EXTERN_REF, EXTERN] -> [],
        HttpUrlTunnelChallenge => "http-url-tunnel-challenge" : [EXTERN_REF, EXTERN, ARRAY_REF, ARRAY_REF] -> [I32, NULLABLE_ARRAY, NULLABLE_ARRAY],
        HttpUrlAuthWithCookieStreaming => "http-url-auth-with-cookie-streaming" : [EXTERN_REF, EXTERN, EQ, ARRAY_REF, ARRAY_REF, ARRAY_REF, STRUCT_REF, STRUCT_REF] -> [I32, NULLABLE_ARRAY, NULLABLE_ARRAY, EQ],
        HttpUrlAuthRetry => "http-url-auth-retry" : [EXTERN_REF, EQ] -> [I32],
        OpenHttpUrlCookieOutput => "open-http-url-cookie-output" : [EXTERN_REF, EQ, ARRAY_REF, ARRAY_REF, STRUCT_REF, STRUCT_REF] -> [I32, EXTERN, EQ],
        WriteHttpUrlOutput => "write-http-url-output" : [EXTERN_REF, NULLABLE_ARRAY, I32, I32] -> [I32],
        HttpUrlOutputControl => "http-url-output-control" : [EXTERN_REF, I32] -> [I32],
        ConfigureHttpUrlOutput => "configure-http-url-output" : [EXTERN_REF, I32, I64] -> [],
        UrlModifiedDate => "url-modified-date" : [I64, ARRAY_REF] -> [NULLABLE_ARRAY],
        FileUrlMetadata => "file-url-metadata" : [NULLABLE_ARRAY, I32] -> [I64],
        SocketRead => "socket-read" : [EXTERN_REF, NULLABLE_ARRAY, I32, I32] -> [I32],
        SocketWrite => "socket-write" : [EXTERN_REF, NULLABLE_ARRAY, I32, I32] -> [I32],
        SocketOptions => "socket-options" : [EXTERN_REF, I32, I32, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY] -> [I32],
        SocketTlsParameters => "socket-tls-parameters" : [EXTERN_REF, I32, STRUCT_REF] -> [I32],
        SocketDefaultTlsName => "socket-default-tls-name" : [EXTERN_REF, STRUCT_REF] -> [NULLABLE_STRUCT],
        SocketSniTask => "socket-sni-task" : [EXTERN_REF, ARRAY_REF, STRUCT_REF, STRUCT_REF] -> [EXTERN, NULLABLE_ARRAY],
        SocketCiphers => "socket-ciphers" : [EXTERN_REF, I32, ARRAY_REF, STRUCT_REF] -> [ARRAY_REF],
        SocketSessionCertificates => "socket-session-certificates" : [EXTERN_REF] -> [EXTERN],
        TlsSessionChain => "tls-session-chain" : [EXTERN, I32, ARRAY_REF, STRUCT_REF] -> [NULLABLE_ARRAY],
        TlsSessionPrincipal => "tls-session-principal" : [EXTERN, I32] -> [EXTERN],
        TlsSessionState => "tls-session-state" : [EXTERN, I32] -> [I64],
        TlsSessionId => "tls-session-id" : [EXTERN, ARRAY_REF] -> [ARRAY_REF],
        TlsSessionContext => "tls-session-context" : [EXTERN] -> [EXTERN],
        TlsSessionEqual => "tls-session-equal" : [EXTERN, EXTERN] -> [I32],
        TlsSessionHash => "tls-session-hash" : [EXTERN] -> [I32],
        TlsSessionView => "tls-session-view" : [EXTERN_REF, STRUCT_REF, STRUCT_REF, ARRAY_REF] -> [STRUCT_REF],
        TlsEngineHandshakeSession => "tls-engine-handshake-session" : [EXTERN_REF, I32] -> [I32, EXTERN],
        SocketHandshakeSession => "socket-handshake-session" : [EXTERN_REF, I32] -> [I32, EXTERN],
        TlsUpdateHandshakeView => "tls-update-handshake-view" : [EXTERN_REF, STRUCT_REF, I32] -> [],
        TlsExportKeyingMaterial => "tls-export-keying-material" : [EXTERN, ARRAY_REF, NULLABLE_ARRAY, I32, ARRAY_REF] -> [I32, NULLABLE_ARRAY],
        TlsSignatureSchemes => "tls-signature-schemes" : [EXTERN, I32, ARRAY_REF, STRUCT_REF] -> [ARRAY_REF],
        TlsSessionServerNames => "tls-session-server-names" : [EXTERN, ARRAY_REF, STRUCT_REF, STRUCT_REF] -> [ARRAY_REF],
        TlsSessionStatuses => "tls-session-statuses" : [EXTERN, ARRAY_REF, ARRAY_REF] -> [ARRAY_REF],
        SniHostName => "sni-host-name" : [I32, ARRAY_REF, ARRAY_REF, STRUCT_REF] -> [NULLABLE_ARRAY, NULLABLE_STRUCT],
        SniNameValue => "sni-name-value" : [I32, I32, ARRAY_REF, NULLABLE_ARRAY, NULLABLE_ARRAY] -> [I32, NULLABLE_ARRAY],
        SniDecision => "sni-decision" : [EXTERN_REF, I32] -> [],
        SniRegexCompileVersioned => "sni-regex-compile-v2" : [ARRAY_REF, I32] -> [EXTERN, NULLABLE_ARRAY, I32],
        SniRegexMatches => "sni-regex-matches" : [EXTERN_REF, ARRAY_REF] -> [I32],
        TlsBindingValue => "tls-binding-value" : [STRUCT_REF, STRUCT_REF, I32, Ref(RefType::EQREF), NULLABLE_STRUCT] -> [Ref(RefType::EQREF)],
        TlsBindingNames => "tls-binding-names" : [STRUCT_REF, ARRAY_REF] -> [ARRAY_REF],
        TlsContextFor => "tls-context-for" : [EXTERN_REF, I32] -> [EXTERN_REF],
        TlsCacheControl => "tls-cache-control" : [EXTERN_REF, I32, I32] -> [I32],
        TlsCacheLookup => "tls-cache-lookup" : [EXTERN_REF, ARRAY_REF, STRUCT_REF, STRUCT_REF, ARRAY_REF] -> [NULLABLE_STRUCT],
        TlsCacheIds => "tls-cache-ids" : [EXTERN_REF, ARRAY_REF, ARRAY_REF] -> [ARRAY_REF],
        CertificatePrincipal => "certificate-principal" : [EXTERN_REF, I32] -> [EXTERN_REF],
        X500Read => "x500-read" : [ARRAY_REF] -> [EXTERN],
        X500Name => "x500-name" : [EXTERN_REF, I32, NULLABLE_ARRAY, ARRAY_REF] -> [NULLABLE_ARRAY],
        X500Encode => "x500-encode" : [EXTERN_REF, ARRAY_REF] -> [ARRAY_REF],
        X500Equal => "x500-equal" : [EXTERN_REF, EXTERN_REF] -> [I32],
        X500Hash => "x500-hash" : [EXTERN_REF] -> [I32],
        SocketAlpn => "socket-alpn" : [EXTERN_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        ServletRange => "servlet-range" : [I64, I32, I32, I32, I32, I32] -> [I32],
        ServletReduce => "servlet-reduce" : [ARRAY_REF, NULLABLE_ARRAY, I32] -> [I32],
        ServletSubtotal => "servlet-subtotal" : [] -> [I32],
        ServletDispatchMethod => "servlet-dispatch-method" : [I64] -> [I32],
        ServletText => "servlet-text" : [I64, I32, NULLABLE_ARRAY, ARRAY_REF] -> [NULLABLE_ARRAY],
        RestResponseMedia => "rest-response-media" : [ARRAY_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        RestResourceIndex => "rest-resource-index" : [ARRAY_REF, ARRAY_REF, ARRAY_REF] -> [I32],
        ServletRequestHeaders => "servlet-request-headers" : [I64, I32, NULLABLE_ARRAY, ARRAY_REF, STRUCT_REF, ARRAY_REF] -> [ARRAY_REF],
        ServletRequestLocalePreferences => "servlet-request-locale-preferences" : [I64, I32, STRUCT_REF, STRUCT_REF, ARRAY_REF, ARRAY_REF] -> [ARRAY_REF, NULLABLE_ARRAY],
        ServletContentLength => "servlet-content-length" : [I64] -> [I64],
        ServletParseHeaderDate => "servlet-parse-header-date" : [ARRAY_REF] -> [I64],
        ServletRequestPort => "servlet-request-port" : [I64, I32] -> [I32],
        ServletRequestIdentity => "servlet-request-identity" : [I64, I32, EQ] -> [EQ],
        ServletStaticRedispatch => "servlet-static-redispatch" : [I64, I32] -> [I32, I32, I32, I64, EXTERN],
        ServletStaticHeader => "servlet-static-header" : [EXTERN_REF, I32, ARRAY_REF] -> [NULLABLE_ARRAY, NULLABLE_ARRAY],
        ServletStaticPart => "servlet-static-part" : [EXTERN_REF, I32, ARRAY_REF] -> [I32, I32, NULLABLE_ARRAY],
        ServletStaticTextChunk => "servlet-static-text-chunk" : [I32, I32, ARRAY_REF] -> [ARRAY_REF, I32],
        ServletResource => "servlet-resource" : [NULLABLE_ARRAY] -> [I32],
        ServletResourceRange => "servlet-resource-range" : [I32] -> [I32, I32],
        ServletResourceText => "servlet-resource-text" : [I32, I32, NULLABLE_ARRAY, ARRAY_REF] -> [NULLABLE_ARRAY],
        ServletResourcePaths => "servlet-resource-paths" : [NULLABLE_ARRAY, ARRAY_REF, STRUCT_REF, ARRAY_REF] -> [I32, NULLABLE_ARRAY],
        ServletStatus => "servlet-status" : [I64, I32] -> [I32],
        ServletSendError => "servlet-send-error" : [I64, I32, NULLABLE_ARRAY] -> [I32],
        ServletErrorBegin => "servlet-error-begin" : [I64, NULLABLE_ARRAY, NULLABLE_ARRAY, I32] -> [I32, I32],
        ServletErrorEnd => "servlet-error-end" : [I64, I32] -> [],
        ServletIsCommitted => "servlet-is-committed" : [I64] -> [I32],
        ServletHeader => "servlet-header" : [I64, ARRAY_REF, ARRAY_REF, I32] -> [I32],
        ServletContainsHeader => "servlet-contains-header" : [I64, NULLABLE_ARRAY] -> [I32],
        ServletResponseHeaders => "servlet-response-headers" : [I64, I32, NULLABLE_ARRAY, ARRAY_REF, STRUCT_REF, ARRAY_REF] -> [I32, ARRAY_REF],
        ServletDateHeader => "servlet-date-header" : [I64, NULLABLE_ARRAY, I64, I32] -> [],
        ServletRedirect => "servlet-redirect" : [I64, NULLABLE_ARRAY, I32, I32] -> [I32],
        ServletWrite => "servlet-write" : [I64, NULLABLE_ARRAY, I32] -> [I32],
        ServletWriteChars => "servlet-write-chars" : [I64, ARRAY_REF, I32, I32] -> [I32],
        ServletWriteBytes => "servlet-write-bytes" : [I64, NULLABLE_ARRAY, I32, I32] -> [I32],
        ServletWriteBuffer => "servlet-write-buffer" : [I64, ARRAY_REF, I32, I32, STRUCT_REF, I32] -> [I32],
        ServletRestEventOpen => "servlet-rest-event-open" : [I64] -> [EXTERN],
        ServletResponseOutput => "servlet-response-output" : [I64, I32, I64] -> [I32],
        ServletReadBody => "servlet-read-body" : [I64, NULLABLE_ARRAY, I32, I32, I32] -> [I32],
        ServletReadAll => "servlet-read-all" : [I64, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        ServletBodyState => "servlet-body-state" : [I64, I32] -> [I32],
        ServletRequestTrailers => "servlet-request-trailers" : [I64, ARRAY_REF, STRUCT_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        ServletGetResponseTrailers => "servlet-get-response-trailers" : [I64] -> [EQ],
        ServletSetResponseTrailers => "servlet-set-response-trailers" : [I64, EQ, Ref(RefType::FUNCREF)] -> [I32],
        ServletResponseTrailerEntry => "servlet-response-trailer-entry" : [I64, NULLABLE_ARRAY, NULLABLE_ARRAY] -> [],
        ServletRequestCookies => "servlet-request-cookies" : [I64, ARRAY_REF, STRUCT_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        ServletAddCookie => "servlet-add-cookie" : [I64, NULLABLE_STRUCT] -> [I32],
        ServletCookieName => "servlet-cookie-name" : [NULLABLE_ARRAY] -> [I32],
        ServletCookieAttribute => "servlet-cookie-attribute" : [STRUCT_REF, STRUCT_REF] -> [NULLABLE_STRUCT],
        ServletCookieSetAttribute => "servlet-cookie-set-attribute" : [STRUCT_REF, NULLABLE_STRUCT, NULLABLE_STRUCT, ARRAY_REF] -> [I32],
        ServletCookieEquals => "servlet-cookie-equals" : [STRUCT_REF, STRUCT_REF] -> [I32],
        ServletCookieHash => "servlet-cookie-hash" : [STRUCT_REF] -> [I32],
        ServletCookieAttributeKeysEqual => "servlet-cookie-attribute-keys-equal" : [STRUCT_REF, ARRAY_REF] -> [I32],
        ServletParameterFirst => "servlet-parameter-first" : [I64, NULLABLE_ARRAY, ARRAY_REF] -> [I32, NULLABLE_ARRAY],
        ServletParameters => "servlet-parameters" : [I64, I32, NULLABLE_ARRAY, ARRAY_REF, ARRAY_REF, STRUCT_REF, ARRAY_REF] -> [I32, EQ],
        ServletParameterMap => "servlet-parameter-map" : [I64, EQ] -> [EQ],
        ServletSetRequestEncoding => "servlet-set-request-encoding" : [I64, NULLABLE_ARRAY] -> [I32],
        ServletSetContextRequestEncoding => "servlet-set-context-request-encoding" : [NULLABLE_ARRAY] -> [I32],
        ServletSetContextResponseEncoding => "servlet-set-context-response-encoding" : [NULLABLE_ARRAY] -> [I32],
        ServletContextConfigure => "servlet-context-configure" : [I32, I32] -> [I32],
        ServletDeclareRole => "servlet-declare-role" : [ARRAY_REF] -> [],
        ServletWebSocketAdd => "servlet-websocket-add" : [I32, ARRAY_REF, ARRAY_REF] -> [I32],
        ServletWebSocketRegister => "servlet-websocket-register" : [ARRAY_REF, ARRAY_REF] -> [],
        ServletRegister => "servlet-register" : [I32, ARRAY_REF] -> [I32],
        ServletRegistrationMappings => "servlet-registration-mappings" : [I32, I32, ARRAY_REF, STRUCT_REF, ARRAY_REF] -> [I32, NULLABLE_ARRAY],
        ServletFilterMappingAdd => "servlet-filter-mapping-add" : [I32, I32, I32, I32, ARRAY_REF] -> [I32],
        ServletStartupOrder => "servlet-startup-order" : [ARRAY_REF] -> [I32],
        ServletRequireSecurity => "servlet-require-security" : [] -> [],
        ServletRequireDescriptorSecurity => "servlet-require-descriptor-security" : [] -> [],
        ServletRequireDenyUncovered => "servlet-require-deny-uncovered" : [] -> [],
        ServletRequireRoleReferences => "servlet-require-role-references" : [] -> [],
        ServletRequireProtectedTransport => "servlet-require-protected-transport" : [] -> [],
        ServletClientCertificates => "servlet-client-certificates" : [I64, ARRAY_REF, STRUCT_REF] -> [NULLABLE_ARRAY],
        ServletAuthentication => "servlet-authentication" : [I64, I32, NULLABLE_ARRAY] -> [I32],
        ServletCredentials => "servlet-credentials" : [I64, I32, NULLABLE_ARRAY, NULLABLE_ARRAY] -> [I32],
        ServletSetResponseText => "servlet-set-response-text" : [I64, I32, NULLABLE_ARRAY] -> [I32],
        ServletGetResponseLocale => "servlet-get-response-locale" : [I64] -> [I32, EQ],
        ServletSetResponseLocale => "servlet-set-response-locale" : [I64, EQ, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY] -> [],
        ServletSetMultipartConfig => "servlet-set-multipart-config" : [I32, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32],
        ServletGetParts => "servlet-get-parts" : [I64, I32, NULLABLE_ARRAY, STRUCT_REF, ARRAY_REF] -> [I32, EQ],
        ServletPartText => "servlet-part-text" : [I64, I32, I32, NULLABLE_ARRAY, STRUCT_REF, ARRAY_REF, ARRAY_REF] -> [EQ],
        ServletPartAction => "servlet-part-action" : [I64, I32, I32, NULLABLE_ARRAY] -> [I64],
        ServletPartRead => "servlet-part-read" : [I64, I32, I64, NULLABLE_ARRAY, I32, I32] -> [I32],
        ServletFilterAt => "servlet-filter-at" : [I64, I32] -> [I32],
        ServletDispatcherTarget => "servlet-dispatcher-target" : [I64, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        ServletDispatchBegin => "servlet-dispatch-begin" : [I64, ARRAY_REF, I32, I32] -> [I32],
        ServletDispatchEnd => "servlet-dispatch-end" : [I64, I32] -> [],
        ServletMapping => "servlet-mapping" : [I64, I32, EQ] -> [EQ],
        ServletDispatchType => "servlet-dispatch-type" : [I64] -> [I32],
        ServletDispatchAttributeNames => "servlet-dispatch-attribute-names" : [I64, ARRAY_REF, STRUCT_REF, ARRAY_REF] -> [ARRAY_REF],
        ServletLegacyDispatchAttributeNames => "servlet-legacy-dispatch-attribute-names" : [I64, ARRAY_REF, STRUCT_REF, ARRAY_REF] -> [ARRAY_REF],
        CdiScannedAdd => "cdi-scanned-add" : [ARRAY_REF] -> [],
        CdiMessage => "cdi-message" : [I32, ARRAY_REF] -> [],
        CdiEnhanceNext => "cdi-enhance-next" : [I32] -> [I32],
        CdiRegisterNext => "cdi-register-next" : [I32] -> [I32],
        CdiSynthetic => "cdi-synthetic" : [I32, I32, ARRAY_REF, I32] -> [I32],
        CdiSyntheticWide => "cdi-synthetic-wide" : [I32, I32, I64] -> [I32],
        CdiTargetName => "cdi-target-name" : [I32, ARRAY_REF] -> [],
        CdiTargetInfo => "cdi-target-info" : [I32, I32] -> [I32],
        CdiParameter => "cdi-parameter" : [I32, I32] -> [I32],
        CdiMetaRegister => "cdi-meta-register" : [I32, ARRAY_REF] -> [I32],
        CdiMetaAdd => "cdi-meta-add" : [I32, ARRAY_REF] -> [],
        ServletConversationStatus => "servlet-conversation-status" : [] -> [I32],
        ServletConversationBegin => "servlet-conversation-begin" : [I64, NULLABLE_ARRAY] -> [I32],
        ServletConversationId => "servlet-conversation-id" : [ARRAY_REF] -> [NULLABLE_ARRAY],
        ServletConversationState => "servlet-conversation-state" : [I32, I64] -> [I64],
        ServletConversationBean => "servlet-conversation-bean" : [I32, EQ] -> [EQ],
        ServletSessionBean => "servlet-session-bean" : [I64, I32, EQ] -> [EQ],
        ServletCurrentToken => "servlet-current-token" : [] -> [I64],
        ServletRequestActive => "servlet-request-active" : [] -> [I32],
        ServletRequestControl => "servlet-request-control" : [I64, EQ, I32] -> [I32],
        ServletContextualRequestBean => "servlet-contextual-request-bean" : [I64, I32, EQ] -> [EQ],
        ServletAsync => "servlet-async" : [I64, I64, I32, I64, EQ] -> [I64],
        ServletAsyncDispatch => "servlet-async-dispatch-path" : [I64, I64, NULLABLE_ARRAY] -> [I32],
        ServletAsyncListen => "servlet-async-listen" : [I64, I64, EQ, EQ, EQ, I32] -> [I32],
        ServletUpgrade => "servlet-upgrade" : [I64, I32, EQ] -> [I32],
        ServletGetSession => "servlet-get-session" : [I64] -> [NULLABLE_STRUCT],
        ServletRestoreSession => "servlet-restore-session" : [I64, STRUCT_REF, ARRAY_REF, I64, I64, I32] -> [I32],
        ServletNewSession => "servlet-new-session" : [I64, STRUCT_REF, ARRAY_REF] -> [I32],
        ServletSessionText => "servlet-session-text" : [I64, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        ServletSessionState => "servlet-session-state" : [I64, I32, I32] -> [I64],
        ServletSessionCookieConfigure => "servlet-session-cookie-configure" : [I32, NULLABLE_ARRAY, NULLABLE_ARRAY] -> [],
        ServletAccessSession => "servlet-access-session" : [I64, ARRAY_REF, Ref(RefType::EQREF)] -> [I32],
        ServletEncodeSessionUrl => "servlet-encode-session-url" : [I64, ARRAY_REF] -> [NULLABLE_ARRAY],
        ServletCloseSessions => "servlet-close-sessions" : [] -> [],
        SystemTime => "system-time" : [I32] -> [I64],
        AvailableProcessors => "available-processors" : [] -> [I32],
        HeapTotalMemory => "heap-total-memory" : [] -> [I64],
        HeapFreeMemory => "heap-free-memory" : [] -> [I64],
        HeapMaxMemory => "heap-max-memory" : [] -> [I64],
        MemoryUsageSample => "memory-usage-sample" : [I32] -> [I64, I64, I64, I64],
        MemoryManagementControl => "memory-management-control" : [I32, I32] -> [I32],
        OperatingSystemMemory => "operating-system-memory" : [I32] -> [I64],
        OperatingSystemLoad => "operating-system-load" : [I32] -> [F64],
        ThreadCpuMetric => "thread-cpu-metric" : [I32, I64] -> [I64],
        ThreadCpuSchedule => "thread-cpu-schedule" : [I32, I64] -> [],
        ClassLoadingMetric => "class-loading-metric" : [I32, I32] -> [I64],
        GarbageCollectorMetric => "garbage-collector-metric" : [I32] -> [I64],
        RuntimeManagementMetric => "runtime-management-metric" : [I32] -> [I64],
        RuntimeManagementName => "runtime-management-name" : [ARRAY_REF] -> [ARRAY_REF],
        RuntimeInputArguments => "runtime-input-arguments" : [ARRAY_REF, ARRAY_REF, STRUCT_REF] -> [ARRAY_REF],
        TelemetryEnabled => "telemetry-enabled" : [] -> [I32],
        TelemetryLog => "telemetry-log" : [STRUCT_REF, Ref(RefType::FUNCREF)] -> [I32],
        JmxPermission => "jmx-permission" : [I32, ARRAY_REF, ARRAY_REF, I32] -> [ARRAY_REF, I32],
        JmxRestoreUrl => "jmx-restore-url" : [ARRAY_REF, NULLABLE_ARRAY, NULLABLE_ARRAY, I32, NULLABLE_ARRAY] -> [I32, ARRAY_REF],
        JmxServiceUrl => "jmx-service-url" : [ARRAY_REF, NULLABLE_ARRAY, I32, NULLABLE_ARRAY] -> [ARRAY_REF, ARRAY_REF, ARRAY_REF, ARRAY_REF, I32],
        JmxNameParse => "jmx-name-parse" : [ARRAY_REF, NULLABLE_ARRAY] -> [EXTERN],
        JmxNameText => "jmx-name-text" : [EXTERN, I32, NULLABLE_ARRAY, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        JmxNameInt => "jmx-name-int" : [EXTERN_REF, I32, EXTERN, NULLABLE_ARRAY] -> [I32],
        FindDeadlockedThreads => "find-deadlocked-threads" : [ARRAY_REF, I32] -> [NULLABLE_ARRAY],
        FindLegacyDeadlockedThreads => "find-legacy-deadlocked-threads" : [ARRAY_REF, I32] -> [NULLABLE_ARRAY],
        TrackSynchronizer => "track-synchronizer" : [Ref(RefType::EQREF), I64, I64] -> [],
        OwnedSynchronizers => "owned-synchronizers" : [I64, ARRAY_REF] -> [ARRAY_REF],
        ZipDecodeText => "zip-decode-text" : [ARRAY_REF, ARRAY_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        ZipEncodeText => "zip-encode-text" : [ARRAY_REF, ARRAY_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        ZipLocalHeader => "zip-local-header" : [ARRAY_REF] -> [I32, I32, I64, I64, I64, I32, I32],
        ZipPackTime => "zip-pack-time" : [I64] -> [I64, I32],
        ZipUnpackTime => "zip-unpack-time" : [I64, I32] -> [I64],
        ZipExtraTimes => "zip-extra-times" : [ARRAY_REF, I32] -> [I64, I64, I64],
        ZipOutputEntryTimed => "zip-output-entry-timed" : [EXTERN_REF, ARRAY_REF, ARRAY_REF, NULLABLE_ARRAY, NULLABLE_ARRAY, I32, I64, I64, I64, I64, I64, I64, I64, I32, ARRAY_REF] -> [NULLABLE_ARRAY, NULLABLE_ARRAY],
        JarUrlParts => "jar-url-parts" : [ARRAY_REF, I32] -> [NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY],
        JarUrlModified => "jar-url-modified" : [I64, ARRAY_REF] -> [I64],
        JarUrlLength => "jar-url-length" : [I64, ARRAY_REF] -> [I64],
        JarUrlLookup => "jar-url-lookup" : [I64, ARRAY_REF] -> [I64, I32],
        JarUrlCacheGet => "jar-url-cache-get" : [ARRAY_REF, I64, STRUCT_REF] -> [NULLABLE_STRUCT],
        JarUrlCachePut => "jar-url-cache-put" : [ARRAY_REF, I64, STRUCT_REF, EXTERN_REF] -> [],
        BootJarCacheClear => "boot-jar-cache-clear" : [] -> [],
        ZipFileOpen => "zip-file-open" : [ARRAY_REF, I32, I32] -> [EXTERN, I32],
        ZipFileOpenCharset => "zip-file-open-charset" : [ARRAY_REF, I32, I32, ARRAY_REF] -> [EXTERN, I32],
        ZipFileArchiveSize => "zip-file-archive-size" : [EXTERN_REF] -> [I64],
        ZipFsRelease => "zip-fs-release" : [EXTERN_REF, I32, I32, ARRAY_REF] -> [I32],
        ZipFsAliases => "zip-fs-aliases" : [EXTERN_REF] -> [EXTERN],
        ZipFsUriPath => "zip-fs-uri-path" : [EXTERN_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        ZipFsConfigure => "zip-fs-configure" : [EXTERN_REF, I32] -> [I32],
        ZipFsChange => "zip-fs-change" : [EXTERN_REF, ARRAY_REF, I32] -> [I32],
        ZipFsSet => "zip-fs-set" : [EXTERN_REF, ARRAY_REF, I32, I64, I64, I64, I32] -> [I32],
        ZipFsCopy => "zip-fs-copy" : [EXTERN_REF, ARRAY_REF, EXTERN_REF, ARRAY_REF, I32] -> [I32, I32],
        ZipFsOutput => "zip-fs-output" : [EXTERN_REF, ARRAY_REF, I32] -> [EXTERN, I32],
        ZipFsTransfer => "zip-fs-transfer" : [EXTERN_REF, EQ, I32, I32, I32] -> [I32],
        ZipFsPosition => "zip-fs-position" : [EXTERN_REF, I64, I32] -> [I64],
        ZipFsFinish => "zip-fs-finish" : [EXTERN_REF, EXTERN_REF] -> [I32],
        ZipFsCommit => "zip-fs-commit" : [EXTERN_REF] -> [I32],
        ZipFsPermissions => "zip-fs-permissions" : [EXTERN_REF, ARRAY_REF] -> [I32],
        ZipFileLookup => "zip-file-lookup" : [EXTERN_REF, ARRAY_REF, I32] -> [I32],
        JarFileInfo => "jar-file-info" : [EXTERN_REF] -> [I32, I32],
        JarFileInfoModern => "jar-file-info-modern" : [EXTERN_REF] -> [I32, I32],
        JarFileLookup => "jar-file-lookup" : [EXTERN_REF, ARRAY_REF, I32, I32] -> [I32],
        JarNames => "jar-names" : [I32] -> [EXTERN_REF],
        JarNextName => "jar-next-name" : [EXTERN_REF, EXTERN_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        ZipFileEntryTimed => "zip-file-entry-timed" : [EXTERN_REF, I32, ARRAY_REF, ARRAY_REF, I32] -> [ARRAY_REF, I64, I64, I64, I32, NULLABLE_ARRAY, NULLABLE_ARRAY, I64],
        ZipFileComment => "zip-file-comment" : [EXTERN_REF, ARRAY_REF] -> [NULLABLE_ARRAY],
        ZipFileStream => "zip-file-stream" : [EXTERN_REF, I32, I32] -> [EXTERN],
        JarFileVerifiedStream => "jar-file-verified-stream" : [EXTERN_REF, I32, I32] -> [EXTERN, I32],
        JarFileSignerChains => "jar-file-signer-chains" : [EXTERN_REF, ARRAY_REF, ARRAY_REF, ARRAY_REF, STRUCT_REF] -> [NULLABLE_ARRAY],
        JarInputSigningStart => "jar-input-signing-start" : [ARRAY_REF, I32] -> [EXTERN_REF],
        JarInputSigningEntry => "jar-input-signing-entry" : [EXTERN_REF, ARRAY_REF] -> [I32],
        JarInputSigningUpdate => "jar-input-signing-update" : [EXTERN_REF, NULLABLE_ARRAY, I32, I32] -> [I32],
        JarInputSignerChains => "jar-input-signer-chains" : [EXTERN_REF, ARRAY_REF, ARRAY_REF, STRUCT_REF] -> [NULLABLE_ARRAY],
        ZipFileClose => "zip-file-close" : [EXTERN_REF] -> [],
        JarManifestRead => "jar-manifest-read" : [I32] -> [EXTERN_REF],
        JarManifestPush => "jar-manifest-push" : [EXTERN_REF, ARRAY_REF, I32] -> [],
        JarManifestNext => "jar-manifest-next" : [EXTERN_REF, ARRAY_REF] -> [I32, NULLABLE_ARRAY, NULLABLE_ARRAY],
        JarManifestFold => "jar-manifest-fold" : [ARRAY_REF, ARRAY_REF, ARRAY_REF, I32] -> [ARRAY_REF],
        ZipFileRead => "zip-file-read" : [EXTERN_REF, NULLABLE_ARRAY, I32, I32] -> [I32],
        ZipFileStreamState => "zip-file-stream-state" : [EXTERN_REF, I32, I64] -> [I64, I32],
        ZipOutputOpen => "zip-output-open" : [] -> [EXTERN_REF],
        ZipOutputEndEntry => "zip-output-end-entry" : [EXTERN_REF, I64, I64, I64, ARRAY_REF, ARRAY_REF] -> [NULLABLE_ARRAY, NULLABLE_ARRAY],
        ZipOutputFinishEntry => "zip-output-finish-entry" : [EXTERN_REF, NULLABLE_ARRAY, ARRAY_REF] -> [NULLABLE_ARRAY],
        ZipLocalSizes => "zip-local-sizes" : [ARRAY_REF, I64, I64] -> [I64, I64, I32],
        ZipEntryCrc => "zip-entry-crc" : [I32, ARRAY_REF, I32, I32] -> [I32],
        ZipAdler32 => "zip-adler32" : [I32, ARRAY_REF, I32, I32] -> [I32],
        ZipCrc32c => "zip-crc32c" : [I32, ARRAY_REF, I32, I32] -> [I32],
        ZipInflateOpen => "zip-inflate-open" : [] -> [I64],
        ZipInflateStep => "zip-inflate-step" : [I64, ARRAY_REF, I32, I32, ARRAY_REF, I32, I32, I32] -> [I32, I32, I32, I32, I32],
        ZipInflateClose => "zip-inflate-close" : [I64] -> [],
        ZipDataDescriptor => "zip-data-descriptor" : [ARRAY_REF, I32] -> [I64, I64, I64, I32],
        ZipCodecOpen => "zip-codec-open" : [STRUCT_REF, I32, I32, I32] -> [I64],
        ZipCodecControl => "zip-codec-control" : [I64, I32, I32] -> [I32],
        ZipCodecDictionary => "zip-codec-dictionary" : [I64, I32, ARRAY_REF, I32, I32] -> [I32],
        ZipCodecStep => "zip-codec-step" : [I64, I32, NULLABLE_ARRAY, I32, I32, ARRAY_REF, I32, I32, I32, I32] -> [I64, I32],
        ZipCodecError => "zip-codec-error" : [I64, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        InstantNow => "instant-now" : [I32] -> [I64, I32],
        InstantMath => "instant-math" : [I32, I64, I32, I64, I32] -> [I32, I64, I32],
        InstantUntil => "instant-until" : [I64, I32, I64, I32, I32, I32] -> [I32, I64],
        InstantEpochMilli => "instant-epoch-milli" : [I64, I32] -> [I32, I64],
        InstantParse => "instant-parse" : [ARRAY_REF, I32] -> [I64, I32, I32, I32, NULLABLE_ARRAY, NULLABLE_ARRAY],
        InstantFormat => "instant-format" : [ARRAY_REF, I64, I32] -> [ARRAY_REF],
        PeriodParse => "period-parse" : [ARRAY_REF] -> [I32, I32, I32, I32, I32],
        DurationScale => "duration-scale" : [I64, I32, I64] -> [I64, I32],
        DurationParse => "duration-parse" : [ARRAY_REF, I32] -> [I64, I32, NULLABLE_ARRAY],
        DurationParseDetailed => "duration-parse-detailed" : [ARRAY_REF, I32] -> [I64, I32, NULLABLE_ARRAY, I32, NULLABLE_ARRAY],
        DurationArithmetic => "duration-arithmetic" : [ARRAY_REF, I64, I32, I64, I32, I32] -> [I64, I32, NULLABLE_ARRAY],
        DurationFormat => "duration-format" : [ARRAY_REF, I64, I32, I32] -> [ARRAY_REF],
        ThreadPark => "thread-park" : [I64] -> [],
        Exit => "exit" : [I32] -> [],
        FullFence => "full-fence" : [] -> [],
        AcquireFence => "acquire-fence" : [] -> [],
        ReleaseFence => "release-fence" : [] -> [],
        ScannerNumberMatch => "scanner-number-match" : [EXTERN_REF, I32, I32, I32, I32] -> [EXTERN_REF, EXTERN_REF],
        ScannerAdvance => "scanner-advance" : [ARRAY_REF, I32, I32, I32] -> [I32],
        ScriptCompile => "script-compile" : [ARRAY_REF, I32, ARRAY_REF] -> [EXTERN, I32, NULLABLE_ARRAY],
        ScriptBinding => "script-binding" : [EXTERN, I32, ARRAY_REF] -> [ARRAY_REF],
        ScriptExecute => "script-execute" : [EXTERN, NULLABLE_ARRAY, ARRAY_REF, ARRAY_REF] -> [EXTERN, I32, NULLABLE_ARRAY],
        ScriptResult => "script-result" : [EXTERN, I32] -> [I32, I64],
        #[cfg(feature = "remote-rmi")]
        RemoteRmi => "remote-rmi" : [I64, I32, ARRAY_REF, ARRAY_REF] -> [I64],
        #[cfg(feature = "swing")]
        SwingRange => "swing-range" : [I32, I32, I32, I32, I32, I32, I32, I32, I32, I32, I32] -> [I32, I32, I32, I32, I32, I32],
        #[cfg(feature = "swing")]
        SwingSingleSelection => "swing-single-selection" : [I32, I32] -> [I32, I32],
        #[cfg(feature = "swing")]
        SwingDispatchUI => "swing-dispatch-ui" : [EQ, EQ, EQ, EQ, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ,I32],
        #[cfg(feature = "swing")]
        SwingUIUpdate => "swing-ui-update" : [EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingMultiDefaults => "swing-multi-defaults" : [EQ, ARRAY_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingCreateUIs => "swing-create-uis" : [EQ, EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingPopupTrigger => "swing-popup-trigger" : [I32, I32] -> [I32],
        #[cfg(feature = "swing")]
        SwingComponentSize => "swing-component-size" : [I32, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingVisibleRectangle => "swing-visible-rectangle" : [EQ, EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), I32, I32, I32, I32, Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingActionProperties => "swing-action-properties" : [I32, NULLABLE_ARRAY, ARRAY_REF, EQ, EQ, Ref(RefType::FUNCREF)] -> [EQ, EQ],
        #[cfg(feature = "swing")]
        SwingLayoutLabel => "swing-layout-label" : [ARRAY_REF, EQ, EQ, EQ, ARRAY_REF, EQ, EQ, EQ, I32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingAncestor => "swing-ancestor" : [I32, EQ, EQ, EQ, EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ, I32],
        #[cfg(feature = "swing")]
        SwingAlignment => "swing-alignment" : [F32] -> [F32],
        #[cfg(feature = "swing")]
        SwingComponentTree => "swing-component-tree" : [EQ, I32, I32, I32, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingHierarchy => "swing-hierarchy" : [I32, EQ, EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ, I32, I32],
        #[cfg(feature = "swing")]
        SwingMouseButton => "swing-mouse-button" : [I32, I32, I32, I32] -> [I32],
        #[cfg(feature = "swing")]
        SwingScrollRectangle => "swing-scroll-rectangle" : [EQ, EQ, I32, I32, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), I32, I32, Ref(RefType::FUNCREF)] -> [I32],
        #[cfg(feature = "swing")]
        SwingRenderCell => "swing-render-cell" : [EQ, EQ, EQ, I32, I32, I32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingKeyEvent => "swing-key-event" : [EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingRouteKey => "swing-route-key" : [EQ, EQ, I32, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32],
        #[cfg(feature = "swing")]
        SwingUIParent => "swing-ui-parent" : [EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ, EQ],
        #[cfg(feature = "swing")]
        SwingNotifyAction => "swing-notify-action" : [EQ, EQ, EQ, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32],
        #[cfg(feature = "swing")]
        SwingKeyBindings => "swing-key-bindings" : [I32, EQ, EQ, EQ, EQ, EQ, ARRAY_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32, EQ],
        #[cfg(feature = "swing")]
        SwingChannelColor => "swing-channel-color" : [I32, I32, I32] -> [I32],
        #[cfg(feature = "swing")]
        SwingPaint => "swing-paint" : [EQ, EQ, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingPaintChildren => "swing-paint-children" : [EQ, EQ, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingPreview => "swing-preview" : [EQ, EQ, I32, I32, I32, I32, I32, I32, EQ, EQ, EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingPreviewSize => "swing-preview-size" : [I32, I32] -> [I32, I32],
        #[cfg(feature = "swing")]
        SwingVisual => "swing-visual" : [EQ, EQ, I32, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingVisibility => "swing-visibility" : [EQ, I32, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), I32, I32, I32, I32] -> [],
        #[cfg(feature = "swing")]
        SwingRepaintTarget => "swing-repaint-target" : [EQ, I32, EQ, EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingPaintDirty => "swing-paint-dirty" : [EQ, ARRAY_REF, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), I32, I32, I32, I32] -> [],
        #[cfg(feature = "swing")]
        SwingImmediate => "swing-immediate" : [EQ, I32, I32, I32, I32, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingPaintRegion => "swing-paint-region" : [EQ, I32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingLabelProperty => "swing-label-property" : [EQ, I32, I32, EQ, EQ, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32],
        #[cfg(feature = "swing")]
        SwingGroupMembers => "swing-group-members" : [ARRAY_REF, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingAccessibleClick => "swing-accessible-click" : [I32] -> [I32],
        #[cfg(feature = "swing")]
        SwingAccessibleButton => "swing-accessible-button" : [EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32],
        #[cfg(feature = "swing")]
        SwingTabbedLayout => "swing-tabbed-layout" : [EQ, EQ, ARRAY_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32, I32, I32, I32],
        #[cfg(feature = "swing")]
        SwingToolBarIcon => "swing-toolbar-icon" : [EQ, EQ, EQ, Ref(RefType::FUNCREF)] -> [I32],
        #[cfg(feature = "swing")]
        SwingCellEditorEvent => "swing-cell-editor-event" : [I32, I32, I32, I32, I32] -> [I32],
        #[cfg(feature = "swing")]
        SwingCellEditorValue => "swing-cell-editor-value" : [I32, EQ, EQ, I32, EQ, EQ, EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingToolBarAxis => "swing-toolbar-axis" : [I32, I32] -> [I32],
        #[cfg(feature = "swing")]
        SwingToolBarChildren => "swing-toolbar-children" : [ARRAY_REF, I32, I32, EQ, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ, I32],
        #[cfg(feature = "swing")]
        SwingTabTip => "swing-tab-tip" : [EQ, EQ, EQ, ARRAY_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingTabValue => "swing-tab-value" : [EQ, I32, I32, I32, Ref(RefType::FUNCREF)] -> [I32],
        #[cfg(feature = "swing")]
        SwingTabbedEdit => "swing-tabbed-edit" : [EQ, ARRAY_REF, I32, I32, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32],
        #[cfg(feature = "swing")]
        SwingTabbedMnemonic => "swing-tabbed-mnemonic" : [ARRAY_REF, I32] -> [I32],
        #[cfg(feature = "swing")]
        SwingComboFinish => "swing-combo-finish" : [EQ, EQ, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingComboAccessible => "swing-combo-accessible" : [EQ, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32],
        #[cfg(feature = "swing")]
        SwingComboKey => "swing-combo-key" : [EQ, I32, EQ, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32],
        #[cfg(feature = "swing")]
        SwingComboSelection => "swing-combo-selection" : [I32, EQ, EQ, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32],
        #[cfg(feature = "swing")]
        SwingCommandConfigure => "swing-command-configure" : [EQ, EQ, EQ, EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingButtonConfigure => "swing-button-configure" : [ARRAY_REF, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingButtonAction => "swing-button-action" : [EQ, EQ, I32, I32, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingButtonSelected => "swing-button-selected" : [EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingButtonIcon => "swing-button-icon" : [EQ, I32, I32, I32, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingDisabledButtonIcon => "swing-button-disabled-icon" : [EQ, I32, I32, I32, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingObservedIcon => "swing-observed-icon" : [EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingLayerChange => "swing-layer-change" : [EQ, EQ, I32, I32, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingLayerQuery => "swing-layer-query" : [EQ, I32, EQ, I32, I32, ARRAY_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32, EQ],
        #[cfg(feature = "swing")]
        SwingMenuInput => "swing-menu-input" : [I32, I32, I32] -> [I32, I32],
        #[cfg(feature = "swing")]
        SwingTableEditorValue => "swing-table-editor-value" : [I32, ARRAY_REF, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32, EQ],
        #[cfg(feature = "swing")]
        SwingTableCellBounds => "swing-table-cell-bounds" : [EQ, I32, I32, I32, I32, I32, I32, I32, I32, I32, I32, I32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32, I32, I32, I32],
        #[cfg(feature = "swing")]
        SwingTreeRows => "swing-tree-rows" : [EQ, EQ, EQ, I32, I32, I32, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ, I32],
        #[cfg(feature = "swing")]
        SwingTreeExpansion => "swing-tree-expansion" : [EQ, EQ, EQ, EQ, EQ, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32],
        #[cfg(feature = "swing")]
        SwingTreeChildren => "swing-tree-children" : [EQ, EQ, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingTreeMap => "swing-tree-map" : [EQ, EQ, EQ, I32, Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingTableEditStart => "swing-table-edit-start" : [EQ, I32, I32, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32],
        #[cfg(feature = "swing")]
        SwingTableEditFinish => "swing-table-edit-finish" : [EQ, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingTableHeaderGeometry => "swing-table-header-geometry" : [EQ, I32, I32, I32, I32, I32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32, I32, I32, I32],
        #[cfg(feature = "swing")]
        SwingExampleTree => "swing-example-tree" : [ARRAY_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingBuildColumns => "swing-build-columns" : [EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingTableChange => "swing-table-change" : [EQ, EQ, EQ, I32, I32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingTableAll => "swing-table-all" : [EQ, EQ, EQ, I32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingTablePrepare => "swing-table-prepare" : [EQ, EQ, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingTableSelected => "swing-table-selected" : [EQ, I32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32],
        #[cfg(feature = "swing")]
        SwingTableOwner => "swing-table-owner" : [EQ, EQ, Ref(RefType::FUNCREF)] -> [I32],
        #[cfg(feature = "swing")]
        SwingTableUpdate => "swing-table-update" : [EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingComboOpening => "swing-combo-opening" : [EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), EQ, I32] -> [],
        #[cfg(feature = "swing")]
        SwingMenuDispatch => "swing-menu-dispatch" : [EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingPopupInsert => "swing-popup-insert" : [EQ, EQ, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32],
        #[cfg(feature = "swing")]
        SwingMenuHierarchy => "swing-menu-hierarchy" : [EQ, EQ, I32, EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32, EQ],
        #[cfg(feature = "swing")]
        SwingMenuDrag => "swing-menu-drag" : [I32, I32, I32, I32, I32, I32] -> [I32],
        #[cfg(feature = "swing")]
        SwingPopupLifecycle => "swing-popup-lifecycle" : [EQ, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingPopupPosition => "swing-popup-position" : [I32, I32, I32, I32] -> [I32, I32],
        #[cfg(feature = "swing")]
        SwingPopupOrigin => "swing-popup-origin" : [I32, I32, I32, I32, I32, I32, I32, I32, I32, I32, I32, I32, I32] -> [I32, I32],
        #[cfg(feature = "swing")]
        SwingMenuAccess => "swing-menu-access" : [ARRAY_REF, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32, EQ],
        #[cfg(feature = "swing")]
        SwingMenuPath => "swing-menu-path" : [EQ, EQ, EQ, ARRAY_REF, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingMenuRoute => "swing-menu-route" : [EQ, EQ, EQ, ARRAY_REF, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32],
        #[cfg(feature = "swing")]
        SwingMenuState => "swing-menu-state" : [EQ, EQ, I32, EQ, ARRAY_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingMenuBindings => "swing-menu-bindings" : [EQ, EQ, EQ, I32, I32, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32],
        #[cfg(feature = "swing")]
        SwingComponentGap => "swing-component-gap" : [ARRAY_REF, I32, I32, I32, I32] -> [I32],
        #[cfg(feature = "swing")]
        SwingScrollSync => "swing-scroll-sync" : [ARRAY_REF, ARRAY_REF, EQ, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingScrollPart => "swing-scroll-part" : [ARRAY_REF, I32] -> [I32],
        #[cfg(feature = "swing")]
        SwingScrollLayout => "swing-scroll-layout" : [I32, ARRAY_REF, ARRAY_REF, EQ, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32, I32, I32, I32],
        #[cfg(feature = "swing")]
        SwingViewportBlit => "swing-viewport-blit" : [I32, I32, I32, I32] -> [I32, I32, I32, I32, I32, I32, I32, I32, I32, I32, I32],
        #[cfg(feature = "swing")]
        SwingViewportVisible => "swing-viewport-visible" : [I32, I32, I32, I32, I32, I32, I32, I32, I32, I32, I32, I32, I32, I32] -> [I32, I32],
        #[cfg(feature = "swing")]
        SwingViewportLayout => "swing-viewport-layout" : [I32, I32, I32, I32, I32, I32, I32, I32, I32, I32, I32, I32] -> [I32, I32, I32, I32],
        #[cfg(feature = "swing")]
        SwingFieldOffset => "swing-field-offset" : [I32, I32, I32, I32, I32] -> [I32, I32],
        #[cfg(feature = "swing")]
        SwingSplitBorder => "swing-split-border" : [EQ, ARRAY_REF, EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingSplitLayout => "swing-split-layout" : [I32, ARRAY_REF, F64, EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32, I32],
        #[cfg(feature = "swing")]
        SwingSplitFraction => "swing-split-fraction" : [I32, I32, F64] -> [I32, I32],
        #[cfg(feature = "swing")]
        SwingTabQuery => "swing-tab-query" : [I32, EQ, EQ, I32, F32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32],
        #[cfg(feature = "swing")]
        SwingTabHash => "swing-tab-hash" : [F32, I32, I32] -> [I32],
        #[cfg(feature = "swing")]
        SwingAccessibleTextRange => "swing-accessible-text-range" : [ARRAY_REF, I32, I32, I32, I32, I32] -> [I32, I32, I32],
        #[cfg(feature = "swing")]
        SwingInstallProperty => "swing-install-property" : [ARRAY_REF, I32, I32] -> [I32],
        #[cfg(feature = "swing")]
        SwingDefaultsLookup => "swing-defaults-lookup" : [EQ, ARRAY_REF, EQ, EQ, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingDefaultValue => "swing-default-value" : [EQ, EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingFieldWidth => "swing-field-width" : [I32, I32, I32, I32, I32] -> [I32],
        #[cfg(feature = "swing")]
        SwingListQuery => "swing-list-query" : [I32, EQ, EQ, EQ, ARRAY_REF, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32],
        #[cfg(feature = "swing")]
        SwingProgressPopup => "swing-progress-popup" : [I32, I32, I32, I32, I32, I32] -> [I32],
        #[cfg(feature = "swing")]
        SwingDesktopFrames => "swing-desktop-frames" : [EQ, EQ, I32, I32, ARRAY_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingChooserDirectory => "swing-chooser-directory" : [EQ, EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingChooserFilter => "swing-chooser-filter" : [EQ, EQ, EQ, EQ, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingOptionPaneButton => "swing-option-pane-button" : [I32, I32, I32] -> [I32, I32],
        #[cfg(feature = "swing")]
        SwingOptionPaneCheck => "swing-option-pane-check" : [I32, I32] -> [I32],
        #[cfg(feature = "swing")]
        SwingLayerEvent => "swing-layer-event" : [I32] -> [I64],
        #[cfg(feature = "swing")]
        SwingOptionPaneLayout => "swing-option-pane-layout" : [ARRAY_REF, I32, I32, I32, I32, I32, I32, I32, I32, I32] -> [I32, I32],
        #[cfg(feature = "swing")]
        SwingOptionPaneText => "swing-option-pane-text" : [EQ, EQ, ARRAY_REF, I32, I32, Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingChooserApprove => "swing-chooser-approve" : [I32, I32, I32, I32, I32] -> [I32],
        #[cfg(feature = "swing")]
        SwingChooserGlob => "swing-chooser-glob" : [ARRAY_REF, ARRAY_REF, I32] -> [I32],
        #[cfg(feature = "swing")]
        SwingElementTraverse => "swing-element-traverse" : [I32, EQ, ARRAY_REF, ARRAY_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ, ARRAY_REF, ARRAY_REF],
        #[cfg(feature = "swing")]
        SwingContentChange => "swing-content-change" : [ARRAY_REF, I32, I32, I32, I32, ARRAY_REF, I32] -> [ARRAY_REF, I32, I32],
        #[cfg(feature = "swing")]
        SwingHighlightPaint => "swing-highlight-paint" : [EQ, EQ, I32, I32, EQ, EQ, EQ, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingStyledRuns => "swing-styled-runs" : [EQ, EQ, EQ, I32, I32, I32, I32, ARRAY_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingTextViewForward => "swing-text-view-forward" : [EQ, EQ, EQ, EQ, I32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingTextViewVertical => "swing-text-view-vertical" : [EQ, I32, I32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32],
        #[cfg(feature = "swing")]
        SwingGlyphSpan => "swing-glyph-span" : [ARRAY_REF, EQ, EQ, I32, I32, F32, F32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [F32, I32],
        #[cfg(feature = "swing")]
        SwingEditorRead => "swing-editor-read" : [EQ, EQ, I32, EQ, ARRAY_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32],
        #[cfg(feature = "swing")]
        SwingTextAction => "swing-text-action" : [ARRAY_REF, I32, I32, I32] -> [I32, I32],
        #[cfg(feature = "swing")]
        SwingRtfRead => "swing-rtf-read" : [EQ, EQ, EQ, I32, I32, ARRAY_REF, ARRAY_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingRtfWrite => "swing-rtf-write" : [EQ, EQ, EQ, I32, ARRAY_REF, ARRAY_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingCssParse => "swing-css-parse" : [ARRAY_REF, ARRAY_REF, I32, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32],
        #[cfg(feature = "swing")]
        SwingCssNumber => "swing-css-number" : [ARRAY_REF, I32, I32, F32] -> [I32],
        #[cfg(feature = "swing")]
        SwingHtmlParse => "swing-html-parse" : [EQ, EQ, I32, ARRAY_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingHtmlContent => "swing-html-content" : [ARRAY_REF, I32, I32] -> [ARRAY_REF, I32],
        #[cfg(feature = "swing")]
        SwingHtmlGrid => "swing-html-grid" : [EQ, EQ, EQ, ARRAY_REF, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        SwingBundleAliases => "swing-bundle-aliases" : [EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        SwingHtmlTree => "swing-html-tree" : [EQ, EQ, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingWriterBreak => "swing-writer-break" : [ARRAY_REF, I32, I32, I32, I32, I32] -> [I32, I32, I32],
        #[cfg(feature = "swing")]
        SwingWriterEntities => "swing-writer-entities" : [ARRAY_REF, I32, I32] -> [ARRAY_REF],
        #[cfg(feature = "swing")]
        SwingHtmlEdit => "swing-html-edit" : [EQ, EQ, EQ, ARRAY_REF, ARRAY_REF, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32, I32, ARRAY_REF],
        #[cfg(feature = "swing")]
        SwingFocusCycle => "swing-focus-cycle" : [EQ, EQ, EQ, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingTextTableGrid => "swing-text-table-grid" : [EQ, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32, I32, I32],
        #[cfg(feature = "swing")]
        SwingZoneSplit => "swing-zone-split" : [EQ, EQ, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingCssFormat => "swing-css-format" : [ARRAY_REF, ARRAY_REF, I32, I32] -> [ARRAY_REF],
        #[cfg(feature = "swing")]
        SwingDtdNumber => "swing-dtd-number" : [ARRAY_REF, I32] -> [I32],
        #[cfg(feature = "swing")]
        SwingDtdModel => "swing-dtd-model" : [EQ, EQ, I32, I32, I32, I32, ARRAY_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32, EQ],
        #[cfg(feature = "swing")]
        SwingDtdRead => "swing-dtd-read" : [EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32],
        #[cfg(feature = "swing")]
        SwingTextFlowRow => "swing-text-flow-row" : [EQ, EQ, EQ, I32, I32, I32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32],
        #[cfg(feature = "swing")]
        SwingBidiElements => "swing-bidi-elements" : [EQ, ARRAY_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        SwingSliderGeometry => "swing-slider-geometry" : [ARRAY_REF,I32,I32,I32,I32] -> [I32],
        SwingScrollGeometry => "swing-scroll-geometry" : [ARRAY_REF] -> [],
        SwingScrollDrag => "swing-scroll-drag" : [I32,I32,I32,I32,I32,I32] -> [I32],
        SwingMetalScroll => "swing-metal-scroll" : [EQ, I32, I32, I32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        SwingMenuLayout => "swing-menu-layout" : [ARRAY_REF] -> [],
        SwingMetalBorder => "swing-metal-border" : [EQ, I32, I32, I32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        SwingFactoryIcon => "swing-factory-icon" : [EQ, I32, I32, I32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        SwingMetalInsets => "swing-metal-insets" : [I32, I32] -> [I32, I32, I32, I32],
        SwingBasicBorder => "swing-basic-border" : [EQ, I32, I32, I32, I32, I32, EQ, EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        SwingTreeLeg => "swing-tree-leg" : [I32,I32,I32,I32,I32,I32,I32,I32,I32,I32,I32,I32] -> [I32,I32,I32],
        SwingNimbusPrefix => "swing-nimbus-prefix" : [EQ, EQ, ARRAY_REF, Ref(RefType::FUNCREF)] -> [EQ],
        SwingNimbusPixels => "swing-nimbus-pixels" : [I32,I32,I32,I32,I32,I32,F32,ARRAY_REF] -> [],
        SwingNimbusOverride => "swing-nimbus-override" : [EQ, EQ, ARRAY_REF, ARRAY_REF, NULLABLE_ARRAY, I32, Ref(RefType::FUNCREF)] -> [EQ],
        SwingNimbusCoordinate => "swing-nimbus-coordinate" : [I32, I32, I32, I32, I32, F32, F32, F32] -> [F32],
        SwingNimbusDerive => "swing-nimbus-derive" : [I32, I32, F32, F32, F32, I32] -> [I32],
        SwingNimbusBlend => "swing-nimbus-blend" : [I32, I32, F32] -> [I32],
        SwingSynthValue => "swing-synth-value" : [ARRAY_REF, NULLABLE_ARRAY, NULLABLE_ARRAY, I32, NULLABLE_ARRAY, I32, EQ, Ref(RefType::FUNCREF)] -> [EQ],
        SwingSynthImage => "swing-synth-image" : [ARRAY_REF, EQ, EQ, Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingListGeometry => "swing-list-geometry" : [ARRAY_REF, EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32, I32, I32, I32],
        #[cfg(feature = "swing")]
        SwingGroupEdit => "swing-group-edit" : [ARRAY_REF, ARRAY_REF, EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32],
        #[cfg(feature = "swing")]
        SwingGroupLayout => "swing-group-layout" : [ARRAY_REF, ARRAY_REF, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32, I32, I32],
        #[cfg(feature = "swing")]
        SwingSpringLayout => "swing-spring-layout" : [EQ, EQ, EQ, EQ, ARRAY_REF, ARRAY_REF, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32, I32],
        #[cfg(feature = "swing")]
        SwingConstraints => "swing-constraints" : [ARRAY_REF, ARRAY_REF, EQ, I32, I32, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingBaselineMap => "swing-baseline-map" : [EQ, EQ, I32, I32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32],
        #[cfg(feature = "swing")]
        SwingSpring => "swing-spring" : [ARRAY_REF, EQ, EQ, I32, F32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32],
        #[cfg(feature = "swing")]
        SwingMenuMouse => "swing-menu-mouse" : [ARRAY_REF, I32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingMenuChildren => "swing-menu-children" : [EQ, I32, EQ, I32, EQ, ARRAY_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32, EQ],
        #[cfg(feature = "swing")]
        SwingMenuProperty => "swing-menu-property" : [EQ, I32, EQ, EQ, EQ, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingRootReplace => "swing-root-replace" : [EQ, EQ, EQ, I32, EQ, I32, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingRootLayout => "swing-root-layout" : [I32, EQ, EQ, EQ, EQ, EQ, I32, I32, I32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32, I32],
        #[cfg(feature = "swing")]
        SwingFiller => "swing-filler" : [I32, I32] -> [I32, I32, I32, I32, I32, I32],
        #[cfg(feature = "swing")]
        SwingLayoutMeasure => "swing-layout-measure" : [EQ, ARRAY_REF, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingLayoutApply => "swing-layout-apply" : [EQ, ARRAY_REF, I32, I32, I32, I32, I32, I32, I32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32, I32],
        #[cfg(feature = "swing")]
        SwingButtonModel => "swing-button-model" : [EQ, EQ, EQ, I32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingButtonMargin => "swing-button-margin" : [EQ, I32, I32, EQ, I32, EQ, I32, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingButtonMnemonic => "swing-button-mnemonic" : [I32] -> [I32],
        #[cfg(feature = "swing")]
        SwingMnemonicKey => "swing-mnemonic-key" : [I32] -> [I32],
        #[cfg(feature = "swing")]
        SwingBuffer => "swing-buffer" : [EQ, EQ, EQ, ARRAY_REF, I32, I32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingTrimBuffers => "swing-trim-buffers" : [EQ, EQ, ARRAY_REF, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingLabelPaint => "swing-label-paint" : [EQ, EQ, EQ, EQ, EQ, EQ, I32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingUnderline => "swing-underline" : [EQ, EQ, EQ, I32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingLabelSize => "swing-label-size" : [I32, I32, I32, I32, I32, I32, I32, I32, I32, I32] -> [I32, I32],
        #[cfg(feature = "swing")]
        SwingLabelKeys => "swing-label-keys" : [I32, EQ, EQ, I32, EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingLabelIcons => "swing-label-icons" : [EQ, I32, EQ, EQ, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingOceanPixel => "swing-ocean-pixel" : [I32,I32,I32] -> [I32],
        #[cfg(feature = "swing")]
        SwingLabelPosition => "swing-label-position" : [EQ, I32, I32, EQ, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingSetUI => "swing-set-ui" : [EQ, I32, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingComponentPopup => "swing-component-popup" : [EQ, EQ, I32, EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingFocusBehavior => "swing-focus-behavior" : [I32] -> [I32],
        #[cfg(feature = "swing")]
        SwingWidgetModel => "swing-widget-model" : [EQ, EQ, EQ, EQ, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingWidgetEditor => "swing-widget-editor" : [EQ, EQ, EQ, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        #[cfg(feature = "swing")]
        SwingAdjustment => "swing-adjustment" : [ARRAY_REF, EQ, Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingRangeModel => "swing-range-model" : [EQ, EQ, EQ, EQ, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingRangeInitial => "swing-range-initial" : [I32, I32, I32, I32, I32, I32] -> [I32, I32, I32, I32],
        #[cfg(feature = "swing")]
        SwingProgressFraction => "swing-progress-fraction" : [EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [F64],
        #[cfg(feature = "swing")]
        SwingLinePaint => "swing-line-paint" : [EQ, EQ, I32, I32, I32, I32, I32, I32, EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingCompoundEdge => "swing-compound-edge" : [EQ, EQ, EQ, EQ, EQ, I32, I32, I32, I32, I32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingChooserPanels => "swing-chooser-panels" : [ARRAY_REF, I32, EQ] -> [EQ],
        #[cfg(feature = "swing")]
        SwingNotifyPanels => "swing-notify-panels" : [ARRAY_REF, EQ, Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingGrayPixel => "swing-gray-pixel" : [I32, I32, I32] -> [I32],
        #[cfg(feature = "swing")]
        SwingGrayVariants => "swing-gray-variants" : [EQ, ARRAY_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingTrackImage => "swing-track-image" : [EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32, I32, I32],
        #[cfg(feature = "swing")]
        SwingFileEntries => "swing-file-entries" : [EQ, EQ, ARRAY_REF, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [ARRAY_REF],
        #[cfg(feature = "swing")]
        SwingCreateFolder => "swing-create-folder" : [EQ, EQ, EQ, ARRAY_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ, I32],
        #[cfg(feature = "swing")]
        SwingExtensionFilter => "swing-extension-filter" : [I32, ARRAY_REF, EQ, EQ, Ref(RefType::FUNCREF)] -> [I32, ARRAY_REF],
        #[cfg(feature = "swing")]
        SwingEventString => "swing-event-string" : [ARRAY_REF, I32, I32, I32, I32, EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [ARRAY_REF],
        #[cfg(feature = "swing")]
        SwingMatte => "swing-matte" : [EQ, EQ, I32, I32, I32, I32, I32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingTile => "swing-tile" : [EQ, EQ, EQ, I32, I32, I32, I32, I32, I32, I32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingRelief => "swing-relief" : [I32, I32, EQ, I32, I32, I32, I32, EQ, EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingDashPattern => "swing-dash-pattern" : [F32, F32, F32, I32] -> [I32, F32, F32, F32, I32, I32],
        #[cfg(feature = "swing")]
        SwingScrollBorder => "swing-scroll-border" : [EQ, I32, I32, I32, I32, I32, I32, EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingLoweredBorder => "swing-lowered-border" : [EQ, I32, I32, I32, I32, I32, EQ, ARRAY_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingTitleGeometry => "swing-title-geometry" : [I32, I32, I32, I32, I32, I32, I32, I32, I32, I32, I32, I32, I32, I32, I32, I32] -> [I32, I32, I32, I32, I32, I32, I32, I32],
        #[cfg(feature = "swing")]
        SwingStrokeBounds => "swing-stroke-bounds" : [I32, I32, I32, I32, F32] -> [F32, F32, F32, F32],
        #[cfg(feature = "swing")]
        SwingMaskEdit => "swing-mask-edit" : [ARRAY_REF, ARRAY_REF, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, I32, I32, I32, I32] -> [ARRAY_REF, I32],
        SwingMask => "swing-mask" : [I32, ARRAY_REF, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, I32, I32] -> [ARRAY_REF, I32],
        #[cfg(feature = "swing")]
        SwingReadFormat => "swing-read-format" : [EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ, I32],
        #[cfg(feature = "swing")]
        SwingFormatterChoice => "swing-formatter-choice" : [EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingFormatValue => "swing-format-value" : [EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingRefreshFormat => "swing-refresh-format" : [EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingCommitFormat => "swing-commit-format" : [EQ, EQ, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingSetFormat => "swing-set-format" : [EQ, EQ, EQ, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingPlacement => "swing-placement" : [I32, I32] -> [I32],
        #[cfg(feature = "swing")]
        SwingSpinnerCalendarField => "swing-spinner-calendar-field" : [I32] -> [I32],
        #[cfg(feature = "swing")]
        SwingSpinnerDate => "swing-spinner-date" : [EQ, EQ, EQ, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingSpinnerBounds => "swing-spinner-bounds" : [EQ, EQ, EQ, Ref(RefType::FUNCREF)] -> [I32],
        #[cfg(feature = "swing")]
        SwingSpinnerStep => "swing-spinner-step" : [EQ, EQ, EQ, EQ, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingSpinnerList => "swing-spinner-list" : [I32, I32, I32, I32] -> [I32, I32],
        #[cfg(feature = "swing")]
        SwingList => "swing-list" : [I32, I32, I32, I32] -> [I32, I32, I32],
        #[cfg(feature = "swing")]
        SwingSelection => "swing-selection" : [ARRAY_REF, I32, I32, I32, I32] -> [ARRAY_REF, I32, I32, I32, I32],
        #[cfg(feature = "swing")]
        SwingSize => "swing-size" : [I32, I32, F32, I32, ARRAY_REF, NULLABLE_ARRAY, NULLABLE_ARRAY, I32, I32, I32, I32] -> [I32, I32, I32, F32, I32],
        #[cfg(feature = "swing")]
        SwingSequence => "swing-sequence" : [ARRAY_REF, I32, I32, I32, I32] -> [ARRAY_REF, I32, I32],
        #[cfg(feature = "swing")]
        SwingRectangle => "swing-rectangle" : [I32, I32, I32, I32, I32, I32, I32, I32, I32, I32] -> [I32, I32, I32, I32, I32],
        #[cfg(feature = "swing")]
        SwingButton => "swing-button" : [I32, I32, I32, I32, I32] -> [I32, I32, I32],
        #[cfg(feature = "swing")]
        SwingResource => "swing-resource" : [ARRAY_REF, ARRAY_REF, I32] -> [NULLABLE_ARRAY],
        #[cfg(feature = "swing")]
        SwingLines => "swing-lines" : [ARRAY_REF, ARRAY_REF, ARRAY_REF, I32, I32] -> [ARRAY_REF, ARRAY_REF, I32, I32, I32],
        #[cfg(feature = "swing")]
        SwingParagraph => "swing-paragraph" : [ARRAY_REF, I32] -> [I32],
        #[cfg(feature = "swing")]
        SwingColumn => "swing-column" : [I32, I32, I32, I32, I32, I32] -> [I32, I32, I32, I32],
        #[cfg(feature = "swing")]
        SwingNumericFilter => "swing-numeric-filter" : [ARRAY_REF, ARRAY_REF] -> [I32],
        #[cfg(feature = "swing")]
        SwingTableRendererLookup => "swing-table-renderer-lookup" : [EQ, EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingTableRendererLabel => "swing-table-renderer-label" : [EQ, EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingTableRendererCheck => "swing-table-renderer-check" : [EQ, EQ, EQ, I32, I32, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingTreeEdit => "swing-tree-edit" : [EQ, EQ, EQ, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32],
        #[cfg(feature = "swing")]
        SwingTableHeaderPaint => "swing-table-header-paint" : [EQ, EQ, EQ, EQ, EQ, EQ, I32, ARRAY_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingTableHeaderSize => "swing-table-header-size" : [EQ, EQ, I32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32, I32],
        #[cfg(feature = "swing")]
        SwingTreeRender => "swing-tree-render" : [EQ, EQ, EQ, I32, I32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingTreeBounds => "swing-tree-bounds" : [EQ, I32, I32, I32, I32, I32, I32, I32, I32, I32, I32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32, I32, I32, I32, I32],
        #[cfg(feature = "swing")]
        SwingTreeEditorGeometry => "swing-tree-editor-geometry" : [I32, I32, I32, I32, I32, I32, I32] -> [I32, I32],
        #[cfg(feature = "swing")]
        SwingTableHeaderKey => "swing-table-header-key" : [I32, I32, I32, I32, I32, I32, I32, I32] -> [I32, I32],
        #[cfg(feature = "swing")]
        SwingTableTip => "swing-table-tip" : [EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingTablePane => "swing-table-pane" : [EQ, I32, EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingDropText => "swing-drop-text" : [ARRAY_REF, ARRAY_REF, ARRAY_REF, I32, I32, I32, I32, I32] -> [ARRAY_REF],
        #[cfg(feature = "swing")]
        SwingTreePaint => "swing-tree-paint" : [EQ, EQ, EQ, EQ, ARRAY_REF, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32, I32],
        #[cfg(feature = "swing")]
        SwingTablePaint => "swing-table-paint" : [EQ, EQ, EQ, EQ, ARRAY_REF, I32, I32, I32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingTableKeyNavigate => "swing-table-key-navigate" : [I32, EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingTableKeyCommand => "swing-table-key-command" : [I32, EQ, EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingTableKeyAccept => "swing-table-key-accept" : [I32, I32, I32, I32, I32, I32, I32] -> [I32],
        #[cfg(feature = "swing")]
        SwingTableKeyPage => "swing-table-key-page" : [I32, I32, I32, I32, I32, I32, I32, I32] -> [I32, I32],
        #[cfg(feature = "swing")]
        SwingTableMouse => "swing-table-mouse" : [EQ, EQ, I32, Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingTreeKey => "swing-tree-key" : [EQ, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingTransferAllowed => "swing-transfer-allowed" : [I32, I32] -> [I32],
        #[cfg(feature = "swing")]
        SwingTableTransfer => "swing-table-transfer" : [EQ, ARRAY_REF, EQ, EQ, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ, EQ],
        #[cfg(feature = "swing")]
        SwingTreeMouse => "swing-tree-mouse" : [EQ, EQ, EQ, EQ, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32],
        #[cfg(feature = "swing")]
        SwingTreeControl => "swing-tree-control" : [I32, I32, I32, I32, I32, I32] -> [I32],
        #[cfg(feature = "swing")]
        SwingTreeTransfer => "swing-tree-transfer" : [EQ, ARRAY_REF, ARRAY_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ, EQ],
        #[cfg(feature = "swing")]
        SwingListTransfer => "swing-list-transfer" : [EQ, ARRAY_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ, EQ],
        #[cfg(feature = "swing")]
        SwingListInput => "swing-list-input" : [EQ, EQ, I32, Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingTreeMatch => "swing-tree-match" : [EQ, EQ, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingTreePrefix => "swing-tree-prefix" : [EQ, EQ, ARRAY_REF, I32, I64, I64, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ, EQ, I32, I32],
        #[cfg(feature = "swing")]
        SwingSortRows => "swing-sort-rows" : [EQ, EQ, EQ, EQ, ARRAY_REF, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ, EQ],
        #[cfg(feature = "swing")]
        SwingTreePrune => "swing-tree-prune" : [I32, EQ, EQ, EQ, EQ, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingTableLayout => "swing-table-layout" : [EQ, EQ, EQ, I32, I32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingTableExtent => "swing-table-extent" : [EQ, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32],
        #[cfg(feature = "swing")]
        SwingTableScroll => "swing-table-scroll" : [EQ, I32, I32, I32, I32, I32, I32, I32, I32, I32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [I32],
        #[cfg(feature = "swing")]
        SwingTableSortRemap => "swing-table-sort-remap" : [EQ, EQ, EQ, EQ, ARRAY_REF, EQ, I32, I32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingTableSortRestore => "swing-table-sort-restore" : [EQ, ARRAY_REF, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [],
        #[cfg(feature = "swing")]
        SwingTableSortNotify => "swing-table-sort-notify" : [EQ, ARRAY_REF, I32, I32, I32, I32, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [EQ],
        #[cfg(feature = "swing")]
        SwingHistory => "swing-history" : [I32, I32, I32] -> [I32, I32],
        #[cfg(feature = "swing")]
        SwingCaret => "swing-caret" : [I32, I32, I32, I32, I32, I32] -> [I32, I32, I32, I32, I32],
        #[cfg(feature = "swing")]
        SwingText => "swing-text" : [ARRAY_REF, I32, I32, I32, NULLABLE_ARRAY, I32] -> [ARRAY_REF, I32, I32],
        #[cfg(feature = "swing")]
        SwingTree => "swing-tree" : [I32, I32, I32, I32, I32] -> [I32],
        #[cfg(feature = "swing")]
        SwingTreeSelection => "swing-tree-selection" : [ARRAY_REF, ARRAY_REF, NULLABLE_ARRAY, ARRAY_REF, I32, I32, I32, I32, EQ, EQ, Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF), Ref(RefType::FUNCREF)] -> [ARRAY_REF, ARRAY_REF, ARRAY_REF, I32],
        #[cfg(feature = "swing")]
        SwingVisibleRows => "swing-visible-rows" : [ARRAY_REF] -> [NULLABLE_ARRAY],
        #[cfg(feature = "swing")]
        SwingColumnName => "swing-column-name" : [ARRAY_REF, I32] -> [ARRAY_REF],
        #[cfg(feature = "swing")]
        SwingTable => "swing-table" : [ARRAY_REF, I32, I32, I32, I32, I32, I32, NULLABLE_ARRAY] -> [ARRAY_REF, I32, I32, I32, I32, I32],
        RmiMethodHash => "rmi-method-hash" : [ARRAY_REF] -> [I64],
        RmiIdentity => "rmi-identity" : [I32] -> [I32, I64, I32, I64],
        RmiIdentityText => "rmi-identity-text" : [I32, I64, I32, I64, I32, ARRAY_REF] -> [ARRAY_REF],
        TraceHeader => "trace-header" : [ARRAY_REF, I32] -> [I32],
        TraceState => "trace-state" : [NULLABLE_ARRAY, NULLABLE_ARRAY, NULLABLE_ARRAY, I32] -> [NULLABLE_ARRAY, I32],
        BaggageEncode => "baggage-encode" : [ARRAY_REF, ARRAY_REF, ARRAY_REF, I32] -> [NULLABLE_ARRAY],
        BaggageDecode => "baggage-decode" : [ARRAY_REF, ARRAY_REF, I32] -> [ARRAY_REF],
        DateParse => "date-parse" : [ARRAY_REF] -> [I64, I32],
        DateCompose => "date-compose" : [I32; 7] -> [I64],
        DateComponent => "date-component" : [I64, I32] -> [I32],
        DateUpdate => "date-update" : [I64, EXTERN, I32, I32] -> [I64, EXTERN_REF],
        DateGmt => "date-gmt" : [ARRAY_REF, I64] -> [ARRAY_REF],
        ZonedStartFieldsFrom => "zoned-start-fields-from" : [I64, I32, I32, NULLABLE_ARRAY, I32, EXTERN] -> [EXTERN_REF],
        ZonedPatternFormatFrom => "zoned-pattern-format-from" : [ARRAY_REF, I32, EXTERN, I64, I32, I32, NULLABLE_ARRAY, I32, EXTERN] -> [ARRAY_REF, I32],
        ZonedBuilderCustomFraction => "zoned-builder-custom-fraction" : [EXTERN_REF, I32, I32, I32, I64, I64, ARRAY_REF] -> [NULLABLE_ARRAY],
        ZonedBuilderEdit => "zoned-builder-edit" : [ARRAY_REF, EXTERN_REF] -> [NULLABLE_ARRAY, I32],
        ZonedStepFields => "zoned-step-fields" : [ARRAY_REF, EXTERN_REF, EXTERN_REF, I32, I64] -> [NULLABLE_ARRAY, NULLABLE_ARRAY, I32, I32],
        ZonedCustomValue => "zoned-custom-value" : [EXTERN_REF, I32] -> [I64, I32],
        ZonedTemporalAttach => "zoned-temporal-attach" : [EXTERN_REF, I64, I64, NULLABLE_ARRAY, I32] -> [EXTERN],
        ZonedRemainingFields => "zoned-remaining-fields" : [EXTERN_REF, ARRAY_REF] -> [],
        ZonedResolveChanges => "zoned-resolve-changes" : [EXTERN_REF, ARRAY_REF, I32, I32] -> [EXTERN],
        ShiftedDateFormat => "shifted-date-format" : [I32, I64, ARRAY_REF] -> [ARRAY_REF],
        RestEncodedPath => "rest-encoded-path" : [I64, I32, I32, ARRAY_REF] -> [NULLABLE_ARRAY],
        RestTlsPoll => "rest-tls-poll" : [EXTERN_REF] -> [I32],
        RestTlsSubmit => "rest-tls-submit" : [EXTERN_REF, EXTERN_REF, I32] -> [I32],
        ZonedParsedFields => "zoned-parsed-fields" : [ARRAY_REF, EXTERN_REF] -> [ARRAY_REF],
    }
}

pub use import_table::Import;

impl Import {
    // Java 8 and 11 share UTF-16 behavior, but disagree on the
    // x-eucJP-Open mapping and JISAutoDetect overflow behavior.
    pub fn java8_decode_name(self) -> Option<&'static str> {
        Some(match self {
            Self::ImageReaderOpen => "image-reader-open-java8",
            Self::TextDecode => "text-decode-java8",
            Self::CharsetDecoderStep => "charset-decoder-step-java8",
            Self::InputReaderOpen => "input-reader-open-java8",
            _ => return None,
        })
    }

    pub fn named_decode_bindings(self) -> [(&'static str, u16); 3] {
        [
            (self.name(), 25),
            (self.legacy_utf16_name().expect("UTF-16 decoder import"), 11),
            (self.java8_decode_name().expect("Java 8 decoder import"), 8),
        ]
    }

    /// OpenJDK 8 and 11 treat the reversed UTF-16 mark as malformed.
    /// Select the decoder at link time without changing existing signatures.
    pub fn legacy_utf16_name(self) -> Option<&'static str> {
        Some(match self {
            Self::TextDecodeKnown => "text-decode-known-legacy-utf16",
            Self::TextDecode => "text-decode-legacy-utf16",
            Self::CharsetDecoderDecode => "charset-decoder-decode-legacy-utf16",
            Self::CharsetDecoderStep => "charset-decoder-step-legacy-utf16",
            Self::CharsetEncoderLegalReplacement => {
                "charset-encoder-legal-replacement-legacy-utf16"
            }
            Self::InputReaderOpen => "input-reader-open-legacy-utf16",
            Self::TextDecoderNew => "text-decoder-new-legacy-utf16",
            _ => return None,
        })
    }

    pub fn utf16_bindings(self) -> [(&'static str, bool); 2] {
        [
            (self.name(), false),
            (
                self.legacy_utf16_name().expect("UTF-16 decoder import"),
                true,
            ),
        ]
    }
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

#[cfg(test)]
mod tests {
    use super::Import;
    use std::collections::HashSet;

    #[test]
    fn import_table_names_are_unique_and_signatures_valid() {
        let swing = 297 * usize::from(cfg!(feature = "swing"));
        assert_eq!(
            Import::ALL.iter().filter(|i| i.name().starts_with("swing-")).count(),
            swing,
        );
        let optional = 7 * usize::from(cfg!(feature = "native-access"))
            + usize::from(cfg!(feature = "remote-rmi"))
            + swing;
        assert_eq!(Import::ALL.len(), 1726 + optional);
        let mut seen = HashSet::with_capacity(Import::ALL.len());
        for &import in Import::ALL {
            let name = import.name();
            assert!(!name.is_empty());
            assert!(seen.insert(name), "duplicate import name: {name}");
            let (params, results) = import.signature();
            assert!(params.len() <= 64 && results.len() <= 64);
        }
    }
}
