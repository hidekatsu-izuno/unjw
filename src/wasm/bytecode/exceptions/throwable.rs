mod format_error;

use crate::wasm::archive_runtime::formatter::Error as FormatKind;
use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::java::classfile::{FINAL, MethodRef, PRIVATE, PROTECTED, PUBLIC, SYNCHRONIZED};

use super::{
    Builtin, CAUSE_LOCKED, CAUSE_SET_LATER, DETAIL_FIELD, FLAGS_FIELD, PAYLOAD,
    SUPPRESSION_DISABLED, TAG, TRACE_CAPTURED, TRACE_DISABLED, TRACE_FIELD, close_catch, get_cause,
    new_throwable, open_catch, set_cause, set_detail, suppressed,
};
use crate::wasm::bytecode::{
    Body, Signature, Value,
    boxing::Primitive,
    concat::{self, Argument},
    filesystem::path::{Class as NioPathClass, channel::Kind as ChannelKind},
    language::{Class as LanguageClass, management::Class as ManagementClass},
    link::{Linker, NULL_REF},
    stack_trace, threads,
};

const EMPTY: &str = "()V";
const MESSAGE: &str = "(Ljava/lang/String;)V";
const OBJECT_MESSAGE: &str = "(Ljava/lang/Object;)V";
const CAUSE: &str = "(Ljava/lang/Throwable;)V";
const EXCEPTION_CAUSE: &str = "(Ljava/lang/Exception;)V";
const MESSAGE_CAUSE: &str = "(Ljava/lang/String;Ljava/lang/Throwable;)V";
const CAUSE_MESSAGE: &str = "(Ljava/lang/Throwable;Ljava/lang/String;)V";
const OPTIONS: &str = "(Ljava/lang/String;Ljava/lang/Throwable;ZZ)V";
const GET_MESSAGE: &str = "()Ljava/lang/String;";
const GET_CAUSE: &str = "()Ljava/lang/Throwable;";
const IO_CAUSE: &str = "(Ljava/io/IOException;)V";
const MESSAGE_IO_CAUSE: &str = "(Ljava/lang/String;Ljava/io/IOException;)V";
const GET_IO_CAUSE: &str = "()Ljava/io/IOException;";
const TRACE_ARRAY: &str = "()[Ljava/lang/StackTraceElement;";
const SET_TRACE: &str = "([Ljava/lang/StackTraceElement;)V";
const INIT_CAUSE: &str = "(Ljava/lang/Throwable;)Ljava/lang/Throwable;";
const RESOURCE: &str = "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V";
const RESOURCE_CAUSE: &str =
    "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/Throwable;)V";
pub(in crate::wasm::bytecode) const RESOURCE_CLASS: u32 = super::THROWABLE_FIELDS.len() as u32;
pub(in crate::wasm::bytecode) const RESOURCE_KEY: u32 = RESOURCE_CLASS + 1;
const CHARSET_NAME: u32 = super::THROWABLE_FIELDS.len() as u32;
const TYPE_NAME: u32 = super::THROWABLE_FIELDS.len() as u32;
const TYPE_NOT_PRESENT: Builtin =
    Builtin::Generic(super::super::reflection::generic::types::Class::MissingType);

#[derive(Clone, Copy)]
enum Message {
    Absent,
    Literal(&'static str),
    Explicit(u32),
    FromCause,
    AssertionDetail(Argument),
    Index { prefix: &'static str, wide: bool },
    MissingType,
    Format(FormatKind),
}

#[derive(Clone, Copy)]
struct Constructor {
    message: Message,
    cause: Option<u32>,
    locks_cause: bool,
    options: bool,
    requires_cause: bool,
    access: u16,
}

fn ssl_detail_exception(class: Builtin) -> bool {
    use super::super::crypto::Class::*;
    matches!(
        class,
        Builtin::Crypto(HandshakeException | PeerUnverifiedException | SslProtocolException | SslKeyException)
    )
}

impl Constructor {
    fn find(class: Builtin, descriptor: &str) -> Option<Self> {
        use Builtin::*;

        if class == NoSqlMappingException && descriptor == EMPTY {
            return None;
        }
        if let FormatError(kind) = class {
            return format_error::constructor(kind, descriptor);
        }
        if ssl_detail_exception(class) && !matches!(descriptor, MESSAGE | MESSAGE_CAUSE) {
            return None;
        }
        if class == BeanValidation(super::super::bean_validation::Class::ViolationException) {
            return None;
        }
        if let Annotation(kind) = class {
            // Annotation-specific exceptions have their own payload constructors.
            if kind != super::super::annotation::Class::FormatError
                || !matches!(descriptor, MESSAGE | MESSAGE_CAUSE | CAUSE)
            {
                return None;
            }
        }
        if class == Collections(super::super::collections::Class::IllformedLocaleException) {
            return None;
        }
        if class == Servlet(super::super::servlet::Class::Unavailable) && descriptor != MESSAGE {
            return None;
        }
        if matches!(
            class,
            Desktop(super::super::desktop::Class::AwtError)
                | ZipReader(super::super::zip_reader::Class::ZipError)
        ) && descriptor != MESSAGE
        {
            return None;
        }

        if class == IoException(super::io::Class::CoderMalfunction) {
            return (descriptor == EXCEPTION_CAUSE).then_some(Self {
                message: Message::FromCause,
                cause: Some(1),
                locks_cause: true,
                options: false,
                requires_cause: false,
                access: PUBLIC,
            });
        }

        if matches!(
            class,
            Language(LanguageClass::Management(ManagementClass::Rmi(_)))
        ) {
            return None;
        }
        if matches!(class, Language(LanguageClass::Management(ManagementClass::Jmx(class)))
            if class.exception_constructors().next().is_some())
        {
            return None;
        }

        if class == TYPE_NOT_PRESENT {
            return (descriptor == MESSAGE_CAUSE).then_some(Self {
                message: Message::MissingType,
                cause: Some(2),
                locks_cause: true,
                options: false,
                requires_cause: false,
                access: PUBLIC,
            });
        }
        if matches!(
            class,
            UnsupportedCharsetException | IllegalCharsetNameException
        ) {
            return (descriptor == MESSAGE).then_some(Self {
                message: Message::Explicit(2),
                cause: None,
                locks_cause: false,
                options: false,
                requires_cause: false,
                access: PUBLIC,
            });
        }
        if class == MatchException {
            return (descriptor == MESSAGE_CAUSE).then_some(Self {
                message: Message::Explicit(1),
                cause: Some(2),
                locks_cause: true,
                options: false,
                requires_cause: false,
                access: PUBLIC,
            });
        }

        if class == MissingResourceException {
            let cause = match descriptor {
                RESOURCE => None,
                RESOURCE_CAUSE => Some(4),
                _ => return None,
            };
            return Some(Self {
                message: Message::Explicit(1),
                cause,
                locks_cause: cause.is_some(),
                options: false,
                requires_cause: false,
                access: if cause.is_some() { 0 } else { PUBLIC },
            });
        }

        if matches!(
            class,
            NioPath(
                super::super::filesystem::path::Class::InvalidPath
                    | super::super::filesystem::path::Class::PrincipalMissing
                    | super::super::filesystem::path::Class::PatternSyntax
            ) | Http(
                super::super::http::Class::UriSyntax
                    | super::super::http::Class::WebSocketHandshake
            )
        ) || matches!(
            class,
            DateTimeParseException
                | HttpRetryException
                | Crypto(super::super::crypto::Class::CertPathValidatorError)
                | Crypto(super::super::crypto::Class::CertificateRevoked)
                | Document(
                    super::super::documents::Class::DomException
                        | super::super::documents::Class::EventException
                        | super::super::documents::Class::LSException
                        | super::super::documents::Class::RangeException
                        | super::super::documents::Class::SaxParsingError
                        | super::super::documents::Class::JsonParsingError
                )
        ) || matches!(
            class,
            DateTimeException
                | ZonedDateTime(super::super::zoned_date_time::Class::UnsupportedField | super::super::zoned_date_time::Class::RulesError)
                | Document(
                    super::super::documents::Class::JsonError
                        | super::super::documents::Class::JsonGenerationError
                )
        ) && !matches!(descriptor, MESSAGE | MESSAGE_CAUSE)
            || !std::iter::successors(Some(class), |class| class.parent())
                .any(|class| class == Throwable)
        {
            return None;
        }
        if matches!(class, Xpath(_)) && !matches!(descriptor, MESSAGE | CAUSE) {
            return None;
        }
        let http_timeout = matches!(
            class,
            Http(super::super::http::Class::Timeout | super::super::http::Class::ConnectTimeout)
        );
        let servlet_exception = matches!(
            class,
            Servlet(
                super::super::servlet::Class::Exception
                    | super::super::servlet::Class::JspException
                    | super::super::servlet::Class::JspTagException
                    | super::super::servlet::Class::SkipPageException
                    | super::super::servlet::Class::ElException
                    | super::super::servlet::Class::ElMethodNotFoundException
                    | super::super::servlet::Class::ElPropertyNotFoundException
                    | super::super::servlet::Class::ElPropertyNotWritableException
            )
        );
        let cause_message = matches!(
            class,
            Throwable
                | Crypto(super::super::crypto::Class::SocketException)
                | Annotation(super::super::annotation::Class::FormatError)
                | Datatype(super::super::datatype::Class::ConfigException)
                | Xpath(_)
                | BeanValidation(_)
                | Exception
                | RuntimeException
                | ConcurrentModificationException
                | NoSqlException | NoSqlMappingException
                | NoSuchElementException
                | DateTimeException
                | ZonedDateTime(super::super::zoned_date_time::Class::UnsupportedField | super::super::zoned_date_time::Class::RulesError)
                | Error
                | BootstrapMethodError
                | LambdaConversionException
                | LayerInstantiationException
                | ModuleFindException
                | ModuleResolutionException
                | ReflectiveOperationException
                | IOException
                | IllegalArgumentException
                | IllegalStateException
                | SecurityException
                | IllegalCallerException
                | WrongThread
                | CreationException
                | ResolutionException
                | UnsatisfiedResolutionException
                | AmbiguousResolutionException
                | UnproxyableResolutionException
                | UnmodifiableSetException
                | InjectionException
                | IllegalProductException
                | ContextException
                | ContextNotActiveException
                | BusyConversationException
                | NonexistentConversationException
                | UnsupportedOperationException
                | ExecutionException
                | CompletionException
                | RejectedExecutionException
                | VirtualMachineError
                | InternalError
                | Crypto(
                    super::super::crypto::Class::CertificateException
                        | super::super::crypto::Class::CertificateParsingException
                        | super::super::crypto::Class::CertStoreError
                        | super::super::crypto::Class::InvalidParameters
                        | super::super::crypto::Class::InvalidParameter
                        | super::super::crypto::Class::InvalidKeySpec
                        | super::super::crypto::Class::InvalidKey
                        | super::super::crypto::Class::KeyException
                        | super::super::crypto::Class::KeyStoreException
                        | super::super::crypto::Class::SignatureException
                        | super::super::crypto::Class::DigestException
                        | super::super::crypto::Class::ProviderException
                        | super::super::crypto::Class::CrlError
                        | super::super::crypto::Class::CertPathBuilderError
                        | super::super::crypto::Class::CertificateEncodingException
                        | super::super::crypto::Class::KeyManagement
                        | super::super::crypto::Class::NoAlgorithm
                        | super::super::crypto::Class::SecurityException
                        | super::super::crypto::Class::SslException
                        | super::super::crypto::Class::XmlUriError
                        | super::super::crypto::Class::NoMechanism
                        | super::super::crypto::Class::XmlTransformError
                        | super::super::crypto::Class::XmlMarshalError
                        | super::super::crypto::Class::XmlSignatureError
                        | super::super::crypto::Class::XmlKeySelectorError
                )
                | Document(
                    super::super::documents::Class::TransformError
                        | super::super::documents::Class::TransformConfigurationError
                        | super::super::documents::Class::SchemaFactoryConfigurationError
                        | super::super::documents::Class::XmlStreamError
                        | super::super::documents::Class::JsonError
                        | super::super::documents::Class::JsonGenerationError
                )
        ) || servlet_exception;
        let legacy = matches!(
            class,
            ClassNotFoundException | ExceptionInInitializerError | InvocationTargetException
        );
        let (message, cause) = match descriptor {
            _ if descriptor != EMPTY
                && matches!(
                    class,
                    EmptyStackException
                        | ReadOnlyFileSystemException
                        | ThreadDeath
                        | NioPath(NioPathClass::Channel(ChannelKind::Socket(_)))
                ) =>
            {
                return None;
            }
            OBJECT_MESSAGE if class == AssertionError => {
                (Message::AssertionDetail(Argument::Object), None)
            }
            "(Z)V" | "(C)V" | "(I)V" | "(J)V" | "(F)V" | "(D)V" if class == AssertionError => (
                Message::AssertionDetail(Argument::Primitive(
                    Primitive::of(descriptor.as_bytes()[1]).unwrap(),
                )),
                None,
            ),
            CAUSE if class == IOError => (Message::FromCause, Some(1)),
            _ if class == IOError => return None,
            _ if class == UndeclaredThrowableException
                && !matches!(descriptor, CAUSE | CAUSE_MESSAGE) =>
            {
                return None;
            }
            IO_CAUSE if class == UncheckedIOException => (Message::FromCause, Some(1)),
            MESSAGE_IO_CAUSE if class == UncheckedIOException => (Message::Explicit(1), Some(2)),
            _ if class == UncheckedIOException => return None,
            EMPTY if class == ServiceConfigurationError => return None,
            EMPTY if class == Document(super::super::documents::Class::TransformConfigurationError) => {
                (Message::Literal("Configuration Error"), None)
            }
            EMPTY if !http_timeout => (Message::Absent, None),
            MESSAGE if class != InvocationTargetException => (Message::Explicit(1), None),
            CAUSE if cause_message => (Message::FromCause, Some(1)),
            CAUSE
                if matches!(
                    class,
                    ExceptionInInitializerError
                        | InvocationTargetException
                        | UndeclaredThrowableException
                ) =>
            {
                (Message::Absent, Some(1))
            }
            MESSAGE_CAUSE
                if cause_message || ssl_detail_exception(class)
                    || matches!(
                        class,
                        LinkageError | ClassNotFoundException | AssertionError | ServiceConfigurationError | StringConcatException
                            | Crypto(super::super::crypto::Class::DecapsulateException)
                    ) =>
            {
                (Message::Explicit(1), Some(2))
            }
            CAUSE_MESSAGE
                if matches!(
                    class,
                    InvocationTargetException | UndeclaredThrowableException
                ) =>
            {
                (Message::Explicit(2), Some(1))
            }
            OPTIONS
                if matches!(
                    class,
                    Throwable | Exception | RuntimeException | Error | LambdaConversionException
                ) =>
            {
                (Message::Explicit(1), Some(2))
            }
            "(I)V" | "(J)V" if class == IndexOutOfBoundsException => (
                Message::Index {
                    prefix: "Index out of range: ",
                    wide: descriptor == "(J)V",
                },
                None,
            ),
            "(I)V" if class == ArrayIndexOutOfBoundsException => (
                Message::Index {
                    prefix: "Array index out of range: ",
                    wide: false,
                },
                None,
            ),
            "(I)V" if class == StringIndexOutOfBoundsException => (
                Message::Index {
                    prefix: "String index out of range: ",
                    wide: false,
                },
                None,
            ),
            _ => return None,
        };
        let options = descriptor == OPTIONS;
        let access = if class == AssertionError && descriptor == MESSAGE {
            PRIVATE
        } else if options && class != LambdaConversionException
            || matches!(class, CompletionException | ExecutionException)
                && matches!(descriptor, EMPTY | MESSAGE)
            || class == InvocationTargetException && descriptor == EMPTY
        {
            PROTECTED
        } else {
            PUBLIC
        };
        Some(Self {
            message,
            cause,
            locks_cause: legacy || cause.is_some(),
            options,
            requires_cause: class == UncheckedIOException,
            access,
        })
    }

    fn emit<R: Read + Seek>(
        self,
        throwable: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<()> {
        if self.requires_cause {
            let cause = self.cause.expect("checked exception cause");
            let null = linker.exception(Builtin::NullPointerException);
            code.push(W::LocalGet(cause));
            super::check_nonnull(code, cause, null);
            code.push(W::Drop);
        }
        if self.options {
            receiver(throwable, code);
            code.extend([
                W::LocalGet(3),
                W::I32Eqz,
                W::I32Const(SUPPRESSION_DISABLED),
                W::I32Mul,
                W::LocalGet(4),
                W::I32Eqz,
                W::I32Const(TRACE_DISABLED),
                W::I32Mul,
                W::I32Or,
                set_field(throwable, FLAGS_FIELD),
                W::LocalGet(4),
                W::If(BlockType::Empty),
            ]);
        }
        let fill = virtual_method(
            throwable,
            Builtin::Throwable,
            "fillInStackTrace",
            GET_CAUSE,
            linker,
        )?;
        code.extend([W::LocalGet(0), W::Call(fill), W::Drop]);
        if self.options {
            code.push(W::End);
        }
        if !matches!(self.message, Message::Absent) {
            receiver(throwable, code);
            match self.message {
                Message::Format(kind) => format_error::initialize(kind, linker, code)?,
                Message::Literal(text) => code.push(W::Call(concat::word(text, linker))),
                Message::Explicit(local) => code.push(W::LocalGet(local)),
                Message::FromCause => cause_text(1, W::RefNull(NULL_REF), linker, code)?,
                Message::AssertionDetail(argument) => {
                    let local = if matches!(argument, Argument::Object) {
                        code.extend([W::LocalGet(1), W::LocalSet(2)]);
                        2
                    } else {
                        1
                    };
                    let string = linker.runtime_string();
                    let chars = linker.classes.load("[C")?;
                    concat::argument_chars(argument, local, string, chars, linker, code)?;
                    code.push(W::StructNew(string));
                }
                Message::Index { prefix, wide } => {
                    let string = linker.runtime_string();
                    code.extend([W::Call(concat::word(prefix, linker)), W::LocalGet(1)]);
                    if !wide {
                        code.push(W::I64ExtendI32S);
                    }
                    code.extend([
                        W::Call(linker.integral_chars()),
                        W::RefCastNonNull(HeapType::Concrete(linker.classes.load("[C")?)),
                        W::StructNew(string),
                        W::Call(linker.concatenate_strings(2)),
                    ]);
                }
                Message::MissingType => code.extend([
                    W::Call(concat::word("Type ", linker)),
                    W::LocalGet(1),
                    W::RefIsNull,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::Call(concat::word("null", linker)),
                    W::Else,
                    W::LocalGet(1),
                    W::End,
                    W::Call(concat::word(" not present", linker)),
                    W::Call(linker.concatenate_strings(3)),
                ]),
                Message::Absent => unreachable!(),
            }
            code.push(set_detail(throwable));
        }
        if let Some(cause) = self.cause {
            receiver(throwable, code);
            code.extend([W::LocalGet(cause), set_cause(throwable)]);
        }
        receiver(throwable, code);
        receiver(throwable, code);
        let locked = if self.locks_cause { CAUSE_LOCKED } else { 0 };
        code.extend([
            field(throwable, FLAGS_FIELD),
            W::I32Const(locked | TRACE_CAPTURED),
            W::I32Or,
            set_field(throwable, FLAGS_FIELD),
        ]);
        if matches!(self.message, Message::AssertionDetail(Argument::Object)) {
            let init_cause = virtual_method(
                throwable,
                Builtin::Throwable,
                "initCause",
                INIT_CAUSE,
                linker,
            )?;
            code.extend([
                W::LocalGet(1),
                W::RefTestNonNull(HeapType::Concrete(throwable)),
                W::If(BlockType::Empty),
                W::LocalGet(0),
                W::LocalGet(1),
                W::Call(init_cause),
                W::Drop,
                W::End,
            ]);
        }
        Ok(())
    }
}

pub(in crate::wasm::bytecode) struct ThrowableMethod(Operation);

enum Operation {
    Constructor(Constructor, u16),
    StreamConstructor(Constructor),
    MissingTypeConstructor(Constructor),
    CharsetConstructor(Builtin, Constructor),
    CharsetName(Builtin),
    ResourceConstructor(Constructor),
    ResourceField(u32),
    Message,
    NullPointerMessage,
    LocalizedMessage,
    Cause,
    SynchronizedCause,
    SuperCause,
    WrapperCause,
    LegacyCause,
    RootCause,
    JspRootCause,
    InitCause,
    ToString,
    AddSuppressed,
    GetSuppressed,
    FillTrace,
    NullPointerFillTrace,
    GetTrace,
    SetTrace,
    PrintTrace(Option<stack_trace::Sink>),
}

impl ThrowableMethod {
    pub fn constructors(class: Builtin) -> impl Iterator<Item = &'static str> {
        [
            EMPTY,
            MESSAGE,
            MESSAGE_CAUSE,
            CAUSE,
            EXCEPTION_CAUSE,
            CAUSE_MESSAGE,
            IO_CAUSE,
            MESSAGE_IO_CAUSE,
            OPTIONS,
            RESOURCE,
            RESOURCE_CAUSE,
            OBJECT_MESSAGE,
            format_error::CONVERSION,
            format_error::MISMATCH,
            "(Z)V",
            "(C)V",
            "(I)V",
            "(J)V",
            "(F)V",
            "(D)V",
        ]
        .into_iter()
        .filter(move |&descriptor| Constructor::find(class, descriptor).is_some())
    }

    pub fn signatures(class: Builtin) -> impl Iterator<Item = (&'static str, &'static str)> {
        [
            ("getMessage", GET_MESSAGE),
            ("getLocalizedMessage", GET_MESSAGE),
            ("getCause", GET_CAUSE),
            ("getCause", GET_IO_CAUSE),
            ("initCause", INIT_CAUSE),
            ("toString", GET_MESSAGE),
            ("getSuppressed", "()[Ljava/lang/Throwable;"),
            ("addSuppressed", CAUSE),
            ("getException", GET_CAUSE),
            ("getTargetException", GET_CAUSE),
            ("getUndeclaredThrowable", GET_CAUSE),
            ("fillInStackTrace", GET_CAUSE),
            ("printStackTrace", EMPTY),
            (
                "printStackTrace",
                stack_trace::Sink::Stream.print_descriptor(),
            ),
            (
                "printStackTrace",
                stack_trace::Sink::Writer.print_descriptor(),
            ),
            ("getStackTrace", TRACE_ARRAY),
            ("setStackTrace", SET_TRACE),
            ("getRootCause", GET_CAUSE),
            ("getClassName", GET_MESSAGE),
            ("getKey", GET_MESSAGE),
            ("getCharsetName", GET_MESSAGE),
        ]
        .into_iter()
        .filter(move |&(name, descriptor)| Self::find(class, name, descriptor).is_some())
    }

    pub fn find(class: Builtin, name: &str, descriptor: &str) -> Option<Self> {
        use Builtin::*;
        Some(Self(match (class, name, descriptor) {
            (Document(super::super::documents::Class::XmlStreamError), "<init>", descriptor) => {
                Operation::StreamConstructor(Constructor::find(class, descriptor)?)
            }
            (TYPE_NOT_PRESENT, "<init>", descriptor) => {
                Operation::MissingTypeConstructor(Constructor::find(class, descriptor)?)
            }
            (MissingResourceException, "<init>", descriptor) => {
                Operation::ResourceConstructor(Constructor::find(class, descriptor)?)
            }
            (UnsupportedCharsetException | IllegalCharsetNameException, "<init>", descriptor) => {
                Operation::CharsetConstructor(class, Constructor::find(class, descriptor)?)
            }
            (
                UnsupportedCharsetException | IllegalCharsetNameException,
                "getCharsetName",
                GET_MESSAGE,
            ) => Operation::CharsetName(class),
            (_, "<init>", descriptor) => {
                let socket_cause = class == Builtin::Crypto(super::super::crypto::Class::SocketException)
                    && matches!(descriptor, CAUSE | MESSAGE_CAUSE);
                let since = if class == Builtin::Crypto(super::super::crypto::Class::InvalidParameter)
                    && matches!(descriptor, CAUSE | MESSAGE_CAUSE) {
                    20
                } else if socket_cause || (descriptor == MESSAGE_CAUSE && ssl_detail_exception(class)) {
                    19
                } else if class == NoSuchElementException && matches!(descriptor, CAUSE | MESSAGE_CAUSE) {
                    15
                } else {
                    8
                };
                Operation::Constructor(Constructor::find(class, descriptor)?, since)
            }
            (MissingResourceException, "getClassName", GET_MESSAGE) => {
                Operation::ResourceField(RESOURCE_CLASS)
            }
            (MissingResourceException, "getKey", GET_MESSAGE) => {
                Operation::ResourceField(RESOURCE_KEY)
            }
            (Throwable | Xpath(super::super::xpath::Class::Error), "printStackTrace", EMPTY) => {
                Operation::PrintTrace(None)
            }
            (
                Throwable | Xpath(super::super::xpath::Class::Error),
                "printStackTrace",
                descriptor,
            ) if descriptor == stack_trace::Sink::Stream.print_descriptor() => {
                Operation::PrintTrace(Some(stack_trace::Sink::Stream))
            }
            (
                Throwable | Xpath(super::super::xpath::Class::Error),
                "printStackTrace",
                descriptor,
            ) if descriptor == stack_trace::Sink::Writer.print_descriptor() => {
                Operation::PrintTrace(Some(stack_trace::Sink::Writer))
            }
            (Throwable, "fillInStackTrace", GET_CAUSE) => Operation::FillTrace,
            (NullPointerException, "fillInStackTrace", GET_CAUSE) => {
                Operation::NullPointerFillTrace
            }
            (Throwable, "getStackTrace", TRACE_ARRAY) => Operation::GetTrace,
            (Throwable, "setStackTrace", SET_TRACE) => Operation::SetTrace,
            (FormatError(kind), "getMessage", GET_MESSAGE) if kind != FormatKind::Format => {
                Operation::Message
            }
            (Throwable, "getMessage", GET_MESSAGE) => Operation::Message,
            (NullPointerException, "getMessage", GET_MESSAGE) => Operation::NullPointerMessage,
            (Throwable, "getLocalizedMessage", GET_MESSAGE) => Operation::LocalizedMessage,
            (Xpath(super::super::xpath::Class::Error), "getCause", GET_CAUSE) => Operation::Cause,
            (Throwable, "getCause", GET_CAUSE) => Operation::SynchronizedCause,
            (
                ClassNotFoundException | ExceptionInInitializerError | UndeclaredThrowableException,
                "getCause",
                GET_CAUSE,
            ) => Operation::LegacyCause,
            (InvocationTargetException, "getCause", GET_CAUSE)
            | (InvocationTargetException, "getTargetException", GET_CAUSE) => Operation::Cause,
            (UncheckedIOException, "getCause", GET_CAUSE | GET_IO_CAUSE) => Operation::SuperCause,
            (ClassNotFoundException | ExceptionInInitializerError, "getException", GET_CAUSE)
            | (UndeclaredThrowableException, "getUndeclaredThrowable", GET_CAUSE) => Operation::WrapperCause,
            (Servlet(super::super::servlet::Class::Exception), "getRootCause", GET_CAUSE) => {
                Operation::RootCause
            }
            (Servlet(super::super::servlet::Class::JspException), "getRootCause", GET_CAUSE) => {
                Operation::JspRootCause
            }
            (Throwable, "initCause", INIT_CAUSE) => Operation::InitCause,
            (Throwable, "toString", GET_MESSAGE) => Operation::ToString,
            (Throwable, "addSuppressed", CAUSE) => Operation::AddSuppressed,
            (Throwable, "getSuppressed", "()[Ljava/lang/Throwable;") => Operation::GetSuppressed,
            _ => return None,
        }))
    }

    pub fn since(&self) -> u16 {
        match self.0 {
            Operation::Constructor(_, since) => since,
            Operation::NullPointerFillTrace | Operation::NullPointerMessage => 14,
            _ => 8,
        }
    }

    pub fn legacy_cause(&self) -> bool {
        matches!(self.0, Operation::LegacyCause)
    }

    pub fn access(&self) -> u16 {
        match self.0 {
            Operation::Constructor(ctor, _)
            | Operation::MissingTypeConstructor(ctor)
            | Operation::CharsetConstructor(_, ctor)
            | Operation::ResourceConstructor(ctor) => ctor.access,
            Operation::FillTrace
            | Operation::NullPointerFillTrace
            | Operation::InitCause
            | Operation::SynchronizedCause => PUBLIC | SYNCHRONIZED,
            Operation::AddSuppressed | Operation::GetSuppressed => PUBLIC | FINAL | SYNCHRONIZED,
            _ => PUBLIC,
        }
    }

    pub fn emit<R: Read + Seek>(
        self,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let throwable = linker.classes.load_builtin(Builtin::Throwable);
        let mut locals = Vec::new();
        match self.0 {
            Operation::Constructor(ctor, _) => {
                ctor.emit(throwable, linker, &mut code)?;
                if matches!(ctor.message, Message::AssertionDetail(Argument::Object)) {
                    locals.push(PAYLOAD);
                }
            }
            Operation::StreamConstructor(ctor) => {
                ctor.emit(throwable, linker, &mut code)?;
                if let Some(cause) = ctor.cause {
                    let class = linker.classes.load_builtin(Builtin::Document(
                        super::super::documents::Class::XmlStreamError,
                    ));
                    receiver(class, &mut code);
                    code.extend([W::LocalGet(cause), set_field(class, 6)]);
                }
            }
            Operation::MissingTypeConstructor(ctor) => {
                ctor.emit(throwable, linker, &mut code)?;
                let class = linker.classes.load_builtin(TYPE_NOT_PRESENT);
                receiver(class, &mut code);
                code.extend([W::LocalGet(1), set_field(class, TYPE_NAME)]);
            }
            Operation::CharsetConstructor(class, ctor) => {
                code.extend([
                    W::LocalGet(1),
                    W::RefIsNull,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::Call(concat::word("null", linker)),
                    W::Else,
                    W::LocalGet(1),
                    W::End,
                    W::LocalSet(2),
                ]);
                ctor.emit(throwable, linker, &mut code)?;
                let class = linker.classes.load_builtin(class);
                receiver(class, &mut code);
                code.extend([W::LocalGet(1), set_field(class, CHARSET_NAME)]);
                locals.push(PAYLOAD);
            }
            Operation::CharsetName(class) => {
                let class = linker.classes.load_builtin(class);
                receiver(class, &mut code);
                code.push(field(class, CHARSET_NAME));
            }
            Operation::ResourceConstructor(ctor) => {
                ctor.emit(throwable, linker, &mut code)?;
                let resource = linker
                    .classes
                    .load_builtin(Builtin::MissingResourceException);
                receiver(resource, &mut code);
                code.extend([W::LocalGet(2), set_field(resource, RESOURCE_CLASS)]);
                receiver(resource, &mut code);
                code.extend([W::LocalGet(3), set_field(resource, RESOURCE_KEY)]);
            }
            Operation::ResourceField(index) => {
                let resource = linker
                    .classes
                    .load_builtin(Builtin::MissingResourceException);
                receiver(resource, &mut code);
                code.push(field(resource, index));
            }
            Operation::Message | Operation::NullPointerMessage => {
                receiver(throwable, &mut code);
                code.push(field(throwable, DETAIL_FIELD));
            }
            Operation::LocalizedMessage => {
                code.extend([
                    W::LocalGet(0),
                    W::Call(virtual_method(
                        throwable,
                        Builtin::Throwable,
                        "getMessage",
                        GET_MESSAGE,
                        linker,
                    )?),
                ]);
            }
            Operation::JspRootCause => {
                // The legacy JSP accessor delegates to getCause(), including
                // subclass overrides and causes assigned through initCause.
                code.extend([
                    W::LocalGet(0),
                    W::Call(virtual_method(
                        throwable,
                        Builtin::Throwable,
                        "getCause",
                        GET_CAUSE,
                        linker,
                    )?),
                ]);
            }
            Operation::RootCause => {
                // ServletException retains the constructor argument independently
                // of a later initCause call or a subclass overriding getCause.
                receiver(throwable, &mut code);
                code.extend([
                    field(throwable, FLAGS_FIELD),
                    W::I32Const(CAUSE_SET_LATER),
                    W::I32And,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::RefNull(NULL_REF),
                    W::Else,
                    W::LocalGet(0),
                ]);
                code.extend(get_cause(throwable));
                code.push(W::End);
            }
            Operation::SuperCause => super_cause(linker, &mut code)?,
            Operation::WrapperCause if linker.classes.target_release() >= 17 => {
                super_cause(linker, &mut code)?;
            }
            Operation::Cause
            | Operation::WrapperCause
            | Operation::SynchronizedCause
            | Operation::LegacyCause => {
                code.push(W::LocalGet(0));
                code.extend(get_cause(throwable));
            }
            Operation::InitCause => {
                init_cause(throwable, linker, &mut code)?;
                locals.push(PAYLOAD);
            }
            Operation::ToString => {
                to_string(throwable, linker, &mut code)?;
                locals.extend([PAYLOAD; 2]);
            }
            Operation::FillTrace | Operation::NullPointerFillTrace => {
                code.extend([
                    W::LocalGet(0),
                    W::Call(linker.stack_capture(stack_trace::Capture::Fill)),
                ]);
            }
            Operation::GetTrace => return stack_trace::get_trace(throwable, linker, code),
            Operation::PrintTrace(None) => {
                return stack_trace::default_print(throwable, linker, code);
            }
            Operation::PrintTrace(Some(sink)) => return stack_trace::print_to(sink, linker, code),
            Operation::SetTrace => return stack_trace::set_trace(throwable, linker, code),
            Operation::AddSuppressed | Operation::GetSuppressed => {
                let array = linker.classes.load("[Ljava/lang/Throwable;")?;
                let add = matches!(self.0, Operation::AddSuppressed);
                let empty = if add {
                    suppression_checks(linker, &mut code);
                    None
                } else {
                    Some(linker.builtin_global(
                        "java/lang/Throwable/EMPTY_THROWABLE_ARRAY",
                        Value::Ref(array),
                    ))
                };
                let backing = linker.classes.reference_array().unwrap();
                return Ok(suppressed(throwable, array, backing, empty, code));
            }
        }
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

fn suppression_checks<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::RefEq,
        W::If(BlockType::Empty),
    ]);
    let self_suppression = concat::word("Self-suppression not permitted", linker);
    code.extend(new_throwable(
        linker.exception(Builtin::IllegalArgumentException),
        W::LocalGet(0),
        W::Call(self_suppression),
        true,
    ));
    code.extend([
        W::Throw(TAG),
        W::End,
        W::LocalGet(1),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    let null_suppression = concat::word("Cannot suppress a null exception.", linker);
    code.extend(new_throwable(
        linker.exception(Builtin::NullPointerException),
        W::RefNull(NULL_REF),
        W::Call(null_suppression),
        false,
    ));
    code.extend([W::Throw(TAG), W::End]);
}

fn receiver(throwable: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(0),
        W::RefCastNonNull(HeapType::Concrete(throwable)),
    ]);
}

fn field(throwable: u32, field: u32) -> W<'static> {
    W::StructGet {
        struct_type_index: throwable,
        field_index: field,
    }
}

fn set_field(throwable: u32, field: u32) -> W<'static> {
    W::StructSet {
        struct_type_index: throwable,
        field_index: field,
    }
}

fn virtual_method<R: Read + Seek>(
    caller: u32,
    class: Builtin,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    let method = MethodRef {
        class: class.name().into(),
        name: name.into(),
        descriptor: descriptor.into(),
    };
    Ok(linker.virtual_call(caller, &method, false)?.0)
}

fn cause_text<R: Read + Seek>(
    cause: u32,
    when_null: W<'static>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let throwable = linker.classes.load_builtin(Builtin::Throwable);
    let to_string = virtual_method(
        throwable,
        Builtin::Throwable,
        "toString",
        GET_MESSAGE,
        linker,
    )?;
    code.extend([
        W::LocalGet(cause),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        when_null,
        W::Else,
        W::LocalGet(cause),
        W::Call(to_string),
        W::End,
    ]);
    Ok(())
}

pub(in crate::wasm::bytecode) fn wrap_cause<R: Read + Seek>(
    class: u32,
    cause: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([W::LocalGet(cause), W::RefNull(NULL_REF)]);
    cause_text(cause, W::RefNull(NULL_REF), linker, code)?;
    code.extend([
        W::I32Const(CAUSE_LOCKED),
        W::RefNull(NULL_REF),
        W::StructNew(class),
        W::Call(linker.stack_capture(stack_trace::Capture::Ensure)),
    ]);
    Ok(())
}

// The wrapper accessor itself is not synchronized. Calling the base
// implementation takes the monitor without dispatching to a user override.
pub(in crate::wasm::bytecode) fn super_cause<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let throwable = linker.classes.load_builtin(Builtin::Throwable);
    let (get, _) = linker.special_call(
        throwable,
        &MethodRef {
            class: Builtin::Throwable.name().into(),
            name: "getCause".into(),
            descriptor: GET_CAUSE.into(),
        },
        false,
    )?;
    code.extend([W::LocalGet(0), W::Call(get)]);
    Ok(())
}

/// Snapshot a failed initialization for later NoClassDefFoundError causes.
pub(in crate::wasm::bytecode) fn initialization_error<R: Read + Seek>(
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    const DETAIL: u32 = 1;
    const SAVED: u32 = 2;
    let throwable = linker.classes.load_builtin(Builtin::Throwable);
    let wrapper = linker.exception(Builtin::ExceptionInInitializerError);
    let get_class = linker.object_class_function();
    let class_name = virtual_method(throwable, Builtin::Class, "getName", GET_MESSAGE, linker)?;
    let get_trace = virtual_method(
        throwable,
        Builtin::Throwable,
        "getStackTrace",
        TRACE_ARRAY,
        linker,
    )?;
    let thread = linker.classes.load_builtin(Builtin::Thread);
    let mut code = vec![
        W::RefNull(NULL_REF), // cause
        W::RefNull(NULL_REF), // suppressed exceptions
        W::Call(concat::word("Exception ", linker)),
        W::LocalGet(0),
        W::Call(get_class),
        W::Call(class_name),
    ];
    receiver(throwable, &mut code);
    code.extend([
        field(throwable, FLAGS_FIELD),
        W::I32Const(super::IMPLICIT_NPE),
        W::I32And,
        W::If(BlockType::Result(PAYLOAD)),
        W::RefNull(NULL_REF),
        W::Else,
    ]);
    receiver(throwable, &mut code);
    code.extend([
        field(throwable, DETAIL_FIELD),
        W::End,
        W::LocalTee(DETAIL),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::Call(concat::word(" [in thread \"", linker)),
        W::Else,
        W::Call(concat::word(": ", linker)),
        W::LocalGet(DETAIL),
        W::Call(concat::word(" [in thread \"", linker)),
        W::Call(linker.concatenate_strings(3)),
        W::End,
        W::Call(linker.current_thread()),
        W::LocalSet(SAVED),
    ]);
    if linker.classes.target_release() >= 21 {
        threads::builder::is_virtual(SAVED, linker, &mut code);
        code.extend([
            W::If(BlockType::Result(PAYLOAD)),
            W::Call(concat::word(threads::CARRIER_NAME, linker)),
            W::Else,
        ]);
    }
    code.extend([
        W::LocalGet(SAVED),
        W::RefCastNonNull(HeapType::Concrete(thread)),
        field(thread, threads::NAME),
    ]);
    if linker.classes.target_release() >= 21 {
        code.push(W::End);
    }
    code.extend([
        W::Call(concat::word("\"]", linker)),
        W::Call(linker.concatenate_strings(3)),
    ]);
    limit_initialization_detail(linker, &mut code)?;
    code.extend([
        W::Call(linker.concatenate_strings(3)),
        W::I32Const(CAUSE_LOCKED | TRACE_CAPTURED),
        W::RefNull(NULL_REF),
        W::StructNew(wrapper),
        W::LocalSet(SAVED),
    ]);
    open_catch(&mut code);
    code.extend([
        W::LocalGet(SAVED),
        W::RefCastNonNull(HeapType::Concrete(throwable)),
        W::LocalGet(0),
        W::Call(get_trace),
        set_field(throwable, TRACE_FIELD),
        W::LocalGet(SAVED),
        W::Return,
    ]);
    close_catch(&mut code);
    // If an override fails, preserve the original failure and use the
    // frames visible where the initialization error was saved.
    code.extend([
        W::Drop,
        W::LocalGet(SAVED),
        W::Call(linker.stack_capture(stack_trace::Capture::Fill)),
        W::End,
    ]);
    Ok((
        Signature {
            params: vec![Value::Ref(throwable)],
            result: Some(Value::Ref(throwable)),
        },
        Body::new(
            [
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                ValType::I32,
                ValType::I32,
                PAYLOAD,
            ],
            code,
        ),
    ))
}

// HotSpot limits the saved detail and thread suffix in modified UTF-8.
// A split final unit decodes as its unsigned leading byte. Work on a fresh
// array so clipping never changes a Java string held by the application.
fn limit_initialization_detail<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    use crate::wasm::bytecode::{documents::cast, standard};
    const DETAIL: u32 = 1;
    const TEXT: u32 = 2;
    const POS: u32 = 3;
    const LEFT: u32 = 4;
    const UNIT: u32 = 5;
    const WIDTH: u32 = 6;
    const COPY: u32 = 7;
    let chars = linker.classes.load("[C")?;
    let string = linker.runtime_string();
    code.push(W::LocalSet(TEXT));
    let source = || standard::text(TEXT, string, chars);
    code.extend(source());
    code.extend([
        W::ArrayLen,
        W::I32Const(666),
        W::I32GtU,
        W::If(BlockType::Empty),
        W::I32Const(2001),
        W::LocalGet(DETAIL),
        W::RefIsNull,
        W::I32Sub,
        W::LocalSet(LEFT),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(POS),
    ]);
    code.extend(source());
    code.extend([W::ArrayLen, W::I32GeU, W::BrIf(1)]);
    code.extend(source());
    code.extend([
        W::LocalGet(POS),
        W::ArrayGetU(chars),
        W::LocalSet(UNIT),
        W::I32Const(1),
        W::I32Const(2),
        W::I32Const(3),
        W::LocalGet(UNIT),
        W::I32Const(2048),
        W::I32LtU,
        W::Select,
        W::LocalGet(UNIT),
        W::I32Const(1),
        W::I32Sub,
        W::I32Const(127),
        W::I32LtU,
        W::Select,
        W::LocalTee(WIDTH),
        W::LocalGet(LEFT),
        W::I32GtU,
        W::If(BlockType::Empty),
        W::LocalGet(POS),
        W::LocalGet(LEFT),
        W::I32Const(0),
        W::I32GtU,
        W::I32Add,
        W::ArrayNewDefault(chars),
        W::LocalTee(COPY),
        cast(chars),
        W::I32Const(0),
    ]);
    code.extend(source());
    code.extend([
        W::I32Const(0),
        W::LocalGet(POS),
        W::ArrayCopy {
            array_type_index_dst: chars,
            array_type_index_src: chars,
        },
        W::LocalGet(LEFT),
        W::If(BlockType::Empty),
        W::LocalGet(COPY),
        cast(chars),
        W::LocalGet(POS),
        W::LocalGet(UNIT),
        W::I32Const(6),
        W::I32ShrU,
        W::I32Const(0xc0),
        W::I32Or,
        W::LocalGet(UNIT),
        W::I32Const(12),
        W::I32ShrU,
        W::I32Const(0xe0),
        W::I32Or,
        W::LocalGet(WIDTH),
        W::I32Const(2),
        W::I32Eq,
        W::Select,
        W::ArraySet(chars),
        W::End,
        W::LocalGet(COPY),
        cast(chars),
        W::StructNew(string),
        W::LocalSet(TEXT),
        W::Br(2),
        W::End,
        W::LocalGet(LEFT),
        W::LocalGet(WIDTH),
        W::I32Sub,
        W::LocalSet(LEFT),
        W::LocalGet(POS),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(POS),
        W::Br(0),
        W::End,
        W::End,
        W::End,
        W::LocalGet(TEXT),
    ]);
    Ok(())
}

fn init_cause<R: Read + Seek>(
    throwable: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    receiver(throwable, code);
    code.extend([
        field(throwable, FLAGS_FIELD),
        W::I32Const(CAUSE_LOCKED),
        W::I32And,
    ]);
    code.extend([W::LocalGet(0)]);
    code.extend(get_cause(throwable));
    code.extend([W::RefIsNull, W::I32Eqz, W::I32Or, W::If(BlockType::Empty)]);
    code.push(W::Call(concat::word("Can't overwrite cause with ", linker)));
    cause_text(1, W::Call(concat::word("a null", linker)), linker, code)?;
    code.extend([W::Call(linker.concatenate_strings(2)), W::LocalSet(2)]);
    code.extend(new_throwable(
        linker.exception(Builtin::IllegalStateException),
        W::LocalGet(0),
        W::LocalGet(2),
        true,
    ));
    code.extend([
        W::Throw(TAG),
        W::End,
        W::LocalGet(0),
        W::LocalGet(1),
        W::RefEq,
        W::If(BlockType::Empty),
    ]);
    let self_causation = concat::word("Self-causation not permitted", linker);
    code.extend(new_throwable(
        linker.exception(Builtin::IllegalArgumentException),
        W::LocalGet(0),
        W::Call(self_causation),
        true,
    ));
    code.extend([W::Throw(TAG), W::End]);
    receiver(throwable, code);
    code.extend([W::LocalGet(1), set_cause(throwable)]);
    receiver(throwable, code);
    receiver(throwable, code);
    code.extend([
        field(throwable, FLAGS_FIELD),
        W::I32Const(CAUSE_LOCKED | CAUSE_SET_LATER),
        W::I32Or,
        set_field(throwable, FLAGS_FIELD),
        W::LocalGet(0),
    ]);
    Ok(())
}

fn to_string<R: Read + Seek>(
    throwable: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let get_class = virtual_method(
        throwable,
        Builtin::Object,
        "getClass",
        "()Ljava/lang/Class;",
        linker,
    )?;
    let name = virtual_method(throwable, Builtin::Class, "getName", GET_MESSAGE, linker)?;
    let get_message = virtual_method(
        throwable,
        Builtin::Throwable,
        "getLocalizedMessage",
        GET_MESSAGE,
        linker,
    )?;
    code.extend([
        W::LocalGet(0),
        W::Call(get_class),
        W::Call(name),
        W::LocalSet(1),
        W::LocalGet(0),
        W::Call(get_message),
        W::LocalTee(2),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(1),
        W::Else,
        W::LocalGet(1),
        W::Call(concat::word(": ", linker)),
        W::LocalGet(2),
        W::Call(linker.concatenate_strings(3)),
        W::End,
    ]);
    Ok(())
}
