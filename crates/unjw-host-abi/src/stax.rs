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
