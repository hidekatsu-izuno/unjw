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
