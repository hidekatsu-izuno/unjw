mod name_index;

use std::{
    collections::BTreeMap,
    io::{Read, Seek},
};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W};

use super::{
    Body,
    classes::Classes,
    concurrent,
    exceptions::{self, Builtin},
    http,
    link::{Linker, NULL_REF},
    servlet,
};

#[derive(Clone, Copy)]
pub(super) enum Query {
    ValueOf,
    Constants,
    DeclaringClass,
}

pub(super) struct EnumClass {
    pub array: u32,
    pub initializer: u32,
    pub constants: Vec<(u32, u32)>,
}

pub(super) struct Lookup {
    mirror_type: u32,
    equals: u32,
    null: u32,
    missing: u32,
    pub declaring: Option<BTreeMap<u32, u32>>,
    pub inspect_constants: bool,
    pub classes: BTreeMap<u32, EnumClass>,
}

impl Lookup {
    pub fn new<R: Read + Seek>(linker: &mut Linker<R>) -> Self {
        Self {
            mirror_type: linker.builtin_instance(Builtin::Class),
            equals: linker.string_equals(),
            null: linker.exception(Builtin::NullPointerException),
            missing: linker.exception(Builtin::IllegalArgumentException),
            declaring: None,
            inspect_constants: false,
            classes: BTreeMap::new(),
        }
    }

    pub fn emit<R: Read + Seek>(&self, query: Query, linker: &Linker<R>) -> Body {
        let mut code = Vec::new();
        code.push(W::LocalGet(0));
        exceptions::check_nonnull(&mut code, 0, self.null);
        code.push(W::Drop);
        if matches!(query, Query::DeclaringClass) {
            for (&class, &mirror) in self.declaring.as_ref().expect("enum declaring classes") {
                code.extend([
                    W::LocalGet(0),
                    W::RefTestNonNull(HeapType::Concrete(class)),
                    W::If(BlockType::Empty),
                    W::Call(mirror),
                    W::Return,
                    W::End,
                ]);
            }
            code.extend([W::RefNull(NULL_REF), W::End]);
            return Body::new([], code);
        }
        for (&class, metadata) in &self.classes {
            code.extend([
                W::LocalGet(0),
                W::RefCastNonNull(HeapType::Concrete(self.mirror_type)),
                W::StructGet {
                    struct_type_index: self.mirror_type,
                    field_index: 3,
                },
                W::I32Const(class as i32),
                W::I32Eq,
                W::If(BlockType::Empty),
                W::Call(metadata.initializer),
            ]);
            if matches!(query, Query::Constants) {
                code.extend(
                    metadata
                        .constants
                        .iter()
                        .map(|&(_, field)| W::GlobalGet(field)),
                );
                code.extend([
                    W::ArrayNewFixed {
                        array_type_index: metadata.array,
                        array_size: metadata.constants.len() as u32,
                    },
                    W::Return,
                    W::End,
                ]);
                continue;
            }
            code.push(W::LocalGet(1));
            exceptions::check_nonnull(&mut code, 1, self.null);
            code.push(W::Drop);
            name_index::emit(&metadata.constants, linker, 1, self.equals, &mut code);
            code.extend(exceptions::throw_new(self.missing));
            code.push(W::End);
        }
        if matches!(query, Query::ValueOf) {
            code.extend(exceptions::throw_new(self.missing));
        } else {
            code.push(W::RefNull(NULL_REF));
        }
        code.push(W::End);
        Body::new([], code)
    }
}

pub(super) fn compare<R: Read + Seek>(
    classes: &Classes<R>,
    mut code: Vec<W<'static>>,
    parent: u32,
    null: u32,
    incompatible: u32,
) -> Body {
    code.push(W::LocalGet(1));
    exceptions::check_nonnull(&mut code, 1, null);
    code.push(W::Drop);
    for class in (0..classes.count()).filter(|&class| classes.parent(class) == Some(parent)) {
        code.extend([
            W::LocalGet(0),
            W::RefTestNonNull(HeapType::Concrete(class)),
            W::LocalGet(1),
            W::RefTestNonNull(HeapType::Concrete(class)),
            W::I32And,
            W::If(BlockType::Empty),
        ]);
        for parameter in 0..2 {
            code.extend([
                W::LocalGet(parameter),
                W::RefCastNonNull(HeapType::Concrete(parent)),
                W::StructGet {
                    struct_type_index: parent,
                    field_index: 1,
                },
            ]);
        }
        code.extend([W::I32Sub, W::Return, W::End]);
    }
    code.extend(exceptions::throw_new(incompatible));
    code.push(W::End);
    Body::new([], code)
}

pub(super) fn constants(builtin: Builtin, release: u16) -> Option<&'static [&'static str]> {
    match builtin {
        super::language::management::telemetry::values::TYPE => {
            Some(super::language::management::telemetry::values::TYPES)
        }
        super::language::management::telemetry::attributes::TYPE =>
            Some(super::language::management::telemetry::attributes::TYPES),
        super::language::management::telemetry::signals::SEVERITY =>
            Some(super::language::management::telemetry::signals::LEVELS),
        super::class_file::handles::KIND => Some(super::class_file::handles::NAMES),
        Builtin::Rest(class) => class.constants(),
        Builtin::CdiSpi(class) => super::cdi::spi::object_constants(class),
        Builtin::WebSocket(super::websocket::Class::CloseReasonCloseCodes) => Some(super::websocket::CODES),
        Builtin::CdiEvent(super::cdievent::Class::Reception)=>Some(&["IF_EXISTS","ALWAYS"]),
        Builtin::CdiEvent(super::cdievent::Class::TransactionPhase)=>Some(&["IN_PROGRESS","BEFORE_COMPLETION","AFTER_COMPLETION","AFTER_FAILURE","AFTER_SUCCESS"]),
        Builtin::Opcodes(kind) => Some(super::opcodes::constants(kind)),
        Builtin::Xpath(super::xpath::Class::ResultType)=>Some(super::xpath::NAMES),
        Builtin::Desktop(super::desktop::Class::NumericRange) => Some(crate::wasm::archive_runtime::numeric::NAMES),
        Builtin::Desktop(super::desktop::Class::FocusCause) if release >= 9 => Some(&[
            "UNKNOWN", "MOUSE_EVENT", "TRAVERSAL", "TRAVERSAL_UP", "TRAVERSAL_DOWN",
            "TRAVERSAL_FORWARD", "TRAVERSAL_BACKWARD", "ROLLBACK", "UNEXPECTED",
            "ACTIVATION", "CLEAR_GLOBAL_FOCUS_OWNER",
        ]),
        Builtin::Desktop(super::desktop::Class::WindowType) => Some(&["NORMAL", "UTILITY", "POPUP"]),
        Builtin::Desktop(super::desktop::Class::ModalityType) => Some(&["MODELESS", "DOCUMENT_MODAL", "APPLICATION_MODAL", "TOOLKIT_MODAL"]),
        Builtin::Desktop(super::desktop::Class::ModalExclusionType) => Some(&["NO_EXCLUDE", "APPLICATION_EXCLUDE", "TOOLKIT_EXCLUDE"]),
        Builtin::Desktop(super::desktop::Class::WindowTranslucency) => Some(&["PERPIXEL_TRANSPARENT", "TRANSLUCENT", "PERPIXEL_TRANSLUCENT"]),
        Builtin::Desktop(super::desktop::Class::BaselineResizeBehavior) => Some(&["CONSTANT_ASCENT", "CONSTANT_DESCENT", "CENTER_OFFSET", "OTHER"]),
        Builtin::Desktop(super::desktop::Class::GradientCycle) => Some(&["NO_CYCLE", "REFLECT", "REPEAT"]),
        Builtin::Desktop(super::desktop::Class::GradientSpace) => Some(&["SRGB", "LINEAR_RGB"]),
        Builtin::AwtDesktop(super::awtdesktop::Class::QuitStrategy) =>
            Some(&["NORMAL_EXIT", "CLOSE_ALL_WINDOWS"]),
        Builtin::AwtDesktop(super::awtdesktop::Class::Reason) =>
            Some(&["UNSPECIFIED", "CONSOLE", "REMOTE", "LOCK"]),
        Builtin::RowMeta(super::rowmeta::Class::ClientInfoStatus) => Some(&[
            "REASON_UNKNOWN",
            "REASON_UNKNOWN_PROPERTY",
            "REASON_VALUE_INVALID",
            "REASON_VALUE_TRUNCATED",
        ]),
        Builtin::RowMeta(super::rowmeta::Class::PseudoColumnUsage) => Some(&[
            "SELECT_LIST_ONLY",
            "WHERE_CLAUSE_ONLY",
            "NO_USAGE_RESTRICTIONS",
            "USAGE_UNKNOWN",
        ]),
        Builtin::RowMeta(super::rowmeta::Class::RowIdLifetime) => Some(&[
            "ROWID_UNSUPPORTED", "ROWID_VALID_OTHER", "ROWID_VALID_SESSION",
            "ROWID_VALID_TRANSACTION", "ROWID_VALID_FOREVER",
        ]),
        Builtin::RowMeta(super::rowmeta::Class::JdbcType)=>Some(super::rowmeta::JDBC_TYPES),
        Builtin::Catalog(c) if !c.constants().is_empty() => Some(c.constants()),
        Builtin::Serialization(super::resource::serialization::Class::FilterStatus)
            if release >= 9 =>
        {
            Some(&["UNDECIDED", "ALLOWED", "REJECTED"])
        }
        super::language::comparator::order::NATURAL => Some(&["INSTANCE"]),
        Builtin::Formatter(super::formatter::Class::LayoutForm) => {
            Some(&["SCIENTIFIC", "DECIMAL_FLOAT"])
        }
        Builtin::LocalDate(class) => class.enum_names(),
        Builtin::Text(super::text::Class::ListType) if release >= 22 => Some(&["STANDARD", "OR", "UNIT"]),
        Builtin::Text(super::text::Class::ListStyle) if release >= 22 => Some(&["FULL", "SHORT", "NARROW"]),
        Builtin::Text(super::text::Class::NormalizerForm) => Some(&["NFD", "NFC", "NFKD", "NFKC"]),
        Builtin::Text(super::text::Class::NumberStyle) if release >= 12 => Some(&["SHORT", "LONG"]),
        Builtin::Collections(super::collections::Class::IsoCountryCode) if release >= 9 => {
            Some(&["PART1_ALPHA2", "PART1_ALPHA3", "PART3"])
        }
        Builtin::Collections(super::collections::Class::FilteringMode) => Some(&[
            "AUTOSELECT_FILTERING", "EXTENDED_FILTERING", "IGNORE_EXTENDED_RANGES",
            "MAP_EXTENDED_RANGES", "REJECT_EXTENDED_RANGES",
        ]),
        Builtin::Collections(super::collections::Class::LocaleCategory) => {
            Some(super::collections::locale::CATEGORIES)
        }
        Builtin::ChronoField => Some(crate::wasm::archive_runtime::chrono::Field::NAMES),
        Builtin::ZonedDateTime(super::zoned_date_time::Class::TextStyle) => {
            Some(crate::wasm::archive_runtime::zoned_date_time::TEXT_STYLES)
        }
        Builtin::ZonedDateTime(super::zoned_date_time::Class::FormatStyle) => {
            Some(crate::wasm::archive_runtime::zoned_date_time::FORMAT_STYLES)
        }
        Builtin::ZonedDateTime(super::zoned_date_time::Class::SignStyle) => {
            Some(crate::wasm::archive_runtime::zoned_date_time::SIGN_STYLES)
        }
        Builtin::ZonedDateTime(super::zoned_date_time::Class::TimeDefinition) => {
            Some(super::zoned_date_time::TIME_DEFINITIONS)
        }
        Builtin::ZonedDateTime(super::zoned_date_time::Class::ResolverStyle) => {
            Some(crate::wasm::archive_runtime::zoned_date_time::RESOLVERS)
        }
        Builtin::ChronoUnit => Some(crate::wasm::archive_runtime::chrono::Unit::NAMES),
        Builtin::IsoField => Some(super::chrono::iso_field::CONSTANTS),
        Builtin::JulianField => Some(super::chrono::julian::CONSTANTS),
        Builtin::IsoDateUnit => Some(super::chrono::week_unit::CONSTANTS),
        Builtin::SystemLogging(super::logging::system::Class::Level) => {
            Some(super::logging::system::LEVELS)
        }
        Builtin::Annotation(class) => class.constants(release),
        Builtin::Compiler(class) => class.constants(release),
        Builtin::Language(super::language::Class::ModuleModifier(class)) => Some(class.names()),
        super::language::var_handle::MODE => Some(super::language::var_handle::modes::NAMES),
        super::language::lookup::CLASS_OPTION => Some(&["NESTMATE", "STRONG"]),
        Builtin::Language(super::language::Class::Access(class)) => Some(class.names(release)),
        Builtin::Language(super::language::Class::Management(
            super::language::management::Class::MemoryType,
        )) => Some(super::language::management::memory_pool::TYPES),
        Builtin::Crypto(super::crypto::Class::KeyRepType) => Some(&["SECRET", "PUBLIC", "PRIVATE"]),
        Builtin::Crypto(super::crypto::Class::CryptoPrimitive) => Some(&[
            "MESSAGE_DIGEST", "SECURE_RANDOM", "BLOCK_CIPHER", "STREAM_CIPHER",
            "MAC", "KEY_WRAP", "PUBLIC_KEY_ENCRYPTION", "SIGNATURE",
            "KEY_ENCAPSULATION", "KEY_AGREEMENT",
        ]),
        Builtin::Crypto(super::crypto::Class::DrbgCapability) => Some(&["PR_AND_RESEED", "RESEED_ONLY", "NONE"]),
        Builtin::Crypto(super::crypto::Class::EngineStatus) => {
            Some(super::crypto::engine::STATUSES)
        }
        Builtin::Crypto(super::crypto::Class::RoundingMode) => {
            Some(&crate::wasm::archive_runtime::big_decimal::Rounding::NAMES)
        }
        Builtin::Crypto(super::crypto::Class::CertPathBasicReason) => {
            Some(super::crypto::pkix_error::BASIC)
        }
        Builtin::Crypto(super::crypto::Class::PkixRevocationOption) => {
            Some(&["ONLY_END_ENTITY", "PREFER_CRLS", "NO_FALLBACK", "SOFT_FAIL"])
        }
        Builtin::Crypto(super::crypto::Class::PkixReason) => Some(super::crypto::pkix_error::PKIX),
        Builtin::Crypto(super::crypto::Class::CrlReason) => Some(super::crypto::revoked::REASONS),
        Builtin::Crypto(super::crypto::Class::HandshakeStatus) => {
            let names = super::crypto::engine::HANDSHAKES;
            Some(if release == 8 { &names[..5] } else { names })
        }
        Builtin::Document(super::documents::Class::ValueType) => Some(super::documents::TYPES),
        Builtin::Document(super::documents::Class::JsonKeyStrategy) => {
            Some(super::documents::KEY_STRATEGIES)
        }
        Builtin::Document(super::documents::Class::JsonParserEvent) => {
            Some(super::documents::PARSER_EVENTS)
        }
        Builtin::Document(super::documents::Class::PatchOperation) => {
            Some(super::documents::PATCH_OPERATIONS)
        }
        Builtin::Http(http::Class::Redirect) => Some(&http::REDIRECT_CONSTANTS),
        Builtin::Http(http::Class::Version) => Some(http::VERSIONS),
        Builtin::Http(http::Class::ProxyType) => Some(http::proxy::TYPES),
        Builtin::Http(http::Class::RequestorType) => Some(http::authentication::TYPES),
        Builtin::Concurrent(concurrent::Class::SubtaskState) if release >= 21 => {
            Some(&concurrent::structured::STATES)
        }
        Builtin::Concurrent(concurrent::Class::FutureState) if release >= 19 => {
            Some(&concurrent::future_state::NAMES)
        }
        Builtin::Process(super::process::Class::Kind) => Some(&["PIPE", "INHERIT", "READ", "WRITE", "APPEND"]),
        Builtin::Concurrent(concurrent::Class::TimeUnit) => Some(&concurrent::time_unit::NAMES),
        Builtin::Language(super::language::Class::WalkerOption) if release >= 22 => Some(&["RETAIN_CLASS_REFERENCE", "DROP_METHOD_INFO", "SHOW_REFLECT_FRAMES", "SHOW_HIDDEN_FRAMES"]),
        Builtin::Language(super::language::Class::WalkerOption) if release >= 9 => Some(&["RETAIN_CLASS_REFERENCE", "SHOW_REFLECT_FRAMES", "SHOW_HIDDEN_FRAMES"]),
        Builtin::Language(super::language::Class::UnicodeScript) => {
            Some(crate::java::identifier::script::names(release))
        }
        Builtin::ThreadState => Some(&super::threads::STATES),
        Builtin::Streams(super::streams::Class::Characteristics) => {
            Some(super::streams::CHARACTERISTICS)
        }
        Builtin::NioPath(super::filesystem::path::Class::FileVisitResult) => {
            Some(&["CONTINUE", "TERMINATE", "SKIP_SUBTREE", "SKIP_SIBLINGS"])
        }
        Builtin::Nio(super::nio::Class::FileVisitOption) => Some(&["FOLLOW_LINKS"]),
        Builtin::NioPath(super::filesystem::path::Class::LinkOption) => Some(&["NOFOLLOW_LINKS"]),
        Builtin::NioPath(super::filesystem::path::Class::AccessMode) => {
            Some(super::filesystem::path::access::NAMES)
        }
        Builtin::NioPath(super::filesystem::path::Class::AclType) => Some(&["ALLOW", "DENY", "AUDIT", "ALARM"]),
        Builtin::NioPath(super::filesystem::path::Class::AclFlag) => Some(super::filesystem::path::acl::FLAGS),
        Builtin::NioPath(super::filesystem::path::Class::AclPermission) => Some(super::filesystem::path::acl::permissions()),
        Builtin::NioPath(super::filesystem::path::Class::PosixPermission) => {
            Some(super::filesystem::path::attributes::PERMISSIONS)
        }
        Builtin::NioPath(super::filesystem::path::Class::ExtendedOpenOption) => {
            const NAMES: &[&str] = &["NOSHARE_READ", "NOSHARE_WRITE", "NOSHARE_DELETE", "DIRECT"];
            Some(if release < 10 { &NAMES[..3] } else { NAMES })
        }
        Builtin::NioPath(super::filesystem::path::Class::ExtendedCopyOption) => {
            Some(&["INTERRUPTIBLE"])
        }
        Builtin::NioPath(super::filesystem::path::Class::ExtendedWatchEventModifier) => {
            Some(&["FILE_TREE"])
        }
        Builtin::NioPath(super::filesystem::path::Class::SensitivityWatchEventModifier) => {
            Some(&["HIGH", "MEDIUM", "LOW"])
        }
        Builtin::NioPath(super::filesystem::path::Class::StandardOpenOption) => {
            Some(crate::wasm::archive_runtime::filesystem::output::STANDARD_OPTIONS)
        }
        Builtin::NioPath(super::filesystem::path::Class::StandardCopyOption) => {
            Some(crate::wasm::archive_runtime::filesystem::move_file::OPTIONS)
        }
        Builtin::NioPath(super::filesystem::path::Class::Channel(
            super::filesystem::path::channel::Kind::Socket(
                super::filesystem::path::channel::socket::Kind::StandardFamily,
            ),
        )) => Some(super::filesystem::path::channel::socket::family::constants(
            release,
        )),
        Builtin::Servlet(servlet::Class::DispatcherType) => {
            Some(&crate::wasm::archive_runtime::DISPATCH_TYPES)
        }
        Builtin::Servlet(servlet::Class::SessionTrackingMode) => {
            Some(servlet::session_tracking::CONSTANTS)
        }
        Builtin::Servlet(servlet::Class::MappingMatch) => {
            Some(&crate::wasm::archive_runtime::SERVLET_MAPPING_KINDS)
        }
        _ => None,
    }
}

pub(super) fn descriptor(builtin: Builtin) -> String {
    format!("L{};", builtin.name())
}

pub(super) fn values<R: Read + Seek>(
    builtin: Builtin,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let names = constants(builtin, linker.classes.target_release()).expect("built-in enum");
    let class = linker.classes.load_builtin(builtin);
    code.push(W::Call(linker.initialize(class)));
    for &name in names {
        code.push(W::GlobalGet(linker.object_constant(builtin, name).index));
    }
    let array = linker.classes.load(&format!("[{}", descriptor(builtin)))?;
    code.push(W::ArrayNewFixed {
        array_type_index: array,
        array_size: names.len() as u32,
    });
    Ok(())
}

pub(super) fn value_of<R: Read + Seek>(
    builtin: Builtin,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let class = linker.classes.load_builtin(builtin);
    code.extend([
        W::Call(linker.initialize(class)),
        W::LocalGet(0),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::NullPointerException),
        W::Call(super::concat::word("Name is null", linker)),
        code,
    );
    code.push(W::End);
    let equals = linker.string_equals();
    let names = constants(builtin, linker.classes.target_release()).expect("built-in enum");
    let mut entries = Vec::with_capacity(names.len());
    for &name in names {
        let index = linker.object_constant(builtin, name).index;
        let name = linker
            .string_literal(&name.encode_utf16().collect::<Vec<_>>())
            .1;
        entries.push((name, index));
    }
    name_index::emit(&entries, linker, 0, equals, code);
    let canonical = builtin.name().replace(['/', '$'], ".");
    let prefix = super::concat::word(&format!("No enum constant {canonical}."), linker);
    exceptions::throw_new_with_detail(
        linker.exception(Builtin::IllegalArgumentException),
        [W::Call(prefix), W::LocalGet(0), W::Call(linker.concatenate_strings(2))],
        code,
    );
}
