//! Operand selectors for file paths and WASI-backed filesystem operations.

pub mod file_time;

pub const SEPARATOR: u16 = b'/' as u16;
pub const PATH_SEPARATOR: u16 = b':' as u16;
pub const ROOT: &str = "/";

pub mod matcher {
    pub const OK: i32 = 0;
    pub const MISSING_SYNTAX: i32 = 1;
    pub const UNKNOWN_SYNTAX: i32 = 2;
    pub const INVALID_PATTERN: i32 = 3;
}

pub mod text {
    pub const NORMALIZE: i32 = 0;
    pub const RESOLVE_CHILD: i32 = 1;
    pub const NAME: i32 = 2;
    pub const PARENT: i32 = 3;
    pub const ABSOLUTE: i32 = 4;
    pub const URI_PATH: i32 = 5;
    pub const URI_DIRECTORY_PATH: i32 = 6;
}

pub mod attribute {
    pub const EXISTS: i32 = 0;
    pub const IS_FILE: i32 = 1;
    pub const IS_DIRECTORY: i32 = 2;
    pub const LENGTH: i32 = 3;
    pub const LAST_MODIFIED: i32 = 4;
    pub const READ: i32 = 5;
    pub const WRITE: i32 = 6;
    pub const EXECUTE: i32 = 7;
    pub const TOTAL_SPACE: i32 = 8;
    pub const FREE_SPACE: i32 = 9;
    pub const USABLE_SPACE: i32 = 10;
    pub const IS_ABSOLUTE: i32 = 11;
    pub const IS_HIDDEN: i32 = 12;
    pub const NOT_EXISTS: i32 = 13;
    pub const IS_SYMBOLIC_LINK: i32 = 14;
}

pub mod mutation {
    pub const CREATE: i32 = 0;
    pub const DELETE: i32 = 1;
    pub const MKDIR: i32 = 2;
    pub const MKDIRS: i32 = 3;
    pub const RENAME: i32 = 4;
    pub const LAST_MODIFIED: i32 = 5;
}

pub mod path {
    pub const OK: i32 = 0;
    pub const NULL: i32 = 1;
    pub const NUL: i32 = 2;
    pub const UNMAPPABLE: i32 = 3;

    pub const NAME: i32 = 0;
    pub const PARENT: i32 = 1;
    pub const ROOT: i32 = 2;
    pub const ELEMENT: i32 = 3;
    pub const SUBPATH: i32 = 4;
    pub const ABSOLUTE: i32 = 5;
    pub const NORMALIZE: i32 = 6;
    pub const RESOLVE: i32 = 7;
    pub const SIBLING: i32 = 8;
    pub const RELATIVIZE: i32 = 9;
    pub const TO_URI: i32 = 10;
    pub const CONTENT_TYPE: i32 = 11;
    // CONTENT_TYPE receives the basename by default.
    pub const FULL_PATH: i32 = 1;

    pub const IS_ABSOLUTE: i32 = 0;
    pub const COUNT: i32 = 1;
    pub const COMPARE: i32 = 2;
    pub const HASH: i32 = 3;
    pub const STARTS_WITH: i32 = 4;
    pub const ENDS_WITH: i32 = 5;
    pub const ATTRIBUTE_MASK: i32 = 6;
    pub const WRITE_ATTRIBUTE: i32 = 7;
}

pub mod path_io {
    pub const OK: i32 = 0;
    pub const MISSING: i32 = 1;
    pub const DENIED: i32 = 2;
    pub const NOT_DIRECTORY: i32 = 3;
    pub const FAILED: i32 = 4;
    pub const NOT_LINK: i32 = 5;
    pub const ALREADY_EXISTS: i32 = 6;
    pub const CREATED_PARENTS: i32 = 7;
    pub const NOT_DIRECTORY_COMPONENT: i32 = 8;
    pub const DIRECTORY_NOT_EMPTY: i32 = 9;
    pub const INVALID_DOS: i32 = 10;
    pub const UNSAFE_LINK: i32 = 11;
    pub const READ_ONLY: i32 = 12;
    pub const UNSUPPORTED_OPERATION: i32 = 13;
    pub const NAME_TOO_LONG: i32 = 14;
    pub const SYMLINK_LOOP: i32 = 15;
    pub const INVALID_ARGUMENT: i32 = 16;
    pub const OPERATION_NOT_PERMITTED: i32 = 17;
}

pub mod real_path {
    pub const FILE_CANONICAL: i32 = 2;
}

pub mod file_permission {
    pub const EXECUTE: i32 = 1;
    pub const WRITE: i32 = 2;
    pub const READ: i32 = 4;
    pub const DELETE: i32 = 8;
    pub const READ_LINK: i32 = 16;

    pub const CANONICAL: i32 = 1;
    pub const DIRECTORY: i32 = 2;
    pub const RECURSIVE: i32 = 4;
    pub const ALL_FILES: i32 = 8;
    pub const INVALID: i32 = 16;
}

pub mod move_file {
    pub const OPTIONS: &[&str] = &["REPLACE_EXISTING", "COPY_ATTRIBUTES", "ATOMIC_MOVE"];
    pub const REPLACE: i32 = 1;
    pub const ATOMIC: i32 = 2;
    pub const COPY_ATTRIBUTES: i32 = 4;
    pub const NOFOLLOW: i32 = 8;

    pub const SOURCE: i32 = 0;
    pub const TARGET: i32 = 1;
    pub const BOTH: i32 = 2;

    pub const ATOMIC_UNSUPPORTED: i32 = 16;
}

pub mod path_attributes {
    // Each attribute occupies one bit in the named readAttributes request.
    pub const NAMES: &[&str] = &[
        "size",
        "lastModifiedTime",
        "lastAccessTime",
        "creationTime",
        "fileKey",
        "isRegularFile",
        "isDirectory",
        "isSymbolicLink",
        "isOther",
        "owner",
        "group",
        "permissions",
        "mode",
        "uid",
        "gid",
        "dev",
        "ino",
        "rdev",
        "nlink",
        "ctime",
        "readonly",
        "hidden",
        "system",
        "archive",
    ];
    pub const BASIC: i32 = (1 << 9) - 1;
    pub const OWNER: i32 = 1 << 9;
    pub const POSIX: i32 = (1 << 12) - 1;
    pub const UNIX: i32 = (1 << 20) - 1;
    pub const DOS_FLAGS: i32 = 15 << 20;
    pub const DOS_VIEW: i32 = 1 << 24;
    pub const UNKNOWN_VIEW: i32 = -1;
    pub const BAD_NAME: i32 = -2;
    pub const USER: i32 = -3;
    pub const XATTR_MAX: usize = 65536;
    pub const USER_SIZE: i32 = 0;
    pub const USER_READ: i32 = 1;
    pub const USER_DELETE: i32 = 2;
    // FileUserValue reports FAILED and distinguishes ENODATA
    // from other failures in the otherwise unused length result.
    pub const USER_NO_DATA_LENGTH: i32 = -1;

    pub const GET_MODE: i32 = 0;
    pub const SET_MODE: i32 = 1;
    pub const GET_DOS: i32 = 2;
    pub const SET_DOS: i32 = 3;
    /// Positive masks enable permission bits and negative masks clear them.
    pub const UPDATE_MODE: i32 = 4;
}

pub mod temporary {
    // The high bit distinguishes ordinary creation from explicit POSIX 0666.
    // Linux masks it off before passing the low nine bits to openat.
    pub const DEFAULT_FILE_MODE: i32 = 0x10000 | 0o666;
    pub const PROPERTY: &str = "java.io.tmpdir";
    pub const DEFAULT: &str = "/tmp";
    pub const STARTUP: i32 = 0;
    pub const LEGACY_CACHED: i32 = 1;
    pub const LEGACY_INSTALL: i32 = 2;
    pub const CLASSIC_CACHED: i32 = 3;
    pub const CLASSIC_INSTALL: i32 = 4;
    pub const CLASSIC_INVALID_NAME: i32 = -1;
}

pub mod basic {
    pub const MODIFIED: i32 = 0;
    pub const ACCESS: i32 = 1;
    pub const CREATED: i32 = 2;

    pub const SIZE: i32 = 0;
    pub const DEVICE: i32 = 1;
    pub const INODE: i32 = 2;
    pub const KIND: i32 = 3;
    pub const MODE: i32 = 4;
    pub const GID: i32 = 5;
    pub const UID: i32 = 6;
    pub const RDEV: i32 = 7;
    pub const NLINK: i32 = 8;
    pub const DOS: i32 = 9;
    // FileBasicOpen flags. The original follow boolean occupies bit zero.
    pub const FOLLOW: i32 = 1;
    pub const READ_DOS: i32 = 2;
    pub const READ_POSIX: i32 = 4;
    pub const CTIME: i32 = 3;

    pub const REGULAR: i32 = 0;
    pub const DIRECTORY: i32 = 1;
    pub const SYMLINK: i32 = 2;
    pub const OTHER: i32 = 3;

    pub const CHANGE_MODIFIED: i32 = 1;
    pub const CHANGE_ACCESS: i32 = 2;
}

pub mod store {
    pub const NAME: i32 = 0;
    pub const TYPE: i32 = 1;
    pub const DISPLAY: i32 = 2;

    pub const TOTAL: i32 = 0;
    pub const FREE: i32 = 1;
    pub const USABLE: i32 = 2;
    pub const BLOCK: i32 = 3;
    pub const READ_ONLY: i32 = 4;
    pub const POSIX: i32 = 5;
    pub const OWNER: i32 = 6;
    pub const XATTR: i32 = 7;
    pub const IDENTITY: i32 = 8;
    pub const HASH: i32 = 9;
}

pub mod output {
    pub const STANDARD_OPTIONS: &[&str] = &[
        "READ",
        "WRITE",
        "APPEND",
        "TRUNCATE_EXISTING",
        "CREATE",
        "CREATE_NEW",
        "DELETE_ON_CLOSE",
        "SPARSE",
        "SYNC",
        "DSYNC",
    ];

    // StandardOpenOption's ordinal supplies the bit position.
    pub const READ: i32 = 1;
    pub const WRITE: i32 = 1 << 1;
    pub const APPEND: i32 = 1 << 2;
    pub const TRUNCATE: i32 = 1 << 3;
    pub const CREATE: i32 = 1 << 4;
    pub const EXCLUSIVE: i32 = 1 << 5;
    pub const DELETE_ON_CLOSE: i32 = 1 << 6;
    pub const SYNC: i32 = 1 << 8;
    pub const DSYNC: i32 = 1 << 9;
    pub const NOFOLLOW: i32 = 1 << 10;
    pub const FILE_OUTPUT_STREAM: i32 = 1 << 11;
    pub const FILE_CHANNEL: i32 = 1 << 12;
    pub const NATIVE_CHANNEL: i32 = 1 << 13;

    pub const OK: i32 = 0;
    pub const MISSING: i32 = 1;
    pub const EXISTS: i32 = 2;
    pub const DENIED: i32 = 3;
    pub const FILESYSTEM: i32 = 4;
    pub const IO: i32 = 5;
    pub const CLOSED: i32 = 6;
    pub const INVALID_PATH: i32 = 7;
    pub const NON_WRITABLE: i32 = 8;
}

pub mod asynchronous {
    pub const PENDING: i32 = 0;
    pub const SUCCESS: i32 = 1;
    pub const CANCELLED: i32 = 2;
    pub const ASYNC_CLOSED: i32 = -8;
}

pub mod mapping {
    pub const READ_ONLY: i32 = 0;
    pub const READ_WRITE: i32 = 1;
    pub const PRIVATE: i32 = 2;
    pub const IS_LOADED: i32 = 0;
    pub const LOAD: i32 = 1;
    pub const FORCE: i32 = 2;
    pub const UNLOAD: i32 = 3;
    pub const RELEASE: i32 = 4;
    pub const CANNOT_EXTEND: i32 = -8;
}

pub mod channel {
    pub const POSITION: i32 = 0;
    pub const SEEK: i32 = 1;
    pub const SIZE: i32 = 2;
    pub const TRUNCATE: i32 = 3;
    pub const FORCE: i32 = 4;
    pub const CLOSE: i32 = 5;
    pub const SET_LENGTH: i32 = 6;
    pub const AVAILABLE: i32 = 7;
    pub const SKIP: i32 = 8;
    pub const REGULAR: i32 = 9;
    pub const VALID: i32 = 10;

    pub const EOF: i32 = -1;
    pub const CLOSED: i32 = -2;
    pub const NOT_READABLE: i32 = -3;
    pub const NOT_WRITABLE: i32 = -4;
    pub const IO: i32 = -5;
    pub const IS_DIRECTORY: i32 = -6;
    pub const LOCK_OVERLAP: i32 = -7;
    pub const TRANSFER_FALLBACK: i64 = -9;

    pub const LOCK_POLL: i32 = 0;
    pub const LOCK_RELEASE: i32 = 1;
    pub const LOCK_READY: i32 = 0;
    pub const LOCK_WAITING: i32 = 1;
}

pub mod watch {
    // Low bits select watch event kinds.
    pub const CONFIGURABLE_LIMIT: i32 = 1 << 16;
    // High bits select the interval only on polling hosts. Zero preserves
    // the two-second default on Java 21+.
    pub const POLL_MEDIUM: i32 = 1 << 17;
    pub const POLL_LOW: i32 = 1 << 18;
    pub const FILE_TREE: i32 = 1 << 19;
    pub const CHECK_OPEN: i32 = 5;
    // CHECK_OPEN uses the otherwise unused key argument to indicate the
    // preliminary check. Zero remains the unconditional service check.
    pub const BEFORE_MODIFIERS: i32 = -1;
    pub const SUPPORTS_TREE: i32 = 6;
    pub const REGISTER_CLOSED: i32 = -100;
    pub const POLL: i32 = 0;
    pub const VALID: i32 = 1;
    pub const CANCEL: i32 = 2;
    pub const RESET: i32 = 3;
    pub const CLOSE: i32 = 4;
    pub const CLOSED: i32 = -1;
    pub const CREATE: i32 = 1;
    pub const DELETE: i32 = 2;
    pub const MODIFY: i32 = 4;
    pub const OVERFLOW: i32 = 8;
}
