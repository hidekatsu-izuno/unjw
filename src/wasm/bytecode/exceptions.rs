//! Java exception classes and the shared exception tag for bytecode output.

pub(super) mod io;
mod throwable;

pub(super) use throwable::{
    RESOURCE_CLASS, RESOURCE_KEY, ThrowableMethod, initialization_error, super_cause, wrap_cause,
};

use std::{borrow::Cow, collections::HashMap, fmt, sync::LazyLock};

use wasm_encoder::{BlockType, Catch, HeapType, Instruction as W, RefType, ValType};

use super::foreign;
use super::{
    unsupported,
    prefs,
    annotation, base64, beans,
    boxing::{self, Primitive},
    builder, collections, compiler, concurrent, desktop,
    filesystem::path,
    http, language, naming, nio,
    reflection::{Call, Operation, generic::types as generic},
    resource::{LoaderMethod, StreamMethod, UrlMethod},
    sam::Sam,
    services, servlet, sql,
    standard::StringMethod,
    streams,
};

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Builtin {
    Object,
    Objects,
    Language(language::Class),
    Annotation(annotation::Class),
    Generic(generic::Class),
    Compiler(compiler::Class),
    ClassFileApi(super::class_file::Class),
    Sam(Sam),
    Collections(collections::Class),
    Streams(streams::Class),
    CommandLine(super::command_line::Class),
    IoException(io::Class),
    Services(services::Class),
    SecurityDomain(super::security_domain::Class),
    Http(http::Class),
    Concurrent(concurrent::Class),
    Servlet(servlet::Class),
    Nio(nio::Class),
    NioPath(path::Class),
    File,
    Formatter(super::formatter::Class),
    Document(super::documents::Class),
    Writer(super::writers::Class),
    Base64(base64::Class),
    Unsupported(unsupported::Class),
    Prefs(prefs::Class),
    Beans(beans::Class),
    Naming(naming::Class),
    Sql(sql::Class),
    Jgss(super::jgss::Class),
    Catalog(super::catalog::Class),
    Datatype(super::datatype::Class),
    Xpath(super::xpath::Class),
    Auth(super::auth::Class),
    Login(super::login::Class),
    Sasl(super::sasl::Class),
    Kerberos(super::kerberos::Class),
    LegacyCert(super::legacycert::Class),
    RowMeta(super::rowmeta::Class),
    RowBase(super::rowbase::Class),
    RowSerial(super::rowserial::Class),
    RowSet(super::rowset::Class),
    Script(super::script::Class),
    Renderable(super::renderable::Class),
    BeanContext(super::beancontext::Class),
    Opcodes(super::opcodes::Class),
    Instruction(super::instruction::Class),
    MemberEntry(super::memberentry::Class),
    Rest(super::rest::Class),
    ImageSpi(super::imagespi::Class),
    ImageMeta(super::imagemeta::Class),
    ImageStream(super::imagestream::Class),
    Accessibility(super::accessibility::Class),
    WebSocket(super::websocket::Class),
    WebSocketServer(super::websocket_server::Class),
    CdiEvent(super::cdievent::Class),
    Transaction(super::transaction::Class),
    CdiLiteral(super::cdiliteral::Class),
    CdiSpi(super::cdi::spi::Class),
    Cdi(super::cdi::Class),
    Jaxb(super::jaxb::Class),
    BeanValidation(super::bean_validation::Class),
    JndiName(super::jndiname::Class),
    JndiDir(super::jndidir::Class),
    Jndi(super::jndi::Class),
    JndiEvent(super::jndievent::Class),
    JndiLdap(super::jndildap::Class),
    PrintService(super::printservice::Class),
    PrintDoc(super::printdoc::Class),
    PrintAttr(super::printattr::Class),
    AwtDesktop(super::awtdesktop::Class),
    AwtPrint(super::awtprint::Class),
    SoundClip(super::soundclip::Class),
    Sampled(super::sampled::Class),
    Midi(super::midi::Class),
    Foreign(foreign::Class),
    Desktop(desktop::Class),
    ZipReader(super::zip_reader::Class),
    Crypto(super::crypto::Class),
    String,
    StringBuilder,
    StringBuffer,
    StringJoiner,
    AbstractStringBuilder,
    Number,
    Wrapper(Primitive),
    Class,
    ReflectArray,
    Proxy,
    ReflectMember,
    AccessibleObject,
    Executable,
    Method,
    ReflectConstructor,
    ReflectParameter,
    Field,
    Record,
    RecordComponent,
    Date,
    Instant,
    Period,
    Temporal(super::temporal::Class),
    Calendar(super::calendar::Class),
    LegacyTimeZone(super::legacy_time_zone::Class),
    LocalDate(super::local_date::Class),
    LocalTime,
    LocalDateTime,
    ChronoLocalDateTime,
    ChronoField,
    ChronoUnit,
    ValueRange,
    WeekFields,
    ComputedWeekField,
    JulianFields,
    JulianField,
    IsoField,
    IsoFields,
    IsoDateUnit,
    TemporalAdjusters,
    TemporalAdjusterValue,
    ZonedDateTime(super::zoned_date_time::Class),
    FormatError(crate::wasm::archive_runtime::formatter::Error),
    Enum,
    ClassLoader,
    SecureClassLoader,
    UrlClassLoader,
    FactoryUrlClassLoader,
    UrlLoaderResources,
    ArchiveClassLoader,
    LayerClassLoader,
    BootClassLoader,
    BootJarUrlClassLoader,
    Url,
    UrlStreamHandler,
    UrlStreamHandlerFactory,
    ContentHandler,
    ContentHandlerFactory,
    FileNameMap,
    DefaultFileNameMap,
    UrlDecoder,
    UrlEncoder,
    UrlConnection,
    ArchiveUrlConnection,
    JarUrlConnection,
    ArchiveJarUrlConnection,
    HttpUrlConnection,
    LiveHttpUrlConnection,
    LiveHttpsUrlConnection,
    HttpUrlRequestOutputStream,
    FileUrlConnection,
    Thread,
    ThreadState,
    ThreadGroup,
    ThreadBuilder(super::threads::builder::Class),
    ThreadLocal(super::threads::local::Class),
    InputStream,
    FilterInputStream,
    PlainTextInputStream,
    SequenceInputStream,
    DataInputStream,
    DataOutputStream,
    ObjectInputStream,
    ObjectOutputStream,
    Process(super::process::Class),
    Serialization(super::resource::serialization::Class),
    ObjectBlockInputStream,
    ObjectBlockOutputStream,
    PushbackInputStream,
    BufferedInputStream,
    NullInputStream,
    NullOutputStream,
    WasiInputStream,
    DigestInputStream,
    DigestOutputStream,
    ArchiveInputStream,
    ByteArrayInputStream,
    Closeable,
    Flushable,
    AutoCloseable,
    System,
    StandardIo,
    DecodedInput,
    LoggingLevel,
    Logging(super::logging::jul::Class),
    SystemLogging(super::logging::system::Class),
    Reference(super::references::Class),
    Text(super::text::Class),
    PrintStream,
    FilterOutputStream,
    BufferedOutputStream,
    OutputStream,
    Cloneable,
    Serializable,
    Throwable,
    StackTraceElement,
    TracePrintVisit,
    MonitorEntry,
    MonitorAcquisition,
    Exception,
    CloneNotSupportedException,
    StringConcatException,
    LambdaConversionException,
    InterruptedException,
    ExecutionException,
    CompletionException,
    CancellationException,
    RejectedExecutionException,
    ScopeFailed,
    ScopeTimeout,
    StructureViolation,
    WrongThread,
    BrokenBarrierException,
    TimeoutException,
    ReflectiveOperationException,
    IllegalClassFormatException,
    UnmodifiableClassException,
    UnmodifiableModuleException,
    ClassNotFoundException,
    NoSuchMethodException,
    NoSuchFieldException,
    InstantiationException,
    IllegalAccessException,
    InvocationTargetException,
    UndeclaredThrowableException,
    IOException,
    IOError,
    UncheckedIOException,
    CharConversionException,
    MalformedURLException,
    ProtocolException,
    FailWebSocketException,
    HttpRetryException,
    UnknownServiceException,
    FileNotFoundException,
    EOFException,
    UtfDataFormatException,
    RuntimeException,
    DateTimeException,
    DateTimeParseException,
    Error,
    ThreadDeath,
    AssertionError,
    ServiceConfigurationError,
    VirtualMachineError,
    StackOverflowError,
    OutOfMemoryError,
    InternalError,
    UnknownError,
    LinkageError,
    UnsatisfiedLinkError,
    ClassFormatError,
    ClassCircularityError,
    UnsupportedClassVersionError,
    VerifyError,
    BootstrapMethodError,
    IncompatibleClassChangeError,
    InstantiationError,
    NoSuchMethodError,
    NoSuchFieldError,
    AbstractMethodError,
    IllegalAccessError,
    ArithmeticException,
    NullPointerException,
    ClassCastException,
    WrongMethodTypeException,
    MatchException,
    IllegalArgumentException,
    UnsupportedCharsetException,
    IllegalCharsetNameException,
    IllegalThreadStateException,
    SecurityException,
    NumberFormatException,
    IllegalStateException,
    CreationException,
    ResolutionException,
    UnsatisfiedResolutionException,
    AmbiguousResolutionException,
    UnproxyableResolutionException,
    UnmodifiableSetException,
    InjectionException,
    IllegalProductException,
    ContextException,
    ContextNotActiveException,
    BusyConversationException,
    NonexistentConversationException,
    IllegalCallerException,
    LayerInstantiationException,
    ModuleFindException,
    ModuleResolutionException,
    InaccessibleObjectException,
    InvalidModuleDescriptorException,
    MalformedParametersException,
    IllegalMonitorStateException,
    UnsupportedOperationException,
    ReadOnlyBufferException,
    ReadOnlyFileSystemException,
    BufferOverflowException,
    BufferUnderflowException,
    InvalidMarkException,
    NoSqlException,
    NoSqlMappingException,
    NoSuchElementException,
    InputMismatchException,
    EmptyStackException,
    MissingResourceException,
    ConcurrentModificationException,
    IndexOutOfBoundsException,
    ArrayIndexOutOfBoundsException,
    StringIndexOutOfBoundsException,
    ArrayStoreException,
    NegativeArraySizeException,
    ExceptionInInitializerError,
    NoClassDefFoundError,
}

macro_rules! standard_package_dispatch {
    ($(($variant:ident, $($module:ident)::+, $mode:ident)),* $(,)?) => {
        impl Builtin {
            fn extend_standard_packages(out: &mut Vec<Self>) {
                $(out.extend($($module)::+::Class::ALL.iter().copied().map(Self::$variant));)*
            }

            fn standard_name(self) -> Option<&'static str> {
                match self {
                    $(Self::$variant(class) => Some(class.name()),)*
                    _ => None,
                }
            }

            fn standard_since(self) -> Option<u16> {
                match self {
                    $(Self::$variant(class) => Some(class.since()),)*
                    _ => None,
                }
            }

            fn standard_parent(self) -> Option<Self> {
                match self {
                    $(Self::$variant(class) => Some(class.parent()),)*
                    _ => None,
                }
            }

            fn standard_is_interface(self) -> Option<bool> {
                match self {
                    $(Self::$variant(class) => Some(class.access() & crate::java::classfile::INTERFACE != 0),)*
                    _ => None,
                }
            }

            pub(super) fn is_standard_package(self) -> bool {
                matches!(self, $(Self::$variant(_))|*)
            }

            pub(super) fn standard_access(self) -> Option<u16> {
                match self {
                    $(Self::$variant(class) => Some(class.access()),)*
                    _ => None,
                }
            }

            pub(super) fn standard_interfaces(self) -> Option<Vec<Self>> {
                match self {
                    $(Self::$variant(class) => Some(Vec::from(class.interfaces())),)*
                    _ => None,
                }
            }

            pub(super) fn standard_fields(self) -> Option<&'static [ValType]> {
                match self {
                    $(Self::$variant(class) => Some(class.fields()),)*
                    _ => None,
                }
            }

            pub(super) fn standard_signatures(self) -> Option<Vec<(&'static str, &'static str)>> {
                match self {
                    $(Self::$variant(class) => Some($($module)::+::Method::signatures(class).collect()),)*
                    _ => None,
                }
            }

            fn standard_method(self, name: &str, descriptor: &str) -> Option<Option<BuiltinMethod>> {
                match self {
                    $(Self::$variant(class) => standard_package_dispatch!(@method $mode, $variant, $($module)::+, class, name, descriptor),)*
                    _ => None,
                }
            }
        }

        impl BuiltinMethod {
            pub(super) fn is_standard_package(&self) -> bool {
                matches!(self, $(Self::$variant(_))|*)
            }

            fn standard_since(&self) -> Option<u16> {
                match self {
                    $(Self::$variant(method) => Some(method.since()),)*
                    _ => None,
                }
            }

            fn standard_access(&self) -> Option<u16> {
                match self {
                    $(Self::$variant(method) => Some(method.access()),)*
                    _ => None,
                }
            }

            pub(super) fn standard_emit<R: std::io::Read + std::io::Seek>(
                &self,
                class: u32,
                linker: &mut super::link::Linker<R>,
                code: Vec<W<'static>>,
            ) -> Option<anyhow::Result<super::Body>> {
                match self {
                    $(Self::$variant(method) => Some(method.emit(class, linker, code)),)*
                    _ => None,
                }
            }
        }
    };
    (@method strict, $variant:ident, $($module:ident)::+, $class:ident, $name:ident, $descriptor:ident) => {
        Some($($module)::+::Method::find($class, $name, $descriptor).map(BuiltinMethod::$variant))
    };
    (@method fallback, $variant:ident, $($module:ident)::+, $class:ident, $name:ident, $descriptor:ident) => {
        $($module)::+::Method::find($class, $name, $descriptor).map(|method| Some(BuiltinMethod::$variant(method)))
    };
}

standard_package_dispatch! {
    (Jgss, super::jgss, strict),
    (Catalog, super::catalog, strict),
    (Datatype, super::datatype, fallback),
    (Xpath, super::xpath, fallback),
    (Auth, super::auth, fallback),
    (Login, super::login, fallback),
    (Sasl, super::sasl, fallback),
    (Kerberos, super::kerberos, fallback),
    (LegacyCert, super::legacycert, fallback),
    (RowMeta, super::rowmeta, strict),
    (RowBase, super::rowbase, strict),
    (RowSerial, super::rowserial, strict),
    (RowSet, super::rowset, strict),
    (Script, super::script, strict),
    (Renderable, super::renderable, strict),
    (BeanContext, super::beancontext, strict),
    (Opcodes, super::opcodes, strict),
    (Instruction, super::instruction, strict),
    (MemberEntry, super::memberentry, strict),
    (ImageSpi, super::imagespi, strict),
    (ImageMeta, super::imagemeta, strict),
    (ImageStream, super::imagestream, strict),
    (Accessibility, super::accessibility, strict),
    (CdiEvent, super::cdievent, strict),
    (Transaction, super::transaction, strict),
    (CdiLiteral, super::cdiliteral, strict),
    (CdiSpi, super::cdi::spi, strict),
    (Cdi, super::cdi, strict),
    (JndiName, super::jndiname, strict),
    (JndiDir, super::jndidir, strict),
    (Jndi, super::jndi, strict),
    (JndiEvent, super::jndievent, strict),
    (JndiLdap, super::jndildap, strict),
    (PrintService, super::printservice, strict),
    (PrintDoc, super::printdoc, strict),
    (PrintAttr, super::printattr, strict),
    (AwtDesktop, super::awtdesktop, strict),
    (AwtPrint, super::awtprint, strict),
    (SoundClip, super::soundclip, strict),
    (Sampled, super::sampled, strict),
    (Midi, super::midi, strict),
}

impl Builtin {
    pub fn name(self) -> &'static str {
        if let Some(name) = self.standard_name() {
            return name;
        }
        match self {
            Self::Object => "java/lang/Object",
            Self::Objects => "java/util/Objects",
            Self::Language(class) => class.name(),
            Self::Annotation(class) => class.name(),
            Self::Generic(class) => class.name(),
            Self::Compiler(class) => class.name(),
            Self::Sam(sam) => sam.name,
            Self::Collections(class) => class.name(),
            Self::Streams(class) => class.name(),
            Self::CommandLine(class) => class.name(),
            Self::IoException(class) => class.name(),
            Self::Services(class) => class.name(),
            Self::SecurityDomain(class) => class.name(),
            Self::Http(class) => class.name(),
            Self::Concurrent(class) => class.name(),
            Self::Servlet(class) => class.name(),
            Self::Nio(class) => class.name(),
            Self::NioPath(class) => class.name(),
            Self::File => "java/io/File",
            Self::Formatter(class) => class.name(),
            Self::Document(class) => class.name(),
            Self::Writer(class) => class.name(),
            Self::Base64(class) => class.name(),
            Self::Naming(class) => class.name(),
            Self::Unsupported(class) => class.name(),
            Self::Prefs(class) => class.name(),
            Self::Beans(class) => class.name(),
            Self::Sql(class) => class.name(),
            Self::Rest(class) => class.name(),
            Self::WebSocket(class) => class.name(),
            Self::WebSocketServer(class) => class.name(),
            Self::Jaxb(class) => class.name(),
            Self::BeanValidation(class) => class.name(),
            Self::Foreign(class) => class.name(),
            Self::Desktop(class) => class.name(),
            Self::ZipReader(class) => class.name(),
            Self::Crypto(class) => class.name(),
            Self::String => "java/lang/String",
            Self::StringBuilder => "java/lang/StringBuilder",
            Self::StringBuffer => "java/lang/StringBuffer",
            Self::StringJoiner => "java/util/StringJoiner",
            Self::AbstractStringBuilder => "java/lang/AbstractStringBuilder",
            Self::Number => "java/lang/Number",
            Self::Wrapper(primitive) => primitive.wrapper(),
            Self::Class => "java/lang/Class",
            Self::ReflectArray => "java/lang/reflect/Array",
            Self::Proxy => "java/lang/reflect/Proxy",
            Self::ReflectMember => "java/lang/reflect/Member",
            Self::AccessibleObject => "java/lang/reflect/AccessibleObject",
            Self::Executable => "java/lang/reflect/Executable",
            Self::Method => "java/lang/reflect/Method",
            Self::ReflectConstructor => "java/lang/reflect/Constructor",
            Self::ReflectParameter => "java/lang/reflect/Parameter",
            Self::Field => "java/lang/reflect/Field",
            Self::Record => "java/lang/Record",
            Self::RecordComponent => "java/lang/reflect/RecordComponent",
            Self::Date => "java/util/Date",
            Self::Instant => "java/time/Instant",
            Self::Period => "java/time/Period",
            Self::Temporal(class) => class.name(),
            Self::Calendar(class) => class.name(),
            Self::ClassFileApi(class) => class.name(),
            Self::LegacyTimeZone(class) => class.name(),
            Self::LocalDate(class) => class.name(),
            Self::LocalTime => "java/time/LocalTime",
            Self::LocalDateTime => "java/time/LocalDateTime",
            Self::ChronoLocalDateTime => "java/time/chrono/ChronoLocalDateTime",
            Self::ChronoField => "java/time/temporal/ChronoField",
            Self::ChronoUnit => "java/time/temporal/ChronoUnit",
            Self::ValueRange => "java/time/temporal/ValueRange",
            Self::WeekFields => "java/time/temporal/WeekFields",
            Self::ComputedWeekField => "java/time/temporal/WeekFields$ComputedDayOfField",
            Self::JulianFields => "java/time/temporal/JulianFields",
            Self::JulianField => "java/time/temporal/JulianFields$Field",
            Self::IsoField => "java/time/temporal/IsoFields$Field",
            Self::IsoFields => "java/time/temporal/IsoFields",
            Self::IsoDateUnit => "java/time/temporal/IsoFields$Unit",
            Self::TemporalAdjusters => "java/time/temporal/TemporalAdjusters",
            Self::TemporalAdjusterValue => "java/time/temporal/TemporalAdjusters$Adjustment",
            Self::ZonedDateTime(class) => class.name(),
            Self::FormatError(error) => error.name(),
            Self::Enum => "java/lang/Enum",
            Self::ClassLoader => "java/lang/ClassLoader",
            Self::SecureClassLoader => "java/security/SecureClassLoader",
            Self::UrlClassLoader => "java/net/URLClassLoader",
            Self::FactoryUrlClassLoader => "java/net/FactoryURLClassLoader",
            Self::UrlLoaderResources => "unjw/internal/UrlLoaderResources",
            Self::LayerClassLoader => "jdk/internal/loader/Loader",
            Self::ArchiveClassLoader => "unjw/internal/ArchiveClassLoader",
            Self::BootClassLoader => "unjw/internal/BootClassLoader",
            Self::BootJarUrlClassLoader => "unjw/internal/BootJarUrlClassLoader",
            Self::Url => "java/net/URL",
            Self::UrlStreamHandler => "java/net/URLStreamHandler",
            Self::UrlStreamHandlerFactory => "java/net/URLStreamHandlerFactory",
            Self::ContentHandler => "java/net/ContentHandler",
            Self::FileNameMap => "java/net/FileNameMap",
            Self::DefaultFileNameMap => "java/net/URLConnection$1",
            Self::ContentHandlerFactory => "java/net/ContentHandlerFactory",
            Self::UrlDecoder => "java/net/URLDecoder",
            Self::UrlEncoder => "java/net/URLEncoder",
            Self::UrlConnection => "java/net/URLConnection",
            Self::ArchiveUrlConnection => "unjw/internal/ArchiveURLConnection",
            Self::JarUrlConnection => "java/net/JarURLConnection",
            Self::ArchiveJarUrlConnection => "unjw/internal/ArchiveJarURLConnection",
            Self::HttpUrlConnection => "java/net/HttpURLConnection",
            Self::LiveHttpUrlConnection => "sun/net/www/protocol/http/HttpURLConnection",
            Self::LiveHttpsUrlConnection => "sun/net/www/protocol/https/HttpsURLConnectionImpl",
            Self::HttpUrlRequestOutputStream => "unjw/internal/HttpUrlRequestOutputStream",
            Self::FileUrlConnection => "sun/net/www/protocol/file/FileURLConnection",
            Self::Thread => "java/lang/Thread",
            Self::ThreadState => "java/lang/Thread$State",
            Self::ThreadGroup => "java/lang/ThreadGroup",
            Self::ThreadBuilder(class) => class.name(),
            Self::ThreadLocal(class) => class.name(),
            Self::InputStream => "java/io/InputStream",
            Self::FilterInputStream => "java/io/FilterInputStream",
            Self::PlainTextInputStream => "sun/net/www/content/text/PlainTextInputStream",
            Self::SequenceInputStream => "java/io/SequenceInputStream",
            Self::DataInputStream => "java/io/DataInputStream",
            Self::DataOutputStream => "java/io/DataOutputStream",
            Self::ObjectInputStream => "java/io/ObjectInputStream",
            Self::ObjectOutputStream => "java/io/ObjectOutputStream",
            Self::Process(class) => class.name(),
            Self::Serialization(class) => class.name(),
            Self::ObjectBlockInputStream => "unjw/internal/ObjectBlockInputStream",
            Self::ObjectBlockOutputStream => "unjw/internal/ObjectBlockOutputStream",
            Self::PushbackInputStream => "java/io/PushbackInputStream",
            Self::BufferedInputStream => "java/io/BufferedInputStream",
            Self::NullInputStream => "java/io/InputStream$1",
            Self::NullOutputStream => "java/io/OutputStream$1",
            Self::WasiInputStream => "unjw/internal/WasiInputStream",
            Self::DigestOutputStream => "java/security/DigestOutputStream",
            Self::DigestInputStream => "java/security/DigestInputStream",
            Self::ArchiveInputStream => "unjw/internal/ArchiveInputStream",
            Self::ByteArrayInputStream => "java/io/ByteArrayInputStream",
            Self::Closeable => "java/io/Closeable",
            Self::Flushable => "java/io/Flushable",
            Self::AutoCloseable => "java/lang/AutoCloseable",
            Self::System => "java/lang/System",
            Self::StandardIo => "java/lang/IO",
            Self::DecodedInput => "unjw/internal/DecodedInput",
            Self::LoggingLevel => "java/util/logging/Level",
            Self::Logging(class) => class.name(),
            Self::SystemLogging(class) => class.name(),
            Self::Reference(class) => class.name(),
            Self::Text(class) => class.name(),
            Self::PrintStream => "java/io/PrintStream",
            Self::FilterOutputStream => "java/io/FilterOutputStream",
            Self::BufferedOutputStream => "java/io/BufferedOutputStream",
            Self::OutputStream => "java/io/OutputStream",
            Self::Cloneable => "java/lang/Cloneable",
            Self::Serializable => "java/io/Serializable",
            Self::Throwable => "java/lang/Throwable",
            Self::StackTraceElement => "java/lang/StackTraceElement",
            Self::TracePrintVisit => "unjw/internal/TracePrintVisit",
            Self::MonitorEntry => "unjw/internal/MonitorEntry",
            Self::MonitorAcquisition => "unjw/internal/MonitorAcquisition",
            Self::Exception => "java/lang/Exception",
            Self::CloneNotSupportedException => "java/lang/CloneNotSupportedException",
            Self::LambdaConversionException => "java/lang/invoke/LambdaConversionException",
            Self::StringConcatException => "java/lang/invoke/StringConcatException",
            Self::InterruptedException => "java/lang/InterruptedException",
            Self::ExecutionException => "java/util/concurrent/ExecutionException",
            Self::CompletionException => "java/util/concurrent/CompletionException",
            Self::CancellationException => "java/util/concurrent/CancellationException",
            Self::RejectedExecutionException => "java/util/concurrent/RejectedExecutionException",
            Self::ScopeFailed => "java/util/concurrent/StructuredTaskScope$FailedException",
            Self::ScopeTimeout => "java/util/concurrent/StructuredTaskScope$TimeoutException",
            Self::StructureViolation => "java/util/concurrent/StructureViolationException",
            Self::WrongThread => "java/lang/WrongThreadException",
            Self::BrokenBarrierException => "java/util/concurrent/BrokenBarrierException",
            Self::TimeoutException => "java/util/concurrent/TimeoutException",
            Self::ReflectiveOperationException => "java/lang/ReflectiveOperationException",
            Self::UnmodifiableClassException => "java/lang/instrument/UnmodifiableClassException",
            Self::UnmodifiableModuleException => "java/lang/instrument/UnmodifiableModuleException",
            Self::IllegalClassFormatException => "java/lang/instrument/IllegalClassFormatException",
            Self::ClassNotFoundException => "java/lang/ClassNotFoundException",
            Self::NoSuchMethodException => "java/lang/NoSuchMethodException",
            Self::NoSuchFieldException => "java/lang/NoSuchFieldException",
            Self::InstantiationException => "java/lang/InstantiationException",
            Self::IllegalAccessException => "java/lang/IllegalAccessException",
            Self::InvocationTargetException => "java/lang/reflect/InvocationTargetException",
            Self::UndeclaredThrowableException => "java/lang/reflect/UndeclaredThrowableException",
            Self::IOException => "java/io/IOException",
            Self::IOError => "java/io/IOError",
            Self::UncheckedIOException => "java/io/UncheckedIOException",
            Self::CharConversionException => "java/io/CharConversionException",
            Self::MalformedURLException => "java/net/MalformedURLException",
            Self::ProtocolException => "java/net/ProtocolException",
            Self::FailWebSocketException => {
                "jdk/internal/net/http/websocket/FailWebSocketException"
            }
            Self::HttpRetryException => "java/net/HttpRetryException",
            Self::UnknownServiceException => "java/net/UnknownServiceException",
            Self::FileNotFoundException => "java/io/FileNotFoundException",
            Self::EOFException => "java/io/EOFException",
            Self::UtfDataFormatException => "java/io/UTFDataFormatException",
            Self::RuntimeException => "java/lang/RuntimeException",
            Self::DateTimeException => "java/time/DateTimeException",
            Self::DateTimeParseException => "java/time/format/DateTimeParseException",
            Self::Error => "java/lang/Error",
            Self::ThreadDeath => "java/lang/ThreadDeath",
            Self::AssertionError => "java/lang/AssertionError",
            Self::ServiceConfigurationError => "java/util/ServiceConfigurationError",
            Self::VirtualMachineError => "java/lang/VirtualMachineError",
            Self::StackOverflowError => "java/lang/StackOverflowError",
            Self::OutOfMemoryError => "java/lang/OutOfMemoryError",
            Self::InternalError => "java/lang/InternalError",
            Self::UnknownError => "java/lang/UnknownError",
            Self::LinkageError => "java/lang/LinkageError",
            Self::UnsatisfiedLinkError => "java/lang/UnsatisfiedLinkError",
            Self::ClassFormatError => "java/lang/ClassFormatError",
            Self::ClassCircularityError => "java/lang/ClassCircularityError",
            Self::UnsupportedClassVersionError => "java/lang/UnsupportedClassVersionError",
            Self::VerifyError => "java/lang/VerifyError",
            Self::BootstrapMethodError => "java/lang/BootstrapMethodError",
            Self::IncompatibleClassChangeError => "java/lang/IncompatibleClassChangeError",
            Self::InstantiationError => "java/lang/InstantiationError",
            Self::NoSuchMethodError => "java/lang/NoSuchMethodError",
            Self::NoSuchFieldError => "java/lang/NoSuchFieldError",
            Self::AbstractMethodError => "java/lang/AbstractMethodError",
            Self::IllegalAccessError => "java/lang/IllegalAccessError",
            Self::ArithmeticException => "java/lang/ArithmeticException",
            Self::NullPointerException => "java/lang/NullPointerException",
            Self::ClassCastException => "java/lang/ClassCastException",
            Self::WrongMethodTypeException => "java/lang/invoke/WrongMethodTypeException",
            Self::MatchException => "java/lang/MatchException",
            Self::IllegalArgumentException => "java/lang/IllegalArgumentException",
            Self::UnsupportedCharsetException => "java/nio/charset/UnsupportedCharsetException",
            Self::IllegalCharsetNameException => "java/nio/charset/IllegalCharsetNameException",
            Self::IllegalThreadStateException => "java/lang/IllegalThreadStateException",
            Self::SecurityException => "java/lang/SecurityException",
            Self::NumberFormatException => "java/lang/NumberFormatException",
            Self::IllegalStateException => "java/lang/IllegalStateException",
            Self::CreationException => "jakarta/enterprise/inject/CreationException",
            Self::ResolutionException => "jakarta/enterprise/inject/ResolutionException",
            Self::UnsatisfiedResolutionException => "jakarta/enterprise/inject/UnsatisfiedResolutionException",
            Self::AmbiguousResolutionException => "jakarta/enterprise/inject/AmbiguousResolutionException",
            Self::UnproxyableResolutionException => "jakarta/enterprise/inject/UnproxyableResolutionException",
            Self::UnmodifiableSetException => "javax/print/attribute/UnmodifiableSetException",
            Self::InjectionException => "jakarta/enterprise/inject/InjectionException",
            Self::IllegalProductException => "jakarta/enterprise/inject/IllegalProductException",
            Self::ContextException => "jakarta/enterprise/context/ContextException",
            Self::ContextNotActiveException => {
                "jakarta/enterprise/context/ContextNotActiveException"
            }
            Self::BusyConversationException => {
                "jakarta/enterprise/context/BusyConversationException"
            }
            Self::NonexistentConversationException => {
                "jakarta/enterprise/context/NonexistentConversationException"
            }
            Self::IllegalCallerException => "java/lang/IllegalCallerException",
            Self::LayerInstantiationException => "java/lang/LayerInstantiationException",
            Self::ModuleFindException => "java/lang/module/FindException",
            Self::ModuleResolutionException => "java/lang/module/ResolutionException",
            Self::InaccessibleObjectException => "java/lang/reflect/InaccessibleObjectException",
            Self::InvalidModuleDescriptorException => {
                "java/lang/module/InvalidModuleDescriptorException"
            }
            Self::MalformedParametersException => "java/lang/reflect/MalformedParametersException",
            Self::IllegalMonitorStateException => "java/lang/IllegalMonitorStateException",
            Self::UnsupportedOperationException => "java/lang/UnsupportedOperationException",
            Self::ReadOnlyBufferException => "java/nio/ReadOnlyBufferException",
            Self::ReadOnlyFileSystemException => "java/nio/file/ReadOnlyFileSystemException",
            Self::BufferOverflowException => "java/nio/BufferOverflowException",
            Self::BufferUnderflowException => "java/nio/BufferUnderflowException",
            Self::InvalidMarkException => "java/nio/InvalidMarkException",
            Self::NoSqlException => "jakarta/nosql/NoSQLException",
            Self::NoSqlMappingException => "jakarta/nosql/MappingException",
            Self::NoSuchElementException => "java/util/NoSuchElementException",
            Self::InputMismatchException => "java/util/InputMismatchException",
            Self::EmptyStackException => "java/util/EmptyStackException",
            Self::MissingResourceException => "java/util/MissingResourceException",
            Self::ConcurrentModificationException => "java/util/ConcurrentModificationException",
            Self::IndexOutOfBoundsException => "java/lang/IndexOutOfBoundsException",
            Self::ArrayIndexOutOfBoundsException => "java/lang/ArrayIndexOutOfBoundsException",
            Self::StringIndexOutOfBoundsException => "java/lang/StringIndexOutOfBoundsException",
            Self::ArrayStoreException => "java/lang/ArrayStoreException",
            Self::NegativeArraySizeException => "java/lang/NegativeArraySizeException",
            Self::ExceptionInInitializerError => "java/lang/ExceptionInInitializerError",
            Self::NoClassDefFoundError => "java/lang/NoClassDefFoundError",
            _ => unreachable!("handled by standard_name"),
        }
    }

    const CORE: &'static [Self] = &[
        Self::Object,
        Self::Objects,
        Self::String,
        Self::StringBuilder,
        Self::StringBuffer,
        Self::StringJoiner,
        Self::AbstractStringBuilder,
        Self::Number,
        Self::Class,
        Self::ReflectArray,
        Self::Proxy,
        Self::ReflectMember,
        Self::AccessibleObject,
        Self::Executable,
        Self::Method,
        Self::ReflectConstructor,
        Self::ReflectParameter,
        Self::Field,
        Self::Record,
        Self::RecordComponent,
        Self::Date,
        Self::Instant,
        Self::Period,
        Self::LocalTime,
        Self::LocalDateTime,
        Self::ChronoLocalDateTime,
        Self::ChronoField,
        Self::ChronoUnit,
        Self::ValueRange,
        Self::WeekFields,
        Self::ComputedWeekField,
        Self::JulianFields,
        Self::JulianField,
        Self::IsoField,
        Self::IsoFields,
        Self::IsoDateUnit,
        Self::TemporalAdjusters,
        Self::TemporalAdjusterValue,
        Self::Enum,
        Self::File,
        Self::ClassLoader,
        Self::SecureClassLoader,
        Self::UrlClassLoader,
        Self::FactoryUrlClassLoader,
        Self::UrlLoaderResources,
        Self::ArchiveClassLoader,
        Self::LayerClassLoader,
        Self::BootClassLoader,
        Self::Url,
        Self::UrlStreamHandler,
        Self::UrlStreamHandlerFactory,
        Self::ContentHandler,
        Self::ContentHandlerFactory,
        Self::FileNameMap,
        Self::DefaultFileNameMap,
        Self::UrlDecoder,
        Self::UrlEncoder,
        Self::UrlConnection,
        Self::ArchiveUrlConnection,
        Self::JarUrlConnection,
        Self::ArchiveJarUrlConnection,
        Self::HttpUrlConnection,
        Self::LiveHttpUrlConnection,
        Self::LiveHttpsUrlConnection,
        Self::HttpUrlRequestOutputStream,
        Self::FileUrlConnection,
        Self::Thread,
        Self::ThreadState,
        Self::ThreadGroup,
        Self::InputStream,
        Self::FilterInputStream,
        Self::PlainTextInputStream,
        Self::SequenceInputStream,
        Self::DataInputStream,
        Self::DataOutputStream,
        Self::ObjectInputStream,
        Self::ObjectOutputStream,
        Self::ObjectBlockInputStream,
        Self::ObjectBlockOutputStream,
        Self::PushbackInputStream,
        Self::BufferedInputStream,
        Self::NullInputStream,
        Self::NullOutputStream,
        Self::WasiInputStream,
        Self::DigestInputStream,
        Self::DigestOutputStream,
        Self::ArchiveInputStream,
        Self::ByteArrayInputStream,
        Self::Closeable,
        Self::Flushable,
        Self::AutoCloseable,
        Self::System,
        Self::StandardIo,
        Self::DecodedInput,
        Self::LoggingLevel,
        Self::PrintStream,
        Self::FilterOutputStream,
        Self::BufferedOutputStream,
        Self::OutputStream,
        Self::Cloneable,
        Self::Serializable,
        Self::Throwable,
        Self::StackTraceElement,
        Self::TracePrintVisit,
        Self::MonitorEntry,
        Self::MonitorAcquisition,
        Self::Exception,
        Self::CloneNotSupportedException,
        Self::StringConcatException,
        Self::LambdaConversionException,
        Self::InterruptedException,
        Self::ExecutionException,
        Self::CompletionException,
        Self::CancellationException,
        Self::RejectedExecutionException,
        Self::ScopeFailed,
        Self::ScopeTimeout,
        Self::StructureViolation,
        Self::WrongThread,
        Self::BrokenBarrierException,
        Self::TimeoutException,
        Self::ReflectiveOperationException,
        Self::IllegalClassFormatException,
        Self::UnmodifiableClassException,
        Self::UnmodifiableModuleException,
        Self::ClassNotFoundException,
        Self::NoSuchMethodException,
        Self::NoSuchFieldException,
        Self::InstantiationException,
        Self::IllegalAccessException,
        Self::InvocationTargetException,
        Self::UndeclaredThrowableException,
        Self::IOException,
        Self::IOError,
        Self::UncheckedIOException,
        Self::CharConversionException,
        Self::MalformedURLException,
        Self::ProtocolException,
        Self::FailWebSocketException,
        Self::HttpRetryException,
        Self::UnknownServiceException,
        Self::FileNotFoundException,
        Self::EOFException,
        Self::UtfDataFormatException,
        Self::RuntimeException,
        Self::DateTimeException,
        Self::DateTimeParseException,
        Self::Error,
        Self::ThreadDeath,
        Self::AssertionError,
        Self::ServiceConfigurationError,
        Self::VirtualMachineError,
        Self::StackOverflowError,
        Self::OutOfMemoryError,
        Self::InternalError,
        Self::UnknownError,
        Self::LinkageError,
        Self::UnsatisfiedLinkError,
        Self::ClassFormatError,
        Self::ClassCircularityError,
        Self::UnsupportedClassVersionError,
        Self::VerifyError,
        Self::BootstrapMethodError,
        Self::IncompatibleClassChangeError,
        Self::NoSuchMethodError,
        Self::NoSuchFieldError,
        Self::AbstractMethodError,
        Self::IllegalAccessError,
        Self::ArithmeticException,
        Self::NullPointerException,
        Self::ClassCastException,
        Self::WrongMethodTypeException,
        Self::MatchException,
        Self::IllegalArgumentException,
        Self::UnsupportedCharsetException,
        Self::IllegalCharsetNameException,
        Self::IllegalThreadStateException,
        Self::SecurityException,
        Self::NumberFormatException,
        Self::IllegalStateException,
        Self::CreationException,
        Self::ResolutionException,
        Self::UnsatisfiedResolutionException,
        Self::AmbiguousResolutionException,
        Self::UnproxyableResolutionException,
        Self::UnmodifiableSetException,
        Self::InjectionException,
        Self::IllegalProductException,
        Self::ContextException,
        Self::ContextNotActiveException,
        Self::BusyConversationException,
        Self::NonexistentConversationException,
        Self::IllegalCallerException,
        Self::LayerInstantiationException,
        Self::ModuleFindException,
        Self::ModuleResolutionException,
        Self::InaccessibleObjectException,
        Self::InvalidModuleDescriptorException,
        Self::MalformedParametersException,
        Self::IllegalMonitorStateException,
        Self::UnsupportedOperationException,
        Self::ReadOnlyBufferException,
        Self::ReadOnlyFileSystemException,
        Self::BufferOverflowException,
        Self::BufferUnderflowException,
        Self::InvalidMarkException,
        Self::NoSqlException,
        Self::NoSqlMappingException,
        Self::NoSuchElementException,
        Self::InputMismatchException,
        Self::EmptyStackException,
        Self::MissingResourceException,
        Self::ConcurrentModificationException,
        Self::IndexOutOfBoundsException,
        Self::ArrayIndexOutOfBoundsException,
        Self::StringIndexOutOfBoundsException,
        Self::ArrayStoreException,
        Self::NegativeArraySizeException,
        Self::ExceptionInInitializerError,
        Self::NoClassDefFoundError,
        Self::InstantiationError,
    ];

    pub fn all() -> impl Iterator<Item = Self> {
        static ALL: std::sync::OnceLock<Vec<Builtin>> = std::sync::OnceLock::new();
        ALL.get_or_init(|| {
            let mut classes = Vec::new();
            classes.extend(Self::CORE);
            classes.extend(language::Class::all().map(Self::Language));
            classes.extend(super::process::Class::ALL.into_iter().map(Self::Process));
            classes.extend(super::logging::jul::Class::ALL.into_iter().map(Self::Logging));
            classes.extend(super::logging::system::Class::ALL.into_iter().map(Self::SystemLogging));
            classes.extend(super::formatter::Class::ALL.into_iter().map(Self::Formatter));
            classes.extend(annotation::Class::ALL.iter().copied().map(Self::Annotation));
            classes.extend(
                annotation::jakarta::Class::all()
                    .map(|class| Self::Annotation(annotation::Class::Jakarta(class))),
            );
            classes.extend(generic::Class::ALL.iter().copied().map(Self::Generic));
            classes.extend(compiler::Class::ALL.into_iter().map(Self::Compiler));
            classes.extend(super::class_file::Class::all().map(Self::ClassFileApi));
            classes.extend(
                Primitive::VALUES
                    .into_iter()
                    .chain([Primitive::Void])
                    .map(Self::Wrapper),
            );
            classes.extend(Sam::ALL.iter().copied().map(Self::Sam));
            classes.extend(collections::Class::ALL.iter().copied().map(Self::Collections));
            classes.extend(services::Class::ALL.into_iter().map(Self::Services));
            classes.extend(super::security_domain::Class::ALL.into_iter().map(Self::SecurityDomain));
            classes.extend(streams::Class::ALL.iter().copied().map(Self::Streams));
            classes.extend(super::command_line::Class::ALL.into_iter().map(Self::CommandLine));
            classes.extend(io::Class::ALL.iter().copied().map(Self::IoException));
            classes.extend(super::resource::serialization::Class::ALL.map(Self::Serialization));
            classes.extend(http::Class::ALL.iter().copied().map(Self::Http));
            classes.extend(concurrent::Class::ALL.iter().copied().map(Self::Concurrent));
            classes.extend(super::threads::builder::Class::ALL.map(Self::ThreadBuilder));
            classes.extend(super::threads::local::Class::ALL.into_iter().map(Self::ThreadLocal));
            classes.extend(super::references::Class::ALL.into_iter().map(Self::Reference));
            classes.extend(super::text::Class::ALL.iter().copied().map(Self::Text));
            classes.extend(super::calendar::Class::ALL.into_iter().map(Self::Calendar));
            classes.extend(super::legacy_time_zone::Class::ALL.into_iter().map(Self::LegacyTimeZone));
            classes.extend(super::local_date::Class::ALL.into_iter().map(Self::LocalDate));
            classes.extend(super::zoned_date_time::Class::ALL.into_iter().map(Self::ZonedDateTime));
            classes.extend(super::temporal::Class::ALL.into_iter().map(Self::Temporal));
            classes.extend(
                crate::wasm::archive_runtime::formatter::Error::ALL
                    .into_iter()
                    .map(Self::FormatError),
            );
            classes.extend(servlet::Class::ALL.iter().copied().map(Self::Servlet));
            classes.extend(nio::Class::ALL.iter().copied().map(Self::Nio));
            classes.extend(path::Class::ALL.iter().copied().map(Self::NioPath));
            classes.extend(super::writers::Class::ALL.into_iter().map(Self::Writer));
            classes.extend(base64::Class::ALL.iter().copied().map(Self::Base64));
            classes.extend(naming::Class::ALL.iter().copied().map(Self::Naming));
            classes.extend(unsupported::Class::ALL.iter().copied().map(Self::Unsupported));
            classes.extend(prefs::Class::ALL.iter().copied().map(Self::Prefs));
            classes.extend(beans::Class::ALL.iter().copied().map(Self::Beans));
            classes.extend(sql::Class::ALL.iter().copied().map(Self::Sql));
            Self::extend_standard_packages(&mut classes);
            classes.extend(super::rest::Class::all().map(Self::Rest));
            classes.extend(super::websocket::Class::ALL.iter().copied().map(Self::WebSocket));
            classes.extend(super::websocket_server::Class::ALL.iter().copied().map(Self::WebSocketServer));
            classes.extend(super::jaxb::Class::ALL.iter().copied().map(Self::Jaxb));
            classes.extend(super::bean_validation::Class::ALL.iter().copied().map(Self::BeanValidation));
            classes.extend(foreign::Class::ALL.iter().copied().map(Self::Foreign));
            classes.extend(desktop::Class::ALL.iter().copied().map(Self::Desktop));
            classes.extend(sql::jdbc::Contract::builtins());
            classes.extend(super::zip_reader::Class::ALL.into_iter().map(Self::ZipReader));
            classes.extend(super::crypto::Class::ALL.iter().copied().map(Self::Crypto));
            classes.extend(super::documents::Class::ALL.iter().copied().map(Self::Document));
            classes.push(Self::BootJarUrlClassLoader);
            classes
        })
        .iter()
        .copied()
    }

    // The complete catalogue is shared, while provider selection belongs
    // to each archive. Never suppress unrelated classes in the same package.
    pub fn enabled(self, opentelemetry: bool) -> bool {
        opentelemetry || !matches!(
            self,
            Self::Language(super::language::Class::Management(
                super::language::management::Class::Telemetry(_)
            ))
        )
    }

    /// A catalogue entry only shadows the archive when this runtime supplies it.
    pub fn provided(name: &str, release: u16, opentelemetry: bool) -> Option<Self> {
        Self::by_name(name).filter(|class| class.enabled(opentelemetry) && class.available(release))
    }

    pub fn by_name(name: &str) -> Option<Self> {
        static BY_NAME: LazyLock<HashMap<&'static str, Builtin>> = LazyLock::new(|| {
            let mut by_name = HashMap::new();
            for class in Builtin::all() {
                by_name.entry(class.name()).or_insert(class);
            }
            by_name
        });
        BY_NAME.get(name).copied()
    }

    pub fn available(self, release: u16) -> bool {
        if self == Self::LayerClassLoader { return release >= 9; }
        if self.is_template()
            || matches!(
                self,
                Self::Concurrent(
                    concurrent::Class::ShutdownOnFailure
                        | concurrent::Class::ShutdownOnSuccess
                        | concurrent::Class::LegacySubtask
                )
            )
        {
            return release == 21;
        }
        self.since() <= release && !(self == Self::FactoryUrlClassLoader && release >= 24)
    }

    fn is_template(self) -> bool {
        matches!(
            self,
            Self::Language(
                language::Class::Template
                    | language::Class::TemplateProcessor
                    | language::Class::TemplateLinkage
                    | language::Class::TemplateProcessorImpl
                    | language::Class::TemplateImpl
                    | language::Class::SimpleTemplate
                    | language::Class::FormatProcessor
            )
        )
    }
    pub fn since(self) -> u16 {
        if matches!(self, Self::NoSqlException | Self::NoSqlMappingException
            | Self::Annotation(annotation::Class::Jakarta(annotation::jakarta::Class::NoSql(_)
                | annotation::jakarta::Class::EmbeddableType))) {
            return 17;
        }
        if self == super::filesystem::path::channel::socket::provider::SELECTOR_HOLDER {
            return 17;
        }
        if let Some(since) = self.standard_since() {
            return since;
        }
        use super::crypto::Class as CryptoClass;
        match self {
            Self::Process(super::process::Class::Handle | super::process::Class::Info | super::process::Class::Native | super::process::Class::Snapshot) => return 9,
            Self::Crypto(CryptoClass::Float16) => return 24,
            Self::Crypto(CryptoClass::Kem | CryptoClass::KemEncapsulator | CryptoClass::KemDecapsulator
                | CryptoClass::KemSpi | CryptoClass::EncapsulatorSpi | CryptoClass::DecapsulatorSpi
                | CryptoClass::Encapsulated | CryptoClass::DecapsulateException) => return 21,
            Self::Crypto(CryptoClass::Kdf | CryptoClass::KdfSpi | CryptoClass::KdfParameters
                | CryptoClass::HkdfSpec | CryptoClass::HkdfBuilder | CryptoClass::HkdfExpand
                | CryptoClass::HkdfExtract | CryptoClass::HkdfBoth) => return 25,
            Self::Crypto(CryptoClass::ChaCha20Spec | CryptoClass::XecKey | CryptoClass::XecPrivateKey | CryptoClass::XecPublicKey
                | CryptoClass::XecPrivateImpl | CryptoClass::XecPublicImpl) => return 11,
            Self::Crypto(CryptoClass::EdEcKey | CryptoClass::EdEcPrivateKey | CryptoClass::EdEcPublicKey
                | CryptoClass::EdEcPrivateImpl | CryptoClass::EdEcPublicImpl | CryptoClass::EdEcPoint) => return 15,
            Self::Streams(class) if class.is_gatherer() => return 24,
            Self::WebSocket(super::websocket::Class::ClientListener) => return 11,
            Self::WebSocket(_) => return 8,
            Self::WebSocketServer(_) => return 8,
            Self::Jaxb(_) => return 8,
            Self::BeanValidation(_) => return 17,
            Self::Foreign(_) | Self::Language(language::Class::SegmentVarHandle | language::Class::AdaptedVarHandle) => return 22,
            Self::Compiler(class) => return class.since(),
            Self::Desktop(desktop::Class::FocusCause) => return 9,
            Self::Desktop(desktop::Class::MultiResolutionImage | desktop::Class::AbstractMultiResolutionImage | desktop::Class::BaseMultiResolutionImage) => return 9,
            Self::Desktop(class) if class.name().starts_with("javax/imageio/plugins/tiff/") => return 9,
            Self::Http(http::Class::UnixAddress) => return 16,
            Self::Http(http::Class::UrlHandlerProvider) => return 9,
            Self::Http(http::Class::Resolver | http::Class::LookupPolicy | http::Class::ResolverProvider
                | http::Class::ResolverConfig | http::Class::BuiltinResolver | http::Class::ResolverConfigImpl) => return 18,
            _ => {}
        }
        if matches!(self, Self::Text(super::text::Class::ToolProvider)) { return 9; }
        if matches!(self, Self::Text(super::text::Class::ListFormat | super::text::Class::ListStyle | super::text::Class::ListType)) {
            return 22;
        }
        if matches!(self, Self::Text(super::text::Class::CompactNumberFormat | super::text::Class::NumberStyle)) {
            return 12;
        }
        if matches!(
            self,
            Self::FailWebSocketException | Self::Writer(super::writers::Class::NullWriter)
        ) {
            return 11;
        }
        if self == Self::ZipReader(super::zip_reader::Class::Crc32c) {
            return 9;
        }
        if self.is_template()
            || matches!(
                self,
                Self::StructureViolation
                    | Self::Concurrent(
                        concurrent::Class::Scope
                            | concurrent::Class::Subtask
                            | concurrent::Class::SubtaskState
                            | concurrent::Class::LegacySubtask
                            | concurrent::Class::ShutdownOnSuccess
                            | concurrent::Class::ShutdownOnFailure
                    )
            )
        {
            return 21;
        }
        if matches!(
            self,
            Self::ScopeFailed
                | Self::ScopeTimeout
                | Self::Concurrent(
                    concurrent::Class::ScopeConfig
                        | concurrent::Class::ScopeConfigImpl
                        | concurrent::Class::ScopeTimer
                        | concurrent::Class::ScopeImpl
                        | concurrent::Class::SubtaskImpl
                        | concurrent::Class::Joiner
                        | concurrent::Class::JoinerImpl
                )
        ) {
            return 25;
        }
        if self == Self::WrongThread {
            return 21;
        }
        if self == Self::Sam(super::sam::SCOPED_CALLABLE) {
            return 25;
        }
        if matches!(
            self,
            Self::Language(language::Class::ScopedValue | language::Class::ScopedCarrier)
        ) {
            return 21;
        }
        if self == Self::Concurrent(concurrent::Class::FutureState) {
            return 19;
        }
        if self == Self::Concurrent(concurrent::Class::DelayedExecutor) {
            return 9;
        }
        if matches!(self, Self::NullInputStream | Self::NullOutputStream) {
            return 11;
        }
        if matches!(self, Self::Annotation(annotation::Class::ConstructorParameters | annotation::Class::ProcessingGenerated | annotation::Class::BeanProperty | annotation::Class::JavaBean)) {
            return 9;
        }
        if self == Self::Annotation(annotation::Class::Serial) {
            return 14;
        }
        use super::resource::serialization::Class as Serial;
        if matches!(self, Self::Serialization(Serial::PredicateFilter | Serial::MergeFilter | Serial::StrictFilter | Serial::ComponentInfo | Serial::FilterFactory)) {
            return 17;
        }
        if matches!(
            self,
            Self::Serialization(
                Serial::PatternFilter | Serial::FilterConfig | Serial::Filter | Serial::FilterInfo | Serial::FilterValues | Serial::FilterStatus
            )
        ) {
            return 9;
        }
        if let Self::ZonedDateTime(class) = self {
            return class.since();
        }
        if let Self::Reference(class) = self {
            return class.since();
        }
        if matches!(self, Self::SystemLogging(_)) {
            return 9;
        }
        if self == Self::Document(super::documents::Class::ElementTraversal) {
            return 9;
        }
        if self == Self::Document(super::documents::Class::NullReader) {
            return 11;
        }
        if self == Self::Document(super::documents::Class::SequenceReader) {
            return 24;
        }
        if self == Self::Language(language::Class::VarHandleDesc) { return 12; }
        if let Self::ClassFileApi(class) = self {
            use super::class_file::Class::*;
            return match class {
                ClassDesc | MethodTypeDesc | ClassSymbol | MethodSymbol | ConstantDesc
                | ConstantDescs | DynamicConstantDesc | EnumDesc | AnonymousDescriptor | DirectDescriptor | HandleKind
                | Constable | TypeDescriptor | OfField | OfMethod => 12,
                _ => 24,
            };
        }
        if self == Self::Language(language::Class::ConstantBootstraps) {
            return 11;
        }
        if self == Self::Language(language::Class::StringConcatFactory) {
            return 9;
        }
        if self == Self::Language(language::Class::ObjectMethods) {
            return 16;
        }
        if self == Self::Language(language::Class::SwitchBootstraps) {
            return 17;
        }
        if self == Self::Language(language::Class::ExactConversionsSupport) {
            return 23;
        }
        if self == Self::Language(language::Class::HexFormat) {
            return 17;
        }
        if matches!(self, Self::Language(language::Class::Access(_))) {
            return 20;
        }
        if self == Self::StandardIo {
            return 25;
        }
        if let Self::Collections(class) = self {
            return class.since();
        }
        if let Self::Services(class) = self {
            return class.since();
        }
        if let Self::Sql(sql::Class::Contract(contract)) = self {
            return contract.since();
        }
        if self == language::lookup::CLASS_OPTION {
            return 15;
        }
        if matches!(
            self,
            Self::CommandLine(_)
                | Self::Text(super::text::Class::GraphemeBreakIterator)
                | Self::MatchException
                | Self::ThreadBuilder(_)
        ) {
            return 21;
        }
        if matches!(
            self,
            Self::Language(
                language::Class::Module
                    | language::Class::LayerController
                    | language::Class::ComposedModuleFinder
                    | language::Class::PathModuleFinder
                    | language::Class::ModuleLayer
                    | language::Class::Configuration
                    | language::Class::ResolvedModule
                    | language::Class::ModuleReference
                    | language::Class::ModuleReferenceImpl
                    | language::Class::ModuleFinder
                    | language::Class::SystemModuleFinder
                    | language::Class::ModuleReader
                    | language::Class::Walker
                    | language::Class::WalkerOption
                    | language::Class::StackFrame
                    | language::Class::FrameImpl
                    | language::Class::ArchiveModuleReader
                    | language::Class::ModuleBuilder
                    | language::Class::ModuleDescriptor
                    | language::Class::ModuleDirective(_)
                    | language::Class::ModuleModifier(_)
                    | language::Class::ModuleVersion
                    | language::Class::RuntimeVersion
                    | language::Class::VarHandle
                    | language::Class::VarHandleAccessMode
                    | language::Class::ArrayVarHandle
                    | language::Class::ByteBufferVarHandle
                    | language::Class::ByteArrayVarHandle
                    | language::Class::FieldVarHandle
            ) | Self::UnmodifiableModuleException
                | Self::IllegalCallerException
                | Self::LayerInstantiationException
                | Self::ModuleFindException
                | Self::ModuleResolutionException
                | Self::InaccessibleObjectException
                | Self::InvalidModuleDescriptorException
        ) {
            return 9;
        }
        if matches!(
            self,
            Self::Crypto(super::crypto::Class::AsymmetricKey | super::crypto::Class::DerEncodable)
        ) {
            return 25;
        }
        if self == Self::Crypto(super::crypto::Class::XmlRSAPSS) { return 17; }
        if matches!(self, Self::Crypto(super::crypto::Class::SecureRandomParameters | super::crypto::Class::DrbgParameters | super::crypto::Class::DrbgCapability | super::crypto::Class::DrbgInstantiation | super::crypto::Class::DrbgNextBytes | super::crypto::Class::DrbgReseed)) {
            9
        } else if matches!(self, Self::Crypto(super::crypto::Class::EdDsaParameterSpec | super::crypto::Class::EdEcPrivateKeySpec | super::crypto::Class::EdEcPublicKeySpec)) {
            15
        } else if matches!(self, Self::Crypto(super::crypto::Class::XecPrivateKeySpec | super::crypto::Class::XecPublicKeySpec)) {
            11
        } else if self == Self::Crypto(super::crypto::Class::NamedParameterSpec) {
            11
        } else if matches!(
            self,
            Self::Record
                | Self::RecordComponent
                | Self::Streams(streams::Class::LongMapMultiConsumer)
                | Self::Streams(streams::Class::IntMapMultiConsumer)
                | Self::Streams(streams::Class::DoubleMapMultiConsumer)
                | Self::FormatError(crate::wasm::archive_runtime::formatter::Error::ArgumentIndex)
        ) {
            16
        } else if self.name().starts_with("java/util/concurrent/Flow")
            || self.name() == "java/util/concurrent/SubmissionPublisher"
        {
            9
        } else if self.name().starts_with("java/net/http/")
            || matches!(self, Self::Http(class) if class.name().starts_with("jdk/internal/net/http/")
                || class.name().starts_with("unjw/internal/Http"))
        {
            // Reflective method discovery also visits implementation classes.
            // Their HTTP callbacks require the Java 11 client API.
            11
        } else {
            8
        }
    }

    pub fn parent(self) -> Option<Self> {
        if let Some(parent) = self.standard_parent() {
            return Some(parent);
        }
        match self {
            Self::FormatError(crate::wasm::archive_runtime::formatter::Error::Format) => {
                Some(Self::IllegalArgumentException)
            }
            Self::FormatError(_) => Some(Self::FormatError(
                crate::wasm::archive_runtime::formatter::Error::Format,
            )),
            Self::Object => None,
            Self::Language(
                language::Class::ConstantCallSite
                | language::Class::MutableCallSite
                | language::Class::VolatileCallSite,
            ) => Some(language::call_site::BASE),
            Self::Language(language::Class::ModuleReferenceImpl) => {
                Some(Self::Language(language::Class::ModuleReference))
            }
            Self::Language(language::Class::UnicodeBlock) => Some(Self::Language(language::Class::CharacterSubset)),
            Self::Language(language::Class::ModuleModifier(_) | language::Class::UnicodeScript | language::Class::WalkerOption) => Some(Self::Enum),
            language::lookup::CLASS_OPTION | language::var_handle::MODE => Some(Self::Enum),
            Self::Language(
                language::Class::ArrayVarHandle
                | language::Class::ByteBufferVarHandle
                | language::Class::ByteArrayVarHandle
                | language::Class::FieldVarHandle | language::Class::SegmentVarHandle
                | language::Class::AdaptedVarHandle,
            ) => Some(Self::Language(language::Class::VarHandle)),
            Self::Language(language::Class::Access(_)) => Some(Self::Enum),
            language::comparator::order::NATURAL => Some(Self::Enum),
            Self::Language(language::Class::Management(class)) => Some(class.parent()),
            Self::Language(language::Class::EnvironmentMap) => Some(language::environment::PARENT),
            Self::Language(language::Class::VarHandleDesc) => Some(Self::ClassFileApi(super::class_file::Class::DynamicConstantDesc)),
            Self::Language(_) => Some(Self::Object),
            Self::Logging(class) => Some(class.parent()),
            Self::SystemLogging(class) => Some(class.parent()),
            Self::Annotation(class) => Some(class.parent()),
            Self::Generic(class) => Some(class.parent()),
            Self::Compiler(class) => Some(class.parent()),
            Self::ClassFileApi(super::class_file::Class::AnonymousDescriptor | super::class_file::Class::EnumDesc) => {
                Some(Self::ClassFileApi(super::class_file::Class::DynamicConstantDesc))
            }
            Self::ClassFileApi(super::class_file::Class::HandleKind) => Some(Self::Enum),
            Self::ClassFileApi(_) => Some(Self::Object),
            Self::Collections(class) => Some(class.parent()),
            Self::Streams(class) => Some(class.parent()),
            Self::CommandLine(class) => Some(class.parent()),
            Self::Formatter(class) => Some(class.parent()),
            Self::IoException(class) => Some(class.parent()),
            Self::Services(_) => Some(Self::Object),
            Self::SecurityDomain(class) => Some(class.parent()),
            Self::Http(class) => Some(class.parent()),
            Self::Concurrent(class) => Some(class.parent()),
            Self::Reference(class) => Some(class.parent()),
            Self::ThreadLocal(class) => Some(class.parent()),
            Self::ThreadBuilder(class) => Some(class.parent()),
            Self::ThreadState => Some(Self::Enum),
            Self::Text(class) => Some(class.parent()),
            Self::Calendar(class) => Some(class.parent()),
            Self::LegacyTimeZone(class) => Some(class.parent()),
            Self::LocalDate(class) => Some(class.parent()),
            Self::ZonedDateTime(class) => Some(class.parent()),
            Self::Servlet(class) => Some(class.parent()),
            Self::Nio(class) => Some(class.parent()),
            Self::NioPath(class) => Some(class.parent()),
            Self::Document(class) => Some(class.parent()),
            Self::Writer(class) => Some(class.parent()),
            Self::Base64(class) => Some(class.parent()),
            Self::Naming(class) => Some(class.parent()),
            Self::Unsupported(_) => Some(Builtin::Object),
            Self::Prefs(class) => Some(class.parent()),
            Self::Beans(class) => Some(class.parent()),
            Self::Sql(class) => Some(class.parent()),
            Self::Rest(class) => Some(class.parent()),
            Self::WebSocket(class) => Some(class.parent()),
            Self::WebSocketServer(class) => Some(class.parent()),
            Self::Jaxb(class) => Some(class.parent()),
            Self::BeanValidation(class) => Some(class.parent()),
            Self::Foreign(_) => Some(Self::Object),
            Self::Desktop(class) => Some(class.parent()),
            Self::ZipReader(class) => Some(class.parent()),
            Self::Crypto(class) => Some(class.parent()),
            Self::Wrapper(primitive) => Some(if primitive.number() {
                Self::Number
            } else {
                Self::Object
            }),
            Self::Throwable
            | Self::StackTraceElement
            | Self::TracePrintVisit
            | Self::MonitorEntry
            | Self::MonitorAcquisition
            | Self::Objects
            | Self::Sam(_)
            | Self::Cloneable
            | Self::Serializable
            | Self::String
            | Self::StringJoiner
            | Self::AbstractStringBuilder
            | Self::Number
            | Self::Class
            | Self::ReflectArray
            | Self::Proxy
            | Self::ReflectMember
            | Self::Record
            | Self::RecordComponent
            | Self::ReflectParameter
            | Self::Date
            | Self::Enum
            | Self::AccessibleObject
            | Self::ClassLoader
            | Self::UrlLoaderResources
            | Self::Url
            | Self::UrlStreamHandler
            | Self::FileNameMap
            | Self::DefaultFileNameMap
            | Self::ContentHandler
            | Self::UrlStreamHandlerFactory
            | Self::ContentHandlerFactory
            | Self::UrlDecoder
            | Self::UrlEncoder
            | Self::UrlConnection
            | Self::Thread
            | Self::ThreadGroup
            | Self::InputStream
            | Self::Closeable
            | Self::Flushable
            | Self::AutoCloseable
            | Self::System
            | Self::LoggingLevel
            | Self::File
            | Self::OutputStream => Some(Self::Object),
            Self::Serialization(class) => Some(class.parent()),
            Self::Process(class) => Some(class.parent()),
            Self::LayerClassLoader => Some(Self::SecureClassLoader),
            Self::SecureClassLoader | Self::ArchiveClassLoader => Some(Self::ClassLoader),
            Self::UrlClassLoader => Some(Self::SecureClassLoader),
            Self::FactoryUrlClassLoader | Self::BootClassLoader | Self::BootJarUrlClassLoader => {
                Some(Self::UrlClassLoader)
            }
            Self::ArchiveUrlConnection
            | Self::HttpUrlConnection
            | Self::FileUrlConnection
            | Self::JarUrlConnection => Some(Self::UrlConnection),
            Self::ArchiveJarUrlConnection => Some(Self::JarUrlConnection),
            Self::LiveHttpUrlConnection => Some(Self::HttpUrlConnection),
            Self::LiveHttpsUrlConnection => Some(Self::Crypto(super::crypto::Class::HttpsConnection)),
            Self::HttpUrlRequestOutputStream | Self::NullOutputStream => Some(Self::OutputStream),
            Self::StringBuilder | Self::StringBuffer => Some(Self::AbstractStringBuilder),
            Self::Executable => Some(Self::AccessibleObject),
            Self::Method | Self::ReflectConstructor => Some(Self::Executable),
            Self::Field => Some(Self::AccessibleObject),
            Self::ArchiveInputStream
            | Self::ByteArrayInputStream
            | Self::FilterInputStream
            | Self::SequenceInputStream
            | Self::ObjectInputStream
            | Self::ObjectBlockInputStream
            | Self::NullInputStream
            | Self::WasiInputStream => Some(Self::InputStream),
            Self::DigestInputStream
            | Self::BufferedInputStream
            | Self::DataInputStream
            | Self::PlainTextInputStream
            | Self::PushbackInputStream => Some(Self::FilterInputStream),
            Self::PrintStream | Self::DataOutputStream | Self::BufferedOutputStream | Self::DigestOutputStream => {
                Some(Self::FilterOutputStream)
            }
            Self::FilterOutputStream | Self::ObjectOutputStream | Self::ObjectBlockOutputStream => {
                Some(Self::OutputStream)
            }
            Self::StandardIo => Some(Self::Object),
            Self::Instant
            | Self::Period
            | Self::LocalTime
            | Self::LocalDateTime
            | Self::ChronoLocalDateTime
            | Self::ValueRange
            | Self::WeekFields
            | Self::ComputedWeekField
            | Self::JulianFields
            | Self::IsoFields
            | Self::TemporalAdjusters
            | Self::TemporalAdjusterValue
            | Self::Temporal(_) => Some(Self::Object),
            Self::ChronoField | Self::ChronoUnit | Self::IsoDateUnit | Self::JulianField | Self::IsoField => Some(Self::Enum),
            Self::Exception | Self::Error => Some(Self::Throwable),
            Self::IOError => Some(Self::Error),
            Self::DecodedInput => Some(Self::Document(super::documents::Class::CharacterReader)),
            Self::ServiceConfigurationError => Some(Self::Error),
            Self::InterruptedException
            | Self::CloneNotSupportedException
            | Self::StringConcatException
            | Self::LambdaConversionException
            | Self::ReflectiveOperationException
            | Self::UnmodifiableClassException
            | Self::IllegalClassFormatException
            | Self::ExecutionException
            | Self::BrokenBarrierException
            | Self::TimeoutException => Some(Self::Exception),
            Self::ClassNotFoundException
            | Self::NoSuchMethodException
            | Self::NoSuchFieldException
            | Self::InstantiationException
            | Self::IllegalAccessException
            | Self::InvocationTargetException => Some(Self::ReflectiveOperationException),
            Self::UndeclaredThrowableException => Some(Self::RuntimeException),
            Self::IOException => Some(Self::Exception),
            Self::EOFException
            | Self::UtfDataFormatException
            | Self::FileNotFoundException
            | Self::MalformedURLException
            | Self::ProtocolException
            | Self::HttpRetryException
            | Self::UnknownServiceException
            | Self::CharConversionException => Some(Self::IOException),
            Self::RuntimeException => Some(Self::Exception),
            Self::DateTimeException => Some(Self::RuntimeException),
            Self::DateTimeParseException => Some(Self::DateTimeException),
            Self::NumberFormatException
            | Self::UnsupportedCharsetException
            | Self::IllegalCharsetNameException => Some(Self::IllegalArgumentException),
            Self::ReadOnlyBufferException | Self::ReadOnlyFileSystemException => {
                Some(Self::UnsupportedOperationException)
            }
            Self::ContextNotActiveException
            | Self::BusyConversationException
            | Self::NonexistentConversationException => Some(Self::ContextException),
            Self::CreationException => Some(Self::InjectionException),
            Self::ResolutionException => Some(Self::InjectionException),
            Self::UnsatisfiedResolutionException => Some(Self::ResolutionException),
            Self::AmbiguousResolutionException => Some(Self::ResolutionException),
            Self::UnproxyableResolutionException => Some(Self::ResolutionException),
            Self::UnmodifiableSetException => Some(Self::RuntimeException),
            Self::IllegalProductException => Some(Self::InjectionException),
            Self::InvalidMarkException => Some(Self::IllegalStateException),
            Self::NoSqlMappingException => Some(Self::NoSqlException),
            Self::NoSqlException => Some(Self::RuntimeException),
            Self::InputMismatchException => Some(Self::NoSuchElementException),
            Self::BufferOverflowException | Self::BufferUnderflowException => {
                Some(Self::RuntimeException)
            }
            Self::CompletionException | Self::UncheckedIOException => Some(Self::RuntimeException),
            Self::CancellationException => Some(Self::IllegalStateException),
            Self::VirtualMachineError => Some(Self::Error),
            Self::OutOfMemoryError | Self::InternalError | Self::StackOverflowError | Self::UnknownError => {
                Some(Self::VirtualMachineError)
            }
            Self::LinkageError | Self::AssertionError | Self::ThreadDeath => Some(Self::Error),
            Self::ClassFormatError
            | Self::ClassCircularityError
            | Self::VerifyError
            | Self::UnsatisfiedLinkError => Some(Self::LinkageError),
            Self::UnsupportedClassVersionError => Some(Self::ClassFormatError),
            Self::IncompatibleClassChangeError => Some(Self::LinkageError),
            Self::AbstractMethodError
            | Self::InstantiationError
            | Self::IllegalAccessError
            | Self::NoSuchMethodError
            | Self::NoSuchFieldError => Some(Self::IncompatibleClassChangeError),
            Self::ArithmeticException
            | Self::RejectedExecutionException
            | Self::ScopeFailed
            | Self::ScopeTimeout
            | Self::StructureViolation
            | Self::WrongThread
            | Self::NullPointerException
            | Self::ClassCastException
            | Self::UnmodifiableModuleException
            | Self::WrongMethodTypeException
            | Self::MatchException
            | Self::IllegalArgumentException
            | Self::SecurityException
            | Self::IllegalStateException
            | Self::InjectionException
            | Self::ContextException
            | Self::IllegalCallerException
            | Self::LayerInstantiationException
            | Self::ModuleFindException
            | Self::ModuleResolutionException
            | Self::InaccessibleObjectException
            | Self::InvalidModuleDescriptorException
            | Self::MalformedParametersException
            | Self::IllegalMonitorStateException
            | Self::UnsupportedOperationException
            | Self::NoSuchElementException
            | Self::EmptyStackException
            | Self::MissingResourceException
            | Self::ConcurrentModificationException
            | Self::IndexOutOfBoundsException
            | Self::ArrayStoreException
            | Self::FailWebSocketException
            | Self::NegativeArraySizeException => Some(Self::RuntimeException),
            Self::ArrayIndexOutOfBoundsException | Self::StringIndexOutOfBoundsException => {
                Some(Self::IndexOutOfBoundsException)
            }
            Self::IllegalThreadStateException => Some(Self::IllegalArgumentException),
            Self::BootstrapMethodError => Some(Self::LinkageError),
            Self::ExceptionInInitializerError | Self::NoClassDefFoundError => {
                Some(Self::LinkageError)
            }
            _ => unreachable!("handled by standard_parent"),
        }
    }

    pub fn method(self, name: &str, descriptor: &str) -> Option<BuiltinMethod> {
        if self == Self::ReflectArray {
            return super::arrays::reflect::Method::find(name, descriptor)
                .map(BuiltinMethod::ReflectArray);
        }
        if self == Self::Date
            && let Some(method) = super::date::Method::find(name, descriptor)
        {
            return Some(BuiltinMethod::Date(method));
        }
        if self == Self::Instant {
            return super::instant::Method::find(name, descriptor).map(BuiltinMethod::Instant);
        }
        if matches!(
            self,
            Self::Period
                | Self::ZonedDateTime(super::zoned_date_time::Class::PeriodImpl)
                | Self::Temporal(super::temporal::Class::ChronoPeriod)
                | Self::LocalDate(
                    super::local_date::Class::Date
                        | super::local_date::Class::MinguoDate
                        | super::local_date::Class::HijrahDate
                        | super::local_date::Class::JapaneseDate
                        | super::local_date::Class::ThaiBuddhistDate
                        | super::local_date::Class::Chrono
                        | super::local_date::Class::Year
                        | super::local_date::Class::YearMonth
                )
                | Self::LocalDateTime
                | Self::ChronoLocalDateTime
                | Self::LocalTime
        ) && let Some(method) = super::period::Method::operation(self, name, descriptor)
        {
            return Some(BuiltinMethod::Period(method));
        }
        if matches!(
            self,
            Self::ChronoField | Self::ChronoUnit | Self::ValueRange
        ) {
            return super::chrono::Method::find(self, name, descriptor)
                .map(|method| BuiltinMethod::Chrono(self, method));
        }
        if let Some(method) = super::chrono::local::Method::operation(self, name, descriptor) {
            return Some(BuiltinMethod::LocalChrono(self, method));
        }
        if let Some(method) = super::chrono::adjusters::Method::operation(self, name, descriptor) {
            return Some(BuiltinMethod::TemporalAdjuster(self, method));
        }
        if self == Self::WeekFields {
            return super::chrono::week_fields::Method::operation(self, name, descriptor)
                .map(BuiltinMethod::WeekFields);
        }
        if self == Self::IsoField {
            return super::chrono::iso_field::Method::operation(self, name, descriptor)
                .map(BuiltinMethod::IsoField);
        }
        if self == Self::JulianField {
            return super::chrono::julian::Method::operation(self, name, descriptor)
                .map(BuiltinMethod::JulianField);
        }
        if self == Self::ComputedWeekField {
            return super::chrono::week_field::Method::operation(self, name, descriptor)
                .map(BuiltinMethod::ComputedWeekField);
        }
        if self == Self::IsoDateUnit {
            return super::chrono::week_unit::Method::operation(self, name, descriptor)
                .map(BuiltinMethod::IsoDateUnit);
        }
        if self == Self::LocalTime {
            return super::local_time::Method::operation(self, name, descriptor)
                .map(BuiltinMethod::LocalTime);
        }
        if matches!(self, Self::LocalDateTime | Self::ChronoLocalDateTime) {
            return super::local_date_time::Method::operation(self, name, descriptor)
                .map(BuiltinMethod::LocalDateTime);
        }
        if self == Self::DateTimeParseException
            && let Some(method) = super::temporal::ParseMethod::find(name, descriptor)
        {
            return Some(BuiltinMethod::DateTimeParse(method));
        }
        if let Self::Temporal(class) = self
            && class.methods().contains(&(name, descriptor))
        {
            return Some(
                super::temporal::DefaultMethod::find(class, name, descriptor)
                    .map(BuiltinMethod::TemporalDefault)
                    .unwrap_or(BuiltinMethod::Abstract),
            );
        }
        if matches!(self, Self::FilterInputStream | Self::DigestInputStream) {
            return super::resource::filter::Method::find(self, name, descriptor)
                .map(BuiltinMethod::FilterInput);
        }
        if matches!(self, Self::FilterOutputStream | Self::BufferedOutputStream | Self::DigestOutputStream) {
            return super::resource::output::Method::operation(self, name, descriptor)
                .map(BuiltinMethod::FilteredOutput);
        }
        if self == Self::DataInputStream {
            return super::resource::data_input::Method::find(name, descriptor)
                .map(BuiltinMethod::DataInput);
        }
        if self == Self::DataOutputStream {
            return super::resource::data_output::Method::find(name, descriptor)
                .map(BuiltinMethod::DataOutput);
        }
        if self == Self::ObjectInputStream {
            return super::resource::object_input::Method::find(name, descriptor)
                .map(BuiltinMethod::ObjectInput);
        }
        if self == Self::ObjectOutputStream {
            return super::resource::object_output::Method::find(name, descriptor)
                .map(BuiltinMethod::ObjectOutput);
        }
        if let Self::Serialization(class) = self {
            return super::resource::serialization::Method::find(class, name, descriptor)
                .map(BuiltinMethod::Serialization);
        }
        if let Self::Process(class) = self {
            return super::process::Method::operation(class, name, descriptor)
                .map(BuiltinMethod::Process);
        }
        if self == Self::ObjectBlockInputStream {
            return super::resource::object_input::block::Method::find(name, descriptor)
                .map(BuiltinMethod::ObjectBlockInput);
        }
        if self == Self::ObjectBlockOutputStream {
            return super::resource::object_output::block::Method::find(name, descriptor)
                .map(BuiltinMethod::ObjectBlockOutput);
        }
        if self == Self::SequenceInputStream {
            return super::resource::sequence::Method::find(name, descriptor)
                .map(BuiltinMethod::SequenceInput);
        }
        if self == Self::PushbackInputStream {
            return super::resource::data_input::pushback::Method::find(name, descriptor)
                .map(BuiltinMethod::PushbackInput);
        }
        if self == Self::StringJoiner {
            return super::joiner::Method::find(name, descriptor).map(BuiltinMethod::StringJoiner);
        }
        if let Self::FormatError(error) = self
            && let Some(field) = super::standard::formatter::error_field(error, name, descriptor)
        {
            let access = if error == crate::wasm::archive_runtime::formatter::Error::ArgumentIndex {
                0
            } else {
                crate::java::classfile::PUBLIC
            };
            return Some(BuiltinMethod::FormatErrorField { field, access });
        }
        if let Self::Reference(class) = self {
            return super::references::Method::find(class, name, descriptor)
                .map(BuiltinMethod::Reference);
        }
        if let Self::Calendar(class) = self {
            return super::calendar::Method::find(class, name, descriptor)
                .map(|method| BuiltinMethod::Calendar(class, method));
        }
        if let Some(bridge) = super::class_file::bridges::find(self, name, descriptor) {
            return Some(BuiltinMethod::ClassFileApi(
                super::class_file::Method::Bridge(bridge),
            ));
        }
        if let Self::ClassFileApi(class) = self
            && let Some(method) = super::class_file::Method::find(class, name, descriptor)
        {
            return Some(BuiltinMethod::ClassFileApi(method));
        }
        if let Self::LegacyTimeZone(class) = self
            && let Some(method) =
                super::legacy_time_zone::Method::operation(class, name, descriptor)
        {
            return Some(BuiltinMethod::LegacyTimeZone(method));
        }
        if let Self::LocalDate(class) = self
            && let Some(method) = super::local_date::Method::find(class, name, descriptor)
        {
            return Some(BuiltinMethod::LocalDate(class, method));
        }
        if let Self::ZonedDateTime(class) = self
            && let Some(method) = super::zoned_date_time::Method::find(class, name, descriptor)
        {
            return Some(BuiltinMethod::ZonedDateTime(class, method));
        }
        if let Self::SecurityDomain(class) = self {
            return super::security_domain::Method::find(class, name, descriptor)
                .map(BuiltinMethod::SecurityDomain);
        }
        if let Self::Text(class) = self {
            return super::text::Method::find(class, name, descriptor).map(BuiltinMethod::Text);
        }
        if self == Self::LoggingLevel {
            return super::logging::Method::find(name, descriptor).map(BuiltinMethod::LoggingLevel);
        }
        if let Self::Logging(class) = self {
            return super::logging::jul::Operation::find(class, name, descriptor)
                .map(BuiltinMethod::Logging);
        }
        if let Self::SystemLogging(class) = self {
            return super::logging::system::Method::operation(class, name, descriptor)
                .map(BuiltinMethod::SystemLogging);
        }
        if let Self::Formatter(class) = self
            && class != super::formatter::Class::Closed
        {
            return super::formatter::Method::operation(class, name, descriptor)
                .map(BuiltinMethod::Formatter);
        }
        if let Self::CommandLine(class) = self {
            return super::command_line::Method::find(class, name, descriptor)
                .map(BuiltinMethod::CommandLine);
        }
        if let Self::IoException(class) = self {
            if class == io::Class::CoderMalfunction && name == "<init>" {
                return ThrowableMethod::find(self, name, descriptor).map(BuiltinMethod::Throwable);
            }
            return io::Method::find(class, name, descriptor).map(BuiltinMethod::IoException);
        }
        if self == Self::AccessibleObject && name == "<init>" && descriptor == "()V" {
            return Some(BuiltinMethod::ProtectedConstructor);
        }
        if super::reflection::member::abstract_declaration(self, name, descriptor) {
            return Some(BuiltinMethod::Abstract);
        }
        if descriptor == "()Ljava/lang/String;" {
            match (self, name) {
                (Self::Method, "toString" | "toGenericString") => {
                    return Some(BuiltinMethod::MethodText {
                        generic: name == "toGenericString",
                        constructor: false,
                    });
                }
                (Self::ReflectConstructor, "toString" | "toGenericString") => {
                    return Some(BuiltinMethod::MethodText {
                        generic: name == "toGenericString",
                        constructor: true,
                    });
                }
                (Self::Field, "toString" | "toGenericString") => {
                    return Some(BuiltinMethod::FieldText(name == "toGenericString"));
                }
                (Self::Executable, "toGenericString") => return Some(BuiltinMethod::Abstract),
                _ => {}
            }
        }
        if self == Self::Method && name == "isDefault" && descriptor == "()Z" {
            return Some(BuiltinMethod::MethodDefault);
        }
        if self == Self::Object && name == "finalize" && descriptor == "()V" {
            return Some(BuiltinMethod::ObjectFinalize);
        }
        if let Some(method) = Operation::find(self, name, descriptor) {
            return Some(BuiltinMethod::Reflection(method));
        }
        if self == Self::Proxy {
            return super::proxy::Method::find(name, descriptor).map(BuiltinMethod::Proxy);
        }
        if self == Self::Thread
            && let Some(method) = super::threads::Method::find(name, descriptor)
        {
            return Some(BuiltinMethod::Thread(method));
        }
        if self == Self::ThreadState
            && let Some(method) = super::threads::Method::find_state(name, descriptor)
        {
            return Some(BuiltinMethod::Thread(method));
        }
        if self == Self::ThreadGroup
            && let Some(method) = super::threads::group::Method::find(name, descriptor)
        {
            return Some(BuiltinMethod::ThreadGroup(method));
        }
        if let Self::ThreadLocal(class) = self {
            return super::threads::local::Method::operation(class, name, descriptor)
                .map(BuiltinMethod::ThreadLocal);
        }
        if let Self::ThreadBuilder(class) = self {
            return super::threads::builder::Method::find(class, name, descriptor)
                .map(BuiltinMethod::ThreadBuilder);
        }
        if let Some(method) = LoaderMethod::find(self, name, descriptor) {
            return Some(BuiltinMethod::Loader(method));
        }
        if let Self::NioPath(class) = self
            && let Some(method) = path::Method::find(class, name, descriptor)
        {
            return Some(BuiltinMethod::NioPath(method));
        }
        if let Self::Naming(class) = self {
            return naming::Method::operation(class, name, descriptor)
                .map(|method| BuiltinMethod::Naming(class, method));
        }
        if let Self::Unsupported(class) = self {
            return unsupported::Method::find(class, name, descriptor).map(BuiltinMethod::Unsupported);
        }
        if let Self::Prefs(class) = self {
            return prefs::Method::find(class, name, descriptor).map(BuiltinMethod::Prefs);
        }
        if let Self::Beans(class) = self {
            return beans::Method::find(class, name, descriptor).map(BuiltinMethod::Beans);
        }
        if let Self::Sql(class) = self {
            return sql::Method::find(class, name, descriptor).map(BuiltinMethod::Sql);
        }
        if let Some(found) = self.standard_method(name, descriptor) {
            return found;
        }
        if let Self::Rest(class) = self {
            return class.find(name, descriptor).map(BuiltinMethod::Rest);
        }
        if let Self::WebSocket(class) = self {
            return super::websocket::Method::find(class, name, descriptor).map(BuiltinMethod::WebSocket);
        }
        if let Self::WebSocketServer(class) = self {
            return super::websocket_server::Method::find(class, name, descriptor).map(BuiltinMethod::WebSocketServer);
        }
        if let Self::Jaxb(class) = self {
            return super::jaxb::Method::find(class, name, descriptor).map(BuiltinMethod::Jaxb);
        }
        if let Self::BeanValidation(class) = self {
            return super::bean_validation::Method::find(class, name, descriptor)
                .map(BuiltinMethod::BeanValidation)
                .or_else(|| ThrowableMethod::find(self, name, descriptor).map(BuiltinMethod::Throwable));
        }
        if let Self::Foreign(class) = self {
            return foreign::Method::find(class, name, descriptor).map(BuiltinMethod::Foreign);
        }
        if let Self::Desktop(class) = self
            && let Some(method) = desktop::Method::find(class, name, descriptor)
        {
            return Some(BuiltinMethod::Desktop(method));
        }
        if let Self::ZipReader(class) = self
            && let Some(method) = super::zip_reader::Method::find(class, name, descriptor)
        {
            return Some(BuiltinMethod::ZipReader(method));
        }
        if let Some(method) = ThrowableMethod::find(self, name, descriptor) {
            return Some(BuiltinMethod::Throwable(method));
        }
        match self {
            Self::Collections(class) => {
                return collections::Method::find(class, name, descriptor)
                    .map(BuiltinMethod::Collections);
            }
            Self::Streams(class) => {
                return streams::Method::find(class, name, descriptor).map(BuiltinMethod::Streams);
            }
            Self::Compiler(class) => {
                return compiler::Method::find(class, name, descriptor)
                    .map(|method| BuiltinMethod::Compiler(class, method));
            }
            Self::Annotation(class) => {
                return annotation::Method::find(class, name, descriptor)
                    .map(|method| BuiltinMethod::Annotation(class, method));
            }
            Self::Generic(class) => {
                return generic::Method::find(class, name, descriptor)
                    .map(|method| BuiltinMethod::Generic(class, method));
            }
            Self::Services(class) => {
                return services::Method::find(class, name, descriptor)
                    .map(BuiltinMethod::Services);
            }
            Self::Http(class) => {
                return http::Method::find(class, name, descriptor).map(BuiltinMethod::Http);
            }
            Self::Concurrent(class) => {
                return concurrent::Method::find(class, name, descriptor)
                    .map(BuiltinMethod::Concurrent);
            }
            Self::Servlet(class) => {
                if class == servlet::Class::DefaultServlet
                    && let Some(method) = super::form_url::Method::jstl(name, descriptor)
                {
                    return Some(BuiltinMethod::FormUrl(method));
                }
                return servlet::Method::find(class, name, descriptor).map(BuiltinMethod::Servlet);
            }
            Self::Nio(class) => {
                return nio::Method::find(class, name, descriptor)
                    .map(|method| BuiltinMethod::Nio(class, method));
            }
            Self::File => {
                return super::filesystem::Method::find(name, descriptor).map(BuiltinMethod::File);
            }
            Self::Base64(class) => {
                return base64::Method::operation(class, name, descriptor)
                    .map(|method| BuiltinMethod::Base64(class, method));
            }
            Self::Crypto(class) => {
                return super::crypto::Method::find(class, name, descriptor)
                    .map(|method| BuiltinMethod::Crypto(class, method));
            }
            Self::Document(class) => {
                return super::documents::Method::find(class, name, descriptor)
                    .map(|method| BuiltinMethod::Document(class, method));
            }
            Self::Writer(class) => {
                return super::writers::Method::find(class, name, descriptor)
                    .map(BuiltinMethod::Writer);
            }
            Self::Sam(sam) => {
                if sam == super::sam::INVOCATION_HANDLER
                    && super::proxy::defaults::matches(name, descriptor)
                {
                    return Some(BuiltinMethod::InvokeProxyDefault);
                }
                if sam == super::sam::FUNCTION
                    && name == "identity"
                    && descriptor == super::sam::FUNCTION_FACTORY
                {
                    return Some(BuiltinMethod::FunctionIdentity);
                }
                if sam == super::sam::FUNCTION
                    && matches!(name, "andThen" | "compose")
                    && descriptor == super::sam::FUNCTION_CHAIN
                {
                    return Some(BuiltinMethod::FunctionChain(name == "compose"));
                }
                if sam == super::sam::COMPARATOR && name == "equals" && descriptor == "(Ljava/lang/Object;)Z" {
                    return Some(BuiltinMethod::Abstract);
                }
                if sam == super::sam::COMPARATOR
                    && let Some(method) = language::Method::find(self, name, descriptor)
                {
                    return Some(BuiltinMethod::Language(method));
                }
                if let Some(method) = language::functional::Method::find(self, name, descriptor) {
                    return Some(BuiltinMethod::Language(language::Method::Functional(
                        method,
                    )));
                }
                if let Some(method) = language::predicate::Method::find(self, name, descriptor) {
                    return Some(BuiltinMethod::Language(language::Method::Predicate(method)));
                }
                return sam
                    .declares(name, descriptor)
                    .then_some(BuiltinMethod::Abstract);
            }
            Self::Objects => {
                return (name == "requireNonNull"
                    && descriptor == "(Ljava/lang/Object;)Ljava/lang/Object;")
                    .then_some(BuiltinMethod::RequireNonNull)
                    .or_else(|| {
                        language::Method::find(self, name, descriptor).map(BuiltinMethod::Language)
                    });
            }
            Self::Language(language::Class::CharSequence) => {
                return language::Method::find(self, name, descriptor)
                    .map(BuiltinMethod::Language)
                    .or_else(|| {
                        language::CHAR_SEQUENCE_METHODS
                            .contains(&(name, descriptor))
                            .then_some(BuiltinMethod::Abstract)
                    });
            }
            Self::Language(_) => {
                return language::Method::find(self, name, descriptor).map(BuiltinMethod::Language);
            }
            Self::Enum => {
                return match (name, descriptor) {
                    ("<init>", "(Ljava/lang/String;I)V") => Some(BuiltinMethod::EnumConstructor),
                    ("clone", "()Ljava/lang/Object;") => Some(BuiltinMethod::EnumClone),
                    ("equals", "(Ljava/lang/Object;)Z") => Some(BuiltinMethod::EnumEquals),
                    ("hashCode", "()I") => Some(BuiltinMethod::EnumHash),
                    ("finalize", "()V") => Some(BuiltinMethod::EnumFinalize),
                    ("name", "()Ljava/lang/String;") => Some(BuiltinMethod::EnumName),
                    ("describeConstable", "()Ljava/util/Optional;") => Some(BuiltinMethod::Language(language::Method::EnumDescriptor)),
                    ("toString", "()Ljava/lang/String;") => Some(BuiltinMethod::EnumToString),
                    ("ordinal", "()I") => Some(BuiltinMethod::EnumOrdinal),
                    ("getDeclaringClass", "()Ljava/lang/Class;") => Some(BuiltinMethod::EnumClass),
                    ("compareTo", "(Ljava/lang/Enum;)I") => Some(BuiltinMethod::EnumCompare(false)),
                    ("compareTo", "(Ljava/lang/Object;)I") => {
                        Some(BuiltinMethod::EnumCompare(true))
                    }
                    ("valueOf", "(Ljava/lang/Class;Ljava/lang/String;)Ljava/lang/Enum;") => {
                        Some(BuiltinMethod::EnumValueOf)
                    }
                    _ => None,
                };
            }
            Self::Record => {
                return match (name, descriptor) {
                    ("<init>", "()V") => Some(BuiltinMethod::ProtectedConstructor),
                    ("equals", "(Ljava/lang/Object;)Z")
                    | ("hashCode", "()I")
                    | ("toString", "()Ljava/lang/String;") => Some(BuiltinMethod::Abstract),
                    _ => None,
                };
            }
            Self::Wrapper(_) => {
                return boxing::Method::find(self, name, descriptor)
                    .map(BuiltinMethod::Boxing)
                    .or_else(|| {
                        language::Method::find(self, name, descriptor).map(BuiltinMethod::Language)
                    });
            }
            Self::Number if name != "<init>" => {
                return boxing::Method::find(self, name, descriptor).map(BuiltinMethod::Boxing);
            }
            Self::StackTraceElement => {
                return super::stack_trace::Element::find(name, descriptor)
                    .map(BuiltinMethod::StackTraceElement);
            }
            Self::String => return StringMethod::find(name, descriptor).map(BuiltinMethod::String),
            Self::Url => return UrlMethod::find(name, descriptor).map(BuiltinMethod::Url),
            Self::UrlStreamHandler => {
                return UrlMethod::handler_find(name, descriptor).map(BuiltinMethod::Url);
            }
            Self::UrlStreamHandlerFactory => {
                return UrlMethod::factory_signatures()
                    .contains(&(name, descriptor))
                    .then_some(BuiltinMethod::Abstract);
            }
            Self::UrlDecoder | Self::UrlEncoder => {
                return super::form_url::Method::find(self == Self::UrlEncoder, name, descriptor)
                    .map(BuiltinMethod::FormUrl);
            }
            Self::FileNameMap
            | Self::DefaultFileNameMap
            | Self::ContentHandler
            | Self::ContentHandlerFactory
            | Self::UrlConnection
            | Self::ArchiveUrlConnection
            | Self::JarUrlConnection
            | Self::ArchiveJarUrlConnection
            | Self::HttpUrlConnection
            | Self::LiveHttpUrlConnection
            | Self::LiveHttpsUrlConnection
            | Self::FileUrlConnection
            | Self::HttpUrlRequestOutputStream
            | Self::HttpRetryException => {
                return UrlMethod::connection(self, name, descriptor).map(BuiltinMethod::Url);
            }
            Self::StringBuilder => {
                return builder::Method::find(name, descriptor).map(BuiltinMethod::StringBuilder);
            }
            Self::StringBuffer => {
                return builder::Method::buffer_find(name, descriptor)
                    .map(BuiltinMethod::StringBuffer);
            }
            Self::AbstractStringBuilder => return None,
            Self::PrintStream => {
                return super::print_stream::Method::find(name, descriptor)
                    .map(BuiltinMethod::Print);
            }
            Self::StandardIo => {
                return super::standard_io::Method::find(name, descriptor)
                    .map(BuiltinMethod::StandardIo);
            }
            Self::DecodedInput => {
                return (name == "read" && descriptor == "()I")
                    .then_some(BuiltinMethod::DecodedInputRead);
            }
            Self::System => {
                if let Some(method) = super::logging::system::Method::factory(name, descriptor) {
                    return Some(BuiltinMethod::SystemLogging(method));
                }
                if let Some(method) = language::Method::find(self, name, descriptor) {
                    return Some(BuiltinMethod::Language(method));
                }
                return match (name, descriptor) {
                    ("setIn", "(Ljava/io/InputStream;)V") => Some(BuiltinMethod::SetStandardInput),
                    ("setOut", "(Ljava/io/PrintStream;)V") => {
                        Some(BuiltinMethod::SetStandardOutput(false))
                    }
                    ("setErr", "(Ljava/io/PrintStream;)V") => {
                        Some(BuiltinMethod::SetStandardOutput(true))
                    }
                    ("exit", "(I)V") => Some(BuiltinMethod::Exit),
                    ("currentTimeMillis", "()J") => Some(BuiltinMethod::Clock(false)),
                    ("nanoTime", "()J") => Some(BuiltinMethod::Clock(true)),
                    ("arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V") => Some(BuiltinMethod::SystemArrayCopy),
                    ("identityHashCode", "(Ljava/lang/Object;)I") => {
                        Some(BuiltinMethod::IdentityHash)
                    }
                    _ => None,
                };
            }
            Self::Cloneable | Self::Serializable | Self::ReflectMember => return None,
            Self::Class => {
                return (name == "getEnumConstants" && descriptor == "()[Ljava/lang/Object;")
                    .then_some(BuiltinMethod::EnumConstants);
            }
            Self::ClassLoader
            | Self::SecureClassLoader
            | Self::UrlClassLoader
            | Self::FactoryUrlClassLoader
            | Self::UrlLoaderResources
            | Self::ArchiveClassLoader
            | Self::LayerClassLoader
            | Self::BootClassLoader
            | Self::BootJarUrlClassLoader
            | Self::Thread
            | Self::AccessibleObject
            | Self::Executable
            | Self::Method
            | Self::ReflectConstructor
            | Self::ReflectParameter
            | Self::Field
            | Self::RecordComponent => {
                return None;
            }
            Self::InputStream if name == "<init>" && descriptor == "()V" => {
                return Some(BuiltinMethod::Constructor);
            }
            Self::InputStream
                if name == "nullInputStream" && descriptor == "()Ljava/io/InputStream;" =>
            {
                return Some(BuiltinMethod::Stream(self, StreamMethod::NullFactory));
            }
            Self::NullInputStream => {
                return StreamMethod::find(name, descriptor)
                    .filter(|method| {
                        !matches!(
                            method,
                            StreamMethod::ReadArray
                                | StreamMethod::Mark
                                | StreamMethod::MarkSupported
                                | StreamMethod::Reset
                        )
                    })
                    .map(|method| BuiltinMethod::Stream(self, method));
            }
            Self::InputStream | Self::ArchiveInputStream => {
                return StreamMethod::find(name, descriptor)
                    .map(|method| BuiltinMethod::Stream(self, method));
            }
            Self::ByteArrayInputStream => {
                return StreamMethod::byte_array(name, descriptor)
                    .map(|method| BuiltinMethod::Stream(self, method));
            }
            Self::WasiInputStream => {
                return super::resource::buffered::native_method(name, descriptor)
                    .map(|method| BuiltinMethod::Stream(self, method));
            }
            Self::BufferedInputStream => {
                return super::resource::buffered::Method::find(name, descriptor)
                    .map(BuiltinMethod::BufferedInput);
            }
            Self::OutputStream | Self::NullOutputStream => {
                if self == Self::OutputStream && name == "<init>" && descriptor == "()V" {
                    return Some(BuiltinMethod::Constructor);
                }
                return servlet::output::Method::standard(self, name, descriptor)
                    .map(BuiltinMethod::OutputStream);
            }
            Self::Closeable | Self::AutoCloseable => {
                return (name == "close" && descriptor == "()V")
                    .then_some(BuiltinMethod::Stream(self, StreamMethod::Close));
            }
            Self::Flushable => {
                return (name == "flush" && descriptor == "()V").then_some(BuiltinMethod::Abstract);
            }
            _ => {}
        }
        if self == Self::Object
            && let Some(method) = super::threads::scheduler::ObjectMonitor::find(name, descriptor)
        {
            return Some(BuiltinMethod::ObjectMonitor(method));
        }
        match (name, descriptor) {
            ("<init>", "()V") => Some(BuiltinMethod::Constructor),
            ("equals", "(Ljava/lang/Object;)Z") if self == Self::Object => {
                Some(BuiltinMethod::Equals)
            }
            ("hashCode", "()I") if self == Self::Object => Some(BuiltinMethod::ObjectHash),
            ("clone", "()Ljava/lang/Object;") if self == Self::Object => {
                Some(BuiltinMethod::ObjectClone)
            }
            ("toString", "()Ljava/lang/String;") if self == Self::Object => {
                Some(BuiltinMethod::ObjectToString)
            }
            ("getClass", "()Ljava/lang/Class;") if self == Self::Object => {
                Some(BuiltinMethod::ObjectClass)
            }
            _ => None,
        }
    }

    pub fn is_marker(self) -> bool {
        matches!(self, Self::Cloneable | Self::Serializable)
    }

    pub fn is_interface(self) -> bool {
        if let Some(is_interface) = self.standard_is_interface() {
            return is_interface;
        }
        matches!(self, Self::Process(super::process::Class::Handle | super::process::Class::Info))
            || self.is_marker()
            || matches!(self,Self::Serialization(class) if class.access() & crate::java::classfile::INTERFACE != 0)
            || matches!(
                self,
                Self::Formatter(super::formatter::Class::Formattable)
                    | Self::Closeable
                    | Self::Flushable
                    | Self::AutoCloseable
                    | Self::ReflectMember
                    | Self::Language(language::Class::MethodHandleInfo)
                    | Self::UrlStreamHandlerFactory
                    | Self::FileNameMap
                    | Self::ContentHandlerFactory
                    | Self::Sam(_)
                    | Self::Language(
                        language::Class::CharSequence
                            | language::Class::StackFrame
                            | language::Class::Template
                            | language::Class::TemplateProcessor
                            | language::Class::TemplateLinkage
                            | language::Class::ModuleFinder
                            | language::Class::ModuleReader
                            | language::Class::Instrumentation
                            | language::Class::ClassFileTransformer
                    )
                    | Self::Nio(nio::Class::Readable)
                    | Self::ZipReader(
                        super::zip_reader::Class::Checksum | super::zip_reader::Class::Constants
                    )
            )
            || matches!(self, Self::Collections(class) if class.is_interface())
            || matches!(self, Self::Rest(class) if class.access() & crate::java::classfile::INTERFACE != 0)
            || matches!(self, Self::WebSocket(class) if class.access() & crate::java::classfile::INTERFACE != 0)
            || matches!(self, Self::WebSocketServer(class) if class.access() & crate::java::classfile::INTERFACE != 0)
            || matches!(self, Self::Jaxb(class) if class.access() & crate::java::classfile::INTERFACE != 0)
            || matches!(self, Self::BeanValidation(class) if class.access() & crate::java::classfile::INTERFACE != 0)
            || matches!(self, Self::Foreign(class) if class.access() & crate::java::classfile::INTERFACE != 0)
            || matches!(self, Self::Desktop(class) if class.is_interface())
            || matches!(self, Self::ThreadBuilder(class) if class.is_interface())
            || matches!(self, Self::SecurityDomain(class)
                if class.access() & crate::java::classfile::INTERFACE != 0)
            || matches!(self, Self::Language(language::Class::Management(class))
                if class.flags() & crate::java::classfile::INTERFACE != 0)
            || matches!(
                self,
                Self::LocalDate(super::local_date::Class::Chrono | super::local_date::Class::Era)
            )
            || self == Self::ChronoLocalDateTime
            || matches!(
                self,
                Self::ZonedDateTime(
                    super::zoned_date_time::Class::Chrono
                        | super::zoned_date_time::Class::Chronology
                        | super::zoned_date_time::Class::InstantSource
                )
            )
            || matches!(self, Self::Temporal(_))
            || matches!(self, Self::Annotation(class) if class.is_interface())
            || matches!(self, Self::Generic(class) if class.is_interface())
            || matches!(self, Self::Compiler(class) if class.access() & crate::java::classfile::INTERFACE != 0)
            || matches!(self, Self::ClassFileApi(class) if class.access() & crate::java::classfile::INTERFACE != 0)
            || matches!(self, Self::Services(services::Class::ProviderInterface))
            || matches!(self, Self::Sql(sql::Class::Contract(_)))
            || matches!(self, Self::Streams(class) if class.is_interface())
            || matches!(self, Self::Logging(super::logging::jul::Class::Filter | super::logging::jul::Class::LoggingMXBean))
            || matches!(
                self,
                Self::SystemLogging(super::logging::system::Class::Logger)
            )
            || matches!(self, Self::Naming(class) if class.access() & crate::java::classfile::INTERFACE != 0)
            || matches!(self, Self::Unsupported(class) if class.access() & crate::java::classfile::INTERFACE != 0)
            || matches!(self, Self::Prefs(class) if class.access() & crate::java::classfile::INTERFACE != 0)
            || matches!(self, Self::Beans(class) if class.access() & crate::java::classfile::INTERFACE != 0)
            || matches!(self, Self::Http(class) if class.access() & crate::java::classfile::INTERFACE != 0)
            || matches!(self, Self::Concurrent(class) if class.access() & crate::java::classfile::INTERFACE != 0)
            || matches!(self, Self::Reference(class) if class.access() & crate::java::classfile::INTERFACE != 0)
            || matches!(self, Self::Servlet(class) if class.access() & crate::java::classfile::INTERFACE != 0)
            || matches!(self, Self::Crypto(class) if class.access() & crate::java::classfile::INTERFACE != 0)
            || matches!(self, Self::Document(class) if class.access() & crate::java::classfile::INTERFACE != 0)
            || matches!(self, Self::Writer(super::writers::Class::Appendable))
            || matches!(
                self,
                Self::Text(super::text::Class::ToolProvider | super::text::Class::CharacterIterator | super::text::Class::AttributedIterator | super::text::Class::MatchResult)
            )
            || matches!(self, Self::NioPath(class)
                if class.access() & crate::java::classfile::INTERFACE != 0)
    }
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(super) enum DefinitionError {
    Format,
    Version,
    Access,
    WrongName,
    Circular,
    Incompatible,
    Verify,
}

impl DefinitionError {
    pub fn builtin(self) -> Builtin {
        match self {
            Self::Version => Builtin::UnsupportedClassVersionError,
            Self::Format => Builtin::ClassFormatError,
            Self::Access => Builtin::IllegalAccessError,
            Self::WrongName => Builtin::NoClassDefFoundError,
            Self::Circular => Builtin::ClassCircularityError,
            Self::Incompatible => Builtin::IncompatibleClassChangeError,
            Self::Verify => Builtin::VerifyError,
        }
    }
}

/// Definitions still waiting for a supertype, grouped by defining loader.
/// Delegation can only go from a Boot application to its parent.
#[derive(Clone, Copy, Default, Eq, Hash, PartialEq)]
pub(super) struct DefinitionTrace {
    /// defineClass failed directly, without a ClassNotFoundException cause.
    pub direct: Option<DefinitionError>,
    pub application: u32,
    pub system: u32,
}

/// A resolution error known from the closed archive classpath.
pub(super) struct LinkageFailure {
    pub class: Builtin,
    pub message: Option<String>,
    pub loader_owner: Option<u32>,
    pub definitions: DefinitionTrace,
    detail: String,
}

impl LinkageFailure {
    pub fn new(class: Builtin, detail: fmt::Arguments<'_>) -> Self {
        Self {
            class,
            message: None,
            loader_owner: None,
            definitions: DefinitionTrace::default(),
            detail: detail.to_string(),
        }
    }

    pub fn with_message(class: Builtin, detail: fmt::Arguments<'_>) -> Self {
        let mut failure = Self::new(class, detail);
        failure.message = Some(failure.detail.clone());
        failure
    }

    pub fn definition(kind: DefinitionError, detail: fmt::Arguments<'_>) -> Self {
        let mut failure = Self::with_message(kind.builtin(), detail);
        failure.definitions.direct = Some(kind);
        failure
    }

    pub fn missing_class(name: &str) -> Self {
        Self {
            class: Builtin::NoClassDefFoundError,
            message: Some(name.to_owned()),
            loader_owner: None,
            definitions: DefinitionTrace::default(),
            detail: format!("class {name} is absent from this archive's classpath"),
        }
    }
}

impl fmt::Display for LinkageFailure {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(output, "{}: {}", self.class.name(), self.detail)
    }
}

impl fmt::Debug for LinkageFailure {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, output)
    }
}

impl std::error::Error for LinkageFailure {}

pub(super) enum BuiltinMethod {
    SetStandardInput,
    SetStandardOutput(bool),
    StandardIo(super::standard_io::Method),
    DecodedInputRead,
    BufferedInput(super::resource::buffered::Method),
    FunctionIdentity,
    FunctionChain(bool),
    Annotation(annotation::Class, annotation::Method),
    Generic(generic::Class, generic::Method),
    Compiler(compiler::Class, compiler::Method),
    ClassFileApi(super::class_file::Method),
    CommandLine(super::command_line::Method),
    IoException(io::Method),
    LoggingLevel(super::logging::Method),
    Logging(super::logging::jul::Operation),
    SystemLogging(super::logging::system::Method),
    Reference(super::references::Method),
    Text(super::text::Method),
    SecurityDomain(super::security_domain::Method),
    Calendar(super::calendar::Class, super::calendar::Method),
    LegacyTimeZone(super::legacy_time_zone::Method),
    Streams(streams::Method),
    File(super::filesystem::Method),
    NioPath(path::Method),
    Abstract,
    RequireNonNull,
    Constructor,
    ProtectedConstructor,
    Throwable(ThrowableMethod),
    StackTraceElement(super::stack_trace::Element),
    Equals,
    ObjectHash,
    ObjectClone,
    ObjectFinalize,
    ObjectMonitor(super::threads::scheduler::ObjectMonitor),
    IdentityHash,
    ObjectClass,
    ObjectToString,
    ReflectArray(super::arrays::reflect::Method),
    Boxing(boxing::Method),
    Language(language::Method),
    EnumConstructor,
    EnumClone,
    EnumEquals,
    EnumHash,
    EnumFinalize,
    SystemArrayCopy,
    EnumName,
    EnumToString,
    EnumOrdinal,
    EnumClass,
    EnumConstants,
    EnumCompare(bool),
    EnumValueOf,
    Reflection(Operation),
    Proxy(super::proxy::Method),
    InvokeProxyDefault,
    MethodText {
        generic: bool,
        constructor: bool,
    },
    FieldText(bool),
    MethodDefault,
    String(StringMethod),
    FormatErrorField { field: u32, access: u16 },
    StringBuilder(builder::Method),
    StringBuffer(builder::Method),
    StringJoiner(super::joiner::Method),
    Date(super::date::Method),
    LocalDate(super::local_date::Class, super::local_date::Method),
    LocalTime(super::local_time::Method),
    LocalDateTime(super::local_date_time::Method),
    Chrono(Builtin, super::chrono::Method),
    LocalChrono(Builtin, super::chrono::local::Method),
    TemporalAdjuster(Builtin, super::chrono::adjusters::Method),
    TemporalDefault(super::temporal::DefaultMethod),
    WeekFields(super::chrono::week_fields::Method),
    ComputedWeekField(super::chrono::week_field::Method),
    JulianField(super::chrono::julian::Method),
    IsoField(super::chrono::iso_field::Method),
    IsoDateUnit(super::chrono::week_unit::Method),
    ZonedDateTime(
        super::zoned_date_time::Class,
        super::zoned_date_time::Method,
    ),
    Instant(super::instant::Method),
    Period(super::period::Method),
    DateTimeParse(super::temporal::ParseMethod),
    Collections(collections::Method),
    Services(services::Method),
    Http(http::Method),
    Concurrent(concurrent::Method),
    Servlet(servlet::Method),
    Nio(nio::Class, nio::Method),
    Document(super::documents::Class, super::documents::Method),
    Writer(super::writers::Method),
    Base64(base64::Class, base64::Method),
    Naming(naming::Class, naming::Method),
    Unsupported(unsupported::Method),
    Prefs(prefs::Method),
    Beans(beans::Method),
    Sql(sql::Method),
    Jgss(super::jgss::Method),
    Catalog(super::catalog::Method),
    Datatype(super::datatype::Method),
    Xpath(super::xpath::Method),
    Auth(super::auth::Method),
    Login(super::login::Method),
    Sasl(super::sasl::Method),
    Kerberos(super::kerberos::Method),
    LegacyCert(super::legacycert::Method),
    RowMeta(super::rowmeta::Method),
    RowBase(super::rowbase::Method),
    RowSerial(super::rowserial::Method),
    RowSet(super::rowset::Method),
    Script(super::script::Method),
    Renderable(super::renderable::Method),
    BeanContext(super::beancontext::Method),
    Opcodes(super::opcodes::Method),
    Instruction(super::instruction::Method),
    MemberEntry(super::memberentry::Method),
    Rest(super::rest::Method),
    ImageSpi(super::imagespi::Method),
    ImageMeta(super::imagemeta::Method),
    ImageStream(super::imagestream::Method),
    Accessibility(super::accessibility::Method),
    WebSocket(super::websocket::Method),
    WebSocketServer(super::websocket_server::Method),
    CdiEvent(super::cdievent::Method),
    Transaction(super::transaction::Method),
    CdiLiteral(super::cdiliteral::Method),
    CdiSpi(super::cdi::spi::Method),
    Cdi(super::cdi::Method),
    Jaxb(super::jaxb::Method),
    BeanValidation(super::bean_validation::Method),
    JndiName(super::jndiname::Method),
    JndiDir(super::jndidir::Method),
    Jndi(super::jndi::Method),
    JndiEvent(super::jndievent::Method),
    JndiLdap(super::jndildap::Method),
    PrintService(super::printservice::Method),
    PrintDoc(super::printdoc::Method),
    PrintAttr(super::printattr::Method),
    AwtDesktop(super::awtdesktop::Method),
    AwtPrint(super::awtprint::Method),
    SoundClip(super::soundclip::Method),
    Sampled(super::sampled::Method),
    Midi(super::midi::Method),
    Foreign(foreign::Method),
    Desktop(desktop::Method),
    ZipReader(super::zip_reader::Method),
    Crypto(super::crypto::Class, super::crypto::Method),
    Print(super::print_stream::Method),
    Formatter(super::formatter::Method),
    Clock(bool),
    Exit,
    Loader(LoaderMethod),
    Thread(super::threads::Method),
    ThreadGroup(super::threads::group::Method),
    ThreadBuilder(super::threads::builder::Method),
    ThreadLocal(super::threads::local::Method),
    Url(UrlMethod),
    FormUrl(super::form_url::Method),
    Stream(Builtin, StreamMethod),
    FilterInput(super::resource::filter::Method),
    FilteredOutput(super::resource::output::Method),
    DataInput(super::resource::data_input::Method),
    DataOutput(super::resource::data_output::Method),
    ObjectInput(super::resource::object_input::Method),
    ObjectOutput(super::resource::object_output::Method),
    Process(super::process::Method),
    Serialization(super::resource::serialization::Method),
    ObjectBlockInput(super::resource::object_input::block::Method),
    ObjectBlockOutput(super::resource::object_output::block::Method),
    PushbackInput(super::resource::data_input::pushback::Method),
    SequenceInput(super::resource::sequence::Method),
    OutputStream(servlet::output::Method),
}

impl BuiltinMethod {
    pub fn available(&self, release: u16) -> bool {
        // These wrappers used to declare getCause themselves. Newer JDKs
        // inherit the synchronized implementation from Throwable.
        if release >= 17 {
            match self {
                Self::Throwable(method) if method.legacy_cause() => return false,
                Self::SecurityDomain(super::security_domain::Method::PrivilegedException(
                    super::security_domain::privileged::ExceptionMethod::LegacyCause,
                )) => return false,
                _ => {}
            }
        }
        self.since() <= release
            && !matches!(self, Self::Concurrent(method) if !method.available(release))
            && !matches!(self, Self::Unsupported(method) if !method.available(release))
            && !matches!(self, Self::Language(language::Method::Scoped(method)) if method.preview_only() && release >= 25)
    }

    pub fn since(&self) -> u16 {
        if let Some(since) = self.standard_since() {
            return since;
        }
        match self {
            Self::Serialization(super::resource::serialization::Method::Compose(..)
                | super::resource::serialization::Method::GetFactory
                | super::resource::serialization::Method::SetFactory) => 17,
            Self::Throwable(method) => method.since(),
            Self::Process(super::process::Method::Handle(_) | super::process::Method::Pipeline) => 9,
            Self::Process(super::process::Method::DurationWait) => 24,
            Self::Process(super::process::Method::Text(..)) => 17,
            Self::Unsupported(method) => method.since(),
            Self::WebSocket(_) => 8,
            Self::WebSocketServer(_) => 8,
            Self::Jaxb(_) => 8,
            Self::BeanValidation(_) => 17,
            Self::Foreign(_) => 22,
            Self::ObjectInput(
                super::resource::object_input::Method::GetFilter
                | super::resource::object_input::Method::SetFilter,
            ) => 9,
            Self::ClassFileApi(super::class_file::Method::Bridge(_)) => 12,
            Self::ClassFileApi(
                super::class_file::Method::TypedResolution
                | super::class_file::Method::Compose(
                    crate::wasm::archive_runtime::symbol::FACTORY_EMPTY
                    | crate::wasm::archive_runtime::symbol::FACTORY_LIST,
                ),
            ) => 21,
            Self::ClassFileApi(super::class_file::Method::Symbol(
                crate::wasm::archive_runtime::symbol::INTERNAL,
            )) => 20,
            Self::OutputStream(servlet::output::Method::NullFactory) => 11,
            Self::InvokeProxyDefault => 16,
            Self::LegacyTimeZone(super::legacy_time_zone::Method::Available { stream: true, .. }) => 25,
            Self::ZonedDateTime(_, method) => method.since(),
            Self::Instant(method) => method.since(),
            Self::StringBuilder(builder::Method::Repeat(_)) | Self::StringBuffer(builder::Method::Repeat(_)) => 21,
            Self::StringBuilder(builder::Method::Compare(_)) | Self::StringBuffer(builder::Method::Compare(_)) => 11,
            Self::Boxing(method) => method.since(),
            Self::LocalDate(kind, method) => method.since(*kind),
            Self::LocalTime(method) => method.since(),
            Self::Collections(method) => method.since(),
            Self::Annotation(_, method) => method.since(),
            Self::Generic(_, method) => method.since(),
            Self::Compiler(_, method) => method.since(),
            Self::Streams(method) => method.since(),
            Self::Services(method) => method.since(),
            Self::Concurrent(method) => method.since(),
            Self::StackTraceElement(method) => method.since(),
            Self::Loader(method) => method.since(),
            Self::PushbackInput(method) => method.since(),
            Self::BufferedInput(method) => method.since(),
            Self::SequenceInput(method) => method.since(),
            Self::Thread(method) => method.since(),
            Self::ThreadBuilder(_) => 21,
            Self::Nio(_, method) => method.since(),
            Self::FormUrl(method) => method.since(),
            Self::Url(UrlMethod::FromUri) => 20,
            Self::Url(UrlMethod::Connection(method)) => method.since(),
            Self::NioPath(method) => method.since(),
            Self::Http(method) => method.since(),
            Self::Crypto(_, method) => method.since(),
            Self::IoException(method) => method.since(),
            Self::Document(_, method) => method.since(),
            Self::Writer(method) => method.since(),
            Self::Print(method) => method.since(),
            Self::Formatter(method) => method.since(),
            Self::Stream(_, method) => method.since(),
            Self::Language(method) => method.since(),
            Self::Logging(method) => method.since(),
            Self::SystemLogging(_) => 9,
            Self::SecurityDomain(method) => method.since(),
            Self::Reference(method) => method.since(),
            Self::Sql(method) => method.since(),
            Self::ZipReader(method) => method.since(),
            Self::Text(method) => method.since(),
            Self::String(method) => method.since(),
            Self::Reflection(Operation::RecordComponents | Operation::RecordComponent(_)) => 16,
            Self::Reflection(Operation::PermittedSubclasses) => 17,
            Self::Reflection(Operation::MemberAccessFlags(_)) => 20,
            Self::Reflection(Operation::Call(Call::CanAccess) | Operation::TrySetAccessible) => 9,
            Self::Reflection(Operation::Parameter(method)) => method.since(),
            _ => 8,
        }
    }

    pub fn access(&self, release: u16) -> u16 {
        if let Some(access) = self.standard_access() {
            return access;
        }
        use crate::java::classfile::{ABSTRACT, FINAL, PROTECTED, PUBLIC, STATIC, SYNCHRONIZED};
        if matches!(self, Self::InvokeProxyDefault) {
            return PUBLIC | STATIC | crate::java::classfile::VARARGS;
        }
        if let Self::FormatErrorField { access, .. } = self {
            return *access;
        }
        if let Self::Formatter(method) = self {
            return method.access();
        }
        if let Self::Print(method) = self {
            return method.access();
        }
        if let Self::StandardIo(method) = self {
            return method.access();
        }
        if matches!(self, Self::FormUrl(_)) {
            return PUBLIC | STATIC;
        }
        if let Self::Url(UrlMethod::Connection(method)) = self {
            return method.access();
        }
        if let Self::Url(UrlMethod::Handler(method)) = self {
            return method.access();
        }
        if matches!(self, Self::Url(UrlMethod::HashCode)) {
            return PUBLIC | SYNCHRONIZED;
        }
        if matches!(self, Self::Url(UrlMethod::SetHandlerFactory | UrlMethod::FromUri)) {
            return PUBLIC | STATIC;
        }
        if let Self::Url(UrlMethod::JarConnection(method)) = self {
            return method.access();
        }
        if let Self::CommandLine(method) = self {
            return method.access();
        }
        if let Self::LoggingLevel(method) = self {
            return method.access();
        }
        if let Self::Logging(method) = self {
            return method.access();
        }
        if let Self::SystemLogging(method) = self {
            return method.access();
        }
        if let Self::Reference(method) = self {
            return method.access();
        }
        if let Self::Calendar(class, method) = self {
            return method.access(*class);
        }
        if let Self::ClassFileApi(method) = self {
            return method.access();
        }
        if let Self::LegacyTimeZone(method) = self {
            return method.access();
        }
        if let Self::LocalDate(_, method) = self {
            return method.access(release);
        }
        if let Self::LocalTime(method) = self {
            return method.access();
        }
        if let Self::LocalDateTime(method) = self {
            return method.access();
        }
        if let Self::Chrono(_, method) = self {
            return method.access();
        }
        if let Self::LocalChrono(owner, method) = self {
            return method.access(*owner);
        }
        if let Self::TemporalAdjuster(_, method) = self {
            return method.access();
        }
        if let Self::WeekFields(method) = self {
            return method.access();
        }
        if let Self::IsoField(method) = self {
            return method.access();
        }
        if let Self::JulianField(method) = self {
            return method.access();
        }
        if let Self::ComputedWeekField(method) = self {
            return method.access();
        }
        if let Self::IsoDateUnit(method) = self {
            return method.access();
        }
        if let Self::ZonedDateTime(_, method) = self {
            return method.access();
        }
        if let Self::Instant(method) = self {
            return method.access();
        }
        if let Self::Period(method) = self {
            return method.access();
        }
        if let Self::DateTimeParse(method) = self {
            return method.access();
        }
        if let Self::SecurityDomain(method) = self {
            return method.access();
        }
        if let Self::Text(method) = self {
            return method.access();
        }
        if matches!(
            self,
            Self::StringBuilder(builder::Method::AppendBridge(_) | builder::Method::Compare(true))
                | Self::StringBuffer(builder::Method::AppendBridge(_) | builder::Method::Compare(true))
        ) {
            return PUBLIC | crate::java::classfile::BRIDGE | crate::java::classfile::SYNTHETIC;
        }
        if let Self::StringBuffer(method) = self {
            return PUBLIC
                | if method.buffer_synchronized() {
                    crate::java::classfile::SYNCHRONIZED
                } else {
                    0
                };
        }
        if matches!(
            self,
            Self::Abstract | Self::OutputStream(servlet::output::Method::Abstract)
        ) {
            return PUBLIC | ABSTRACT;
        }
        if matches!(
            self,
            Self::FunctionIdentity | Self::OutputStream(servlet::output::Method::NullFactory)
        ) {
            return PUBLIC | STATIC;
        }
        if matches!(self, Self::ObjectClone) {
            return PROTECTED | crate::java::classfile::NATIVE;
        }
        if matches!(
            self,
            Self::EnumConstructor | Self::ProtectedConstructor | Self::ObjectFinalize
        ) {
            return PROTECTED;
        }
        if matches!(self, Self::EnumClone | Self::EnumFinalize) {
            return PROTECTED | FINAL;
        }
        if matches!(self, Self::IdentityHash | Self::SystemArrayCopy) {
            return PUBLIC | STATIC | crate::java::classfile::NATIVE;
        }
        if matches!(
            self,
            Self::EnumEquals | Self::EnumHash | Self::EnumName | Self::EnumOrdinal | Self::EnumClass | Self::EnumCompare(false)
        ) {
            return PUBLIC | FINAL;
        }
        if matches!(self, Self::EnumCompare(true)) {
            return PUBLIC | crate::java::classfile::BRIDGE | crate::java::classfile::SYNTHETIC;
        }
        if matches!(
            self,
            Self::ObjectClass
                | Self::Reflection(Operation::Call(Call::CanAccess) | Operation::TrySetAccessible)
        ) {
            return PUBLIC | FINAL;
        }
        if let Self::Throwable(method) = self {
            return method.access();
        }
        if let Self::ObjectMonitor(method) = self {
            use super::threads::scheduler::ObjectMonitor;
            let native = match method {
                ObjectMonitor::Notify(_) => true,
                ObjectMonitor::Wait(args) => *args == 1 && release <= 17,
            };
            return PUBLIC
                | FINAL
                | if native {
                    crate::java::classfile::NATIVE
                } else {
                    0
                };
        }
        if let Self::Thread(method) = self {
            return method.access();
        }
        if let Self::Proxy(method) = self {
            return method.access();
        }
        if let Self::ThreadGroup(method) = self {
            return method.access();
        }
        if let Self::ThreadBuilder(method) = self {
            return method.flags();
        }
        if let Self::ThreadLocal(method) = self {
            return method.access();
        }
        if let Self::Loader(method) = self {
            return method.access();
        }
        if let Self::Stream(builtin, method) = self {
            return method.access(*builtin);
        }
        if let Self::FilterInput(method) = self {
            return method.access();
        }
        if let Self::FilteredOutput(method) = self {
            return method.access(release);
        }
        if let Self::DataInput(method) = self {
            return method.flags();
        }
        if let Self::DataOutput(method) = self {
            return method.flags();
        }
        if let Self::ObjectInput(method) = self {
            return method.flags();
        }
        if let Self::ObjectOutput(method) = self {
            return method.flags();
        }
        if let Self::Process(method) = self {
            return method.flags();
        }
        if let Self::Serialization(method) = self {
            return method.flags();
        }
        if let Self::IoException(method) = self {
            return method.access();
        }
        if let Self::SequenceInput(method) = self {
            return method.access();
        }
        if let Self::PushbackInput(method) = self {
            return method.flags(release);
        }
        if let Self::Boxing(method) = self {
            return method.access();
        }
        if matches!(self, Self::Reflection(Operation::SetAccessibleArray)) {
            return PUBLIC | STATIC;
        }
        if matches!(self, Self::ReflectArray(_)) {
            return super::arrays::reflect::Method::ACCESS;
        }
        if let Self::Date(method) = self {
            return method.access();
        }
        if let Self::Language(method) = self {
            return method.access(release);
        }
        if let Self::Collections(method) = self {
            return method.access(release);
        }
        if let Self::Compiler(class, method) = self {
            return method.access(*class, release);
        }
        if let Self::Annotation(_, method) = self {
            return method.access();
        }
        if matches!(
            self,
            Self::Reflection(
                Operation::Lookup {
                    kind: super::reflection::Kind::Method | super::reflection::Kind::Constructor,
                    ..
                } | Operation::Call(Call::Invoke | Call::Construct)
            )
        ) {
            return PUBLIC | crate::java::classfile::VARARGS;
        }
        if let Self::Generic(_, method) = self {
            return method.access();
        }
        if let Self::Streams(method) = self {
            return method.access();
        }
        if let Self::Services(method) = self {
            return method.access();
        }
        if let Self::Http(method) = self {
            return method.flags;
        }
        if let Self::Concurrent(method) = self {
            return method.access(release);
        }
        if let Self::Servlet(method) = self {
            return method.flags;
        }
        if let Self::Nio(_, method) = self {
            return method.access();
        }
        if let Self::BufferedInput(method) = self {
            return method.access(release);
        }
        if let Self::File(method) = self {
            return method.access();
        }
        if let Self::NioPath(method) = self {
            return method.access(release);
        }
        if let Self::Base64(_, method) = self {
            return method.access();
        }
        if let Self::Naming(_, method) = self {
            return method.access();
        }
        if let Self::Unsupported(method) = self {
            return method.access();
        }
        if let Self::Prefs(method) = self {
            return method.access();
        }
        if let Self::Beans(method) = self {
            return method.access();
        }
        if let Self::Sql(method) = self {
            return method.access();
        }
        if let Self::Rest(method) = self {
            return method.access();
        }
        if let Self::WebSocket(method) = self {
            return method.access();
        }
        if let Self::WebSocketServer(method) = self {
            return method.access();
        }
        if let Self::Jaxb(method) = self {
            return method.access();
        }
        if let Self::BeanValidation(method) = self {
            return method.access();
        }
        if let Self::Foreign(method) = self {
            return method.access();
        }
        if let Self::Desktop(method) = self {
            return method.access();
        }
        if let Self::ZipReader(method) = self {
            return method.flags();
        }
        if let Self::Crypto(_, method) = self {
            return method.access(release);
        }
        if let Self::Document(_, method) = self {
            return method.access(release);
        }
        if let Self::Writer(method) = self {
            return method.access();
        }
        if let Self::String(method) = self {
            return PUBLIC
                | if method.is_static() { STATIC } else { 0 }
                | if method.is_varargs() {
                    crate::java::classfile::VARARGS
                } else {
                    0
                }
                | if method.is_bridge() {
                    crate::java::classfile::BRIDGE | crate::java::classfile::SYNTHETIC
                } else {
                    0
                };
        }
        PUBLIC
            | if matches!(
                self,
                Self::Exit
                    | Self::SetStandardInput
                    | Self::SetStandardOutput(_)
                    | Self::Clock(_)
                    | Self::RequireNonNull
                    | Self::EnumValueOf
            ) {
                STATIC
            } else {
                0
            }
    }
}

pub(super) const TAG: u32 = 0;
pub(super) const PAYLOAD: ValType = ValType::Ref(RefType::EQREF);
pub(super) const CAUSE_FIELD: u32 = crate::wasm::dynamic_class::THROWABLE_CAUSE;
pub(super) const SUPPRESSED_FIELD: u32 = 1;
pub(super) const DETAIL_FIELD: u32 = crate::wasm::dynamic_class::THROWABLE_DETAIL;
pub(super) const FLAGS_FIELD: u32 = 3;
pub(super) const TRACE_FIELD: u32 = 4;
pub(super) const CAUSE_LOCKED: i32 = 1;
pub(super) const SUPPRESSION_DISABLED: i32 = 2;
pub(super) const TRACE_DISABLED: i32 = 4;
pub(super) const TRACE_CAPTURED: i32 = 8;
pub(super) const IMPLICIT_NPE: i32 = 16;

pub(super) fn implicit_npe(class: u32, detail: W<'static>) -> [W<'static>; 6] {
    [
        W::RefNull(super::link::NULL_REF),
        W::RefNull(super::link::NULL_REF),
        detail,
        W::I32Const(IMPLICIT_NPE),
        W::RefNull(super::link::NULL_REF),
        W::StructNew(class),
    ]
}
const CAUSE_SET_LATER: i32 = 32;
pub(super) const THROWABLE_FIELDS: &[ValType] = &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD];

pub(super) fn suppressed(
    throwable: u32,
    array: u32,
    backing: u32,
    empty: Option<u32>,
    mut code: Vec<W<'static>>,
) -> super::Body {
    let add = empty.is_none();
    let original = if add { 2 } else { 1 };
    let (length, result) = (original + 1, original + 2);
    let heap = HeapType::Concrete(throwable);
    // An exception can carry a suppressed list allocated by another image.
    // Only the fresh copy has this image's concrete Throwable[] type.
    let storage = HeapType::Concrete(array);
    if add {
        code.extend([
            W::LocalGet(0),
            W::RefCastNonNull(heap),
            W::StructGet {
                struct_type_index: throwable,
                field_index: FLAGS_FIELD,
            },
            W::I32Const(SUPPRESSION_DISABLED),
            W::I32And,
            W::If(BlockType::Empty),
            W::Return,
            W::End,
        ]);
    }
    code.extend([
        W::LocalGet(0),
        W::RefCastNonNull(heap),
        W::StructGet {
            struct_type_index: throwable,
            field_index: SUPPRESSED_FIELD,
        },
        W::LocalTee(original),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(0),
        W::Else,
        W::LocalGet(original),
        W::RefCastNonNull(HeapType::Concrete(backing)),
        W::ArrayLen,
        W::End,
        W::LocalTee(length),
    ]);
    if let Some(global) = empty {
        // Only the zero-length result is safe to share across throwables.
        code.extend([
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::GlobalGet(global),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::I32Const(0),
            W::ArrayNewDefault(array),
            W::GlobalSet(global),
            W::End,
            W::GlobalGet(global),
            W::Return,
            W::End,
            W::LocalGet(length),
        ]);
    } else {
        code.extend([W::I32Const(1), W::I32Add]);
    }
    code.extend([
        W::ArrayNewDefault(array),
        W::LocalSet(result),
        W::LocalGet(length),
        W::If(BlockType::Empty),
        W::LocalGet(result),
        W::RefCastNonNull(storage),
        W::I32Const(0),
        W::LocalGet(original),
        W::RefCastNonNull(HeapType::Concrete(backing)),
        W::I32Const(0),
        W::LocalGet(length),
        W::ArrayCopy {
            array_type_index_dst: array,
            array_type_index_src: backing,
        },
        W::End,
    ]);
    if add {
        code.extend([
            W::LocalGet(result),
            W::RefCastNonNull(storage),
            W::LocalGet(length),
            W::LocalGet(1),
            W::ArraySet(array),
            W::LocalGet(0),
            W::RefCastNonNull(heap),
            W::LocalGet(result),
            W::StructSet {
                struct_type_index: throwable,
                field_index: SUPPRESSED_FIELD,
            },
        ]);
    } else {
        code.push(W::LocalGet(result));
    }
    code.push(W::End);
    super::Body::new([PAYLOAD, ValType::I32, PAYLOAD], code)
}

/// Route every explicit return in a balanced instruction sequence through
/// the immediately enclosing block, preserving its return value for cleanup.
pub(super) fn redirect_returns(body: &mut [W<'_>]) {
    let mut depth = 0;
    for instruction in body {
        match instruction {
            W::Block(_) | W::Loop(_) | W::If(_) | W::TryTable(_, _) => depth += 1,
            W::End => depth -= 1,
            W::Return => *instruction = W::Br(depth),
            _ => {}
        }
    }
    debug_assert_eq!(depth, 0);
}

pub(super) fn open_catch(code: &mut Vec<W<'static>>) {
    code.extend([
        W::Block(BlockType::Result(PAYLOAD)),
        W::TryTable(
            BlockType::Empty,
            Cow::Borrowed(&[Catch::One { tag: TAG, label: 0 }]),
        ),
    ]);
}

pub(super) fn close_catch(code: &mut Vec<W<'static>>) {
    // Normal control must leave the table through a branch or return.
    code.extend([W::End, W::Unreachable, W::End]);
}

pub(super) fn throw_new(class: u32) -> [W<'static>; 2] {
    [W::StructNewDefault(class), W::Throw(TAG)]
}

pub(super) fn new_throwable(
    class: u32,
    cause: W<'static>,
    detail: W<'static>,
    locks_cause: bool,
) -> [W<'static>; 6] {
    [
        cause,
        W::RefNull(super::link::NULL_REF),
        detail,
        W::I32Const(if locks_cause { CAUSE_LOCKED } else { 0 }),
        W::RefNull(super::link::NULL_REF),
        W::StructNew(class),
    ]
}

/// Initialize the subclass field after the common Throwable fields.
pub(super) fn throw_with_field(
    class: u32,
    cause: W<'static>,
    detail: W<'static>,
    field: impl FnOnce(&mut Vec<W<'static>>),
    code: &mut Vec<W<'static>>,
) {
    let [cause, trace, detail, flags, suppressed, construct] =
        new_throwable(class, cause, detail, true);
    code.extend([cause, trace, detail, flags, suppressed]);
    field(code);
    code.extend([construct, W::Throw(TAG)]);
}

pub(super) fn throw_new_with_message(class: u32, message: W<'static>, code: &mut Vec<W<'static>>) {
    throw_new_with_detail(class, [message], code);
}

pub(super) fn throw_new_with_detail(
    class: u32,
    detail: impl IntoIterator<Item = W<'static>>,
    code: &mut Vec<W<'static>>,
) {
    let [cause, trace, _, flags, suppressed, construct] =
        new_throwable(class, W::RefNull(super::link::NULL_REF), W::Nop, true);
    code.extend([cause, trace]);
    code.extend(detail);
    code.extend([flags, suppressed, construct, W::Throw(TAG)]);
}

pub(super) fn check_nonnull(code: &mut Vec<W<'static>>, local: u32, exception: u32) {
    code.extend([W::LocalTee(local), W::RefIsNull, W::If(BlockType::Empty)]);
    code.extend(throw_new(exception));
    code.extend([W::End, W::LocalGet(local)]);
}

pub(super) fn set_cause(throwable: u32) -> W<'static> {
    W::StructSet {
        struct_type_index: throwable,
        field_index: CAUSE_FIELD,
    }
}

fn set_detail(throwable: u32) -> W<'static> {
    W::StructSet {
        struct_type_index: throwable,
        field_index: DETAIL_FIELD,
    }
}

pub(super) fn get_cause(throwable: u32) -> [W<'static>; 2] {
    [
        W::RefCastNonNull(HeapType::Concrete(throwable)),
        W::StructGet {
            struct_type_index: throwable,
            field_index: CAUSE_FIELD,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::Builtin;
    use std::collections::HashSet;

    #[test]
    fn all_builtins_resolve_metadata_and_lookup() {
        let mut seen = HashSet::new();
        for class in Builtin::all() {
            let name = class.name();
            assert!(!name.is_empty());
            assert!(class.since() >= 8);
            let _ = class.parent();
            let _ = class.is_interface();
            if seen.insert(name) {
                assert!(
                    Builtin::by_name(name) == Some(class),
                    "by_name mismatch for {name}"
                );
            } else {
                assert!(Builtin::by_name(name).is_some());
            }
        }
        assert!(seen.len() > 100);
    }
}
