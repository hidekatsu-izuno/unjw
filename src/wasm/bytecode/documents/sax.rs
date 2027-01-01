//! SAX parser declarations and the Java side of the fastxml event bridge.

mod attributes;
mod bridge;
mod helpers;
pub(super) use bridge::read_stream_callback;
mod ext;
mod features;
mod filter;
pub(super) use filter::driver;
mod legacy;
mod parse_error;
pub(super) const ERROR_LOCATION: u32 = parse_error::LOCATION;

use super::*;
use crate::wasm::{
    archive_runtime::sax as abi,
    bytecode::{concat, link::NULL_REF},
};

const READER: &str = "()Lorg/xml/sax/XMLReader;";
const PARSER: &str = "()Ljavax/xml/parsers/SAXParser;";
const FACTORY: &str = "()Ljavax/xml/parsers/SAXParserFactory;";
const ELEMENT: &str = "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V";
const START_ELEMENT: &str =
    "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Lorg/xml/sax/Attributes;)V";
const TWO_STRINGS: &str = "(Ljava/lang/String;Ljava/lang/String;)V";
const SET_LOCATOR: &str = "(Lorg/xml/sax/Locator;)V";
const TEXT: &str = "([CII)V";
const ERROR: &str = "(Lorg/xml/sax/SAXParseException;)V";
pub(super) const RESOLVE_ENTITY: &str = "(Ljava/lang/String;Ljava/lang/String;)Lorg/xml/sax/InputSource;";
pub(super) const RESOLVE_ENTITY2: &str = "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Lorg/xml/sax/InputSource;";
const PARSE: &str = "(Lorg/xml/sax/InputSource;)V";
const GET_PROPERTY: &str = "(Ljava/lang/String;)Ljava/lang/Object;";
const SET_PROPERTY: &str = "(Ljava/lang/String;Ljava/lang/Object;)V";
const GET_FEATURE: &str = "(Ljava/lang/String;)Z";
const SET_FEATURE: &str = "(Ljava/lang/String;Z)V";
const LEXICAL_PROPERTY: &str = "http://xml.org/sax/properties/lexical-handler";
pub(super) const GUEST_READ: &str =
    "(Lunjw/internal/FastSaxContext;Ljava/lang/Object;I)Ljava/lang/Throwable;";
pub(super) const GUEST_RESOLVE: &str =
    "(Lunjw/internal/FastSaxContext;Ljava/lang/Object;[C[C[C[C[C)Ljava/lang/Throwable;";
pub(super) const GUEST_DOM: &str =
    "(Lunjw/internal/FastSaxContext;II)Ljava/lang/Throwable;";
const GUEST_EVENT: &str =
    "(Lunjw/internal/FastSaxContext;I[Ljava/lang/Object;II)Ljava/lang/Throwable;";

const CONTENT: u32 = 0;
const ERRORS: u32 = 1;
const DTD: u32 = 2;
const RESOLVER: u32 = 3;
const OPTIONS: u32 = abi::OPTIONS as u32;
const PARSING: u32 = 5;
const LEXICAL: u32 = 6;
const INITIAL_OPTIONS: u32 = 7;
const DOCUMENT: u32 = 8;
const LOCALE_SLOT: u32 = 9;
const DECLARATIONS: u32 = 10;
const LOCALE_TYPE: Builtin =
    Builtin::Collections(crate::wasm::bytecode::collections::Class::Locale);

const NO_REF: W<'static> = W::RefNull(NULL_REF);

#[derive(Clone, Copy)]
pub(super) enum Method {
    Filter(filter::Method),
    Abstract,
    Declaration,
    Ignore,
    Null,
    ThrowArgument,
    Factory(bool, u16, bool),
    DefaultXInclude,
    Parser,
    Reset,
    ResetUnsupported,
    Get(u32),
    Set(u32),
    ParserProperty(bool),
    ReaderProperty(bool),
    Feature(bool),
    FactoryOption(i32, bool),
    ParserOption(i32),
    Parse,
    ParseWithHandler(bool, bool),
    GuestRead,
    GuestDom,
    GuestResolve,
    GuestEvent,
    Attributes(attributes::Method),
    Extension(ext::Method),
    Helpers(helpers::Method),
    Location(u32),
    Exception(parse_error::Method),
    Legacy(legacy::Method),
    ResolveEntity,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (SaxFactory, "<init>", "()V") => Self::Ignore,
        (SaxParser, "<init>", "()V") => Self::Ignore,
        (SaxFactory, "newInstance", FACTORY) => Self::Factory(false, 8, false),
        (SaxFactory, "newDefaultInstance", FACTORY) => Self::Factory(false, 9, false),
        (SaxFactory, "newNSInstance" | "newDefaultNSInstance", FACTORY) => Self::Factory(true, 13, false),
        (SaxFactory, "newInstance", "(Ljava/lang/String;Ljava/lang/ClassLoader;)Ljavax/xml/parsers/SAXParserFactory;") => Self::Factory(false, 8, true),
        (SaxFactory, "newNSInstance", "(Ljava/lang/String;Ljava/lang/ClassLoader;)Ljavax/xml/parsers/SAXParserFactory;") => Self::Factory(true, 13, true),
        (SaxFactory, "isXIncludeAware", "()Z") => Self::FactoryOption(abi::XINCLUDE, false),
        (SaxFactory, "setXIncludeAware", "(Z)V") => Self::FactoryOption(abi::XINCLUDE, true),
        (SaxFactory, "getSchema", "()Ljavax/xml/validation/Schema;") => Self::Get(1),
        (SaxFactory, "setSchema", "(Ljavax/xml/validation/Schema;)V") => Self::Set(1),
        (SaxParser, "getSchema", "()Ljavax/xml/validation/Schema;") => Self::Null,
        (SaxParserImpl, "getSchema", "()Ljavax/xml/validation/Schema;") => Self::Get(1),
        (SaxParser, "isXIncludeAware", "()Z") => Self::DefaultXInclude,
        (SaxParserImpl, "isXIncludeAware", "()Z") => Self::ParserOption(abi::XINCLUDE),
        (SaxFactory, "isNamespaceAware", "()Z") => Self::FactoryOption(abi::NAMESPACES, false),
        (SaxFactory, "setNamespaceAware", "(Z)V") => Self::FactoryOption(abi::NAMESPACES, true),
        (SaxFactory, "isValidating", "()Z") => Self::FactoryOption(abi::VALIDATION, false),
        (SaxFactory, "setValidating", "(Z)V") => Self::FactoryOption(abi::VALIDATION, true),
        (SaxFactory, "getFeature", GET_FEATURE) => Self::Abstract,
        (SaxFactory, "setFeature", SET_FEATURE) => Self::Abstract,
        (SaxFactoryImpl | SaxReader | SaxReaderImpl, "getFeature", GET_FEATURE) => Self::Feature(false),
        (SaxFactoryImpl | SaxReader | SaxReaderImpl, "setFeature", SET_FEATURE) => Self::Feature(true),
        (SaxFactory, "newSAXParser", PARSER) => Self::Abstract,
        (SaxFactoryImpl, "newSAXParser", PARSER) => Self::Parser,
        (SaxParser, "getXMLReader", READER) => Self::Abstract,
        (SaxParserImpl, "getXMLReader", READER) => Self::Get(0),
        (SaxParser, "reset", "()V") => Self::ResetUnsupported,
        (SaxParserImpl, "reset", "()V") => Self::Reset,
        (SaxParser, "isNamespaceAware" | "isValidating", "()Z") => Self::Abstract,
        (SaxParserImpl, "isNamespaceAware", "()Z") => Self::ParserOption(abi::NAMESPACES),
        (SaxParserImpl, "isValidating", "()Z") => Self::ParserOption(abi::VALIDATION),
        (SaxParser, "getProperty", GET_PROPERTY) => Self::Abstract,
        (SaxParser, "setProperty", SET_PROPERTY) => Self::Abstract,
        (SaxParserImpl, "getProperty", GET_PROPERTY) => Self::ParserProperty(false),
        (SaxParserImpl, "setProperty", SET_PROPERTY) => Self::ParserProperty(true),
        (SaxParser, "parse", "(Lorg/xml/sax/InputSource;Lorg/xml/sax/helpers/DefaultHandler;)V") => Self::ParseWithHandler(false, false),
        (SaxParser, "parse", "(Ljava/io/InputStream;Lorg/xml/sax/helpers/DefaultHandler;)V") => Self::ParseWithHandler(true, false),
        (SaxParser, "parse", "(Ljava/io/InputStream;Lorg/xml/sax/helpers/DefaultHandler;Ljava/lang/String;)V") => Self::ParseWithHandler(true, true),
        (SaxReader, "parse", PARSE) => Self::Abstract,
        (SaxReaderImpl, "parse", PARSE) => Self::Parse,
        (SaxReader | SaxReaderImpl, "getProperty", GET_PROPERTY) => Self::ReaderProperty(false),
        (SaxReader | SaxReaderImpl, "setProperty", SET_PROPERTY) => Self::ReaderProperty(true),
        (SaxReader | SaxReaderImpl, "getContentHandler", "()Lorg/xml/sax/ContentHandler;") => Self::Get(CONTENT),
        (SaxReader | SaxReaderImpl, "getErrorHandler", "()Lorg/xml/sax/ErrorHandler;") => Self::Get(ERRORS),
        (SaxReader | SaxReaderImpl, "getDTDHandler", "()Lorg/xml/sax/DTDHandler;") => Self::Get(DTD),
        (SaxReader | SaxReaderImpl, "getEntityResolver", "()Lorg/xml/sax/EntityResolver;") => Self::Get(RESOLVER),
        (SaxReader | SaxReaderImpl, "setContentHandler", "(Lorg/xml/sax/ContentHandler;)V") => Self::Set(CONTENT),
        (SaxReader | SaxReaderImpl, "setErrorHandler", "(Lorg/xml/sax/ErrorHandler;)V") => Self::Set(ERRORS),
        (SaxReader | SaxReaderImpl, "setDTDHandler", "(Lorg/xml/sax/DTDHandler;)V") => Self::Set(DTD),
        (SaxReader | SaxReaderImpl, "setEntityResolver", "(Lorg/xml/sax/EntityResolver;)V") => Self::Set(RESOLVER),
        (SaxContentHandler, "declaration", ELEMENT) => Self::Declaration,
        (SaxDefaultHandler, "<init>", "()V") => Self::Ignore,
        (SaxContentHandler | SaxDefaultHandler, "setDocumentLocator", SET_LOCATOR) => Self::Ignore,
        (SaxContentHandler | SaxDefaultHandler, "startDocument" | "endDocument", "()V") => Self::Ignore,
        (SaxContentHandler | SaxDefaultHandler, "startElement", START_ELEMENT) => Self::Ignore,
        (SaxContentHandler | SaxDefaultHandler, "endElement", ELEMENT) => Self::Ignore,
        (SaxContentHandler | SaxDefaultHandler, "startPrefixMapping" | "processingInstruction", TWO_STRINGS) => Self::Ignore,
        (SaxContentHandler | SaxDefaultHandler, "endPrefixMapping" | "skippedEntity", "(Ljava/lang/String;)V") => Self::Ignore,
        (SaxContentHandler | SaxDefaultHandler, "characters" | "ignorableWhitespace", TEXT) => Self::Ignore,
        (SaxErrorHandler | SaxDefaultHandler, "warning" | "error", ERROR) => Self::Ignore,
        (SaxErrorHandler | SaxDefaultHandler, "fatalError", ERROR) => Self::ThrowArgument,
        (SaxDtdHandler | SaxDefaultHandler, "notationDecl", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V") => Self::Ignore,
        (SaxDtdHandler | SaxDefaultHandler, "unparsedEntityDecl", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V") => Self::Ignore,
        (SaxEntityResolver | SaxDefaultHandler, "resolveEntity", RESOLVE_ENTITY) => Self::Null,
        (SaxDefaultHandler2, "<init>", "()V") => Self::Ignore,
        (SaxLexicalHandler | SaxDefaultHandler2, "comment", TEXT) => Self::Ignore,
        (SaxLexicalHandler | SaxDefaultHandler2, "startCDATA" | "endCDATA" | "endDTD", "()V") => Self::Ignore,
        (SaxLexicalHandler | SaxDefaultHandler2, "startEntity" | "endEntity", "(Ljava/lang/String;)V") => Self::Ignore,
        (SaxLexicalHandler | SaxDefaultHandler2, "startDTD", ELEMENT) => Self::Ignore,
        (SaxDeclHandler | SaxDefaultHandler2, "elementDecl" | "internalEntityDecl", TWO_STRINGS) => Self::Ignore,
        (SaxDeclHandler | SaxDefaultHandler2, "externalEntityDecl", ELEMENT) => Self::Ignore,
        (SaxDeclHandler | SaxDefaultHandler2, "attributeDecl", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V") => Self::Ignore,
        (SaxEntityResolver2 | SaxDefaultHandler2, "getExternalSubset", RESOLVE_ENTITY) => Self::Null,
        (SaxEntityResolver2 | SaxDefaultHandler2, "resolveEntity", RESOLVE_ENTITY2) => Self::Null,
        (SaxDefaultHandler2, "resolveEntity", RESOLVE_ENTITY) => Self::ResolveEntity,
        (SaxLocator | SaxLocatorImpl | SaxParsingError, "getPublicId", STRING) => Self::Location(0),
        (SaxLocator | SaxLocatorImpl | SaxParsingError, "getSystemId", STRING) => Self::Location(1),
        (SaxLocator | SaxLocatorImpl | SaxParsingError, "getLineNumber", "()I") => Self::Location(2),
        (SaxLocator | SaxLocatorImpl | SaxParsingError, "getColumnNumber", "()I") => Self::Location(3),
        (SaxContext, "read", GUEST_READ) => Self::GuestRead,
        (SaxContext, "resolve", GUEST_RESOLVE) => Self::GuestResolve,
        (SaxContext, "domFilter", GUEST_DOM) => Self::GuestDom,
        (SaxContext, "event", GUEST_EVENT) => Self::GuestEvent,
    }

    pub(super) fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        let method = Self::operation(class, name, descriptor)
            .or_else(|| filter::find(class, name, descriptor).map(Self::Filter))
            .or_else(|| legacy::Method::operation(class, name, descriptor).map(Self::Legacy))
            .or_else(|| ext::Method::operation(class, name, descriptor).map(Self::Extension))
            .or_else(|| helpers::Method::operation(class, name, descriptor).map(Self::Helpers))
            .or_else(|| {
                attributes::Method::operation(class, name, descriptor).map(Self::Attributes)
            })
            .or_else(|| {
                parse_error::Method::operation(class, name, descriptor).map(Self::Exception)
            })?;
        if matches!(method, Self::Declaration) {
            return Some(method);
        }
        Some(
            if class.access() & INTERFACE != 0 || (class == SaxParser && name == "getParser") {
                Self::Abstract
            } else {
                method
            },
        )
    }

    pub(super) fn attributes_signatures(
        class: Class,
    ) -> impl Iterator<Item = (&'static str, &'static str)> {
        attributes::Method::operation_signatures(class)
            .chain(filter::signatures(class))
            .chain(ext::Method::operation_signatures(class))
            .chain(helpers::Method::operation_signatures(class))
    }

    pub(super) fn legacy_signatures(
        class: Class,
    ) -> impl Iterator<Item = (&'static str, &'static str)> {
        legacy::Method::operation_signatures(class)
    }

    pub(super) fn exception_signatures(
        class: Class,
    ) -> impl Iterator<Item = (&'static str, &'static str)> {
        parse_error::Method::operation_signatures(class)
    }

    pub(super) fn flags(self, class: Class) -> u16 {
        match self {
            Self::Filter(_) if class == SaxXmlReaderFactory => PUBLIC | STATIC,
            Self::Abstract => PUBLIC | ABSTRACT,
            Self::Legacy(legacy::Method::Factory(_)) => PUBLIC | STATIC,
            Self::Factory(..) | Self::GuestRead | Self::GuestDom | Self::GuestResolve | Self::GuestEvent => PUBLIC | STATIC,
            Self::Ignore if matches!(class, SaxFactory | SaxParser) => {
                crate::java::classfile::PROTECTED
            }
            _ => PUBLIC,
        }
    }

    pub(super) fn since(self) -> u16 {
        match self {
            Self::Declaration => 14,
            Self::Factory(_, release, _) => release,
            _ => 8,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        owner: Class,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Helpers(method) => return method.emit(class, owner, linker, code),
            Self::Filter(m) => return m.emit(class, linker, code),
            Self::Abstract => code.push(W::Unreachable),
            Self::Legacy(method) => return method.emit(class, owner, linker, code),
            Self::Declaration | Self::Ignore => {}
            Self::Null => code.push(NO_REF),
            Self::ThrowArgument => code.extend([W::LocalGet(1), W::Throw(exceptions::TAG)]),
            Self::DefaultXInclude => code.push(W::I32Const(0)),
            Self::Factory(aware, _, named) => {
                if named {
                    parser_provider(SaxFactory, linker, code);
                }
                code.extend([
                    W::I32Const(if aware { abi::NAMESPACES } else { 0 }),
                    NO_REF,
                    W::StructNew(instance(SaxFactoryImpl, linker)),
                ]);
            }
            Self::Parser => {
                code.extend([NO_REF, NO_REF, NO_REF, NO_REF]);
                features::factory_flags(instance(SaxFactory, linker), code);
                code.extend([
                    W::LocalTee(1),
                    W::I32Const(0),
                    NO_REF,
                    W::LocalGet(1),
                    NO_REF,
                    W::Call(crate::wasm::bytecode::instant::static_call(
                        class,
                        LOCALE_TYPE,
                        "getDefault",
                        "()Ljava/util/Locale;",
                        linker,
                    )?),
                    NO_REF,
                    W::StructNew(instance(SaxReaderImpl, linker)),
                ]);
                field(instance(SaxFactory, linker), 1, 0, code);
                code.push(W::StructNew(instance(SaxParserImpl, linker)));
                return Ok(vec![ValType::I32]);
            }
            Self::ResetUnsupported => throw(Builtin::UnsupportedOperationException, linker, code),
            Self::Reset => {
                field(class, 0, 0, code);
                code.push(W::LocalSet(1));
                let reader = instance(SaxReaderImpl, linker);
                for slot in [CONTENT, ERRORS, DTD, RESOLVER, LEXICAL, DOCUMENT, DECLARATIONS] {
                    write(reader, 1, slot, NO_REF, code);
                }
                code.extend([W::LocalGet(1), cast(reader)]);
                field(reader, INITIAL_OPTIONS, 1, code);
                code.push(W::StructSet {
                    struct_type_index: reader,
                    field_index: OPTIONS,
                });
                return Ok(vec![PAYLOAD]);
            }
            Self::ParserOption(mask) => {
                field(class, 0, 0, code);
                let reader = instance(SaxReaderImpl, linker);
                code.extend([
                    cast(reader),
                    get(reader, OPTIONS),
                    W::I32Const(mask),
                    W::I32And,
                    W::I32Eqz,
                    W::I32Eqz,
                ]);
            }
            Self::Get(slot) => field(class, slot, 0, code),
            Self::Set(slot) => write(class, 0, slot, W::LocalGet(1), code),
            Self::ParserProperty(set) => {
                field(class, 0, 0, code);
                code.push(W::LocalGet(1));
                let (name, descriptor) = if set {
                    code.push(W::LocalGet(2));
                    ("setProperty", SET_PROPERTY)
                } else {
                    ("getProperty", GET_PROPERTY)
                };
                code.push(W::Call(call(SaxReader, name, descriptor, linker)?));
            }
            Self::ReaderProperty(set) => {
                code.extend([
                    W::Call(concat::word(
                        "http://apache.org/xml/properties/locale",
                        linker,
                    )),
                    W::LocalGet(1),
                    W::Call(linker.string_equals()),
                    W::If(BlockType::Empty),
                ]);
                if set {
                    let locale = linker.classes.load_builtin(LOCALE_TYPE);
                    code.push(W::LocalGet(2));
                    linker.checked_cast(locale, 2, code);
                    code.push(W::Drop);
                    write(class, 0, LOCALE_SLOT, W::LocalGet(2), code);
                } else {
                    field(class, LOCALE_SLOT, 0, code);
                }
                code.extend([W::Return, W::End]);
                handler_property(class, set, linker, code);
            }
            Self::Feature(set) => {
                return Ok(features::emit(
                    class,
                    owner == SaxFactoryImpl,
                    set,
                    linker,
                    code,
                ));
            }
            Self::FactoryOption(mask, set) => features::factory_option(class, mask, set, code),
            Self::Location(slot) => {
                if owner == SaxParsingError {
                    field(class, parse_error::LOCATION + slot, 0, code);
                    if slot >= 2 {
                        code.extend([W::I32Const(1), W::I32Sub]);
                    }
                } else {
                    field(class, slot, 0, code);
                }
            }
            Self::Exception(method) => return method.emit(class, linker, code),
            Self::ResolveEntity => code.extend([
                W::LocalGet(0),
                NO_REF,
                W::LocalGet(1),
                NO_REF,
                W::LocalGet(2),
                W::Call(call(
                    SaxEntityResolver2,
                    "resolveEntity",
                    RESOLVE_ENTITY2,
                    linker,
                )?),
            ]),
            Self::ParseWithHandler(stream, system_id) => {
                return parse_with_handler(stream, system_id, false, linker, code);
            }
            Self::Parse => return bridge::parse(class, linker, code),
            Self::GuestRead => return bridge::read(class, linker, code),
            Self::GuestResolve => return super::transform::resolve_entity(class, linker, code),
            Self::GuestDom => return super::dom::filter_event(class, linker, code),
            Self::GuestEvent => return bridge::event(class, linker, code),
            Self::Extension(method) => return method.emit(class, owner, linker, code),
            Self::Attributes(method) => return method.emit(class, linker, code),
        }
        Ok(Vec::new())
    }
}

fn handler_property<R: Read + Seek>(
    reader: u32,
    set: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    nonnull_with(1, Builtin::NullPointerException, linker, code);
    for (name, slot, interface) in [
        (LEXICAL_PROPERTY, LEXICAL, SaxLexicalHandler),
        ("http://xml.org/sax/properties/declaration-handler", DECLARATIONS, SaxDeclHandler),
    ] {
        code.extend([
            W::Call(concat::word(name, linker)),
            W::LocalGet(1),
            W::Call(linker.string_equals()),
            W::If(BlockType::Empty),
        ]);
        if set {
            let ty = linker.classes.load_builtin(Builtin::Document(interface));
            code.extend([
                W::LocalGet(2), W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty), W::LocalGet(2),
            ]);
            linker.type_test(ty, code);
            code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
            let class = interface.name().replace('/', ".");
            let message = format!("The value specified for property '{name}' cannot be casted to {class}.");
            parse_error::throw_message(
                linker.exception(Builtin::Document(SaxNotSupported)),
                W::Call(concat::word(&message, linker)),
                code,
            );
            code.extend([W::End, W::End]);
            write(reader, 0, slot, W::LocalGet(2), code);
        } else {
            field(reader, slot, 0, code);
        }
        code.extend([W::Return, W::End]);
    }
    code.extend([
        W::Call(concat::word("Property '", linker)),
        W::LocalGet(1),
        W::Call(concat::word("' is not recognized.", linker)),
        W::Call(linker.concatenate_strings(3)),
        W::LocalSet(1),
    ]);
    parse_error::throw_message(
        linker.exception(Builtin::Document(SaxNotRecognized)),
        W::LocalGet(1),
        code,
    );
}

fn parse_with_handler<R: Read + Seek>(
    stream: bool,
    system_id: bool,
    legacy: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (api, getter, ty, setter, ty_handler) = if legacy {
        (
            SaxLegacyParser,
            "getParser",
            legacy::PARSER_TYPE,
            "setDocumentHandler",
            legacy::SET_DOCUMENT,
        )
    } else {
        (
            SaxReader,
            "getXMLReader",
            READER,
            "setContentHandler",
            "(Lorg/xml/sax/ContentHandler;)V",
        )
    };
    let reader = if system_id { 4 } else { 3 };
    nonnull_with(1, Builtin::IllegalArgumentException, linker, code);
    if stream {
        code.extend([
            W::LocalGet(1),
            NO_REF,
            if system_id { W::LocalGet(3) } else { NO_REF },
            NO_REF,
            NO_REF,
            W::StructNew(instance(InputSource, linker)),
            W::LocalSet(1),
        ]);
    }
    code.extend([
        W::LocalGet(0),
        W::Call(call(SaxParser, getter, ty, linker)?),
        W::LocalSet(reader),
    ]);
    code.extend([
        W::LocalGet(2),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    for (name, descriptor) in [
        (setter, ty_handler),
        ("setErrorHandler", "(Lorg/xml/sax/ErrorHandler;)V"),
        ("setDTDHandler", "(Lorg/xml/sax/DTDHandler;)V"),
        ("setEntityResolver", "(Lorg/xml/sax/EntityResolver;)V"),
    ] {
        code.extend([
            W::LocalGet(reader),
            W::LocalGet(2),
            W::Call(call(api, name, descriptor, linker)?),
        ]);
    }
    code.extend([
        W::End,
        W::LocalGet(reader),
        W::LocalGet(1),
        W::Call(call(api, "parse", PARSE, linker)?),
    ]);
    Ok(vec![PAYLOAD])
}

fn call<R: Read + Seek>(
    owner: Class,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    virtual_call(Builtin::Document(owner), name, descriptor, linker)
}

fn get(class: u32, slot: u32) -> W<'static> {
    W::StructGet {
        struct_type_index: class,
        field_index: slot,
    }
}

fn write(class: u32, local: u32, slot: u32, value: W<'static>, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(local),
        cast(class),
        value,
        W::StructSet {
            struct_type_index: class,
            field_index: slot,
        },
    ]);
}
